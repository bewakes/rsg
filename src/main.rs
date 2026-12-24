use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use rsg::{config::SiteConfig, generator::SiteGenerator};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use tokio::time::sleep;

mod cli;
mod init_site;
mod serve;

use serve::serve_site;

async fn watch_and_build(source: PathBuf, output: PathBuf, host: String, port: u16) -> Result<()> {
    let source = resolve_path(&source);
    let output = resolve_path(&output);
    let git_dir = source.join(".git");
    let watch_output = output.clone();
    let (tx, rx) = mpsc::channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let relevant = event.paths.is_empty()
                    || event
                        .paths
                        .iter()
                        .any(|path| !is_within(path, &watch_output) && !is_within(path, &git_dir));
                if relevant {
                    tx.send(()).unwrap_or(());
                }
            }
        },
        Config::default(),
    )?;

    watcher.watch(&source, RecursiveMode::Recursive)?;

    // Initial build
    let generator = SiteGenerator::new(source.clone(), output.clone())?;
    generator.build()?;

    // Discard any events queued while the initial build was running.
    while rx.try_recv().is_ok() {}

    let serve_output = output.clone();
    tokio::spawn(async move {
        if let Err(e) = serve_site(serve_output, host, port).await {
            eprintln!("Server error: {e}");
        }
    });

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
                        eprintln!("Build error: {e}");
                    }
                }
                Err(e) => eprintln!("Generator error: {e}"),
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
            init_site::init_site(&site_path)?;
        }
        Commands::Build { source, output } => {
            let output = resolve_output_dir(&source, output);
            let generator = SiteGenerator::new(source, output)?;
            generator.build()?;
        }
        Commands::Watch {
            source,
            output,
            port,
            host,
        } => {
            let output = resolve_output_dir(&source, output);
            watch_and_build(source, output, host, port).await?;
        }

        Commands::Serve {
            source,
            output,
            port,
            host,
        } => {
            let output = resolve_output_dir(&source, output);
            // Build first if output doesn't exist
            if !output.exists() {
                println!("Output directory doesn't exist, building first...");
                let generator = SiteGenerator::new(source, output.clone())?;
                generator.build()?;
            }

            serve_site(output, host, port).await?;
        }
    }

    Ok(())
}

fn resolve_output_dir(source: &Path, explicit: Option<PathBuf>) -> PathBuf {
    if let Some(output) = explicit {
        return output;
    }

    let config_path = source.join("config.yaml");
    if let Ok(content) = std::fs::read_to_string(config_path) {
        if let Ok(config) = serde_yaml::from_str::<SiteConfig>(&content) {
            if !config.output_dir.trim().is_empty() {
                let configured = PathBuf::from(config.output_dir);
                return if configured.is_absolute() {
                    configured
                } else {
                    source.join(configured)
                };
            }
        }
    }

    source.join("_site")
}

fn resolve_path(path: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    absolute.components().collect()
}

fn is_within(path: &Path, directory: &Path) -> bool {
    let resolved_path = std::fs::canonicalize(path).unwrap_or_else(|_| resolve_path(path));
    let resolved_directory =
        std::fs::canonicalize(directory).unwrap_or_else(|_| resolve_path(directory));
    resolved_path.starts_with(resolved_directory)
}

async fn build_and_serve() {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_paths_are_detected_as_within_directory() {
        let root = std::env::temp_dir().join(format!("rsg-watch-test-{}", std::process::id()));
        let output = root.join("docs");
        let post = output.join("posts").join("hello.html");
        std::fs::create_dir_all(output.join("posts")).unwrap();
        std::fs::write(&post, "test").unwrap();

        assert!(is_within(&post, &output));
        assert!(is_within(&output, &output));
        assert!(!is_within(&root.join("content").join("post.md"), &output));

        std::fs::remove_dir_all(&root).unwrap();
    }
}
