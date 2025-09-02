mod cli;
mod backup;
mod download;
mod decrypt;

use clap::Parser;
use cli::{Cli, Commands};
use log::{info, error};

fn main() {
    pretty_env_logger::init();
    log::set_max_level(log::LevelFilter::Info);
    let cli = Cli::parse();

    let result = match &cli.command {
        Commands::Create { source, recipient, remote } => {
            backup::handle_create(source, recipient, remote)
        }
        Commands::Download { remote } => {
            download::handle_download(remote)
        }
        Commands::Decrypt { file } => {
            decrypt::handle_decrypt(file)
        }
    };

    if let Err(e) = result {
        error!("Operation failed: {}", e);
        std::process::exit(1);
    }

    info!("Backup process completed.");
}