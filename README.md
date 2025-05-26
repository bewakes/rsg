# RSG - Rust Static Site Generator

A fast and flexible static site generator inspired by Hakyll, built in Rust.

## Features

- **Markdown Processing**: Full CommonMark support with extensions (tables, strikethrough, footnotes)
- **Template System**: Handlebars templating with partials and helpers
- **YAML Front Matter**: Metadata support for posts and pages
- **Tag System**: Automatic tag page generation
- **Static Files**: Copy static assets automatically
- **Watch Mode**: Development server with auto-rebuild
- **Fast Builds**: Parallel processing and efficient file handling

## Installation

```bash
cargo install --path .
```

## Quick Start

1. **Initialize a new site:**
```bash
rsg init my-blog
cd my-blog
```

2. **Build the site:**
```bash
rsg build
```

3. **Watch for changes during development:**
```bash
rsg watch
```

## Project Structure

```
my-site/
├── config.yaml          # Site configuration
├── content/              # Markdown content
│   ├── hello-world.md
│   └── about.md
├── templates/            # Handlebars templates
│   ├── base.hbs         # Base layout
│   ├── post.hbs         # Post template
│   ├── index.hbs        # Index page
│   └── tag.hbs          # Tag page template
├── static/              # Static files (CSS, images, etc.)
│   └── style.css
└── _site/               # Generated output (default)
```

## Configuration

The `config.yaml` file contains site-wide settings:

```yaml
title: "My Awesome Blog"
description: "A blog about interesting things"
url: "https://myblog.com"
author: "Your Name"
template_dir: "templates"  # Template directory (default: templates)
content_dir: "content"     # Content directory (default: content)
```

## Content

Content files are written in Markdown with YAML front matter:

```markdown
---
title: "My First Post"
date: 2024-01-01T12:00:00Z
tags: ["rust", "blogging"]
template: "post"
draft: false
---

# Hello World

This is my first blog post!

## Features

- Markdown support
- Syntax highlighting
- And much more...
```

### Front Matter Fields

- `title`: Post title (required)
- `date`: Publication date (ISO 8601 format)
- `tags`: List of tags for categorization
- `template`: Template to use (defaults to "post")
- `draft`: Set to true to exclude from build

## Templates

Templates use Handlebars syntax with access to site configuration and content data.

### Available Variables

- `site`: Site configuration
- `post`: Current post data (in post templates)
- `posts`: List of all posts (in index and tag templates)
- `tag`: Current tag name (in tag templates)

### Template Example

```handlebars
<!DOCTYPE html>
<html>
<head>
    <title>{{#if post.metadata.title}}{{post.metadata.title}} - {{/if}}{{site.title}}</title>
</head>
<body>
    <header>
        <h1><a href="/">{{site.title}}</a></h1>
    </header>
    
    <main>
        {{#if post}}
            <article>
                <h1>{{post.metadata.title}}</h1>
                {{#if post.metadata.date}}
                <time>{{post.metadata.date}}</time>
                {{/if}}
                
                <div class="content">
                    {{{post.html_content}}}
                </div>
                
                {{#if post.metadata.tags}}
                <div class="tags">
                    {{#each post.metadata.tags}}
                    <a href="/tags/{{this}}.html">#{{this}}</a>
                    {{/each}}
                </div>
                {{/if}}
            </article>
        {{else}}
            {{{content}}}
        {{/if}}
    </main>
</body>
</html>
```

## Commands

### `rsg init [path]`
Initialize a new site in the specified directory (defaults to current directory).

### `rsg build`
Build the static site.

Options:
- `-s, --source <SOURCE>`: Source directory (default: current directory)
- `-o, --output <OUTPUT>`: Output directory (default: `_site`)

### `rsg watch`
Watch for file changes and automatically rebuild.

Options:
- `-s, --source <SOURCE>`: Source directory (default: current directory)
- `-o, --output <OUTPUT>`: Output directory (default: `_site`)

## Advanced Usage

### Custom Templates

Create custom templates for different content types:

1. Add a new template file: `templates/page.hbs`
2. Reference it in your content's front matter: `template: "page"`

### Static Files

Place any static files (CSS, images, JavaScript) in the `static/` directory. They will be copied to the output directory maintaining their structure.

### Tag Pages

Tag pages are automatically generated at `/tags/{tag-name}.html` for each tag used in your content.

## Development

To contribute to RSG:

```bash
git clone <repository>
cd rsg
cargo build
cargo test
```

## License

MIT License - see LICENSE file for details.
