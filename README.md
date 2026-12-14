# ZeroTraceBaker

![Python](https://img.shields.io/badge/Language-Python-yellow)
![Rust](https://img.shields.io/badge/Language-Rust-orange)
![Platform](https://img.shields.io/badge/Platform-Windows%20%2F%20Linux-red)
![AI](https://img.shields.io/badge/Core-LLM%20Planner-purple)
![Category](https://img.shields.io/badge/Category-OpSec%20%2F%20Anti--Forensics-critical)
![Status](https://img.shields.io/badge/Status-Active-brightgreen)

**AI-Driven Anti-Forensic Simulation Pipeline**

TraceBaker is an automated OpSec framework designed to evaluate the "time gap" between periodic File Integrity Monitoring (FIM) and kernel-level auditing. 

It pairs a **Python control plane** (for AI-driven reconnaissance and tactical planning) with a lightning-fast **Rust payload** (for on-target execution via raw syscalls).

## 📸 Proof of Concept

Below is a demonstration of the Python AI control plane and the Rust payload executing the `phone_home` action. The Rust binary connects back to the Python C2 server to report a successful execution.

<img width="799" height="468" alt="poc" src="https://github.com/user-attachments/assets/750a0097-0ff0-4b91-b3c1-07f8de5eff95" />

## ⚙️ Architecture

TraceBaker uses a strict split architecture to minimize the on-target footprint:

1. **The Brain (Python):** Runs off-target. It gathers read-only recon data, feeds it to an LLM (Llama 3.1 via Groq), and forces the AI to output a strict JSON execution plan based on a predefined action menu.
2. **The Contract (JSON Schema):** Both languages speak the exact same language. The Python planner validates against `schema/plan.schema.json` before sending it to the payload.
3. **The Muscle (Rust):** Runs on-target. It parses the JSON plan and executes native syscalls. It avoids spawning shell processes (no `/bin/sh` or `bash -c`), drastically reducing the footprint in process auditing logs.

## ⚡ Performance
  
During local testing, the release binary executes a full anti-forensic kill chain (wiping files, changing timestamps, zeroing memory, and self-deleting) in **~26 milliseconds**. 

Because polling-based FIM (like AIDE or Wazuh) typically scans every 60 seconds, a 26ms execution window means the FIM is completely blind to the modifications.
 
## 🚀 Current Features

- [x] **Automated Recon:** Read-only shell scripts gather OS, logging, and FIM data.
- [x] **AI Triage:** The LLM analyzes recon data and applies OpSec rules (e.g., skipping local log deletion if logs are forwarded remotely, avoiding noisy daemon kills).
- [x] **Fail-Safe Protocol:** If recon fails or the environment is unknown, the AI defaults to immediate self-removal (`selfremove`).
- [x] **Rust Dispatcher:** The Rust binary parses the JSON and routes actions.
- [x] **Implemented Actions:**
  - `clear_history`: Truncates bash/zsh/fish history files.
  - `trim_syslog`: Empties `/var/log/syslog`, `/var/log/messages`, and `/var/log/auth.log`.
  - `trim_journal`: Locates systemd journal directories.
  - `timestomp`: Uses the `utimensat` raw syscall to backdate file `atime` and `mtime` (T1070.006).
  - `wipe_memory`: Allocates and zeroes heap memory to prevent RAM scraping.
  - `selfremove`: Unlinks the payload executable from disk while running in memory.
  - `phone_home`: tcp streams to attacker kali machine http server and gives success/failure results.

## 🛠️ Usage (Local Dev)

### 1. Requirements
* Python 3.10+
* Rust / Cargo
* Any API key. I used [Groq API Key](https://console.groq.com/)

### 2. Setup
Clone the repo and set up your environment:

```bash
# Create and activate a virtual environment
python -m venv venv
source venv/bin/activate  # On Windows: .\venv\Scripts\activate
```
```bash
# Install dependencies
pip install -r python/requirements.txt
Create a .env file in the root directory and add your API keys (supports rotation):
```
```env
GROQ_API_KEY=your_key_here
GROQ_API_KEY2=your_backup_key_here
```

3. Run the Pipeline
Step 1: Generate the Plan

```bash
cd python
python -m cub.cli
This runs the recon, calls the AI, and writes the tactical plan to plans/plan.json.
```

Step 2: Build the Payload

```bash
cd ../rust/baker
cargo build --release
Step 3: Execute the Payload
```
```bash
./target/release/baker ../../plans/plan.json
This parses the AI's plan and executes the Rust actions at native speed.
```
🗺️ Roadmap
□ Delivery Module: Implement base64 piping or memfd_create to deliver the binary without touching the target's disk.
□ Reporting Engine: Generate a final report.json detailing the AI's plan and execution success.
□ Linux Validation: Test the syslog and auditd manipulation in a true Linux VM environment.

⚠️ Disclaimer
This tool is for educational and defensive purposes only. It was built to understand how AI agents can be used for anti-forensic (MITRE ATT&CK T1070) techniques, and to help defenders build better detection rules. Do not use this on systems you do not own or have explicit permission to test.
