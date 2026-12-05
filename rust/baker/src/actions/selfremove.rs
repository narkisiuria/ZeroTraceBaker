// cub: unlink self. Feature: selfremove.
use std::env;
use std::fs;

pub fn execute() {
    println!("[*] Executing selfremove...");
    
    // Get the path of the currently running executable
    let exe_path = env::current_exe().unwrap_or_else(|_| {
        println!("[!] Could not determine current executable path.");
        return std::path::PathBuf::from("");
    });

    if exe_path.as_os_str().is_empty() {
        return;
    }

    // Attempt to delete the file
    match fs::remove_file(&exe_path) {
        Ok(_) => println!("[+] Successfully unlinked self: {:?}", exe_path),
        Err(e) => println!("[!] Failed to unlink self (expected on Windows): {}", e),
    }
}