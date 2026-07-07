use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

const SERVER_BINARY_NAME: &str = "aptos-language-server";

struct MoveOnAptosExtension;

impl zed::Extension for MoveOnAptosExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let mut args: Vec<String> = Vec::new();

        // 1. Binary path configured in Zed settings:
        //    { "lsp": { "aptos-language-server": { "binary": { "path": "...", "arguments": [...] } } } }
        if let Ok(lsp_settings) = LspSettings::for_worktree(SERVER_BINARY_NAME, worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(binary_args) = binary.arguments {
                    args = binary_args;
                }
                if let Some(path) = binary.path {
                    return Ok(zed::Command {
                        command: path,
                        args,
                        env: Default::default(),
                    });
                }
            }
        }

        // 2. Binary on $PATH (e.g. installed via cargo).
        if let Some(path) = worktree.which(SERVER_BINARY_NAME) {
            return Ok(zed::Command {
                command: path,
                args,
                env: Default::default(),
            });
        }

        // 3. Download from GitHub releases: implemented in Phase 2.
        Err(format!(
            "{SERVER_BINARY_NAME} not found. Install it on your PATH or set \
             `lsp.{SERVER_BINARY_NAME}.binary.path` in your Zed settings."
        ))
    }
}

zed::register_extension!(MoveOnAptosExtension);
