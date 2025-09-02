# gdrive_backup: Send encrypted backups directly to your google drive

`gdrive_backup` is a lightweight CLI tool designed to simplify and secure your personal backup process by sending GPG-encrypted archives directly to a cloud remote like Google Drive.

## Installation

### Dependencies

Before you begin, ensure you have the following installed and configured:

- Rust and Cargo: The Rust programming toolchain.

- [rclone](https://rclone.org/): Must be installed and configured with a remote (e.g., Google Drive).

- GPG: A private key must already be created and available.

- make: For using the installation helper.
- Cargo

### Steps

```bash
git clone https://github.com/alissa-l/gdrive_backup.git

cd gdrive_backup

make install
```

## Usage

```bash
gdrive_backup [operation] ...args
```

### Examples

The tool is operated through three main subcommands: create, download, and decrypt.

#### Creating/Updating backup

This command archives a source directory, encrypts it using GPG, and uploads it to your configured rclone remote.

```bash
gdrive_backup create --source <path_to_source> --recipient <gpg_key_id> --remote <rclone_remote:path>
```

```bash
gdrive_backup create --source ~/Documents --recipient your.email@example.com --remote mydrive:Backups
```

#### Downloading backups

This finds and downloads the most recent backup file from the specified remote to your current directory.

```bash
gdrive_backup download --remote <rclone_remote:path>
```

#### Decrypting backups

This decrypts a local .gpg file that you have downloaded.

```bash
gdrive_backup decrypt --file <path_to_file>
```

```bash
gdrive_backup decrypt --file ./backup_2025-01-01.tar.gz.gpg
```

## Author notes

Im aware this tool doesn't cover all possible use cases or every best practice, but it fits my personal workflow perfectly.

While other tools(even rclone itself) and scripts can achieve the same goal, I wanted something small and reliable with a codebase I could fully understand. I encourage you to read the source code to understand what this tool does before using it with your own data.

My main motivation was to take full advantage of my available Google Drive space without storing unencrypted sensitive files or needing to run a chain of commands for a simple task.
