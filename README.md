# IS7MC Client — Codex Implementation Pack v2

**20/12/2026 | Planning package, not launcher source code or build.**

Extract this archive into a new project directory or copy these documents to the root of the intended Git repository (review collisions, don't overwrite existing instructions blindly).

1. Read plan.md (product brief, architecture, performance, security, 38 task backlog and release gates).
2. Keep AGENTS.md in repo root so AI coding tools follow repository-wide quality rules.
3. Give Codex/AI the contents of CODEX_PROMPT.md to start M0. Do not ask it to immediately implement all milestones.
4. Use docs/CONTRACTS.md and docs/TEST_MATRIX.md for each implementation PR and QA run.
5. Use docs/UI_REFERENCE.png as visual reference only; actual brand assets must be owner-approved. Correct offline account selection per plan.
6. Review M0 report, pins/license, Android/runtime and protocol compatibility proof before M1. Missing hardware or staging means BLOCKED, not PASS.

Target is lightweight Native + Classic, Windows x64 and Android ARM64 first, all certified releases from Minecraft 1.21.4 onward. The package contains no proprietary Minecraft files, credentials, actual builds, QA pass claims or production configuration. Binaries and certification are future work. Plan assumptions and provisional budgets are explicit.
