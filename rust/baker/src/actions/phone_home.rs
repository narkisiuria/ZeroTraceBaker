use std::net::TcpStream;
use std::io::Write;

pub fn execute(overall_success: bool) {
    println!("tool ran - addressing server...");
    
    // Connect to the server
    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:9999") {
        println!("Connected to the server!");
        
        // Decide what to send based on the boolean
        let payload = if overall_success { b"200" } else { b"500" };
        
        let _ = stream.write(payload);
    } else {
        println!("could not connect to server!");
    }
} 