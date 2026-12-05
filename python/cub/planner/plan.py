# cub: profile -> plan.json. One shot, blind.
import json
from pathlib import Path
from cub.planner.llm import call_ai # <--- CHANGED THIS

def write_dict(dct, path_to_write):
    path = Path(path_to_write)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(dct, f, indent=4, ensure_ascii=False)

def generate_plan_from_recon(recon_text: str) -> dict:
    # 1. Get the raw JSON string
    raw_json_string = call_ai(recon_text) # <--- CHANGED THIS
    
    # 2. Parse it
    try:
        plan_dict = json.loads(raw_json_string)
        return plan_dict
    except json.JSONDecodeError:
        raise ValueError(f"AI returned invalid JSON: {raw_json_string}")