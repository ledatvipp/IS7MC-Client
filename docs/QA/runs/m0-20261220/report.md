# QA Run Record — `m0-20261220`

- **Run ID:** `m0-20261220`
- **Timestamp (UTC):** 2026-12-20T07:53Z–08:05Z
- **Repository Base Commit:** `4729212` (`chore: initialize repository with IS7MC Client v2 planning pack`)
- **Host OS / HW:** Windows 11 Home Single Language 10.0.26300 (64-bit), Intel Core i7-1355U (10C/12T), Intel Iris Xe Graphics (`32.0.101.7076`), 16 GiB RAM, `C:` ~14.9 GiB free / `D:` ~34.66 GiB free after clones.
- **No secrets, personal credentials, or proprietary Mojang game binaries stored.**

## Executed / Evaluated Test Matrix Rows

| Test ID | Priority | Scope | Status | Upstream SHA / Artifact | Command / Method | Expected vs Actual | Evidence |
|---|---|---|---|---|---|---|---|
| `AUD-01` | P0 | B | **PASS** | `horizon@c2fa48c53ba54f2202b08cdba0fbcaf7ced29711`; `MojoLauncher@39baabb80d1c57ef0a45caec62a09c1292e0da16`; `Rayan-XOO@e60c121b26f8896b6f87fb02e0b5716ce8b05881`; `starling@97dd36553a67cbd7af3038603464f7725b9efaa0` | Git submodule/clone pin + license & notice inspection | Đã xác minh LICENSE, THIRD_PARTY_NOTICES, tách biệt các repo PolyForm Shield/GPL/AGPL bị từ chối. | [upstream-pins.json](../../../upstream-pins.json), [NOTICES.md](../../../third_party/NOTICES.md) |
| `AUD-02` | P0 | B | **BLOCKED** | `horizon@c2fa48c53ba54f2202b08cdba0fbcaf7ced29711` | `cargo check --locked -p horizon-prepare` (MSVC) & `cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-prepare` (GNU) | Kỳ vọng build ra executable; thực tế fail exit code `101`: MSVC thiếu `link.exe` (chưa cài C++ Build Tools/Windows SDK), GNU thiếu `dlltool.exe`. | [t02-msvc-check.log](logs/t02-msvc-check.log), [t02-gnu-build.log](logs/t02-gnu-build.log) |
| `AUD-03` | P0 | D | **BLOCKED** | `Rayan-XOO@e60c121b26f8896b6f87fb02e0b5716ce8b05881` (ref) | Source audit `ANDROID.md` + env check | Thiếu Android SDK/NDK (`ndk;27.2.12479018`), `adb` và thiết bị ARM64 vật lý. Tài liệu upstream cũng ghi chưa chạy trên thiết bị thật. | [t00-env.log](logs/t00-env.log), [0001-engine-choice.md](../../adr/0001-engine-choice.md) |
| `AUD-04` | P0 | D | **BLOCKED** | `MojoLauncher@39baabb80d1c57ef0a45caec62a09c1292e0da16` | Source audit `app_mojo/build.gradle` + `assets/` + env check | Thiếu Android SDK/NDK (`ndk;29.0.14206865`), `adb` và thiết bị ARM64 vật lý; chưa kiểm chứng runtime Java 25 cho 26.x trên Android. | [t00-env.log](logs/t00-env.log), [0001-engine-choice.md](../../adr/0001-engine-choice.md) |
| `CAT-01` | P0 | F | **PASS** | Mojang `version_manifest_v2.json` (15 releases `1.21.4..26.4.1`) | Python fetch metadata + đối chiếu `engines/horizon/crates/horizon-protocol/src/adapter.rs` | Đã ghi đầy đủ 15 release theo thứ tự thời gian phát hành, Java major (21/25), asset index, SHA-1 version JSON và protocol adapter mapping. | [official-releases-catalog.json](official-releases-catalog.json), [horizon-protocol-audit.txt](horizon-protocol-audit.txt) |
| `SEC-08` | P0 | S | **BLOCKED** | ViaVersion `5.12.3` / `5.13.2` notes | GitHub release notes recheck (pre-check hoàn tất; staging chưa chạy) | ViaVersion `5.12.3` thêm mitigation `ignore-1_20_5-1_21_4-click-items` nhưng khuyến cáo vẫn nên chặn client `1.20.5–1.21.4`. Chưa có staging & owner sign-off → giữ `SECURITY_BLOCKED` cho `1.21.4` online. | [0002-version-strategy.md](../../adr/0002-version-strategy.md) |

## Defect / Blocker Summary
1. **BLK-M0-01 (Desktop build toolchain):** Máy dev thiếu MSVC C++ Build Tools + Windows SDK (`link.exe`) và MinGW `dlltool.exe`. Khuyến nghị cài Visual Studio 2022 Build Tools (Desktop development with C++ + Windows 10/11 SDK) và toolchain Rust `1.99.1` khớp `engines/horizon/tools/ci/rust-version`.
2. **BLK-M0-02 (Android SDK/NDK + Real Device):** Thiếu Android SDK (`platforms;android-35/36`), NDK (`27.2.12479018` / `29.0.14206865`), `adb`, và tối thiểu 1 thiết bị Android ARM64 vật lý (Adreno/Mali).
3. **BLK-M0-03 (Native Desktop Protocol PoC inputs):** Thiếu binary `horizon-client.exe` (từ `BLK-M0-01`), thiếu bộ game `26.4.1` hợp pháp để chạy `horizon-prepare`, và thiếu server local Vanilla / IS7MC staging `1.21.11` được ủy quyền.
4. **BLK-M0-04 (Security staging sign-off `SEC-08`):** Chưa có môi trường staging được ủy quyền để kiểm chứng exploit/mitigation của `1.21.4`.
