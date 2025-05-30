use std::path::PathBuf;

use clap::{command, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rsg")]
#[command(about = "A static site generator inspired by Hakyll")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new site
    Init {
        /// Site directory
        path: Option<PathBuf>,
    },
    /// Build the site
    Build {
        /// Source directory
        #[arg(short, long, default_value = ".")]
        source: PathBuf,
        /// Output directory
        #[arg(short, long, default_value = "_site")]
        output: PathBuf,
    },
    /// Watch for changes and rebuild
    Watch {
        /// Source directory
        #[arg(short, long, default_value = ".")]
        source: PathBuf,
        /// Output directory
        #[arg(short, long, default_value = "_site")]
        output: PathBuf,
    },

    /// Local development server
    Serve {
        /// Source directory
        #[arg(short, long, default_value = ".")]
        source: PathBuf,
        /// Output directory  
        #[arg(short, long, default_value = "_site")]
        output: PathBuf,
        /// Port to serve on
        #[arg(short, long, default_value = "3000")]
        port: u16,
        /// Host to bind to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },
}
