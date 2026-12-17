# The Lost Cities — Horizon port

Generates procedural cities in their own Horizon dimension — streets, buildings, rail lines and dungeons assembled from The Lost Cities’ jar parts.

## Overview

The Lost Cities is a world-generation mod by McJty that generates city dimensions full of streets, buildings, railways and dungeons.

This repository is a clean-room Horizon port shipped as one flat `.hmod` package (mod API `0.2`). It registers a `lostcities:lostcity` dimension and ships a deterministic Rust city chunk generator that decodes the jar’s part and palette files.

## Original mod

| | |
|---|---|
| Upstream mod | The Lost Cities 26.3-12.0.2 (NeoForge) |
| Original authors | McJty (McJtyMods) |
| Port author | AdLf0208 |
| Upstream repository | https://github.com/McJtyMods/LostCities |
| Project page | [Modrinth](https://modrinth.com/mod/the-lost-cities) |
| Port kind | Clean-room Rust rewrite; carried block tags, chest loot tables and lang come from the MIT-licensed jar. |

## Features

- **Lost City dimension** — registers `lostcities:lostcity` from the jar’s `dimension_type/lostcity.json` values (min_y 0, height 256, ambient light 0, sky/fog/cloud colours and spawn rules) through `Registrar::register_dimension`.
- **Deterministic city generator** — decodes jar parts and palettes in Rust and lays them at their own heights: streets, six-layer buildings and city centres, shop fronts, stone stairs, rail lines, bends, three-way splits, descents and rail dungeons, including water-filled variants.
- **Carried data** — five authored block tags (`lights`, `notbreakable`, `foliage`, `needspoi`, `rotatable`), two chest loot tables (`lostcitychest`, `raildungeonchest`) and the language file; the loot tables received the documented 26.3 entry-type fix.
- **In-game proof** — hosted e2e checks the city dimension, part placement at their height bands, loot rolls and an inverted `SELFTEST` counterfactual; the gap list is recorded in `notes.md`.

### Not yet ported

- The other 182 jar parts, 38 buildings, 31 palettes, 15 multibuildings, spheres and the remaining rail-dungeon parts; Java-assembled structures (`blocked(no-city-data-decoder)` / `blocked(no-structure-type-for-cities)`).
- **Replacing vanilla terrain in the Overworld** — `blocked(level_reset:R11)`: the pin has no level-reset surface; this port generates cities only in its own dimension.
- **`lostcities:lostcity`/`lostcities:spheres` features and biome modifiers** — `blocked(configured-feature-not-registered)`.
- Config GUI, its 18 textures, editor/commands/network classes — out of tier for this port.

## Install

1. Install the [Horizon launcher](https://github.com/horizon-rust/horizon/releases).
2. Download `the_lost_cities.hmod` from the latest release (or build it below).
3. Add the package to the instance's mods; the launcher checks the manifest pin.

## Compatibility

- Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, Minecraft Java 26.3
- Mod API `0.2`; package kind `native-mod`; side `both`
- Package file `the_lost_cities.hmod`; pins are owned by `horizon-mod.toml`.

## Build, test and verification

Validation history is recorded per version in `VALIDATION.md`, `notes.md` and (where present) `RECEIPT.md`; the campaign runs slice acceptance in hosted GitHub Actions and the recorded logs remain the source of truth.

For maintainers inspecting a checkout: `cargo test` runs the pure decoder and dimension tests; `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, then `cargo horizon-mod build`, `cargo horizon-mod check` and `cargo horizon-mod fits --build <pin>`.

Verification record:
- Per-slice ladder results, package digests and in-game assertions are recorded in `VALIDATION.md`, `notes.md` and `RECEIPT.md`.

## Licensing

**Code licence:** MIT — see [`LICENSE`](LICENSE).

**Assets:** The carried block tags, chest loot tables and `en_us.json` are the MIT-licensed upstream files; the 18 config-GUI icons are deliberately not packed. `LICENSE-NOTICE.md` records what travels with the package.

**Attribution / source:** The Lost Cities by McJty (McJtyMods). The upstream copyright line is preserved verbatim in `LICENSE`; `LICENSE-NOTICE.md` records evidence and provenance. The Rust is a clean-room rewrite, not a translation of the Java.

**Files:** `LICENSE`, `LICENSE-NOTICE.md`.

## Links and media

- Upstream repository: https://github.com/McJtyMods/LostCities
- Official Modrinth page: https://modrinth.com/mod/the-lost-cities

**Media policy:** No upstream screenshots or ARR images are copied into this repository; link the official gallery instead or use generated visuals with a recorded licence basis.

## Project guide

- `notes.md` — jar inventory, registrar measurements, slice coverage and gaps.
- `VALIDATION.md` — ladder and in-game evidence per version.
- `RECEIPT.md` — package digest and verification.
