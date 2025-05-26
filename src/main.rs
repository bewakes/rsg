use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use rsg::config::SiteConfig;
use rsg::generator::SiteGenerator;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use tokio::time::sleep;

mod cli;

fn init_site(path: &Path) -> Result<()> {
    println!("Initializing new site at {:?}", path);

    fs::create_dir_all(path)?;
    fs::create_dir_all(path.join("content"))?;
    fs::create_dir_all(path.join("templates"))?;
    fs::create_dir_all(path.join("static"))?;

    // Create config file
    let config = SiteConfig::default();
    let config_yaml = serde_yaml::to_string(&config)?;
    fs::write(path.join("config.yaml"), config_yaml)?;

    // Create default templates
    let base_template = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{#if post.metadata.title}}{{post.metadata.title}} - {{/if}}{{site.title}}</title>
    <meta name="description" content="{{site.description}}">
</head>
<body>
    <header>
        <h1><a href="/">{{site.title}}</a></h1>
        <p>{{site.description}}</p>
    </header>
    
    <main>
        {{{content}}}
    </main>
    
    <footer>
        <p>&copy; {{site.author}}</p>
    </footer>
</body>
</html>"#;

    let post_template = r#"<article>
    <h1>{{post.metadata.title}}</h1>
    {{#if post.metadata.date}}
    <time datetime="{{post.metadata.date}}">{{post.metadata.date}}</time>
    {{/if}}
    
    {{#if post.metadata.tags}}
    <div class="tags">
        {{#each post.metadata.tags}}
        <a href="/tags/{{this}}.html">#{{this}}</a>
        {{/each}}
    </div>
    {{/if}}
    
    <div class="content">
        {{{post.html_content}}}
    </div>
</article>"#;

    let index_template = r#"<div class="posts">
    {{#each posts}}
    <article class="post-summary">
        <h2><a href="{{url}}">{{metadata.title}}</a></h2>
        {{#if metadata.date}}
        <time datetime="{{metadata.date}}">{{metadata.date}}</time>
        {{/if}}
        
        {{#if metadata.tags}}
        <div class="tags">
            {{#each metadata.tags}}
            <a href="/tags/{{this}}.html">#{{this}}</a>
            {{/each}}
        </div>
        {{/if}}
    </article>
    {{/each}}
</div>"#;

    fs::write(path.join("templates/base.hbs"), base_template)?;
    fs::write(path.join("templates/post.hbs"), post_template)?;
    fs::write(path.join("templates/index.hbs"), index_template)?;

    // Create sample post
    let sample_post = r#"---
title: "Hello World"
date: 2024-01-01T00:00:00Z
tags: ["welcome", "first-post"]
template: "post"
---

# Welcome to your new site!

This is your first post. You can edit this file or create new ones in the `content` directory.

## Features

- Markdown support
- Template system with Handlebars
- Tag-based organization
- Static file copying
- Watch mode for development

Happy blogging!"#;

    fs::write(path.join("content/hello-world.md"), sample_post)?;

    println!("Site initialized! Edit the files and run 'rsg build' to generate your site.");
    Ok(())
}

async fn watch_and_build(source: PathBuf, output: PathBuf) -> Result<()> {
    let (tx, rx) = mpsc::channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(_event) = res {
                tx.send(()).unwrap_or(());
            }
        },
        Config::default(),
    )?;

    watcher.watch(&source, RecursiveMode::Recursive)?;

    // Initial build
    let generator = SiteGenerator::new(source.clone(), output.clone())?;
    generator.build()?;

    println!("Watching for changes... Press Ctrl+C to stop.");

    loop {
        if rx.try_recv().is_ok() {
            // Debounce rapid file changes
            sleep(Duration::from_millis(100)).await;

            // Consume any additional events
            while rx.try_recv().is_ok() {}

            println!("Changes detected, rebuilding...");
            match SiteGenerator::new(source.clone(), output.clone()) {
                Ok(generator) => {
                    if let Err(e) = generator.build() {
                        eprintln!("Build error: {}", e);
                    }
                }
                Err(e) => eprintln!("Generator error: {}", e),
            }
        }
        sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { path } => {
            let site_path = path.unwrap_or_else(|| PathBuf::from("."));
            init_site(&site_path)?;
        }
        Commands::Build { source, output } => {
            let generator = SiteGenerator::new(source, output)?;
            generator.build()?;
        }
        Commands::Watch { source, output } => {
            watch_and_build(source, output).await?;
        }
    }

    Ok(())
}

