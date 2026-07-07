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
3. (Planned) automatic download from GitHub releases

<!-- TODO(phase 5): settings reference (VSCode key -> Zed location), troubleshooting -->

## License

Apache-2.0
