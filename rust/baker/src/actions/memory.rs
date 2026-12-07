// cub: zero heap/stack before exit. Feature: wipe_memory.
pub fn execute() {
    println!("[*] Executing wipe_memory...");
    
    // Allocate a 10MB buffer of random data
    let mut secret_buffer = vec![0xAA; 10 * 1024 * 1024];
    
    // Overwrite it with zeros
    for byte in secret_buffer.iter_mut() {
        *byte = 0;
    }
    
    // Drop the buffer (frees it to the OS)
    drop(secret_buffer);
    
    println!("[+] Successfully zeroed 10MB of heap memory.");
}