use anyhow::Result;
use std::process::Command;
use log::{info};

pub fn handle_download(remote: &str) -> Result<()> {
    info!("Downloading latest backup from: {}", remote);

    let rclone_pass = rpassword::prompt_password("Type rclone password: ")?;

    let output = Command::new("rclone")
        .env("RCLONE_CONFIG_PASS", &rclone_pass)
        .arg("lsf")
        .arg(remote)
        .arg("--files-only")
        .output()?;
    
    if !output.status.success() {
        anyhow::bail!("Failed to list files in remote: {}", String::from_utf8_lossy(&output.stderr));
    }

    let latest_file = String::from_utf8(output.stdout)?
        .lines()
        .max()
        .map(|s| s.to_string());

    if let Some(file_name) = latest_file {
        info!("Last backup found: {}", file_name);
        let remote_path = format!("{}/{}", remote, file_name);

        let status_copy = Command::new("rclone")
            .env("RCLONE_CONFIG_PASS", rclone_pass)
            .arg("copy")
            .arg(&remote_path)
            .arg("./") 
            .status()?;
        
        if status_copy.success() {
            info!("Backup {} downloaded successfully!", file_name);
        } else {
            anyhow::bail!("Failed to download the file.");
        }

    } else {
        info!("No backup found in remote.");
    }
    
    Ok(())
}