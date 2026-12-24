# RSG - Rust Static Site Generator

A fast and flexible static site generator built in Rust, inspired by Hakyll.

## Features

- **Fast Builds**: Parallel processing and efficient file handling
- **Markdown Processing**: Full CommonMark support with YAML front matter
- **Handlebars Templates**: Flexible templating system with partials and helpers
- **Auto Tag Pages**: Automatic generation of tag-based archive pages
- **Development Server**: Watch mode with auto-rebuild and local serving
- **Static Assets**: Automatic copying of CSS, images, and other files
- **Built-in Metadata**: Atom feed, sitemap, robots.txt, canonical/Open Graph tags, heading anchors, and prev/next post navigation
- **Reading Metadata**: Optional `description` front matter, auto-derived excerpts, and ISO dates

## Installation

```bash
cargo install --path .
```

## Quick Start

```bash
# Install RSG
cargo install --path .

# Initialize a new site
rsg init my-site
cd my-site

# Build the site
rsg build

# Development with auto-rebuild
rsg watch

# Serve locally (builds first if needed)
rsg serve
```

## How it works

RSG follows a simple structure:

```
my-site/
├── config.yaml          # Site configuration
├── content/              # Markdown content
├── templates/            # Handlebars templates
├── static/              # Static assets
└── _site/               # Generated output
```

**Content** → Markdown files with YAML front matter
**Templates** → Handlebars layouts for different page types
**Static** → CSS, images, and other assets copied as-is
**Config** → Site-wide settings in `config.yaml`

## Content & Templates

Write content in Markdown with YAML front matter:

```markdown
---
title: "My First Post"
date: 2024-01-01T12:00:00Z
tags: ["rust", "blogging"]
template: "post"
---

# Hello World

This is my first blog post with **markdown** support!
```

Templates use Handlebars with these variables:
- `site` - Configuration from config.yaml
- `post` - Current post data
- `posts` - List of all posts (for indexes)
- `tag` - Current tag (for tag pages)

## Configuration

Create a `config.yaml` file in your site root:

```yaml
title: "My Site"
description: "A static site"
url: "https://example.com"
author: "Your Name"
template_dir: "templates"    # default: templates
content_dir: "content"       # default: content
other_pages: ["about"]       # non-archival pages
raw_pages: ["contact.html"]  # raw HTML pages to copy to output dir. note that these won't have visible links in the site.
```

## Commands

```bash
rsg init [path]           # Initialize new site
rsg build                 # Build site. Optional:  -o <output dir: default '_site'> and -s <source dir: default '.'>
rsg watch                 # Watch and rebuild on changes
rsg serve                 # Serve site locally (default: localhost:3000)
```

All commands support `-s/--source` and `-o/--output` options to specify directories.

## Development

```bash
cargo build              # Build the project
cargo test               # Run tests
cargo run -- <command>   # Run RSG commands directly
```
