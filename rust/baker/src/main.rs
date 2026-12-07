// cub: entry. Parse plan, dispatch actions, exit. No business logic.
mod proto;
mod actions; // <-- This tells Rust to look at src/actions/mod.rs
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: baker <path_to_plan.json>");
        std::process::exit(1);
    }

    let plan_path = &args[1];
    let file_content = fs::read_to_string(plan_path).expect("Failed to read plan file");
    let plan: proto::Plan = serde_json::from_str(&file_content).expect("Failed to parse JSON");

    println!("\n--- TRACEBAKER PAYLOAD ---");
    println!("AI Reasoning: {}", plan.reasoning);
    println!("Estimated Time: {} ms", plan.estimated_ms);
    println!("Skipped Actions: {:?}", plan.skip);
    
    // Execute the actions
    for action in &plan.actions {
        match action.as_str() {
            "selfremove" => actions::selfremove::execute(),
            "clear_history" => actions::history::execute(),
            "trim_syslog" => actions::logs::trim_syslog(),
            "trim_journal" => actions::logs::trim_journal(),
            "timestomp" => actions::timestomp::execute(), 
            "wipe_memory" => actions::memory::execute(),  
            _ => println!("[!] Action '{}' not implemented yet.", action),
        }
    }
    
    println!("Success. Exiting.");
}