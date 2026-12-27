# Inkwell

[简体中文](./README.md)

Lightweight static site generator that renders Markdown source files into HTML pages, supporting Frontmatter metadata parsing, concurrent multi-page generation, and a plugin-style page processor.

## Features

- **Multiple subcommands**: `build`, `new`, `version`, `default`, with command-line argument parsing and dispatch, and persistent input/output directories via `default` command and `config.cfg`
- **Markdown parsing**: Powered by `pulldown-cmark`, supports headings, bold, italic, inline code, links, unordered lists, paragraphs, tables, strikethrough, task lists
- **Frontmatter metadata**: YAML-style `---` delimiters, automatically parses title, author and other metadata
- **Plugin-style page processor**: `PageProcessor` trait + `Box<dyn PageProcessor>` dynamic dispatch, built-in `MarkdownProcessor`
- **Concurrent generation**: `std::thread` + `Arc<ProcessorRegistry>`, each `.md` file rendered in an independent thread
- **Structured error handling**: Custom `SitegenError` implementing `std::error::Error`, `?` operator propagation, targeted error messages by type
- **Multi-module structure**: `src/lib.rs` exports core modules, `src/bin/main.rs` handles entry and dispatch only

## Quick Start

### Build

```bash
# Enter project directory
cd Inkwell

# Build (first time will download pulldown-cmark dependency)
cargo build --release

# Check version
inkwell version

# Create example site source directory
inkwell new ./my-site

# Save input/output directories to config file
inkwell default ./my-site ./out

# Render Markdown directory to HTML
inkwell build ./my-site ./out
