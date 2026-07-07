use std::fs;
use zed_extension_api::{self as zed, serde_json, settings::LspSettings, LanguageServerId, Result};

const SERVER_BINARY_NAME: &str = "aptos-language-server";
const GITHUB_RELEASE_REPO: &str = "aptos-labs/move-vscode-extension";

/// The configuration section the server queries via `workspace/configuration`
/// after a `workspace/didChangeConfiguration` notification. Zed indexes the
/// value returned by `language_server_workspace_configuration` by this key.
const CONFIG_SECTION: &str = "move-on-aptos";

struct MoveOnAptosExtension {
    cached_binary_path: Option<String>,
}

impl MoveOnAptosExtension {
    fn language_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let (platform, _arch) = zed::current_platform();

        // Without the `lsp-server` subcommand the binary exits immediately.
        let mut args: Vec<String> = vec!["lsp-server".to_string()];
        let mut env: Vec<(String, String)> = match platform {
            zed::Os::Mac | zed::Os::Linux => worktree.shell_env(),
            zed::Os::Windows => Vec::new(),
        };

        // 1. Binary configured in Zed settings:
        //    { "lsp": { "aptos-language-server": { "binary": { "path": "...", "arguments": [], "env": {} } } } }
        if let Ok(lsp_settings) = LspSettings::for_worktree(SERVER_BINARY_NAME, worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(arguments) = binary.arguments {
                    args = arguments;
                }
                if let Some(binary_env) = binary.env {
                    env.extend(binary_env);
                }
                if let Some(path) = binary.path {
                    return Ok(zed::Command { command: path, args, env });
                }
            }
        }

        // 2. Binary on $PATH (e.g. installed via `cargo install` or `cargo xtask install --server`).
        if let Some(path) = worktree.which(SERVER_BINARY_NAME) {
            return Ok(zed::Command { command: path, args, env });
        }

        // 3. Previously downloaded binary, still present in the extension work dir.
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(zed::Command {
                    command: path.clone(),
                    args,
                    env,
                });
            }
        }

        // 4. Download from GitHub releases.
        let binary_path = self
            .download_from_github_release(language_server_id, platform)
            .inspect_err(|err| {
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::Failed(err.clone()),
                );
            })?;

        self.cached_binary_path = Some(binary_path.clone());
        Ok(zed::Command {
            command: binary_path,
            args,
            env,
        })
    }

    /// Downloads the latest `aptos-language-server` release asset for the
    /// current platform into the extension work dir and returns the binary path.
    ///
    /// Release assets are named `aptos-language-server-<target-triple>.<gz|zip>`
    /// (see `xtask/src/dist.rs` in move-vscode-extension): a bare gzipped binary
    /// on macOS/Linux, a zip containing `aptos-language-server.exe` on Windows.
    fn download_from_github_release(
        &mut self,
        language_server_id: &LanguageServerId,
        platform: zed::Os,
    ) -> Result<String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = zed::latest_github_release(
            GITHUB_RELEASE_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (_, arch) = zed::current_platform();
        let target_triple = match (platform, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
            (zed::Os::Mac, zed::Architecture::X8664) => "x86_64-apple-darwin",
            (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-gnu",
            (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
            (platform, arch) => {
                return Err(format!(
                    "no prebuilt {SERVER_BINARY_NAME} release for {platform:?}/{arch:?}. \
                     Build it from source instead: `cargo install --git \
                     https://github.com/{GITHUB_RELEASE_REPO} aptos-language-server` \
                     and make sure it is on your PATH."
                ));
            }
        };

        let asset_extension = match platform {
            zed::Os::Windows => "zip",
            zed::Os::Mac | zed::Os::Linux => "gz",
        };
        let asset_name = format!("{SERVER_BINARY_NAME}-{target_triple}.{asset_extension}");
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| {
                format!("release {} has no asset named {asset_name}", release.version)
            })?;

        let version_dir = format!("{SERVER_BINARY_NAME}-{}", release.version);
        let binary_path = match platform {
            zed::Os::Windows => format!("{version_dir}/{SERVER_BINARY_NAME}.exe"),
            zed::Os::Mac | zed::Os::Linux => format!("{version_dir}/{SERVER_BINARY_NAME}"),
        };

        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            match platform {
                zed::Os::Windows => {
                    zed::download_file(
                        &asset.download_url,
                        &version_dir,
                        zed::DownloadedFileType::Zip,
                    )
                    .map_err(|err| format!("failed to download {asset_name}: {err}"))?;
                }
                zed::Os::Mac | zed::Os::Linux => {
                    fs::create_dir_all(&version_dir)
                        .map_err(|err| format!("failed to create {version_dir}: {err}"))?;
                    zed::download_file(
                        &asset.download_url,
                        &binary_path,
                        zed::DownloadedFileType::Gzip,
                    )
                    .map_err(|err| format!("failed to download {asset_name}: {err}"))?;
                    zed::make_file_executable(&binary_path)?;
                }
            }

            // Drop older cached versions.
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    if entry.file_name().to_str() != Some(&version_dir) {
                        fs::remove_dir_all(entry.path()).ok();
                    }
                }
            }
        }

        Ok(binary_path)
    }
}

impl zed::Extension for MoveOnAptosExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        self.language_server_binary(language_server_id, worktree)
    }

    /// The server reads its configuration from `initializationOptions` at
    /// startup (rust-analyzer style): the flattened `move-on-aptos` config
    /// object. Users put it under `lsp.aptos-language-server.settings`; an
    /// explicit `initialization_options` takes precedence if both are set.
    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let lsp_settings = LspSettings::for_worktree(SERVER_BINARY_NAME, worktree).ok();
        Ok(lsp_settings
            .and_then(|settings| settings.initialization_options.or(settings.settings)))
    }

    /// After `workspace/didChangeConfiguration`, the server re-queries its
    /// configuration with `workspace/configuration` for the section
    /// `"move-on-aptos"`. Zed resolves that request by indexing the object
    /// returned here with the section name, so wrap the settings accordingly.
    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree(SERVER_BINARY_NAME, worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings)
            .unwrap_or_else(|| serde_json::json!({}));
        Ok(Some(serde_json::json!({ CONFIG_SECTION: settings })))
    }
}

zed::register_extension!(MoveOnAptosExtension);
