# TraceBaker

**AI-Driven Anti-Forensic Simulation Pipeline**

TraceBaker is an automated OpSec framework designed to evaluate the "time gap" between periodic File Integrity Monitoring (FIM) and kernel-level auditing. 

It pairs a **Python control plane** (for AI-driven reconnaissance and tactical planning) with a lightning-fast **Rust payload** (for on-target execution via raw syscalls).

## ⚙️ Architecture

TraceBaker uses a strict split architecture to minimize the on-target footprint:

1. **The Brain (Python):** Runs off-target. It gathers read-only recon data, feeds it to an LLM (Llama 3.1 via Groq), and forces the AI to output a strict JSON execution plan based on a predefined action menu.
2. **The Contract (JSON Schema):** Both languages speak the exact same language. The Python planner validates against `schema/plan.schema.json` before sending it to the payload.
3. **The Muscle (Rust):** Runs on-target. It parses the JSON plan and executes native syscalls. It is designed to avoid spawning shell processes (no `/bin/sh` or `bash -c`), drastically reducing the footprint in process auditing logs.

## 🚀 Current Features

- [x] **Automated Recon:** Read-only shell scripts gather OS, logging, and FIM data.
- [x] **AI Triage:** The LLM analyzes recon data and applies OpSec rules (e.g., skipping local log deletion if logs are forwarded remotely).
- [x] **Fail-Safe Protocol:** If recon fails or the environment is unknown, the AI defaults to immediate self-removal.
- [x] **Rust Dispatcher:** The Rust binary successfully parses the JSON and routes actions.
- [x] **Self-Removal (T1070.004):** The payload can unlink its own executable from disk while running in memory.

## 🛠️ Usage (Local Dev)

### 1. Requirements
* Python 3.10+
* Rust / Cargo
* A [Groq API Key](https://console.groq.com/)

### 2. Setup
Clone the repo and set up your environment:

```bash
# Create and activate a virtual environment
python -m venv venv
source venv/bin/activate  # On Windows: .\venv\Scripts\activate

# Install dependencies
pip install -r python/requirements.txt
Create a .env file in the root directory and add your API keys:

env
GROQ_API_KEY=your_key_here
GROQ_API_KEY2=your_backup_key_here
3. Run the Pipeline
Step 1: Generate the Plan

bash
cd python
python -m cub.cli
This runs the recon, calls the AI, and writes the tactical plan to plans/plan.json.

Step 2: Execute the Payload

bash
cd ../rust/baker
cargo run ../../plans/plan.json
This parses the plan and executes the Rust actions.

⚠️ Disclaimer
This tool is for educational and defensive purposes only. It was built to understand how AI agents can be used for anti-forensic (MITRE ATT&CK T1070) techniques, and to help defenders build better detection rules. Do not use this on systems you do not own or have explicit permission to test.
