# cub: push read-only recon cmds through your shell
import subprocess
from pathlib import Path

def run_linux_recon() -> str:
    """Executes the recon shell script and returns the text output."""
    
    # Find the script path relative to this file
    script_path = Path(__file__).resolve().parent / "scripts" / "linux.sh"
    
    try:
        # Run the bash script and capture the output
        result = subprocess.run(
            ["bash", str(script_path)],
            capture_output=True,
            text=True,
            check=False # Don't crash on permission errors in recon
        )
        return result.stdout
    except FileNotFoundError:
        return "Error: bash is not installed or available on this system."