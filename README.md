# Move on Aptos — Zed Extension

[Move](https://aptos.dev/en/build/smart-contracts) language support for
[Zed](https://zed.dev), powered by
[`aptos-language-server`](https://github.com/aptos-labs/move-vscode-extension)
and the official
[tree-sitter-move-on-aptos](https://github.com/aptos-labs/tree-sitter-move-on-aptos)
grammar.

## Features

- Syntax highlighting, outline, code folding, and bracket matching for Move,
  including Move 2 syntax (enums, receiver-style calls) and the spec language
- Full LSP support via `aptos-language-server`: completion, hover,
  go-to-definition, find references, rename, diagnostics, signature help,
  document/workspace symbols, code actions, selection ranges, and inlay hints
- Formatting via [movefmt](https://github.com/movebit/movefmt) (through the
  language server)
- Optional LSP semantic highlighting on top of tree-sitter
- Run `#[test]` functions directly from the editor via runnables

## Requirements

- To resolve dependencies (e.g. `AptosFramework`), packages must have been
  compiled at least once: run `aptos move compile` in the package directory.
  The language server does not download dependencies itself.
- For formatting, `movefmt` must be installed (`aptos update movefmt` or from
  source). Point the server at a custom location with the `movefmt.path`
  setting if it is not on your `PATH`.

## Language server installation

The extension looks for `aptos-language-server` in this order:

1. A binary path configured in Zed settings:

   ```json
   {
     "lsp": {
       "aptos-language-server": {
         "binary": {
           "path": "/path/to/aptos-language-server",
           "arguments": ["lsp-server"],
           "env": {}
         }
       }
     }
   }
   ```

2. `aptos-language-server` on your `PATH`
3. A previously downloaded binary in the extension cache
4. Automatic download of the latest release from
   [aptos-labs/move-vscode-extension](https://github.com/aptos-labs/move-vscode-extension/releases)

Prebuilt binaries exist for macOS (arm64, x64), Linux (x64), and Windows (x64).
On other platforms (e.g. Linux arm64), install the server yourself and put it
on your `PATH`:

```sh
cargo install --git https://github.com/aptos-labs/move-vscode-extension aptos-language-server
```

## Server settings

Settings are passed through to `aptos-language-server` from
`lsp.aptos-language-server.settings` in your Zed settings. The keys are the
same as the VSCode extension's `move-on-aptos.*` options, minus the prefix:

```json
{
  "lsp": {
    "aptos-language-server": {
      "settings": {
        "aptosPath": null,
        "completion": { "autoimport": { "enable": false } },
        "diagnostics": {
          "enable": true,
          "disabled": ["missing-const-doc-comment"],
          "enableOnly": [],
          "needsTypeAnnotation": false
        },
        "inlayHints": {
          "renderColons": true,
          "parameterHints": { "enable": true },
          "rangeExclusiveHints": { "enable": true },
          "typeHints": {
            "enable": true,
            "hideClosureParameter": false,
            "showForTuples": true
          }
        },
        "lens": {
          "enable": true,
          "location": "above_name",
          "run": { "enable": true },
          "specifications": { "enable": true }
        },
        "movefmt": { "path": null, "extraArgs": [] },
        "tests": { "extraArgs": [] }
      }
    }
  }
}
```

### Migrating from VSCode

| VSCode (`settings.json`)                  | Zed (`settings.json`)                                        |
| ----------------------------------------- | ------------------------------------------------------------ |
| `move-on-aptos.server.path`               | `lsp.aptos-language-server.binary.path`                       |
| `move-on-aptos.server.extraEnv`           | `lsp.aptos-language-server.binary.env`                        |
| `move-on-aptos.<any other key>`           | `lsp.aptos-language-server.settings.<key>`                    |
| `editor.formatOnSave`                     | `"languages": { "Move": { "format_on_save": "on" } }`         |
| inlay hint display toggles                | `"inlay_hints": { "enabled": true }` (global or per-language) |

VSCode-client-only options (`trace.server`, `statusBar.*`, `dap.*`,
`showSyntaxTree`, `initializeStopped`) have no Zed equivalent.

### Not ported 1:1 from the VSCode extension

- **Run/Debug code lenses** (`lens.run`): Zed does not execute code lenses.
  Use the runnables instead — a play button appears next to each `#[test]`
  function and runs `aptos move test --filter <name>` (see Tasks below).
- **Organize Imports command**: uses a custom LSP request
  (`aptos-language-server/organizeImports`) that Zed cannot invoke. Regular
  code actions (including auto-import completions) still work.
- **Syntax tree view / analyzer status / server version commands**: custom
  LSP requests, not reachable from Zed. For a tree-sitter (not server) syntax
  tree, use Zed's `dev: open syntax tree view`.
- **Move debugger (`dap.*`)**: the VSCode DAP integration is not part of this
  extension.

## Tasks and running tests

`#[test]` functions get a runnable indicator in the gutter, wired to:

```sh
aptos move test --filter <function_name>
```

Tasks run from the worktree root. If your `Move.toml` lives in a
subdirectory, define your own task in `.zed/tasks.json` with the appropriate
`"cwd"`, reusing the `move-test` tag:

```json
[
  {
    "label": "aptos move test $ZED_SYMBOL",
    "command": "aptos",
    "args": ["move", "test", "--filter", "$ZED_SYMBOL"],
    "cwd": "$ZED_WORKTREE_ROOT/contracts",
    "tags": ["move-test"]
  }
]
```

The `aptos move test` / `aptos move compile` tasks are also available via
`task: spawn`. All of them require the
[Aptos CLI](https://aptos.dev/en/build/cli) on your `PATH`.

## Formatting

The server formats through `movefmt`. Enable format-on-save for Move:

```json
{
  "languages": {
    "Move": {
      "format_on_save": "on"
    }
  }
}
```

## Semantic tokens

`aptos-language-server` provides rust-analyzer-style semantic highlighting on
top of tree-sitter. Zed has this **off by default**; opt in per language:

```json
{
  "languages": {
    "Move": {
      "semantic_tokens": "combined"
    }
  }
}
```

`"combined"` layers LSP tokens over tree-sitter highlighting; `"full"` uses
LSP tokens exclusively. The extension ships mappings for the server's
non-standard token types (e.g. `builtinType`, `boolean`, operator and
punctuation subtypes) in `languages/move/semantic_token_rules.json`; you can
override any of them via `semantic_token_rules` in your Zed settings.

## Troubleshooting

- **No diagnostics / features missing**: make sure the package compiles:
  `aptos move compile`. The server needs resolvable dependencies.
- **Which binary is running?** Open the language server logs:
  `dev: open language server logs` from the command palette, which also shows
  the server's stderr. The download cache lives in the extension work
  directory (`~/.local/share/zed/extensions/work/move-on-aptos` on Linux,
  `~/Library/Application Support/Zed/extensions/work/move-on-aptos` on macOS).
- **Formatting fails**: install `movefmt`, or set `movefmt.path`. Version
  mismatches are reported in the server logs.
- **Verbose logging**: launch Zed as `zed --foreground` in a terminal to see
  extension and language server output, or check the Zed log via
  `zed: open log`.
- **Restart the server**: `editor: restart language server` from the command
  palette.

## License

Apache-2.0
