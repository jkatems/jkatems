# Jkatems VS Code Extension

This extension starts the Jkatems language server with:

```bash
jkatems lsp
```

During local development, build the compiler first:

```bash
cargo build
```

Then open this folder in VS Code and run the extension host. The extension looks for `target/debug/jkatems` in the workspace. If the binary lives elsewhere, set:

```json
{
  "jkatems.serverPath": "/absolute/path/to/jkatems"
}
```

Supported files:

- `.jk`
- `.jkatems`

Implemented LSP features:

- diagnostics on open/change;
- document symbols;
- go-to-definition for known local symbols;
- hover for variables, functions and builtins;
- completion for keywords, builtins and visible symbols.
