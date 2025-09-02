// src/cli.rs

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Create {
        #[arg(long, required = true, help = "Path of backup directory")]
        source: PathBuf,

        #[arg(long, required = true, help = "GPG recipient ID")]
        recipient: String,

        #[arg(long, required = true, help = "Rclone remote destination ex: 'mydrive:backups'")]
        remote: String,
    },
    Download {
        #[arg(long, required = true, help = "Rclone remote destination ex: 'mydrive:backups'")]
        remote: String,
    },
    Decrypt {
        #[arg(long, required = true, help = "Path to the .gpg file to decrypt")]
        file: PathBuf,
    },
}