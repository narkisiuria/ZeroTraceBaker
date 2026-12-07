# cub: plan -> cargo build --features=...
import subprocess
from pathlib import Path

def build_payload() -> Path:
    """Compiles the Rust binary in release mode and returns the path to it."""
    print("[*] Compiling Rust payload (cargo build --release)...")
    
    # Locate the rust directory
    project_root = Path(__file__).resolve().parent.parent.parent.parent
    rust_dir = project_root / "rust" / "baker"
    
    # Run cargo build
    try:
        subprocess.run(
            ["cargo", "build", "--release"],
            cwd=rust_dir,
            check=True,
            stdout=subprocess.DEVNULL, # Hide the cargo output for a cleaner CLI
            stderr=subprocess.PIPE
        )
    except subprocess.CalledProcessError as e:
        print(f"[!] Compilation failed:\n{e.stderr.decode()}")
        raise

    # Determine the binary name based on OS
    bin_name = "baker.exe" if subprocess.os.name == "nt" else "baker"
    binary_path = rust_dir / "target" / "release" / bin_name
    
    if not binary_path.exists():
        raise FileNotFoundError(f"Build succeeded, but binary not found at {binary_path}")
        
    print(f"[+] Build successful: {binary_path.name}")
    return binary_path