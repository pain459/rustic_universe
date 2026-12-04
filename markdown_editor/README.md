# Markdown Editor

A markdown editor with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine.

## Features

### Markdown → HTML

| Element | Syntax | Example |
|---|---|---|
| Heading 1–6 | `# … ######` | `## Section` |
| Bold | `**text**` or `__text__` | `**bold**` |
| Italic | `*text*` or `_text_` | `*italic*` |
| Bold+Italic | `***text***` | `***both***` |
| Inline code | `` `code` `` | `` `fn main()` `` |
| Code block | ` ``` ` fenced | ` ```rust … ``` ` |
| Link | `[text](url)` | `[docs](https://…) ` |
| Image | `![alt](url)` | `![logo](img.png)` |
| Unordered list | `- item` or `* item` | `- first` |
| Ordered list | `1. item` | `1. first` |
| Blockquote | `> text` | `> quoted` |
| Horizontal rule | `---` / `***` / `___` | `---` |
| Paragraph | consecutive lines | `line1\nline2` |

### Statistics

`compute_stats(md)` returns:
- Word count, character count, line count
- Heading counts by level (H1–H6)
- Link count, code block count

### Outline / Table of Contents

`extract_outline(md)` returns a list of headings with level, text, and line number.
Useful for generating a TOC sidebar.

### Lint

`lint_markdown(md)` checks for:
- Missing space after `#` in headings
- Inconsistent list markers (mixing `-` and `*`)
- Unclosed code blocks
- Unclosed bold/italic
- Lines longer than 200 characters
- Multiple consecutive blank lines

## Architecture

Two layers:

- **`src/lib.rs`** — pure Rust engine (no UI, no I/O, no dependencies).
  Markdown parser → HTML renderer, statistics, outline, lint.
  Fully unit-tested in isolation.
- **`web/src/app.ts`** — TypeScript web UI. Contains a standalone mirror of
  the Rust engine (markdown→HTML, stats, outline, lint) so the web UI works
  without shelling out to a Rust CLI. Split-pane editor with live preview,
  toolbar, and status bar.

## Run

### Web UI

```sh
cd markdown_editor/web
npm install
npm run build    # bundles app.ts → app.js via esbuild
npm run serve    # serves on http://localhost:8081
```

## Test

```sh
# Rust engine
cargo test -p markdown_editor

# TypeScript engine + UI (43 tests)
cd markdown_editor/web
npm test
```

## Using the Rust engine as a library

```rust
use markdown_editor::{md_to_html, compute_stats, extract_outline, lint_markdown};

let md = "# Hello\n\nWorld **bold** [link](x)";
let html = md_to_html(md);
println!("{}", html);

let stats = compute_stats(md);
println!("{} words, {} links", stats.words, stats.links);

let outline = extract_outline(md);
for h in &outline {
    println!("H{}: {} (line {})", h.level, h.text, h.line);
}

let issues = lint_markdown(md);
for issue in &issues {
    println!("L{}: {}", issue.line, issue.message);
}
```
