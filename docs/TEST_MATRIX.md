# IS7MC — QA certification matrix v2

All test rows below are **NOT_RUN** at planning time. Execute only authorized local fixtures and staging; no production vulnerability testing. Record each result separately per affected combination. Never infer hardware/real server success from fixture. Priorities P0 blocks release, P1 owner-reviewed exceptions if safe, P2 backlog. A shared P0 vulnerability/data loss blocks all builds. Each target release/engine/scope/platform availability is independently certified.

## 1. Coverage layers and release tuple
- F: local unit/integration/fixture; B: clean actual build/package; D: real device/OS; S: authorized local server or IS7MC staging as specified; P: real-device benchmark; R: release rehearsal.
- For each official exact Minecraft release >=1.21.4, Classic exact metadata validation + launch on each claimed platform; Native actual recognized protocol + adapted registry/pack/network tests on each claimed target and engine build; group only regression breadth, not release-ID coverage. Native local world format is engine pin, not target protocol. Include 1.21.4, 1.21.11 IS7MC baseline, all intermediate patches, 26.x releases through catalog at test time. New releases pending; 1.21.4 online blocked if security unresolved.
- Windows x64 and Android ARM64 first. Linux/macOS only after certification. Minimum cohort: Windows Intel iGPU, AMD iGPU, NVIDIA; Android Adreno and Mali, at least 4GB and 6–8GB class where available; lower GPU class pending. Freeze OS/device/GPU/driver/client/resource/server versions; emulator smoke not real device performance. Coverage plan documents exact tuple, representative tests and exceptions, not broad implied pass.
- Standard fixture accounts test synthetic local identities and authorized Microsoft test user. Never use real player secrets or data; staging synthetic premium-name collision tests use fixture identities. Staging approval and actual server/pack build recorded.

