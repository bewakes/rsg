use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use rsg::generator::SiteGenerator;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use tokio::time::sleep;

mod cli;
mod init_site;
mod serve;

use serve::serve_site;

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
            init_site::init_site(&site_path)?;
        }
        Commands::Build { source, output } => {
            let generator = SiteGenerator::new(source, output)?;
            generator.build()?;
        }
        Commands::Watch { source, output } => {
            // TODO: watch and serve
            watch_and_build(source, output).await?;
        }

        Commands::Serve {
            source,
            output,
            port,
            host,
        } => {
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

async fn build_and_serve() {
    todo!()
}
