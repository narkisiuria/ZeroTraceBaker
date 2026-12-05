# clean_up_baker : architecture map

Python plans off-target. Rust executes on-target via raw syscalls.
The AI never touches the target, it reads a recon text dump, writes a plan.

## Contract (both sides depend on these — change together)
- schema/plan.schema.json     Python→Rust contract: what actions, in what order
- schema/report.schema.json   Fixed output: target_profile / plan / execution
- rust/baker/Cargo.toml       One feature flag per action; build only what the plan needs

## Python (off-target, on Kali)
- python/cub/cli.py           Entry point — clean_up_baker.py
- python/cub/recon/runner.py  Pushes read-only recon cmds through your shell
- python/cub/recon/parser.py  Text dump → target_profile dict
- python/cub/recon/scripts/   The actual recon commands, one file per OS
- python/cub/planner/menu.py  Action grammar — source of truth, validates vs schema
- python/cub/planner/llm.py   LLM client wrapper (swappable)
- python/cub/planner/plan.py  profile → plan.json (one shot, blind)
- python/cub/builder/cargo.py plan → cargo build --features=...
- python/cub/delivery/shell.py base64 → target shell → run
- python/cub/report/writer.py Assemble report.json
- python/cub/lab/replay.py    Lab only: replay plan vs mirror SIEM for gap analysis

## Rust (on-target, ephemeral)
- rust/baker/src/main.rs      Parse plan.json, run actions, exit
- rust/baker/src/proto.rs     plan.json deserialize (matches schema)
- rust/baker/src/exec.rs      memfd_create + fexecve loader
- rust/baker/src/syscall.rs   Thin wrappers — no shell spawns, ever
- rust/baker/src/actions/     One file per action, each behind a Cargo feature

## Data (gitignored)
- plans/    saved plan.json files
- reports/  output reports