# AGENTS.md — IS7MC Client

Applies to repository root and all first-party code. Preserve upstream instructions/licenses within imported code. User instructions take precedence; explain conflicts and ask before changing scope.

## Mission
Build one lightweight, reliable IS7MC launcher: Native (audited pinned Horizon Rust) + Classic (official Minecraft Java with optional approved Fabric profile), Windows x64 and Android ARM64 first, all official Java releases from 1.21.4 onward as verified target, Microsoft and explicit Offline profiles. Three home actions, IS7MC charcoal/gold/orange visual identity, popup-based UI. Read plan.md and docs/CONTRACTS.md, docs/TEST_MATRIX.md; plan section II overrides earlier v1 implementation details.

## Invariant rules
- Always inspect repo and current state first. Respect existing changes; do not wipe/rewrite/reset user files. Do not modify production IS7MC, DNS, auth, permissions, plugins or firewall. Testing only local/authorized staging.
- Start M0 (T00–T07). No invented upstream SHA, build result, license, version or feature. Record provenance before import. Do not copy proprietary game assets/UI or use unlicensed forks; comply with upstream copyleft/source distribution. Do not bundle proprietary game files or circumvent entitlements. Microsoft OAuth registered official flow; Offline is separate local identity with permitted scope, not premium impersonation or bypass.
- No cheats, combat assist, packet abuse, anti-cheat bypass or weakening Grim to pass. Server authoritative. Production debug/control sockets disabled. No hardcoded secrets, shared admin tokens, arbitrary shell or arbitrary remote code, updater must verify cryptographic integrity. Never send secrets to logs or UI.
- Native accepted target protocol != exact Java engine version. Classic must launch exact requested version with correct metadata/runtime/natives. Every release tuple must have evidence before Stable. Unsupported/security-blocked rows show reason; never force 1.21.4 public join to satisfy marketing. No silent switch of profile/account/engine.
- Build minimal code; no Electron, duplicate backends, unnecessary services, libraries, background polling or complex abstraction. Profile before optimize; measure P95/P99, memory, CPU, real device thermal. Do not remove safety/parity features for FPS.
- User data protected: isolated instances, transactional managed installs, signed manifest, hash checks, secure stores, journal/rollback, bounded downloads/extraction/in-flight tasks, safe path and argv APIs. Never auto-delete saves or mutate running build.
- UX 3 home buttons (Play, Version, Settings), real state/status, compact dialogs, keyboard/Android touch, no filler. Release UI must use live adapters, not simulated status. All errors safely redacted. Demo corrected: Offline name field only in Offline selection.

## Task workflow
1. Read applicable plan/contract/test IDs, git status, relevant code and upstream docs. Identify missing inputs. Specify acceptance, affected files, tests and dependencies in a small issue/PR.
2. Add failing regression or contract test where practical; implement smallest maintainable change, typed errors and cancellation. Avoid speculative feature creep and large refactors.
3. Run formatting/lint/typecheck/unit/integration applicable to changed code; build actual target. Typical commands: cargo fmt --check, cargo clippy --locked --all-targets, cargo test --locked; pnpm lint/typecheck/test/build; gradlew test/lint/assemble. Discover actual repo scripts/toolchain, lock versions; do not skip failures or falsely claim these ran. Test release build separately. Use CI and real hardware when required.
4. Record result for each required test: PASS / FAIL / BLOCKED / NOT_RUN, commit hash, exact command, env, timestamp, log/artifact path, checksums and metrics. PASS only real verified results; mocks/fixture results labeled and not substituting device or staging tests. Report failure and fix or block. Never edit tests to hide regressions. Never certify untested rows.
5. Review diff/security/license, update docs/ADR/test matrix/changelog. Keep PR focused. Report what changed, measured values, evidence, known limitations, next task. Stop at milestone gate until prerequisites verified/owner decides risk. Do not deploy public build or edit production without explicit approval.

## Code standards
Rust: no unwrap/expect/panic on untrusted inputs or production I/O; bounded channels; structured tracing redaction; errors typed; cancellation and asynchronous I/O; unit tests pure resolver/policy and fixture tests. Unsafe minimized and documented invariants (particularly JNI/FFI). Review FFI ownership/surface lifecycle. TS strict, typed IPC, semantic accessible controls, localized strings; no untrusted HTML. Kotlin structured coroutines, lifecycle-aware state, no main-thread disk/network work; avoid leaking Activity/surface. Shared Rust domain is source of truth. Dependencies pinned, license/scanning and rationale for new dependencies.

## Definition of done
Task evidence checked; P0 must pass; no fake buttons/data; no unexpected behavior, license/security issues or scope changes. Stable claim only per signed certified tuple; release requires signed artifact, tested rollback, source notices and QA matrix. Any untested hardware or staging explicitly BLOCKED/NOT_RUN. Never claim "production ready" based only on compilation.

## Initial prompt
Use CODEX_PROMPT.md for M0 audit only. If real hardware, staging or credentials are unavailable, continue safe local work and report precisely what blocks the next gate.
