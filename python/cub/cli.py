# cub: entry - clean_up_baker.py. Wires recon -> plan -> build -> deliver -> report
from pathlib import Path
from cub.recon.runner import run_linux_recon
from cub.recon.parser import parse_recon_text
from cub.planner.plan import generate_plan_from_recon, write_dict

def main():
    print("[*] TraceBaker: Starting recon phase...")
    
    # TEMPORARY: Read mock recon instead of running bash
    raw_text = run_linux_recon()
        
    print("[+] Recon complete.")
    
    profile = parse_recon_text(raw_text)
    print(f"[+] Target Profile: {profile}")
    
    print("[*] TraceBaker: Starting AI planning phase...")
    try:
        plan = generate_plan_from_recon(raw_text)
    except Exception as e:
        print(f"[!] Planning failed: {e}")
        return
    
    print(f"[+] AI Reasoning: {plan.get('reasoning')}")
    print(f"[+] Actions selected: {plan.get('actions')}")
    
    project_root = Path(__file__).resolve().parent.parent.parent
    output_path = project_root / "plans" / "plan.json"
    
    write_dict(plan, output_path)
    print(f"[+] Plan successfully written to {output_path}")

if __name__ == "__main__":
    main()