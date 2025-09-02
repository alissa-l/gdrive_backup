use std::path::PathBuf;
use std::process::Command;
use anyhow::Result;
use log::{info};

pub fn handle_create(source: &PathBuf, recipient: &str, remote: &str) -> Result<()> {
    info!("Starting backup creation process for {:?}", source);
    info!("GPG Recipient: {}", recipient);
    info!("Rclone Remote: {}", remote);

    let data = chrono::Local::now().format("%Y-%m-%d").to_string();
    let backup_dir = source.join(".backup_files");
    std::fs::create_dir_all(&backup_dir)?;
    
    let tar_file = backup_dir.join(format!("backup_{}.tar.gz", data));
    let gpg_file = backup_dir.join(format!("backup_{}.tar.gz.gpg", data));

    let backup_ignore = backup_dir.join(".backupignore");

    let mut exclude_patterns = Vec::new();
    if backup_ignore.exists() {
        exclude_patterns = std::fs::read_to_string(backup_ignore)?
            .lines()
            .map(|line| format!("--exclude={}", line))
            .collect::<Vec<_>>();

        info!("Excluding patterns from backup: {:?}", exclude_patterns);
    }

    info!("Compressing files...");
    let status_tar = Command::new("tar")
        .arg("-cvzf")
        .arg(&tar_file)
        .arg("--exclude=*.backup_files*")
        .args(&exclude_patterns)
        .arg("-C")
        .arg(source)
        .arg(".")
        .status()?;

    if !status_tar.success() {
        anyhow::bail!("Falha ao compactar arquivos com tar.");
    }
    
    info!("Encrypting with GPG...");
    let gpg_pass = rpassword::prompt_password("Type GPG passphrase: ")?;

    let status_gpg = Command::new("gpg")
        .args(["--batch", "--yes", "--pinentry-mode", "loopback"])
        .arg("--passphrase")
        .arg(&gpg_pass)
        .arg("--output")
        .arg(&gpg_file)
        .arg("--encrypt")
        .arg("--recipient")
        .arg(recipient)
        .arg(&tar_file)
        .status()?;

    if !status_gpg.success() {
        anyhow::bail!("Failed to encrypt file.");
    }

    info!("Sending to Google Drive via rclone...");
    let rclone_pass = rpassword::prompt_password("Type rclone password: ")?;

    let status_rclone = Command::new("rclone")
        .env("RCLONE_CONFIG_PASS", &rclone_pass)
        .arg("copy")
        .arg(&gpg_file)
        .arg(remote)
        .status()?;

    if !status_rclone.success() {
        anyhow::bail!("Failed to send file with rclone.");
    }

    info!("Cleaning up temporary files...");
    std::fs::remove_file(&tar_file)?;
    std::fs::remove_file(&gpg_file)?;

    info!("Backup completed successfully!");

    Ok(())
}