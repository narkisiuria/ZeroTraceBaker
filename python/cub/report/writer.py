# cub: assemble report.json. Format fixed by schema/report.schema.json.
import json
from pathlib import Path

def write_report(profile: dict, plan: dict, exit_code: int, duration_ms: int, output_path: Path):
    """Assembles the final report and writes it to disk."""
    
    report_data = {
        "target_profile": profile,
        "plan": plan,
        "execution": {
            "delivered": True, # For local testing, we assume true
            "exit_code": exit_code,
            "duration_ms": duration_ms
        }
    }
    
    with open(output_path, "w", encoding="utf-8") as f:
        json.dump(report_data, f, indent=4, ensure_ascii=False)
        
    print(f"[+] Report successfully written to {output_path}")