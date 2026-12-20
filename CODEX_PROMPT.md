# Initial Codex / AI agent prompt — M0 only

You are principal software engineer and QA lead for IS7MC Client. The repository's root includes AGENTS.md, plan.md, docs/CONTRACTS.md, docs/TEST_MATRIX.md and UI reference. Read all of these before coding. Preserve user files, upstream licenses and current git state.

Goal: one lightweight desktop and Android launcher, Native Horizon Rust + Classic official Minecraft Java (Vanilla/approved Fabric), Microsoft and explicit local Offline profiles. IS7MC brand with three home actions: Chơi ngay, Phiên bản, Cài đặt. All Minecraft release targets from 1.21.4 onward, accurately certified per engine/platform/scope; 1.21.4 online security gate. Do not claim exact Native runtime version from protocol translation.

**For this turn implement only M0/T00–T07**. Inspect environment and existing repo. Audit upstream Horizon and candidate Android ports (exact pinned SHA, file-level license/provenance/asset constraints). Build unmodified candidate on actual target where possible. Test Native 1.21.11 real local server join and authorized IS7MC staging if available; Android Native surface/touch PoC and Classic Android runtime PoC on real devices if available. Collect official current exact release catalog, native protocol/resource pin mapping, Android runtime Java/GL constraints, 1.21.4 security advisory recheck. Check actual current toolchain and dependencies. Do not invent success, SHA or performance. Do not edit production, require private credentials unnecessarily, import unclear sources, download copyrighted game files unlawfully, bypass entitlement/auth or anticheat.

Write:
1. docs/QA/M0_REPORT.md with each T00–T07 status PASS/FAIL/BLOCKED/NOT_RUN, actual commands, env/commit/artifact hashes, links to sanitized logs, tables of capabilities and missing inputs, baseline performance only if measured.
2. docs/adr/0001-engine-choice.md through 0005-distribution.md (decision status Proposed/Accepted/Blocked, alternatives, reason, consequence, staged exit).
3. upstream-pins file only verified commit/license; record source obligations and rejected sources.
4. minimal PoC code or scripts needed for evidence; no premature mass scaffolding or false UI. Document clean-build and reproduction steps.
5. TEST_MATRIX run records, critical risks and recommended next task.

Run applicable actual tests and clean build. If no real device or staging, report BLOCKED with exact next action; emulator smoke/compile not proof. Do not mark M0 done if gating evidence missing. Stop and report instead of starting M1 or deploying. Ask owner for missing decisions after doing safe independent work. When M0 is accepted, proceed one task at a time according to plan and AGENTS; keep actual tests and evidence for every task.
