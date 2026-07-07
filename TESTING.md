# Manual test checklist

Everything here needs the Zed GUI and must be verified by a human. Run through
it before publishing and after any grammar/query/adapter change.

Setup: `zed: install dev extension` from the command palette, select this
directory. Then open a real Move package (e.g. a checkout of
`aptos-core/aptos-move/framework/aptos-framework`) that has been compiled once
with `aptos move compile`.

## Grammar and queries

- [ ] `.move` files open with language "Move" (status bar, bottom right)
- [ ] Highlighting looks right in a large file (`coin.move`): keywords, types,
      abilities after `has`, `#[attributes]`, addresses (`@aptos_framework`),
      `///` doc comments styled distinctly from `//` comments, spec blocks
- [ ] Outline panel (`outline: toggle`) shows modules, structs (with
      `public`/`native` context), enums + variants, consts, functions (with
      `public entry fun` context), spec blocks, struct fields
- [ ] Brackets: matching/auto-close for `()[]{}`, `<>` in generics, `|param|`
      lambdas; typing `"` auto-closes only outside strings/comments
- [ ] Indentation: new line inside a block/struct literal/match arm indents;
      closing `}` outdents
- [ ] Code folding works on functions, structs, spec blocks
- [ ] Vim mode: `af`/`if` select around/inside a function; `ac`/`ic` around a
      struct or module body; `gc` comment textobjects
- [ ] A play button appears next to `#[test]` functions (including
      parameterized `#[test(a = @0x1)]`), and NOT next to `#[test_only]`
      helpers; running it executes `aptos move test --filter <name>`

## Language server — binary resolution (test all three paths)

- [ ] **Download path**: with no `aptos-language-server` on PATH and no
      `binary.path` setting, the extension downloads the latest release
      (status shows checking/downloading), and the server starts. Verify the
      binary landed under the extension work dir
      (`~/.local/share/zed/extensions/work/move-on-aptos/` on Linux)
- [ ] Downloaded binary runs: `<work-dir>/aptos-language-server-<version>/aptos-language-server --version`
- [ ] **PATH path**: put the server on PATH (`cargo install ...` or symlink),
      restart the server, confirm via the LSP logs that the PATH binary is used
- [ ] **Settings path**: set `lsp.aptos-language-server.binary.path` to a
      specific binary, restart, confirm it wins over PATH
- [ ] Unsupported-platform error message appears on e.g. linux-arm64 (skip if
      no such machine available)

## Language server — features

- [ ] Diagnostics appear (introduce a type error; also check a
      `missing-const-doc-comment` style lint is suppressed per default settings)
- [ ] Completion, including auto-import suggestions when
      `completion.autoimport.enable: true`
- [ ] Hover docs, go-to-definition (into framework deps too), find references,
      rename (prepare + apply), document highlights
- [ ] Signature help while typing a call
- [ ] Inlay hints when enabled in Zed settings (type hints, parameter hints)
- [ ] Formatting: `editor: format` runs movefmt; `format_on_save` works;
      missing movefmt produces a clear log message rather than a crash
- [ ] `$/progress` indicators show during initial indexing
- [ ] Settings passthrough: set e.g. `inlayHints.typeHints.enable: false`
      under `lsp.aptos-language-server.settings`, restart server, verify the
      hints disappear (checks initializationOptions); change it again while
      running and save settings — verify live reload (checks
      workspace/configuration wrapping)
- [ ] Semantic tokens: set `"languages": {"Move": {"semantic_tokens": "combined"}}`,
      confirm constants/methods/etc. pick up server styling and nothing
      renders as unstyled text

## Regression checks

- [ ] Open a Move 2 file with enums/receiver calls — no ERROR-node artifacts
      in highlighting (`fungible_asset.move` exercises both)
- [ ] Open a `.spec.move` file — parses and highlights
- [ ] Large file performance: `coin.move` (2.2k lines) scrolls smoothly
- [ ] Non-package loose `.move` file: extension doesn't crash; server may
      report no package (that's fine, no hard errors)
