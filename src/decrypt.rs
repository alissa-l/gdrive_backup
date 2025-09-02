use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;
use log::{info};

pub fn handle_decrypt(file: &PathBuf) -> Result<()> {
    if !file.exists() {
        anyhow::bail!("File not found: {:?}", file);
    }
    info!("Decrypting file: {:?}", file);

    let gpg_pass = rpassword::prompt_password("Digite a senha GPG: ")?;

    // Define o nome do arquivo de saída removendo a extensão .gpg
    let output_file = file.with_extension("");

    let status = Command::new("gpg")
        .args(["--batch", "--yes", "--pinentry-mode", "loopback"])
        .arg("--passphrase")
        .arg(gpg_pass)
        .arg("--output")
        .arg(output_file.to_str().unwrap())
        .arg("--decrypt")
        .arg(file)
        .status()?;

    if status.success() {
        info!("File decrypted successfully to: {:?}", output_file);
    } else {
        anyhow::bail!("Decryption failed. Check the password or the file.");
    }
    
    Ok(())
}