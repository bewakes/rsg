# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

RSG is a fast static site generator built in Rust, inspired by Hakyll. It processes Markdown content with YAML front matter using Handlebars templates to generate static websites.

## Development Commands

### Building and Testing
```bash
# Build the project
cargo build

# Run tests
cargo test

# Build release version
cargo build --release

# Install locally for testing
cargo install --path .
```

### Running the Application
```bash
# Initialize a new site
cargo run -- init [path]

# Build a site
cargo run -- build -s source_dir -o output_dir

# Watch for changes and rebuild
cargo run -- watch -s source_dir -o output_dir

# Serve built site locally
cargo run -- serve -s source_dir -o output_dir -p 3000
```

### Development Testing (via Makefile)
```bash
# Run example build with test data
make run

# Serve example site
make serve
```

## Code Architecture

### Core Components

- **SiteGenerator** (`src/generator.rs`): Main engine that coordinates the build process
- **Post** (`src/post.rs`): Represents markdown content with front matter metadata
- **SiteConfig** (`src/config.rs`): Site configuration from `config.yaml`
- **ConceptsContainer** (`src/concept.rs`): Handles special concept pages with structured JSON content

### Template System

- Templates use Handlebars syntax stored in `templates/` directory
- Context objects (`src/context.rs`) provide data to templates:
  - `PostContext`: Individual post rendering
  - `ArchiveContext`: Post listing pages
  - `TagContext`: Tag-specific pages
  - `LayoutContext`: Base layout wrapper

### Content Processing Pipeline

1. Parse YAML front matter from markdown files
2. Convert markdown to HTML using pulldown-cmark
3. Apply appropriate Handlebars template
4. Generate tag pages and archive listings
5. Copy static assets
6. Handle special concept pages (JSON-structured educational content)

### File Structure Patterns

```
project/
├── config.yaml          # Site configuration
├── content/             # Markdown content
│   └── posts/           # Blog posts
├── templates/           # Handlebars templates
│   └── default/         # Default theme templates
└── static/              # Static assets (copied as-is)
```

### Key Dependencies

- **clap**: CLI argument parsing
- **handlebars**: Template rendering
- **pulldown-cmark**: Markdown processing
- **gray_matter**: YAML front matter parsing
- **serde_yaml/serde_json**: Configuration and data serialization
- **notify**: File watching for development
- **warp**: Development server

### Special Features

- **Concepts**: Educational content with structured JSON format including quizzes, examples, and scenarios
- **Tag System**: Automatic generation of tag-specific archive pages
- **Watch Mode**: Development server with auto-rebuild
- **Flexible Templates**: Support for different content types via template selection