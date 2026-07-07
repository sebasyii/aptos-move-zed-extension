# Move on Aptos — Zed Extension

[Move](https://aptos.dev/en/build/smart-contracts) language support for
[Zed](https://zed.dev), powered by
[`aptos-language-server`](https://github.com/aptos-labs/move-vscode-extension).

## Features

- Syntax highlighting via the official
  [tree-sitter-move-on-aptos](https://github.com/aptos-labs/tree-sitter-move-on-aptos) grammar
- Full LSP support through `aptos-language-server`: completion, hover,
  go-to-definition, references, rename, diagnostics, inlay hints, and
  formatting via movefmt

## Language server installation

The extension looks for `aptos-language-server` in this order:

1. A binary path configured in Zed settings:

   ```json
   {
     "lsp": {
       "aptos-language-server": {
         "binary": {
           "path": "/path/to/aptos-language-server",
           "arguments": []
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

VSCode-client-only options (`server.path`, `server.extraEnv`, `trace.server`,
`statusBar.*`, `dap.*`, `showSyntaxTree`, `initializeStopped`) do not apply.
Use `lsp.aptos-language-server.binary.{path,arguments,env}` to control the
server binary instead.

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

<!-- TODO(phase 5): full VSCode key -> Zed location mapping table, troubleshooting -->

## License

Apache-2.0
