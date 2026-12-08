// cub: clear shell history (disk + memory). Feature: clear_history.
use std::fs;
use std::path::Path;

// Change the return type to Result
pub fn execute() -> Result<(), String> {
    println!("[*] Executing clear_history...");
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());

    let history_files = [".bash_history", ".zsh_history", ".history"];

    for file in history_files {
        let path_str = format!("{}/{}", home, file);
        let path = std::path::Path::new(&path_str);

        if path.exists() {
            // If it fails, return an error
            if let Err(e) = std::fs::write(path, "") {
                return Err(format!("Failed to wipe {}: {}", path_str, e));
            }
            println!("[+] Successfully wiped history: {}", path_str);
        }
    }
    
    // If we make it to the end, it was a success
    Ok(())
}