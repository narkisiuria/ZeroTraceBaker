# TraceBaker

An automated OpSec and anti-forensic simulation framework. 

TraceBaker uses a split architecture: a **Python control plane** for AI-driven reconnaissance and planning, and a lightweight **Rust payload** for sub-second execution on the target. It is designed to evaluate the "time gap" between periodic file-integrity monitoring (FIM) and kernel-level auditing (eBPF/auditd).

### Core Architecture
*   **AI Planner (Python):** Operates off-target. Reads a recon text dump and outputs a deterministic JSON plan from a strict action grammar.
*   **Payload (Rust):** Operates on-target. Executes raw syscalls (no shell spawns) to clear history, trim logs, and timestomp, executing the entire sequence in under 300ms.
*   **Lab Harness (Python):** Replays generated plans against a mirrored SIEM to measure detection blind spots and generate gap reports.

### Project Status
🚧 *Currently in scaffold phase. Contract schemas and core modules are under construction.*