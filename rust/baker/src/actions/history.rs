// cub: clear shell history (disk + memory). Feature: clear_history.
use std::fs;
use std::path::Path;

pub fn execute() {
    println!("[*] Executing clear_history...");

    // Find the user's home directory (Linux: HOME, Windows: USERPROFILE)
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());

    let history_files = [".bash_history", ".zsh_history", ".history"];

    for file in history_files {
        let path_str = format!("{}/{}", home, file);
        let path = Path::new(&path_str);

        if path.exists() {
            // Open the file with write and truncate flags to empty it instantly
            match fs::write(path, "") {
                Ok(_) => println!("[+] Successfully wiped history: {}", path_str),
                Err(e) => println!("[!] Failed to wipe {}: {}", path_str, e),
            }
        }
    }
}