## 2. Cases
| ID | Priority | Layer | Procedure | Expected/evidence |
|---|---|---|---|---|
| AUD-01 | P0 | B | checkout exact upstream SHA; inspect LICENSE, NOTICE, assets, transitive runtime deps | provenance table, compatibility and source obligations, no unclear imported files |
| AUD-02 | P0 | B | clean build unmodified pinned Horizon on desktop | commands/toolchain/exit code, executable SHA, smoke |
| AUD-03 | P0 | D | ARM64 native port PoC launch actual local game | APK hash/device log, actual surface+input test |
| AUD-04 | P0 | D | Android Classic Java/graphics runtime candidate on device | exact valid version runs, driver/runtime/limitations record |
| BLD-01 | P0 | B | clean locked first-party builds, PR + release configs | lint/test logs, dependencies pinned, no dev controls release |
| BLD-02 | P0 | B,R | build provenance/notice/SBOM/signatures verification | correct checkouts, artifacts and license source offer |
| CAT-01 | P0 | F | catalog every official release >=1.21.4; order patch and 26.x IDs | exact IDs, future pending not Stable; no snapshot by default |
| CAT-02 | P0 | F | resolver per OS/arch/flavor and version | exact metadata dependencies, correct OS rules; deterministic hash |
| CAT-03 | P0 | F | native target protocol vs pinned world/resource | separate fields, UI no false exact claim |
| CAT-04 | P0 | F | unavailable/unknown/runtime unsupported | reason and disabled play, no fake install |
| SEC-01 | P0 | F,R | corrupt signed bytes/signature/key ID/algorithm | reject all without activation; verified old policy fallback only |
| SEC-02 | P0 | F | replay sequence, expiry, revocation, unknown schema | rejected or defined valid cached policy; never run known-revoked |
| SEC-03 | P0 | F | malicious/oversized ZIP with traversal/symlink/path collisions, archive bomb synthetic bounded | no escape/write/execute; bounded failure, prior build unchanged |
| SEC-04 | P0 | F | malformed IPC/profile/path/argv/JSON/event inputs | schema reject, no injection, no arbitrary file access or shell |
| SEC-05 | P0 | F,B | external UI/remote CSP and capabilities checks, debug access | local UI only, least privilege, no debug agent/control socket |
| SEC-06 | P0 | F | fuzz bounded packet decoder and resource parser with fixtures | no crash/unbounded allocation; sanitized logs |
| SEC-07 | P0 | F,D | diagnostics with synthetic tokens/chat/private paths | export redacted, opt-in only, bounded; no secrets |
| SEC-08 | P0 | S | owner-approved 1.21.4 patched staging risk review / advisory validation | signed owner security decision + mitigations/test; if unsafe block online |
| SEC-09 | P0 | S | offline fixture account collision/replay/duplicate and proxy/backend trust checks | server authoritative no escalation; backend direct inaccessible; no trust claimed UUID/brand |
| SEC-10 | P0 | R | tampered update, wrong platform/package signature and revoked rollback | refused, current valid install intact |
| AUTH-01 | P0 | F,D | create/select/remove offline profile, names valid/invalid, duplicate | stable local IDs, explicit mode, invalid rejected, no saves loss |
| AUTH-02 | P0 | D | authorized Microsoft flow/login cancellation/state/expiry | verified OAuth, secure token store, no embedded password form |
| AUTH-03 | P0 | F,D | refresh/revoke/logout and concurrent token use | serialized refresh, secure cleanup, no token leaks |
| AUTH-04 | P0 | D,S | local identity on online-mode staging vs allowed offline staging | online-mode denied; allowed offline still server auth; no silent fallback |
| AUTH-05 | P0 | D | no network + resources installed vs absent | lawful local use only where appropriate, clear missing-resource/online auth state |
| DL-01 | P0 | F | download clean artifact + hash/length verify and activation | exact expected bytes; bounded memory/streams |
| DL-02 | P0 | F | flaky network, pause/resume, 206/200, ETag mismatch, retries | data verified, restart partial if bad; no indefinite retry |
| DL-03 | P0 | F | wrong hash, full disk, permission error, timeout | typed error, no broken Ready, valid previous preserved |
| DL-04 | P0 | F | kill process at each transaction step, restart | recover verified old or new atomically, no corruption |
| DL-05 | P0 | F | simultaneous repair/download/game, concurrent app | one lock/writer; no mutate running instance; clean cancellation |
| DL-06 | P0 | F | GC preview + cleanup with shares/rollback/running/saves | only unpinned managed files removed; saves hash unchanged |
| DL-07 | P0 | F | schema migrate crash, rerun and schema newer | idempotent backup/safe read-only; no data loss |
| RUN-01 | P0 | D,S | clean Classic official exact version launch+local world/actual server | game version/log/real join, correct JVM/natives/argv |
| RUN-02 | P0 | D,S | pinned Fabric per exact validated release, mod conflict fixture | correct behavior; vanilla fallback explicit and isolated |
| RUN-03 | P0 | D,S | Native actual build target protocol connect/join/move/disconnect | real join/move not ping, protocol trace sanitized |
| RUN-04 | P0 | D | game crash/restart/hang, stop during prepare, double play | launcher recoverable, no stuck lock or zombie process |
| RUN-05 | P0 | D | switch engine/version/profile including custom settings and world | immutable running snapshot, no silent save migration/downgrade |
| NET-01 | P0 | S | status API unavailable/server down/timeout/transfer/reconnect | unknown vs down accurate, bounded retry, stable session |
| NET-02 | P0 | S | compression, encryption, login, secure chat, dimension change | approved behavior correct; no protocol regression |
| NET-03 | P1 | S | staging edge failover, IPv4/IPv6 where supported | no reconnect storms, report outage/recovery |
| WORLD-01 | P0 | S | chunks, light, biome, entities, teleport, respawn | no missing chunk/stale entities, compare original client fixture |
| WORLD-02 | P0 | S | click/shift-click inventory, trade/craft/recipe, GUI close & resync | server and client agree, no duplication or stuck cursor |
| WORLD-03 | P0 | S | movement/sprint/sneak/swim/boat/elytra/mining/place/combat | Vanilla-equivalent behavior; approved staged Grim false-positive comparison |
| PACK-01 | P0 | S | IS7MC resource pack receive/decline/reload, stacking, corrupt | hash/permission checks, clear failure and reliable reload |
| PACK-02 | P0 | S | Vietnamese text/font, models/custom model data/components, GUI texture | actual screenshots/visual compare, correct interactions |
| PACK-03 | P0 | S,P | Block/Item/TextDisplay metadata, transforms/interpolation/billboard | compare fixture captures, cleanup on disconnect/teleport |
| PACK-04 | P1 | S,P | representative LeDatHPet dragon at 50/100/300 displays | frame-time/memory curves, actual animation and no leak |
| MODE-01 | P0 | S | lobby/auth/SMP/Survival/SkyBlock/SkyFree/BoxPvP/Tu Tiên/RNG as enabled | smoke checklist for each configured mode, actual pack/menu |
| MODE-02 | P0 | S | crates/shop/quest/MythicMobs/scoreboard/battlepass/bossbar | UI/layout/pack gameplay parity; no economic/security bypass |
| UI-01 | P0 | D | home three controls, valid cached game one repeat click | real controls and launched engine; no fake success |
| UI-02 | P0 | D | new install missing account/resources, version selection | guided prompts, accurate mode/account, no unneeded UI |
| UI-03 | P0 | D | version popup native vs classic, blocked status and apply/cancel | pending choices don't mutate running state, correct scope |
| UI-04 | P0 | D | settings basic/advanced, Offline vs Microsoft tab | no Offline field on Microsoft selection, all controls real |
| UI-05 | P1 | D | 960x600 desktop; scaled 125/150/200%, keyboard focus/Esc | no clipping, focus restoration, contrast target |
| UI-06 | P0 | D | Android portrait 360dp, landscape game, back/IME/touch/insets | correct bottom sheet/readable labels, no trapped keyboard |
| UI-07 | P0 | D | long downloads and cancel/Retry/Repair/Change engine | actual event state, stale generation ignored, error meaningful |
| UI-08 | P1 | D | VI/EN localizations/reduced motion/accessibility | no broken keys, no mandatory animations, labels |
| AND-01 | P0 | D | Adreno/Mali actual native surface rotation/pause/resume | no crash, correct ownership, no input/render leak |
| AND-02 | P0 | D | Android Classic exact actual runtime launch with approved mods | native graphics and input/audio, no illegal resource bundle |
| AND-03 | P0 | D | touches, multitouch, controller, keyboard/IME; switch app/call | valid input mapping, graceful resume/cancel |
| AND-04 | P0 | D | memory pressure/system kill/relaunch, screen off | state recovery, no stale/wake lock, no save loss |
| PERF-01 | P0 | P | 20 cold/warm starts per reference device, idle 60s | raw latency percentiles, memory incl process tree, CPU budgets |
| PERF-02 | P0 | P | same fixture Native vs Vanilla vs approved Fabric | comparable settings, raw P50/P95/P99/1% low and RSS/CPU/GPU |
| PERF-03 | P0 | P | 3 x 30-min gameplay each device, thermal+battery | raw samples, stable frame time, no crash; thermal/battery report |
| PERF-04 | P0 | P | 100 staged launch/join runs representative certified path | >=99 successful; denominator, retries/errors, logs |
| PERF-05 | P1 | P | install I/O under slow network, popup and render input | UI latency budget, bounded CPU/memory/progress updates |
| PERF-06 | P0 | P | compare prior pinned baseline regression and repeated samples | no >10% unjustified P95 frame-time regression, no leaks |
| REL-01 | P0 | R,D | fresh install signed desktop/APK, actual launcher identity | OS signature verified, package install, clean launch |
| REL-02 | P0 | R,D | valid signed update interruption, rollback and recovery | correct pointer/signature/OS update path, intact saves |
| REL-03 | P0 | R | CDN outage, expired policy, unknown status, revoked artifact | verified policy fallback only; safe refusal, actionable error |
| REL-04 | P0 | R | canary/stop rollout/rollback drill in staging | verified build artifacts, owner approval and runbook |
| REL-05 | P0 | R | website support claims vs signed certification and source offer | no unsupported platform/version claims; notice/source/FAQ match |

## 3. Run template (save docs/QA/runs/<run-id>/)
- run ID / test ID / priority / scope / status: NOT_RUN until executed
- date/time / commit / upstream SHA / artifact hash / OS/arch / physical device / GPU/driver / Java/engine build / target release / pack digest / server build
- setup and test command/manual steps, expected vs actual, logs and artifacts (sanitized), sample counts, screenshots or device trace
- PASS requires evidence; FAIL requires observed failure; BLOCKED requires missing input and next action; NOT_RUN not evaluated
- defect ID, affected support tuples, severity, owner review
- no credentials, proprietary game assets, IP/private player identity in published artifacts

## 4. Gate checklist
M0: AUD-01–04, CAT-01 and actual protocol PoC; missing hardware/staging is BLOCKED. M1: applicable BLD/CAT/DL/AUTH/SEC/UI/RUN/REL fixture gates; no false device certification. M2: RUN/NATIVE, NET/WORLD/PACK/MODE, Android Native, PERF on actual devices; M3 includes Classic Android, offline-mode and old protocol security; M4–M5 all applicable P0 + documented P1 issue decisions + signed certification. Never label stable if required evidence absent. P0 shared security failure blocks whole release, other row failures block affected row. All target versions from official catalog remain visible with accurate status.
