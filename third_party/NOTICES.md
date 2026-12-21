# Third-Party Notices — LD Client (IS7MC Client)

Last audited: 2026-12-20 (M0 / T01, `AUD-01`).

This file records the license and source-distribution obligations for upstream repositories pinned or referenced by IS7MC Client. First-party code MUST NOT import source from rejected repositories listed in `upstream-pins.json`.

## 1. Pinned Upstream Submodules

### `engines/horizon` — Horizon (`horizon-rust/horizon`)
- **Pinned Base Commit:** `7bb1dbb16cee81d9f44b45553ab378e258aa8e16` (`main` → local fork branch `is7mc-fork`, synced from `c2fa48c53ba54f2202b08cdba0fbcaf7ced29711`)
- **Local Modifications (LGPL-3.0-or-later, exported in `patches/horizon/is7mc-branding-and-pack-security.patch`):**
  - Rebranded boot splash (`IS7 Client` / `IS7MC Network · Native Rust Engine`), OS window titles (`IS7 Client`), `en_us.json` & `vi_vn.json` display values (keys preserved), F3 debug overlay (`IS7MC Client`, `IS7MC GPU`, `IS7MC passes`, `IS7MC pass detail`), sign-in notice, loading mark palette (obsidian/amber `#F5A524`), and boot renderer/autotune logs to `IS7MC`.
  - Capped boot splash bottom-left log lines to `6` rows so startup logs no longer overlap the centered `IS7 Client` wordmark.
  - Preserved wire/protocol compatibility (`"horizon"` brand), Launch API `0.1.1` schema (`--launch-api`, `"Horizon: crash report saved to "`), and all upstream notices.
  - Hardened server resource pack downloads (`server_packs.rs`, `server_packs/download.rs`): SSRF host/IP validation (blocking localhost/private/link-local/metadata/credentials), max 5 HTTP redirects with post-redirect URL re-check, and ZIP central-directory validation (max 25,000 entries, max 1 GiB uncompressed, ratio <= 100, anti-traversal path guard).
- **License:** GNU Lesser General Public License v3.0 (`LGPL-3.0`, see `engines/horizon/LICENSE`)
- **Bundled / Vendored Third-Party Notices:** See `engines/horizon/THIRD_PARTY_NOTICES.md` and `engines/horizon/LICENSES/`:
  - `cap-std` / `cap-fs-ext` (Apache-2.0 WITH LLVM-exception, Apache-2.0, or MIT)
  - `horizon-mixins` (MIT — Copyright (c) 2026 levzzz)
  - `Catnip / Ponder` (`FluidRenderHelper` translation, MIT — Copyright (c) 2022 The Create Team)
  - `third_party/wgpu-hal` 31.0.1 (MIT or Apache-2.0)
  - `third_party/naga` 31.0.1 (MIT or Apache-2.0)
- **Source Removal Note Verified:** `engines/horizon/THIRD_PARTY_NOTICES.md` confirms prior Iris/OpenJDK-derived code has been removed from `main`.
- **Obligations for Public Distribution:**
  - Retain `LICENSE`, `LICENSES/`, and `THIRD_PARTY_NOTICES.md`.
  - Offer corresponding source code and relinking information for any modified LGPL-3.0 Horizon binaries shipped to players.
  - Keep `horizon-client` built without upstream proprietary brand extras (`--no-default-features` + approved runtime features) and disable debug control socket endpoints in production.

### `engines/classic-android` — MojoLauncher (`MojoLauncher/MojoLauncher`)
- **Pinned Commit:** `39baabb80d1c57ef0a45caec62a09c1292e0da16` (`v3_openjdk`, 2026-12-15)
- **License:** GNU Lesser General Public License v3.0 (`LGPL-3.0`, see `engines/classic-android/LICENSE`)
- **Component Licenses:** See `engines/classic-android/app_mojo/src/main/assets/licenses/` (`LICENSE-bytehook`, `LICENSE-gl4es`, `LICENSE-mesa`, `LICENSE-mesa-c11threads`, `LICENSE-mojoexec`, `LICENSE-pffft`) and `font/LICENSE_OFL.txt`.
- **Declared Nested Submodules (not initialized yet in M0):**
  - `MojoLauncher/glfw`
  - `MojoLauncher/mojoexec`
  - `MojoLauncher/MojoSDL`
  - `MojoLauncher/NoBlocklist`
- **Obligations for Public Distribution:**
  - Comply with LGPL-3.0 and nested component licenses separately from the IS7MC launcher UI shell.
  - Never bundle proprietary Mojang Minecraft jars or assets.

## 2. Local Audit References (NOT tracked in Git, NOT yet imported)

- **`Rayan-XOO/horizon`** (`android-port` @ `e60c121b26f8896b6f87fb02e0b5716ce8b05881`) — LGPL-3.0. Located locally at `third_party/audit-refs/rayan-xoo-horizon` (gitignored).
- **`starling-client/starling`** (historical snapshot @ `97dd36553a67cbd7af3038603464f7725b9efaa0`) — MIT (Copyright (c) 2026 Ludovic Marie and the Horizon contributors). Located locally at `third_party/audit-refs/starling-mit-97dd3655` (gitignored). **Strictly do not update to HEAD**, which is licensed under PolyForm Shield 1.0.0.

## 3. Rejected Repositories (No Code Imported)

- `sunrise-org/sunrise` @ `206002f75491e35945f17d62335632c81f4a8c73` — PolyForm Shield 1.0.0 + Sunrise Additional Terms 1.0
- `starling-client/starling` HEAD @ `1541394ca139a7309c1532af067bee869622fb90` — PolyForm Shield 1.0.0 + Starling Additional Terms 1.0
- `PommeMC/Client` @ `ad29e65dcc772c26818d6f6d486ab60872cc2157` — GPL-3.0
- `torch-client/torch-client` @ `2f28edddf2eb6004503f74cc3bdfa4295744140c` — AGPL-3.0

## 4. Proprietary Assets Policy

This repository contains **zero** proprietary Minecraft: Java Edition JARs, textures, sounds, fonts, or Mojang assets. Players must obtain official game files through authorized Microsoft/Mojang channels.
