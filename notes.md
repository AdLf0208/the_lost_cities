# The Lost Cities — port notes (slices 1–27)

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

**Class + tier:** `content` / `deep` (worldgen: dimension, biome source, structures, city generation).
Ledger row `ports/ledger.csv:470`: `the_lost_cities,The Lost Cities,content,deep,MIT,pending,P1,,ports/the_lost_cities`;
source map `ports/_shared/source-map/atm10-sources.csv:459`
(`McJtyMods/LostCities`, Modrinth `8VDCUS3b`). Approach from
`horizon/docs/modpacks.md` §"Tiers"/§"Carry-over" (lines 58, 74, 183, 269-279, 505-541)
and `docs/mods.md`/`docs/native-mods.md` (content `.hmod` vs code, `api = "0.2"`):
carry the jar's data/assets that the pin can decode, plus pure registrar glue for the
families the SDK exposes; no Java translation, no decompilation. The precedent for an
honest data worldgen port at this pin is `ports/tectonic/` (first slice 2026-11-24).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, `api = "0.2"`, game 26.3, package format 6
(re-cut from `0a875da` in slice 21, version 0.1.20; the `0a875da` pin's assets now
answer 404, so nothing at that pin can be rebuilt).

**Licence: MIT (rank 0).** The jar's `META-INF/neoforge.mods.toml` says
`license="MIT License https://github.com/McJtyMods/LostCities/blob/1.21_neo/LICENSE"`
and `authors="McJty"`; Modrinth `8VDCUS3b` declares MIT. Dispatch gate exit 0; the
id is on neither upstream `main` nor any open PR, so this is a **first publication**
at version **0.1.0** (the orchestrator publishes; this port does not touch the
registry, PRs or ledger). Credit in README: McJty, <https://github.com/McJtyMods/LostCities>.

**Artifact:** `ports/_shared/licence-cache/the-lost-cities.jar` — **1,414,750 B**,
SHA-256 `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`
(verified 2026-11-24). The Modrinth version is `26.3-12.0.2` (NeoForge); the jar's
own `neoforge.mods.toml` declares a 26.3 version range. The jar is the authority.

## Jar inventory — measured with `unzip -Z1`/`unzip -l` before any family was chosen

741 entries, 686 files. The mod is a **Java core plus data**:

| Location | Files | What it is |
|---|---:|---|
| `data/lostcities/lostcities/**` | 322 | the Java generator's own JSON data format: `parts` 208, `buildings` 38, `palettes` 31, `multibuildings` 15, `variants` 13, `scattered` 6, `citystyles` 6, `styles` 5, `stuff` 4, `conditions` 4, `worldstyles` 3 |
| `mcjty/lostcities/**` | 321 | Java core: `worldgen` 215, `api` 27, `varia` 20, `gui` 20, `commands` 15, `setup` 13, `config` 12, `editor` 6, `network` 3, `datagen` 3, `mixin` 2, `data` 2 + root classes — analysis aid only |
| `data/lostcities/tags/block/*.json` | 6 | block tags: `easybreakable`, `foliage`, `lights`, `needspoi`, `notbreakable`, `rotatable` |
| `assets/lostcities/lang/*` | 6 | `en_us.json` (one key, `generator.lc_cavern`) + 5 legacy `.lang` files |
| `assets/lostcities/textures/gui/*.png` | 18 | GUI icons/config icon (the config screen is Java) |
| `data/lostcities/worldgen/feature/*.json` | 2 | `lostcities.json` (`{"type":"lostcities:lostcity"}`), `spheres.json` (`{"type":"lostcities:spheres"}`) — **custom Java feature types** |
| `data/lostcities/worldgen/placed_feature/*.json` | 2 | `lostcities`, `spheres` — `{"feature":"lostcities:…","placement":[{"type":"minecraft:count","count":1}]}` |
| `data/lostcities/neoforge/biome_modifier/*.json` | 2 | `neoforge:add_features` placing `lostcities:lostcities` at `raw_generation` and `lostcities:spheres` at `top_layer_modification` on `#minecraft:is_overworld` |
| `data/lostcities/loot_table/chests/*.json` | 2 | `lostcitychest`, `raildungeonchest` — vanilla-format loot pools of vanilla items (`type:"item"`, 1.21.1 `modifier` key) |
| `data/lostcities/dimension/lostcity.json` | 1 | `{"type":"lostcities:lostcity","generator":{"type":"minecraft:noise","seed":0,"settings":"minecraft:overworld","biome_source":{"type":"minecraft:multi_noise","preset":"overworld"}},"forge:use_server_seed":true}` |
| `data/lostcities/dimension_type/lostcity.json` | 1 | min_y 0, height 256, logical_height 256, ambient_light 0.0, skylight, no ceiling, coordinate_scale 1.0, `#minecraft:infiniburn_overworld`, monster_spawn_block_light_limit 2, respawn anchors/portal piglins true, raids false, sky `#78a7ff`, fog `#c0d8ff`, cloud height 192.33, `timelines: #minecraft:in_overworld`, `default_clock: minecraft:overworld` |
| `META-INF/*` | 3 | `neoforge.mods.toml`, `MANIFEST.MF`, `accesstransformer.cfg` |

**Census facts:** the mod registers **no** items, blocks, models, recipes,
advancements, structures (`worldgen/structure/`), biomes (`worldgen/biome/`) or
preset tags (`tags/worldgen/`). Those families are **not in the artefact** — the brief's
generic list is deliberately not invented here. Its cities, spheres, rail dungeons
and scattered buildings are generated by the Java `worldgen` classes reading the
322 internal JSON files, not by carried data files.

## SDK registrar surface — measured before choosing a family

Measured on `ports/_shared/sdk/0a875da/` (`surface.json` + `api-source/crates/**/*.rs`),
2026-11-24. Counts are `grep -oi <symbol> surface.json | wc -l`:

| Symbol | hits | Verdict |
|---|---:|---|
| `BiomeSource` / `register_biome_source` | 31 / 4 | **exists** — `BiomeSource::possible_biomes`, `noise_biome` (`world/biome_source.rs:17-29`) |
| `StructuresRegistrar` / `register_structure_type` | 6 / 3 | **exists** — `StructureType`, `StructurePiece` (`parts/structures.rs`, `world/structure_type.rs`) |
| `BiomeModifiersRegistrar` | 7 | **exists** — `declare_biome_modifier(path, BiomeModifier)` (`parts/biome_modifiers.rs:28-50`) |
| `BiomeRegionsRegistrar` / `register_chunk_generator` | 7 / 5 | **exist** — `ChunkGenerator::build_terrain` + `vanilla_stages` (`world/chunk_generator.rs`) |
| `register_dimension` (`DimensionSettings`) | 1 | **exists** — `parts/dimensions.rs:36`, `world/dimension.rs:92` with an Overworld-shaped `Default` |
| `register_density_function_type` | 3 | exists (Tectonic precedent) |
| `LevelRef::structures_at` / `StructureAt` | 3 / 14 | **exists** — newly added at this pin (`sdk.json` `changes`) |
| `register_feature` / `configured_feature` / `PlacementModifier` | **0 / 0 / 0** | **absent** — `configured-feature-not-registered` |
| `levels_reset` / `RuntimeLevels::reset_vanilla` | **0 / 0** | **absent** — `blocked(level_reset:R11)` |

This is stronger than the brief anticipated: the dimension, biome source, structure
type and biome modifier registrars **do** exist at this pin. The holes are the
feature registrar, the terrain reset, and the Java generator's own data format.

## Family choice (made after the two measurements above)

Slice 1 carries the verbatim block tags, the language file and the loot tables where
the 26.3 decoder accepts them, and registers the `lostcities:lostcity` dimension from
the jar's `dimension_type` values through `Registrar::register_dimension`. The
in-game assertions are a `ctl` read of the dimension id (only the package produces
it) and a carried block tag, each with a vanilla control and an inverted leg.
Everything else is `blocked(<symbol>)` with the evidence recorded below.

## Slice 2 — the first city chunk generator (0.1.1)

### R11 gate — measured, passes for the mod's own dimension

The brief required proving that registering a chunk generator on the mod's own
dimension does **not** need the R11-refused `[native] level_reset` manifest key.
Measured on the pin (`ports/_shared/sdk/0a875da/`, 2026-11-24):

- `grep -oi 'level_reset\|levels_reset\|reset_vanilla' surface.json` → **0 hits**.
  `RuntimeLevels::reset_vanilla` exists only in nightly `f1bb66f…`, not our pin.
- `register_chunk_generator` is a plain `Registrar` method in the `register`
  hook (`world/chunk_generator.rs:76-85`, `parts/dimensions.rs:47-49`) — it takes
  a `ChunkGenerator`, needs **no manifest key**, and names a generator id that a
  registered dimension's `DimensionSettings::generator` field selects
  (`world/dimension.rs:103-106`). `register_dimension` names the level stem.
- The manifest stays `game`/`horizon`/`mixins` only — no `level_reset` key.

**Ruling:** the gate passes. A mod-owned level gets the generator through the
registrar, not through a vanilla level reset. `blocked(level_reset:R11)` still
holds **only** for replacing vanilla's three levels (the Java mixins' effect),
which this port deliberately does not do.

### The one part decoded — schema as read, with source

Read verbatim from the cached jar
(`ports/_shared/licence-cache/the-lost-cities.jar`, sha `666cd25d…`):

- `data/lostcities/lostcities/parts/street_straight.json` (478 B): `xsize: 16`,
  `zsize: 16`, one `slices` layer of 16 strings of 16 chars. Rows 0–3 and 12–15
  are `b` (street base); rows 4–11 are `S` (street). A space is air.
- `data/lostcities/lostcities/palettes/default.json`: `S` →
  `minecraft:smooth_stone_slab[type=double]` (with a `damaged: minecraft:iron_bars`
  field), `b` → `minecraft:structure_void`. Both entries are embedded verbatim
  as `runtime::STREET_PART_JSON`/`STREET_PALETTE_JSON`.
- `data/lostcities/lostcities/citystyles/citystyle_border.json` names the
  `street`/`streetbase` chars `S`/`b`, confirming the role of each char.

`runtime.rs` contains a clean-room JSON decoder (no crate dependency, no Java
translation) with validated rules: a row's char count must equal `xsize`, a
slice's row count must equal `zsize`, every non-space char must resolve in the
palette, `blocks` arrays use deterministic weighted picks, and `id[prop=val]`
splits into state properties. `lib.rs` requests the two block keys once,
registers `lostcities:lostcity` as a `ChunkGenerator`, and `build_terrain`
writes the 16×16 part at y=90 in every chunk of that level with no vanilla
stages. The dimension switches to the pin-required `Fixed` biome source: the
jar's multi-noise preset is not expressible for a mod-owned generator
(`world/dimension.rs:358-360`, recorded as a deviation).

**Red verbatim** (`evidence/the_lost_cities/decoder-test-red.log`, before the
decoder existed): eleven `error[E0425]/[E0433]` — *"cannot find value
`STREET_PART_JSON` in this scope"*, *"cannot find function `parse_json` in this
scope"*, *"cannot find type `Part` in this scope"*, *"cannot find function
`decode_city` in this scope"*, *"cannot find function `split_block` in this
scope"* — `error: could not compile ... due to 11 previous errors`. The
part-size/bounds/palette rules then failed as assertions before the glue:
the decoder's first green run also caught a wrong test expectation (256 cells,
not 128 — the `b` border is a block too), fixed to assert 128 slab + 128 void.

### Both fits lines on the delivered 0.1.1 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```
Delivered `the_lost_cities.hmod` **22,266 B**, SHA-256
`ae8b3ab10fb9992b7a54d738e93fd79a356bf57508b1339701171ed367929777`, 17 entries.

## Slice 3 — the second, six-layer building part (0.1.2)

### The part and its variant/palette as read from the jar (source first)

Everything below was read from the cached jar
(`ports/_shared/licence-cache/the-lost-cities.jar`, sha `666cd25d…`) before any
code was written; the brief's illustrative char list was not trusted:

- `data/lostcities/lostcities/parts/building1_1.json`: `xsize: 16`, `zsize: 16`,
  **6 slices**. The exact non-space char set is `#` `a` `@` `F` `D` `L` `l` `1`
  `*` `T` (the brief omitted `T` and the space cells; the artefact wins). Slice 0
  and slices 4–5 are all `#`; slices 1–3 are the walls (`a`/`@`/`#`), the `L`
  bookshelf, `l` ladder, `F` weighted furniture, `D` dirt, `1` spawner, `*` potted
  cactus and `T` wall torch. Embedded verbatim as `runtime::BUILDING_PART_JSON`.
- `data/lostcities/lostcities/palettes/bricks_standard.json`: char `#` is
  **`{"variant": "stonebrick"}`**, not a `block`. Its
  `data/lostcities/lostcities/variants/stonebrick.json` is a weighted list
  (`cracked_stone_bricks` 9, `mossy_stone_bricks` 8, `stone_bricks` 1000);
  embedded verbatim as `runtime::STONEBRICK_VARIANT_JSON`.
- `data/lostcities/lostcities/palettes/common.json` supplies `1`/`T`/`F`/`D`/
  `l`/`L`/`*`/space verbatim — in particular `L` → `minecraft:bookshelf`, the
  char the in-game assertion replaces.
- `a` and `@` are **not** in those two palettes. `styles/standard.json`
  selects `common`, `default`, one `bricks_*` and one `glass_full*`/`glass_pane*`
  and one `glass_side_variant_*` palette *together*, so the port carries the
  exact `a` → `minecraft:glass` entry from `palettes/glass_full.json` and the
  exact `@` → `{"frompalette": "#"}` entry from
  `palettes/glass_side_variant_bricks.json` into the merged
  `runtime::BUILDING_PALETTE_JSON` (every entry byte-copied from its jar source,
  comment citing each). No block id or char was invented.

The decoder grew two `PaletteEntry` forms — `Variant(name)` resolved through the
variant table, and `FromPalette(ch)` followed with a cycle bound — plus a
`VariantTable::from_files` reader and six-layer bound checks in `Part::from_json`.
`lib.rs` lays the street at y=90 and the building at y=72 (`BUILDING_BASE_Y`),
requesting the union of block keys from both parts once. No new SDK API or
manifest key: the registrar and `ChunkAccess` surface is slice 2's.

**Red verbatim** (`evidence/the_lost_cities/building-test-red.log`, before the
variant/part data existed): 11 `error[E0425]/[E0433]` — *"cannot find value
`STONEBRICK_VARIANT_JSON` in this scope"*, *"cannot find value `BUILDING_PART_JSON`
in this scope"*, *"cannot find value `BUILDING_PALETTE_JSON` in this scope"*,
*"cannot find type `VariantTable` in this scope"*, *"cannot find function
`decode_city_with_variants` in this scope"* (plus the one-cell test fixtures) —
`error: could not compile ... due to 11 previous errors`.

### Both fits lines on the delivered 0.1.2 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```
Delivered `the_lost_cities.hmod` **25,576 B**, SHA-256
`9e3220960cc2fd173026339ccf79048f3e09a5dbe202c8119d5c44eefa6057db`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` API exists in both
cached builds; only the clean-room decoder and its embedded jar data are ours.

## Slice 4 — the third, six-layer horizontal rail part (0.1.3)

### The part and its palettes as read from the jar (source first)

Everything below was read from the cached jar
(`ports/_shared/licence-cache/the-lost-cities.jar`, sha `666cd25d…`) before any
code was written. **The brief's char list was wrong, so the artefact won:**

- `data/lostcities/lostcities/parts/rails_horizontal.json`: `xsize: 16`,
  `zsize: 16`, `refpalette: "rails"`, **6 slices**. The exact non-space char set
  is `T` `e` `f` `g` `y` `~` — the same six the brief named — and every row is
  16 chars. Slice 1's three rail rows are `eeeeeeefeeeeeeee` (7 `e`, one `f`,
  8 `e`), so the part writes 45 east-west rails and 3 powered rails. Embedded
  verbatim as `runtime::RAILS_PART_JSON`.
- `data/lostcities/lostcities/palettes/rails.json`: the brief's example ids were
  **not** what the jar says. The artefact declares `k` →
  `minecraft:rail[shape=north_south]`, **`e` → `minecraft:rail[shape=east_west]`**,
  `f` → `minecraft:powered_rail[powered=true,shape=east_west]`, plus `j`/`q`/`s`/
  `r`/`n`/`m`/`E`/`H`/`i` for the other rail shapes. All twelve entries are
  carried verbatim into `runtime::RAILS_PALETTE_JSON` (the part's `refpalette`).
- `y` is the `{"variant": "stonebrick"}` entry of `palettes/default.json`
  (resolved through the same jar `variants/stonebrick.json` as slice 3); `T`
  (`wall_torch[facing=north]`), `g` (`redstone_torch[lit=true]`), `~`
  (`structure_void`) and space (`minecraft:air`) are copied verbatim from
  `palettes/common.json`. No id or char was invented.

The decoder needed no new form — `variant`, `frompalette`, weighted `blocks`
and six-layer bounds already exist. `lib.rs` lays the part at y=54
(`RAILS_BASE_Y`) alongside the street (90) and building (72) and requests the
union of all three parts' block keys once. No new SDK API or manifest key.

**Red verbatim** (`evidence/the_lost_cities/rails-test-red.log`, before the rail
data existed): `error[E0425]: cannot find value 'RAILS_PART_JSON' in this scope`
(twice) and `cannot find value 'RAILS_PALETTE_JSON' in this scope` —
`error: could not compile ... due to 3 previous errors`, build-slot exit 101.
The new tests then passed green: **13 passed / 0 failed**, including
`rails_tests::rail_chars_resolve_to_the_jar_rail_ids` which asserts the artefact's
`e`/`f` ids and the 45/3 counts.

### Both fits lines on the delivered 0.1.3 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```
Delivered `the_lost_cities.hmod` **27,133 B**, SHA-256
`857e338962757c3ecc4b209d90c5b86e3819a7a0c62b783c7465befa6daf9e63`, 17 entries.
The second line is honest: the registrar/`ChunkAccess` API exists in both
cached builds; only the clean-room decoder and its embedded jar data are ours.

## Slice 5 — the fourth, six-layer rail bend (0.1.4)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar` (sha
`666cd25d…`) before any edit: `data/lostcities/lostcities/parts/rails_bend.json`,
**2,643 B**, sha256 `9969f02e8c9b566de15616eecb5598dbea4a4ff5528c5b8792fd4143497e3232`.
It is `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, **six slices**, each a
16×16 layer with 134 non-space cells. Its exact char census is `k` 9, `m` 2,
`r` 1, `s` 1, `e` 14, `f` 2, `g` 2, `y` 488, `~` 285.

**Correction record:** for the first time the brief's example ids matched the
artefact — `palettes/rails.json` really says `k` → `minecraft:rail[shape=north_south]`,
`r` → `rail[shape=north_west]`, `s` → `rail[shape=south_west]`, `m` →
`powered_rail[powered=true,shape=north_south]`, beside `e` → `rail[shape=east_west]`
and `f` → `powered_rail[powered=true,shape=east_west]`. They were still checked
against the jar before the carry; the whole 2,643-byte part is embedded
byte-identically in `runtime::RAILS_BEND_PART_JSON` (verified by sha256), and the
part reuses slice 4's verbatim `RAILS_PALETTE_JSON` and the same jar
`variants/stonebrick.json`. No id or char was invented.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and six-layer bounds already exist. `lib.rs` lays the bend at y=36
(`BEND_BASE_Y`) alongside street (90), building (72) and horizontal line (54),
and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/bend-test-red.log`, before the part existed: two
`error[E0425]: cannot find value 'RAILS_BEND_PART_JSON' in this scope` (at the
six-layer shape assertion and at the rail-shape resolver), with rustc's
*similarly named constant `RAILS_PART_JSON`* hint —
`error: could not compile 'the_lost_cities' (lib test) due to 2 previous errors`,
build-slot exit **101**. The new tests then passed green: **15 passed / 0
failed**, including `bend_tests::bend_chars_resolve_to_the_jar_rail_shapes`,
which pins the artefact's 9 `k` / 2 `m` / 1 `r` / 1 `s` / 14 `e` / 2 `f` counts
and asserts the horizontal line writes **zero** north_south rails.

### Both fits lines on the delivered 0.1.4 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 6 — the fifth, six-layer three-way rail split (0.1.5)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar` (sha
`666cd25d…`) before any edit: `data/lostcities/lostcities/parts/rails_3split.json`,
**2,643 B**, sha256 `b0c8bd61f1f3b3641b9bf20a57087429123b7de9353dd1fd3129e40717777eb0`.
It is `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, six slices. Its exact
non-space char census is `y` 606, `~` 415, `e` 26, `k` 9, `g` 8, `f` 4, `T` 2,
`m` 2, `n` 1, `q` 1 (1,074 cells). The palette ids were checked against the
artefact, not the brief: `palettes/rails.json` really says `n` →
`minecraft:rail[shape=north_east]` and `q` → `minecraft:rail[shape=south_east]`.
Neither shape is written by the street, building, horizontal line or bend; the
`shape(8,5)`/`shape(8,9)` cells of slice 1 carry them. The whole 2,643-byte part
is embedded byte-identically in `runtime::RAILS_3SPLIT_PART_JSON` (verified by
sha256 after rustfmt) and reuses slice 4's verbatim `RAILS_PALETTE_JSON` plus the
same jar `variants/stonebrick.json`. No id or char was invented.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and six-layer bounds already exist. `lib.rs` lays the split at y=18
(`SPLIT_BASE_Y`) alongside street (90), building (72), line (54) and bend (36),
and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/split-test-red.log`, before the part existed: two
`error[E0425]: cannot find value 'RAILS_3SPLIT_PART_JSON' in this scope` (at the
six-layer shape assertion and at the rail-shape resolver), with rustc's
*similarly named constant `RAILS_BEND_PART_JSON`* hint —
`error: could not compile 'the_lost_cities' (lib test) due to 2 previous errors`,
build-slot exit **101**. The new tests then passed green: **17 passed / 0
failed**, including `split_tests::split_chars_resolve_to_the_jar_rail_shapes`,
which pins the artefact's 1 `n` / 1 `q` / 9 `k` / 2 `m` / 26 `e` / 4 `f` / 0 `r` /
0 `s` counts and asserts none of the first four parts writes either east-facing
shape.

### Both fits lines on the delivered 0.1.5 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 7 — the sixth, eighteen-layer rail descent (0.1.6)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar` (sha
`666cd25d…`, verified before any edit):
`data/lostcities/lostcities/parts/rails_down2.json`, **7,779 B**, sha256
`f2f6ebabe2ae71dc6c094496de0b90ebda97415ecc619b7c7b8c78161e65be89`. It is
`xsize: 16`, `zsize: 16`, `refpalette: "rails"`, **18 slices** (not the six of
the earlier parts), every row 16 chars. Its exact non-space char census is
`y` 504, `~` 420, `j` 21, `i` 15, `f` 12, `g` 6 (978 cells). The palette ids were
checked against the **jar's** `palettes/rails.json`, not the brief: it says
`j` → `minecraft:rail[shape=ascending_east]` and
`i` → `minecraft:powered_rail[powered=true,shape=ascending_east]`, two shapes
none of the first five decoded parts writes. The whole 7,779-byte part is
embedded byte-identically in `runtime::RAILS_DOWN2_PART_JSON` (verified by
sha256 after rustfmt) and reuses slice 4's verbatim `RAILS_PALETTE_JSON` plus
the same jar `variants/stonebrick.json`. No id or char was invented. The
decoder's layer loop is generic (`Part::from_json` checks every slice against
`zsize`/`xsize`), so 18 layers needed no new decoder form, SDK API or manifest
key.

`lib.rs` lays the descent at y=4 (`DOWN2_BASE_Y`), spanning y=4..21 alongside
street (90), building (72), line (54), bend (36) and split (18), and unions its
block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/down2-test-red.log`, before the part existed: two
`error[E0425]: cannot find value 'RAILS_DOWN2_PART_JSON' in this scope` (at the
18-layer shape assertion and at the rail-shape resolver), with rustc's
*similarly named constant `RAILS_BEND_PART_JSON`* hint —
`error: could not compile 'the_lost_cities' (lib test) due to 2 previous errors`,
build-slot exit **101**. The new tests then passed green: **19 passed / 0
failed**, including `down2_tests::down2_chars_resolve_to_the_jar_ascending_rail_shapes`,
which pins the artefact's 21 `j` / 15 `i` / 12 `f` counts and asserts none of
the first five parts writes either ascending_east shape.

### Both fits lines on the delivered 0.1.6 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

### Harness defect fixed (not a port defect)

The first 0.1.6 default e2e leg failed at the **pre-existing** loot assertion
with `Dropped 1 [Diamond Sword]`: 26.3's `loot give` names the dropped item
instead of saying `items` when the random table yields exactly one, while the
regex only matched `Dropped N items`. The regex now accepts both
`Dropped N items` and `Dropped N [Item...]` (still refusing `Dropped 0 items`),
so the assertion remains fail-capable. No package file changed; the leg was
re-run green (4 and 3 items).

## Slice 8 — the seventh, twelve-layer first rail descent (0.1.7)

### The part and both palette sources as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit):

- `data/lostcities/lostcities/parts/rails_down1.json`: **5,211 B**, sha256
  `822a38fa5420ab545f78248a216a937e0f1f8dc78d6a258ffbae45da8340411e`. The
  brief's byte guess was wrong; the artefact is the authority. It is `xsize: 16`,
  `zsize: 16`, `refpalette: "rails"`, **12 slices** (911 non-space cells), every
  row 16 chars. The exact non-space char census is `:` 30, `_` 26, `e` 27, `f` 3,
  `g` 2, `j` 18, `y` 279, `~` 526 — measured from the jar, not from the brief.
  Embedded byte-identically in `runtime::RAILS_DOWN1_PART_JSON` (verified by
  sha256 after rustfmt).
- The part's `refpalette` is `palettes/rails.json`, whose twelve entries are the
  same verbatim set slice 4 already carries in `RAILS_PALETTE_JSON`; `y` is the
  jar's `variant: stonebrick` entry and `g`/`~`/space come from
  `palettes/common.json`. No id or char was invented.
- `:` and `_` are **absent** from `RAILS_PALETTE_JSON`. Both are copied verbatim
  from the jar's `palettes/default.json`: `:` → `minecraft:iron_bars`, `_` →
  `minecraft:smooth_stone_slab[type=bottom]`. They are merged into a new
  `runtime::RAILS_DOWN1_PALETTE_JSON` (the 17 rail entries plus these two, byte
  for byte). No other decoded part writes `iron_bars`: the street/building/rail
  palettes only name it as a `damaged` field, which the decoder does not place.
  That makes it a clean in-game differential.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=100 (`DOWN1_BASE_Y`), spanning y=100..111 above the street (y=90) — the
dimension's min_y=0 leaves no room below the 18-layer descent's y=4..21, so the
sealed band above the street is the only free one. Its block ids are unioned into
the same one-time `block_key` request. The seven parts do not collide: the
highest existing part before this slice was the street at y=90.

### Red verbatim

`evidence/the_lost_cities/down1-test-red.log`, before the part or its palette
existed: three `error[E0425]` — *"cannot find value `RAILS_DOWN1_PART_JSON` in
this scope"* (twice, at the 12-layer shape assertion and at the id resolver) and
*"cannot find value `RAILS_DOWN1_PALETTE_JSON` in this scope"* — each with
rustc's *similarly named constant `RAILS_DOWN2_PART_JSON`* hint —
`error: could not compile 'the_lost_cities' (lib test) due to 3 previous errors`,
build-slot exit **101**. The new tests then passed green: **21 passed / 0
failed**, including `down1_tests::down1_chars_resolve_to_the_jar_iron_bars_and_bottom_slab`,
which pins the artefact's 30 `:` / 26 `_` counts and asserts none of the first six
parts writes an iron bar.

### Both fits lines on the delivered 0.1.7 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **34,134 B**, SHA-256
`9f2c2e28d8eaec9252187bea4c2fed3c079c02f4c1d48718b67597101923ac3f`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` surface exists in
both cached builds; only the clean-room decoder and embedded jar data are ours.

## Slice 9 — the eighth, six-layer second building part (0.1.8)

### The part and both palette sources as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit); the brief's measurements were checked
against the artefact and matched:

- `data/lostcities/lostcities/parts/building1_2.json`: **2,618 B**, sha256
  `b2130f36f887c90c4b1602f04e3d70bcff0835ac5b176b070ca78e94ff264f74`. It is
  `xsize: 16`, `zsize: 16`, no `refpalette`, **6 slices**, 998 non-space cells, every
  row 16 chars. Exact census: `#` 812, `a` 144, `@` 24, `l` 6, `Q` 3, `*` 2, `:` 2,
  `T` 2, `F` 2, `1` 1. The three `Q` cells are at (x,y,z) (10,1,1), (11,1,1),
  (12,1,1) and the two `:` cells at (2,2,10), (3,2,10) — read from the bytes, not
  guessed. Embedded byte-identically in `runtime::BUILDING_1_2_PART_JSON`
  (verified by sha256 after rustfmt).
- `data/lostcities/lostcities/palettes/default.json`: `Q` →
  `minecraft:quartz_block` with `damaged: minecraft:iron_bars`, and `:` →
  `minecraft:iron_bars`. Both entries are copied verbatim from the jar.
- The part's other chars are the standard-style groups `styles/standard.json`
  selects together: `#` (variant stonebrick), `a`/`@` (glass) and `1`/`T`/`F`/
  `l`/`*`/space from `common` — exactly slice 3's
  `runtime::BUILDING_PALETTE_JSON` (`D` and `L` are declared there but unused by
  this part). No block id or char was invented; the merged
  `runtime::BUILDING_1_2_PALETTE_JSON` is those 11 building entries plus the two
  verbatim `default.json` entries (13 total).

`Q`/quartz is placed by no other decoded part: the street, rail and descent
palettes never name quartz, and the first building part has no `Q` char. That
makes it the clean in-game differential.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=116 (`BUILDING12_BASE_Y`), spanning y=116..121 above the first descent
(y=100..111), and unions its block ids into the same one-time `block_key`
request.

### Red verbatim

`evidence/the_lost_cities/building12-test-red.log`, before the part or its
palette existed: three `error[E0425]` — *"cannot find value
`BUILDING_1_2_PART_JSON` in this scope"* (twice, at the six-layer shape assertion
and at the id resolver, each with rustc's *similarly named constant
`BUILDING_PART_JSON`* hint) and *"cannot find value
`BUILDING_1_2_PALETTE_JSON` in this scope"* (with the `BUILDING_PALETTE_JSON`
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 3 previous
errors`, build-slot exit **101**. The new tests then passed green:
**23 passed / 0 failed**, including
`building1_2_tests::building12_chars_resolve_to_the_jar_quartz_block`, which pins
the artefact's 3 `Q` / 2 `:` counts and asserts none of the first seven parts
writes a quartz block.

### Both fits lines on the delivered 0.1.8 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **35,434 B**, SHA-256
`00515ddedd40fcab8c97d68442f7bd12e75a3044946a5bcc5e293747e7ebe877`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` surface exists in
both cached builds; only the clean-room decoder and embedded jar data are ours.
No type or variant named `Block`/`Item` was introduced (the `fits` false-fail
trap), and a local type or variant named `Block`/`Item` would false-fail it.

## Slice 10 — the ninth, six-layer city centre (0.1.9)

### The part and its palette sources as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit); the brief's measurements matched
the artefact:

- `data/lostcities/lostcities/parts/center00_1.json`: **2,618 B**, sha256
  `5ade2e7903e012f38fb9e9559ccda6aa51ef4c9856d2d365b891c118acebdc54`. It is
  `xsize: 16`, `zsize: 16`, no `refpalette`, **6 slices**, 680 non-space cells,
  every row 16 chars. Exact census: `#` 338, `a` 126, `Q` 107, `S` 97, `)` 12 —
  measured from the bytes, not from the brief. The twelve `)` cells are at
  (x,y,z) (13,0,14), (14,0,14), (13,1,9), (14,1,9), (13,2,10), (14,2,10),
  (13,3,11), (14,3,11), (13,4,12), (14,4,12), (13,5,13), (14,5,13). Embedded
  byte-identically in `runtime::CENTER00_1_PART_JSON` (verified by sha256 after
  rustfmt). It is an **escaped** string literal, as in 0.1.8: every brick row
  begins `"#`, which would close a `r#"..."#` raw string immediately.
- `data/lostcities/lostcities/palettes/default.json`: `Q` →
  `minecraft:quartz_block` with `damaged: minecraft:iron_bars`, `S` →
  `minecraft:smooth_stone_slab[type=double]` with the same `damaged` field, and
  the one genuinely new entry `)` →
  `minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]`. All three
  are copied verbatim from the jar.
- The part's other chars are the standard-style groups `styles/standard.json`
  selects together: `#` (variant stonebrick) and `a` (glass) come from the
  carried `runtime::BUILDING_PALETTE_JSON`. The merged
  `runtime::CENTER00_1_PALETTE_JSON` is those 11 building entries plus the 3
  verbatim `default.json` entries (14 total). No block id or char was invented.

Quartz stairs are placed by no other decoded part: the eight earlier parts place
slabs, glass, bookshelves, rails, iron bars and quartz_block, never stairs. That
makes `)` the clean in-game differential. No new decoder form, SDK API or
manifest key: `variant`, `frompalette`, weighted `blocks` and generic
multi-layer bounds already exist. `lib.rs` lays the part at y=128 (`CENTER001_BASE_Y`,
spanning y=128..133 above building1_2 at y=116..121) and unions its block ids
into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/center001-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`CENTER00_1_PART_JSON` in this scope"* (twice, at the six-layer shape assertion
and at the id resolver) and *"cannot find value `CENTER00_1_PALETTE_JSON` in
this scope"* — `error: could not compile 'the_lost_cities' (lib test) due to 3
previous errors`, build-slot exit **101**. The new tests then passed green:
**25 passed / 0 failed** (up from 23), including
`center00_1_tests::center001_chars_resolve_to_the_jar_quartz_stairs`, which pins
the artefact's 12 `)` / 107 `Q` / 97 `S` counts and asserts none of the first
eight parts writes a quartz stair.

### Both fits lines on the delivered 0.1.9 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **37,092 B**, SHA-256
`ebeca9f22eb117d2b512d9bde1df315e6aa5120f96c22a8a8304e56ad57155d7`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` surface exists in
both cached builds; only the clean-room decoder and embedded jar data are ours.
No local type or variant named `Block`/`Item` was introduced (the `fits`
false-fail trap).

## Slice 11 — the tenth, six-layer shopping-open front (0.1.10)

### The part and its palette as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit); the brief's measurements matched
the artefact:

- `data/lostcities/lostcities/parts/shopping_open01_1.json`: **2,697 B**, sha256
  `c16f5ff65b9a32b168b8c5bb5edfbdaa970a994bc1434f4a35679b30b4a4ed5d`. It is
  `xsize: 16`, `zsize: 16`, **6 slices**, 12 non-space cells, every row 16 chars.
  Exact census: `w` 12 only; the twelve `w` cells are at x=1, z=0 or 14, y=0..5 —
  read from the bytes, not guessed. A private `meta` array (`dontconnect: true`)
  is carried byte-identically and ignored by the decoder like any unknown key.
  The whole part is embedded verbatim as `runtime::SHOPPING_OPEN01_1_PART_JSON`
  (verified by sha256 after rustfmt). It is a **raw** string literal: no row
  contains the `"#` sequence that would close `r#"..."#` (unlike 0.1.8/0.1.9).
- `data/lostcities/lostcities/palettes/default.json`: the one genuinely new
  entry `w` → `minecraft:cobblestone_wall`, copied verbatim into
  `runtime::SHOPPING_OPEN01_1_PALETTE_JSON`. Spaces are air and are skipped by
  the decoder; no id or char was invented.

Cobblestone walls are placed by no other decoded part (the nine earlier parts
write slabs, glass, bookshelves, rails, iron bars, quartz_block and
quartz_stairs), so `w` is the clean in-game differential. No new decoder form,
SDK API or manifest key: `variant`, `frompalette`, weighted `blocks` and generic
multi-layer bounds already exist. `lib.rs` lays the part at y=140 (`SHOPPING1_BASE_Y`,
spanning y=140..145 above the city centre at y=128..133) and unions its block id
into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/shopping1-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`SHOPPING_OPEN01_1_PART_JSON` in this scope"* (twice, at the six-layer shape
assertion and at the id resolver) and *"cannot find value
`SHOPPING_OPEN01_1_PALETTE_JSON` in this scope"* — `error: could not compile
'the_lost_cities' (lib test) due to 3 previous errors`, build-slot exit **101**.
The new tests then passed green: **27 passed / 0 failed** (up from 25), including
`shopping_open01_1_tests::shopping1_chars_resolve_to_the_jar_cobblestone_wall`,
which pins the artefact's 12 `w` cells and asserts none of the first nine parts
writes a cobblestone wall.

### Both fits lines on the delivered 0.1.10 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **38,460 B**, SHA-256
`a729fbd163b15a7ef1f87804c67adfb508b46f404f262d21be2f270d87a97e9f`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` surface exists in
both cached builds; only the clean-room decoder and embedded jar data are ours.
No type or variant named `Block`/`Item` was introduced (the `fits` false-fail
trap).

## Slice 12 — the eleventh, seven-layer stone stair (0.1.11)

### The part and its palette as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit); the brief's measurements matched
the artefact exactly:

- `data/lostcities/lostcities/parts/stairsnormal.json`: **1,484 B**, sha256
  `c6d17e44238f625378d2f8e474aba1a1ea48c755200ecd5214b3b75d9bb387bc`. It is
  `xsize: 6`, `zsize: 11`, no `refpalette`, **7 slices** (every slice 11 rows of
  six chars), 138 non-space cells. Exact census: `x` 102, `/` 24, `_` 12 —
  measured from the bytes. The twelve `/` cells are at x=5,y=0,z=6..9;
  x=4,y=1,z=6..9; x=3,y=2,z=6..9; x=2,y=3,z=6..9; x=1,y=4,z=6..9 and
  x=0,y=5,z=6..9. A private `meta` array (`z1`=5, `z2`=10) is carried
  byte-identically and ignored by the decoder like any unknown key. The whole
  part is embedded byte-identically in `runtime::STAIRSNORMAL_PART_JSON`
  (sha verified in the source after rustfmt **and** in the packed archive).
- `data/lostcities/lostcities/palettes/default.json`: three verbatim entries —
  `x` → the jar's `variant: stonebrick` entry (resolved through the same
  `variants/stonebrick.json` as every earlier part), `_` →
  `minecraft:smooth_stone_slab[type=bottom]`, and the one new id `/` →
  `minecraft:stone_stairs[facing=west,half=bottom,shape=straight]`. They are
  copied byte-for-byte into `runtime::STAIRSNORMAL_PALETTE_JSON`. No id or char
  was invented.

Stone stairs are placed by no other decoded part (the ten earlier parts write
slabs, glass, bookshelves, rails, iron bars, quartz_block, quartz_stairs and
cobblestone walls), so `/` is the clean in-game differential. No new decoder
form, SDK API or manifest key: `variant`, `frompalette`, weighted `blocks` and
the generic row/slice bounds already validate a non-16 footprint. `lib.rs`
lays the part at y=152 (`STAIRSNORMAL_BASE_Y`, spanning y=152..158 above the
shopping front at y=140..145) and unions its block ids into the same one-time
`block_key` request.

### Red verbatim

`evidence/the_lost_cities/stairsnormal-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`STAIRSNORMAL_PART_JSON` in this scope"* (twice, at the 7-layer shape assertion
and at the id resolver) and *"cannot find value
`STAIRSNORMAL_PALETTE_JSON` in this scope"* — `error: could not compile
'the_lost_cities' (lib test) due to 3 previous errors`, build-slot exit **101**.
The new tests then passed green: **29 passed / 0 failed** (up from 27),
including `stairsnormal_tests::stairsnormal_chars_resolve_to_the_jar_stone_stairs`,
which pins the artefact's 24 `/` / 12 `_` / 138-cell census and asserts none of
the first ten parts writes a stone stair.

### Both fits lines on the delivered 0.1.11 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 13 — the twelfth, seven-layer large stone stair (0.1.12)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar` (sha
`666cd25d…`, verified before any edit):
`data/lostcities/lostcities/parts/stairsbig.json`, **1,596 B**, sha256
`ae9dc82a2450c587cad447355021b5985549d4d17702de6e38b7b31a2cfe3a2c`. It is
`xsize: 6`, `zsize: 12`, no `refpalette`, **7 slices** (each slice 12 rows of six
chars), 180 non-space cells. Exact census: `x` 132, `/` 36, `_` 12 — measured
from the bytes. A private `meta` array (`z1`=4, `z2`=11) is carried
byte-identically and ignored by the decoder like any unknown key. The whole
part is embedded byte-identically in `runtime::STAIRSBIG_PART_JSON` — verified
by sha256 in the source **after rustfmt** and again **inside the packed
archive**. It is a raw string literal: no row contains the `"#` sequence that
would close `r#"..."#`.

All three chars are already declared verbatim in the carried
`runtime::STAIRSNORMAL_PALETTE_JSON` (`x` = jar stonebrick variant, `_` = bottom
smooth-stone slab, `/` = `minecraft:stone_stairs[facing=west,half=bottom,
shape=straight]`), so **only the part bytes are new**: no new palette entry,
decoder form, SDK API or manifest key. Because the part shares the stone-stairs
id with `stairsnormal`, the in-game differential is a **disjoint height band**:
`lib.rs` lays it at y=164 (`STAIRSBIG_BASE_Y`, spanning y=164..170 above the
earlier stair's y=152..158) and unions its block ids into the same one-time
`block_key` request.

### Red verbatim

`evidence/the_lost_cities/stairsbig-test-red.log`, before the part existed: two
`error[E0425]: cannot find value 'STAIRSBIG_PART_JSON' in this scope` (at the
7-layer shape assertion and at the `/`/stone-stairs id resolver), each with
rustc's *similarly named constant `RAILS_PART_JSON`* hint — `error: could not
compile 'the_lost_cities' (lib test) due to 2 previous errors`, build-slot exit
**101**. The new tests then passed green: **31 passed / 0 failed** (up from 29),
including `stairsbig_tests::stairsbig_chars_resolve_to_the_jar_stone_stairs`,
which pins the artefact's 36 `/` / 12 `_` / 180-cell census, the exact
west-facing stone-stairs properties, and that the earlier stair part writes only
24 stone stairs.

### Both fits lines on the delivered 0.1.12 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 14 — the thirteenth, six-layer third building part (0.1.13)

### The part and its palette as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(sha `666cd25d…`, verified before any edit):

- `data/lostcities/lostcities/parts/building1_3.json`: **2,618 B**, sha256
  `93cd0a5bac82a1e54b838f70a2e5366db4d4e54f33f087271426050f26ef9974` — measured
  from the jar bytes, not from the brief. `xsize: 16`, `zsize: 16`, no
  `refpalette`, **6 slices**, 1,206 non-space cells, every row 16 chars. Exact
  census: `#` 784, `a` 186, `W` 168, `:` 30, `@` 24, `l` 6, `L` 3, `F` 2, `1` 2,
  `T` 1. The 168 `W` cells occupy x=1..14, z=1..4 in slices 1..3 (56 per slice),
  read from the bytes. Embedded byte-identically in
  `runtime::BUILDING_1_3_PART_JSON` — verified by sha256 in the source **after
  rustfmt** and again **inside the packed archive**. It is an **escaped** string
  literal: every brick row begins `"#`, which would close an `r#"..."#` raw
  string immediately.
- The part's `refpalette`-less chars are the standard-style groups that
  `styles/standard.json` selects together. Nine of the ten chars (`#`, `a`,
  `@`, `:`, `l`, `L`, `F`, `1`, `T`) are already carried verbatim in
  `runtime::BUILDING_1_2_PALETTE_JSON` (the building groups plus the two
  `palettes/default.json` entries `Q`/`:`). The one new char is `W`, copied from
  the jar's `palettes/common.json`: `{"char": "W", "block": "minecraft:water"}`
  (field names, order and values verbatim; only insignificant whitespace
  normalised to the compact style of every other carried entry). The merged
  `runtime::BUILDING_1_3_PALETTE_JSON` is those 14 entries. No block id or char
  was invented. Water is placed by no other decoded part, so it is the clean
  in-game differential.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=176 (`BUILDING13_BASE_Y`, spanning y=176..181 above the large stair at
y=164..170) and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/building13-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`BUILDING_1_3_PART_JSON` in this scope"* (twice, at the six-layer shape assertion
and at the id resolver, each with rustc's *similarly named constant
`BUILDING_1_2_PART_JSON`* hint) and *"cannot find value
`BUILDING_1_3_PALETTE_JSON` in this scope"* (with the `BUILDING_1_2_PALETTE_JSON`
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 3 previous
errors`, build-slot exit **101**. The two new tests then passed green:
**33 passed / 0 failed** (up from 31), including
`building1_3_tests::building1_3_chars_resolve_to_the_jar_water_id`, which pins
the artefact's 168 `W` / 30 `:` / 186 `a` counts and the exact `minecraft:water`
id, and asserts none of the first twelve decoded parts writes water.

### Both fits lines on the delivered 0.1.13 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 15 — the fourteenth, six-layer second city centre (0.1.14)

### The part and its palette as read from the cached jar (source first)

Everything below was read from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d…`, verified before any edit):

- `data/lostcities/lostcities/parts/center00_2.json`: **2,618 B**, sha256
  `3fdc948a024ae6100518f23c434137f27462b597a003f00cfd2e47ba9b99349e` — measured
  from the jar bytes, not from the brief. `xsize: 16`, `zsize: 16`, no
  `refpalette`, **6 slices**, 771 non-space cells, every row 16 chars. Exact
  census: `#` 420, `a` 126, `Q` 107, `S` 97, `)` 12, `1` 5, `C` 2, `4` 1,
  `T` 1. The two `C` cells are at (x,y,z) (3,1,11) and (4,1,11), the one `4`
  cell at (7,3,11) — read from the bytes. Embedded byte-identically in
  `runtime::CENTER00_2_PART_JSON` — verified by sha256 in the source **after
  rustfmt** and again **inside the packed archive**. It is an **escaped** string
  literal: every brick row begins `"#`, which would close an `r#"..."#` raw
  string immediately.
- The part's `C` and `4` chars are absent from `CENTER00_1_PALETTE_JSON`; both
  come from the jar's `palettes/common.json`, copied verbatim (field names,
  order and values; only insignificant whitespace normalised to the compact
  style of every other carried entry): `{"char": "C", "block":
  "minecraft:chest[facing=north]", "loot": "chestloot"}` (the `loot` field is
  ignored by the decoder exactly as `mob` is) and `{"char": "4", "block":
  "minecraft:spawner", "mob": "hardmobs"}` (the block id is already placed by
  the carried `1` entry, so `C` is the one genuinely new id). The merged
  `runtime::CENTER00_2_PALETTE_JSON` is the 14 `CENTER00_1_PALETTE_JSON` entries
  plus these two. No block id or char was invented. A chest is placed by no
  other decoded part, so it is the clean in-game differential.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=188 (`CENTER002_BASE_Y`, spanning y=188..193 above building1_3 at y=176..181)
and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/center002-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`CENTER00_2_PART_JSON` in this scope"* (twice, at the six-layer shape assertion
and at the id resolver, each with rustc's *similarly named constant
`CENTER00_1_PART_JSON`* hint) and *"cannot find value
`CENTER00_2_PALETTE_JSON` in this scope"* (with the `CENTER00_1_PALETTE_JSON`
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 3 previous
errors`, build-slot exit **101** (the log shows `forwarding test … to the remote
runner`). The two new tests then passed green: **35 passed / 0 failed** (up from
33), including `center00_2_tests::center002_chars_resolve_to_the_jar_chest_id`,
which pins the artefact's 2 `C` / 6 spawner / 107 `Q` / 97 `S` / 12 `)` counts,
the exact north-facing chest id at (3,1,11)/(4,1,11) and the hardmobs spawner at
(7,3,11), and asserts none of the first thirteen decoded parts writes a chest.

### Both fits lines on the delivered 0.1.14 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 16 — the fifteenth, six-layer library part (0.1.15)

### The part and its palette as read from the cached jar (source first)

Everything below was read from
`ports/_shared/licence-cache/the-lost-cities.jar` (1,414,750 B, sha
`666cd25d…`, verified before any edit); the brief's measurements were checked
against the artefact and matched:

- `data/lostcities/lostcities/parts/library10_2.json`: **2,618 B**, sha256
  `e52c4556d19cf3eb5617161852cba5a0f632f7b5794a6acc3e888976d5fcc30b`. It is
  `xsize: 16`, `zsize: 16`, no `refpalette`, **6 slices**, 680 non-space cells,
  every row 16 chars. Exact census: `#` 361, `Q` 144, `a` 75, `S` 56, `L` 30,
  `-` 6, `.` 6, `T` 2 — measured from the bytes. The six `.` cells are at
  (x,y,z) (5,1,7), (8,1,7), (11,1,7), (5,1,10), (8,1,10), (11,1,10); the six
  `-` cells are the same x/z at y=2. Embedded byte-identically in
  `runtime::LIBRARY_10_2_PART_JSON` — verified by sha256 in the source **after
  rustfmt** and again **inside the packed archive**. It is an **escaped** string
  literal: every brick row begins `"#`, which would close an `r#"..."#` raw
  string immediately.
- The part's other chars are the standard-style groups: `#` (variant
  stonebrick), `a` (glass), `Q`/`S` (the verbatim `palettes/default.json`
  entries), `L`/`T` (`palettes/common.json`). All sixteen of those entries
  are already carried verbatim in `runtime::CENTER00_2_PALETTE_JSON`. The one
  genuinely new pair comes from the jar's `palettes/common.json`, copied
  verbatim (field names, order and values; only insignificant whitespace
  normalised): `{"char": ".", "block": "minecraft:oak_fence"}` and
  `{"char": "-", "block": "minecraft:oak_pressure_plate"}`. The merged
  `runtime::LIBRARY_10_2_PALETTE_JSON` is those 18 entries. Neither id is
  written by any of the fourteen earlier parts, so both are clean in-game
  differentials.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`,
weighted `blocks` and generic multi-layer bounds already exist. `lib.rs` lays
the part at y=200 (`LIBRARY1002_BASE_Y`, spanning y=200..205 above center00_2 at
y=188..193) and unions its block ids into the same one-time `block_key`
request.

### Red verbatim

`evidence/the_lost_cities/library1002-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`LIBRARY_10_2_PART_JSON` in this scope"* (twice, at the six-layer shape
assertion and at the id resolver) and *"cannot find value
`LIBRARY_10_2_PALETTE_JSON` in this scope"* (with rustc's *similarly named
constant `BUILDING_1_2_PALETTE_JSON`* hint) — `error: could not compile
'the_lost_cities' (lib test) due to 3 previous errors`, build-slot exit **101**
(the log shows `forwarding test … to the remote runner`). The two new tests then
passed green: **37 passed / 0 failed** (up from 35), including
`library10_2_tests::library1002_chars_resolve_to_the_jar_fence_and_pressure_plate`,
which pins the artefact's 6 `.` / 6 `-` cells, their exact ids and their
no-properties state, the 680-cell census, and asserts none of the fourteen
earlier parts writes an oak fence or an oak pressure plate.

### Both fits lines on the delivered 0.1.15 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **45,919 B**, SHA-256
`291a9485beb61ac758f60ae83880a2bc94869bce7d2caf5ec3d435601866b49a`, 17
entries. The second green line is honest: the registrar/`ChunkAccess` surface
exists in both cached builds; only the clean-room decoder and embedded jar data
are ours. No type or variant named `Block`/`Item` was introduced (the `fits`
false-fail trap). As in 0.1.14, the releases API answered 404, so both runs
used full 40-hex shas and `HORIZON_SDK_BASE=.sdk-mirror`.

### Harness fact found and fixed (not a port defect)

The first default e2e leg authored 6 oak fences but **0 pressure plates**: each
`-` plate sits directly on a `.` fence, and replacing the supporting fences
with air first made the plates fall away. The fill order in the leg was
swapped (plate fill first, fence fill second) and a second property-exact
read-back at (5,202,7) was added; the re-run reports **6 plates, 6 fences, 0 on
the vanilla-noise control** for both, with `EXIT:0`. Nothing in the package
changed; the leg remains fail-capable (`LIBRARY1002_SELFTEST=1` → `EXIT:1`).

## Slice 17 — the sixteenth, six-layer rail-dungeon part (0.1.16)

### The part and its palette as read from the cached jar (source first)

Everything below was read from
`ports/_shared/licence-cache/the-lost-cities.jar` (1,414,750 B, sha
`666cd25d…`, verified before any edit):

- `data/lostcities/lostcities/parts/rail_dungeon1.json`: **2,643 B**, sha256
  `1216e3346e3be52eb2b5f93b39816e9f0305c45101fb393614f198d95204225c` — measured
  from the jar bytes, not from the brief. `xsize: 16`, `zsize: 16`,
  `refpalette: "rails"`, **6 slices**, 1,536 non-space cells, every row 16 chars.
  Exact census: `y` 1127, `~` 382, `!` 17, `C` 4, `1` 3, `4` 3. The seventeen
  `!` cells occupy x=10..12, y=2..3, z=6..8 except (12,2,7) — read from the
  bytes. **Correction record:** the 0.1.15 `## Next slice` said "no
  `refpalette`"; the artefact declares `"refpalette": "rails"`, so the artefact
  won. Embedded byte-identically in `runtime::RAIL_DUNGEON1_PART_JSON`
  (sha256 verified in the source **after rustfmt** and again **inside the
  packed archive**). It is a **raw** string literal: no row contains the `"#`
  sequence that would close `r#"..."#`.
- `data/lostcities/lostcities/palettes/common.json`: the one genuinely new
  entry `!` → a weighted `blocks` list
  (`diamond_block` 15, `gold_block` 20, `emerald_block` 15, `iron_block` 1000),
  copied verbatim (field names, order and values; only insignificant whitespace
  normalised). The carried decoder's deterministic `pick_weighted` resolves
  **all seventeen** `!` cells to `minecraft:iron_block` (the picks, computed
  from the salt formula at `runtime.rs:403-405`, are 84/594/54/968/428/30/540/
  0/744/204/714/578/38/548/690/150/660 — every one lands in the 1000-weight
  iron bucket). The part's `y`/`~` chars come from its `refpalette: rails`
  entries, which the earlier rail parts carried verbatim from
  `palettes/default.json` and `palettes/common.json`; `C`/`1`/`4` are already in
  the carried centre palette. The merged `runtime::RAIL_DUNGEON1_PALETTE_JSON`
  is those 16 centre entries plus the 2 rail entries and the new `!` entry
  (19 total). No block id or char was invented. Iron blocks are written by no
  other decoded part (iron bars appear only as a `damaged` field, which the
  decoder does not place), so the id is a clean in-game differential.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=212 (`RAILDUNGEON1_BASE_Y`, spanning y=212..217 above library10_2 at
y=200..205) and unions its block ids into the same one-time `block_key`
request.

### Red verbatim

`evidence/the_lost_cities/raildungeon1-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`RAIL_DUNGEON1_PART_JSON` in this scope"* (twice, at the six-layer shape
assertion and at the id resolver, each with rustc's *similarly named constant
`RAILS_DOWN1_PART_JSON`* hint) and *"cannot find value
`RAIL_DUNGEON1_PALETTE_JSON` in this scope"* (with the `RAILS_DOWN1_PALETTE_JSON`
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 3 previous
errors`, build-slot exit **101** (the log shows `forwarding test … to the remote
runner`). The two new tests then passed green: **39 passed / 0 failed** (up from
37), including `rail_dungeon1_tests::rail_dungeon1_bang_resolves_to_the_jar_iron_block`,
which pins the artefact's 17 `!` cells at their exact coordinates, the 1,536-cell
census, the 382 `~` / 4 `C` / 6 spawner counts, and asserts none of the first
fifteen parts writes an iron block.

### Both fits lines on the delivered 0.1.16 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Delivered `the_lost_cities.hmod` **47,904 B**, SHA-256
`9ca15754eef6471e266b8b2267679ac8554e94041fcc923828ea63724522ef4b`, 17 entries.
The second green line is honest: the registrar/`ChunkAccess` surface exists in
both cached builds; only the clean-room decoder and embedded jar data are ours.
No type or variant named `Block`/`Item` was introduced (the `fits` false-fail
trap). As in 0.1.15, the releases API was not used: both runs used
`HORIZON_SDK_BASE=.sdk-mirror` and full 40-hex build shas.

### Harness note

The launcher native build again failed on the far box
(`libxkbcommon-x11.so.0` absent), so **`BUILD_LOCAL=1` was set for that one
launcher step only**; every Rust test/check/clippy/fmt/build step forwarded to
AdLf-PC with no `BUILD_LOCAL`. The installed `native-*` tag
`native-0a875da-97781ab6d70c` was the only one carrying the_lost_cities (at
0.1.16); no stale tag needed moving aside.

### In-game `ctl` transcript — the new leg (0.1.16)

```
ctl command "execute in lostcities:lostcity run execute if block 10 214 6 minecraft:iron_block"
   -> {"chat":["Test passed"],"ok":true}          # rail dungeon's ! char at y=214
ctl command "execute in lostcities:lostcity run fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["Successfully filled 17 block(s)"],"ok":true}   # all seventeen ! cells
ctl command "fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
RAILDUNGEON1_SELFTEST=1 -> FAIL: the part authored 17 iron block(s);
   the inverted assertion expected 0 + EXIT:1
```

All 19 earlier legs were re-run against 0.1.16 and stayed green; the new leg
brings `check-e2e-logs.py the_lost_cities-e2e --strict` to **20/20**.

## Slice 18 — the seventeenth, six-layer second rail dungeon (0.1.17)

### The part and its palette as read from the cached jar (source first)

Everything below was read from
`ports/_shared/licence-cache/the-lost-cities.jar` (1,414,750 B, sha
`666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`, verified
before any edit):

- `data/lostcities/lostcities/parts/rail_dungeon2.json`: **2,643 B**, sha256
  `6b5081f14b4cbf30d5cc771c9bd3d5ed8ae82d8dad8b3bfa4190fb9b218bb2f5` — measured
  from the jar bytes, not from the brief. `xsize: 16`, `zsize: 16`,
  `refpalette: "rails"`, **6 slices**, 1,536 non-space cells, every row 16 chars.
  Exact census: `y` 1148, `~` 380, `1` 3, `!` 3, `F` 2. The three `!` cells are
  at (x,y,z) (9,2,8), (9,2,9), (9,2,10); the two `F` cells at (3,3,6), (3,3,7);
  the three `1` cells at (9,2,7), (12,2,9), (9,2,11) — read from the bytes.
  Embedded byte-identically in `runtime::RAIL_DUNGEON2_PART_JSON` (sha256
  verified in the source after rustfmt and again inside the packed archive). It
  is a **raw** string literal: no row contains the `"#` sequence that would
  close `r#"..."#`.
- All five chars are already declared verbatim in the carried
  `runtime::RAIL_DUNGEON1_PALETTE_JSON`: `y`/`~` from the part's
  `refpalette: rails` entries and `1`/`F`/`!` from `palettes/common.json`. The
  `F` entry is the jar's weighted furniture list
  (`furnace` 25 / `crafting_table` 20 / `brewing_stand` 7 / `anvil` 6 /
  `cauldron` 5 / `enchanting_table` 2 / `cobweb` 1000) and the decoder's
  deterministic `pick_weighted` resolves both `F` cells to
  `minecraft:cobweb` (picks 734/178). The `!` entry is the same weighted
  treasure list (diamond 15 / gold 20 / emerald 15 / iron 1000) whose picks at
  the three cells are 570/404/238, all landing in the iron bucket — exactly the
  values computed before the edit from the jar bytes. So
  `runtime::RAIL_DUNGEON2_PALETTE_JSON` is a documented alias of the first
  dungeon's palette: **no new id or palette entry is introduced**.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=224 (`RAILDUNGEON2_BASE_Y`, spanning y=224..229 above rail_dungeon1 at
y=212..217) and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/raildungeon2-test-red.log`, before the part or its
palette existed: three `error[E0425]: cannot find value` — *"cannot find value
`RAIL_DUNGEON2_PART_JSON` in this scope"* (twice, at the six-layer shape
assertion and at the id resolver, each with rustc's *similarly named constant
`RAIL_DUNGEON1_PART_JSON`* hint) and *"cannot find value
`RAIL_DUNGEON2_PALETTE_JSON` in this scope"* (with the
`RAIL_DUNGEON1_PALETTE_JSON` hint) — `error: could not compile
'the_lost_cities' (lib test) due to 3 previous errors`, build-slot exit **101**
(the log shows `forwarding test … to the remote runner`). The two new tests then
passed green: **41 passed / 0 failed** (up from 39), including
`rail_dungeon2_tests::rail_dungeon2_bang_resolves_to_three_iron_blocks`, which
pins the artefact's 3 `!` cells at their exact coordinates, the two `F` cells
resolving to cobweb, the 1,536-cell census and the differential that the lower
dungeon writes seventeen iron blocks.

### Both fits lines on the delivered 0.1.17 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

## Slice 19 — the eighteenth, six-layer rail end cap (0.1.18)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
verified before any edit):
`data/lostcities/lostcities/parts/rails_horizontal_end.json`, **2,643 B**, sha256
`6e302fa0ba450e26eae406b1f9219817a5e5bd41cd46fbc11e32c5587d3cd529` — measured
from the jar bytes, matching the `## Next slice` measurement. It is `xsize: 16`,
`zsize: 16`, `refpalette: "rails"`, **6 slices**, 942 non-space cells, every row
16 chars. Exact census: `y` 589, `~` 314, `e` 33, `f` 3, `g` 2, `T` 1; the first
`e` cells are at (x,y,z) (0,1,5)..(6,1,5), (8,1,5)..(11,1,5), (15,1,5) and the
same x pattern at z=7 and z=9, with `f` at (7,1,5)/(7,1,7)/(7,1,9), `g` at
(7,1,6)/(7,1,8) and `T` at (8,4,4) — read from the bytes. Embedded byte-identically
in `runtime::RAILS_HORIZONTAL_END_PART_JSON` — verified by sha256 in the source
**after rustfmt** and again **inside the packed archive**. It is a **raw** string
literal: no row contains the `"#` sequence that would close `r#"..."#`.

All six chars are already declared verbatim in the carried
`runtime::RAILS_PALETTE_JSON`: `y` (variant stonebrick), `~` (structure_void),
`e` (`rail[shape=east_west]`), `f` (`powered_rail[powered=true,shape=east_west]`),
`g` (`redstone_torch[lit=true]`) and `T` (`wall_torch[facing=north]`). So the
slice introduces **no new id or palette entry** — `RAILS_HORIZONTAL_END_PALETTE_JSON`
would only be an alias of the rail palette and was not added.

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=236 (`RAILEND_BASE_Y`, spanning y=236..241 above rail_dungeon2's y=224..229)
and unions its block ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/rails-end-test-red.log`, before the part existed: two
`error[E0425]: cannot find value 'RAILS_HORIZONTAL_END_PART_JSON' in this scope`
(at the six-layer shape assertion and at the id resolver) —
`error: could not compile 'the_lost_cities' (lib test) due to 2 previous errors`,
build-slot exit **101** (the log shows `forwarding test … to the remote runner`).
The two new tests then passed green: **43 passed / 0 failed** (up from 41),
including `rails_horizontal_end_tests::rails_horizontal_end_e_resolves_to_thirty_three_east_west_rails`,
which pins the artefact's 33 `e` cells at their exact coordinates, the 942-cell
census, the 3 `f` / 2 `g` / 1 `T` / 314 `~` counts and the differential that the
lower horizontal line writes 45 east-west rails with the same verbatim entry.

### Both fits lines on the delivered 0.1.18 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

As in 0.1.15–0.1.17, the releases API was not used: both runs used full 40-hex
build shas and `HORIZON_SDK_BASE=.sdk-mirror`.

### Correction record: the brief's "33" versus the measured "36"

The `## Next slice` proposal (and the dispatch brief) put the in-game count at
**33** — that is the part's **in-chunk** `e` count, correct for the unit test but
not for the `fill 0 236 0 16 241 16` command it names. That command's inclusive
17×17 window also takes the `e` cell at x=16 from chunk (1,0) for each of the
three rail rows, adding **3** and making the true in-game count **36**. This was
calibrated against three earlier legs with the same 9-chunk forceload and
window: the lower line read 48 (= 45 in-chunk + 3 rim), the bend 10 (= 9 + 1)
and the split 1 (= 1 + 0) — all three match the byte-level simulation exactly.
The e2e therefore asserts **36** and the report states the 33 + 3 breakdown.
This is the same class of correction as the earlier "the artefact wins" records;
no package byte was changed by it.

### Harness note

The forwarded Rust steps (red/green test, clippy, fmt, source check, package
build, package check and both fits) all went to **AdLf-PC** with no
`BUILD_LOCAL=1`. As in 0.1.16/0.1.17, the launcher native build ran with
`BUILD_LOCAL=1` **for that step only**; it printed
`Compiling the_lost_cities (1 of 1)` and produced tag
`native-0a875da-b173507aacf6`, whose `native-mods.json` names **0.1.18**. The
previous 0.1.17 tag `native-0a875da-8e4c8de453c1` also carried the mod after the
build, so it was moved aside to `~/.cache/horizon-e2e/retired-tags/`; exactly one
active `native-*` tag then carried the_lost_cities, so no leg could test a stale
export. No exit 10 from a concurrent native build occurred. Every leg used
`E2E_TMP` from `launcher-game.sh env`
(`/home/adlf/.cache/horizon-e2e/scratch`, never `/tmp`) and blocked in its own
slot until `EXIT:`.

### In-game `ctl` transcript — the new leg (0.1.18)

```
ctl command "execute in lostcities:lostcity run execute if block 0 237 5 minecraft:rail[shape=east_west]"
   -> {"chat":["Test passed"],"ok":true}                   # an e cell at base+1
ctl command "execute in lostcities:lostcity run fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail"
   -> {"chat":["Successfully filled 36 block(s)"],"ok":true}  # 33 in-chunk + 3 x=16 rim
ctl command "fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail"
   -> {"chat":["No blocks were filled"],"ok":true}         # vanilla-noise control = 0
RAILEND_SELFTEST=1 -> FAIL: RAILEND_SELFTEST: the part authored 36 rail(s);
   the inverted assertion expected 0 + EXIT:1
```

All 21 earlier legs were re-run against 0.1.18 and stayed green; the new leg
brings `check-e2e-logs.py the_lost_cities-e2e --strict` to **22/22**.

## Slice 20 — the nineteenth, six-layer vertical rail (0.1.19)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
verified before any edit):
`data/lostcities/lostcities/parts/rails_vertical.json`, **2,643 B**, sha256
`2390fcb999a78b728d23903adc4cc4877e142c31340e5564b8e4fb9f733fc2d6` — matching
the `## Next slice` measurement. It is `xsize: 16`, `zsize: 16`,
`refpalette: "rails"`, **6 slices**, 480 non-space cells, every row 16 chars.
Exact census measured from the bytes: `y` 318, `~` 143, `k` 15, `g` 2, `m` 1,
`T` 1. The fifteen `k` cells are all at (x=8, y=1, z=0..7 and 9..15); the one
`m` cell at (8,1,8), the two `g` cells at (7,1,8)/(9,1,8) and the one `T` cell
at (7,4,7) — read from the bytes, not guessed. Embedded byte-identically in
`runtime::RAILS_VERTICAL_PART_JSON` (sha256 verified in the source after
rustfmt and again **inside the packed archive**). It is a raw string literal:
no row contains the `"#` sequence that would close `r#"..."#`.

All six chars are already declared verbatim in the carried
`runtime::RAILS_PALETTE_JSON`: `y` (variant stonebrick), `~` (structure_void),
`k` (`minecraft:rail[shape=north_south]`), `m` (`minecraft:powered_rail[powered=true,
shape=north_south]`), `g` (`minecraft:redstone_torch[lit=true]`) and `T`
(`minecraft:wall_torch[facing=north]`). So this slice introduces **no new id or
palette entry**, exactly as the end-cap slice did.

**Gate (before coding):** `evidence/the_lost_cities/rails-vertical-gate.log`
records the jar sha/bytes/census, a python extraction of every part char from
the verbatim `RAILS_PALETTE_JSON` literal, the generic multi-layer decoder at
`runtime.rs:337` and `decode_city_with_variants` at `:614`, and the already-used
registrar/`ChunkAccess` path in `lib.rs`. Result: **pass** — no new SDK symbol,
decoder form or manifest key. (The first grep in that log missed the escaped
quotes of the Rust literal; the python extraction immediately below it is the
correct evidence and confirms all six chars.)

No new decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist. `lib.rs` lays the part at
y=248 (`RAILVERT_BASE_Y`, spanning y=248..253 above the end cap's y=236..241 —
the last six-layer band inside the dimension's 256 height) and unions its block
ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/rails-vertical-test-red.log`, before the part existed:
two `error[E0425]: cannot find value 'RAILS_VERTICAL_PART_JSON' in this scope`
(at the six-layer/480-cell shape assertion and at the 15-cell north_south id
resolver), each with rustc's *similarly named constant `RAILS_3SPLIT_PART_JSON`*
hint — `error: could not compile 'the_lost_cities' (lib test) due to 2 previous
errors`, build-slot exit **101** (the log shows `forwarding test … to the remote
runner`). The two new tests then passed green: **45 passed / 0 failed** (up from
43), including `rails_vertical_tests::rails_vertical_k_resolves_to_fifteen_north_south_rails`,
which pins the artefact's 15 `k` cells at their exact coordinates, the 480-cell
census, the 1 `m` / 2 `g` / 1 `T` / 143 `~` counts, and the differential that
the lower rail bend writes only 9 north_south rails with the same verbatim
entry.

### Both fits lines on the delivered 0.1.19 sha

```
The Lost Cities:
0a875da  made for
The Lost Cities:
0b14f8a  fits
```

Both runs used `HORIZON_SDK_BASE=.sdk-mirror` and full 40-hex build shas, and
were repeated on the final package (`sdk-fits-029.log`); no new API item was
needed (132 API items). No local type or variant named `Block`/`Item` was
introduced (the `fits` false-fail trap).

### In-game leg: `blocked(in-game-green: launcher-sdk-assets)`

The Rust/decoder/package gates are green, but the **in-game leg could not run**.
Every launcher build attempt — the forwarded step, three local attempts via
`launcher-game.sh build` (`BUILD_LOCAL=1` for that step only), a retry after
clearing the stale `native/mods.incoming/the_lost_cities` staging dir, a clean
staged-source build via the new `tools/build-game.sh`, and a direct
`native-build --json` diagnostic — ended with the verbatim error:

```
error: The mod tools for the Nov 20 update were refused: missing SDK assets: runtime-x86_64-unknown-linux-gnu.tar.xz
```

The shared offline repair described in `var/autopilot/SDK-OUTAGE.md` was checked:
`native/prebuilt/0a875da91dbb0fdcb7ba8c42c11341aa229af51a-x86_64-unknown-linux-gnu-client/{runtime,api}`
exist with matching stamps (index `a0ec3d4b…`), and all 677 files in each stamp
exist with the recorded sizes; the launcher still refused to use them for this
port. Full attempt record: `evidence/the_lost_cities/rails-vertical-in-game-blocked.log`.
**No green gameplay result is claimed for 0.1.19.** The new e2e leg is present
in `tools/e2e.sh` but has no log; the 22 prior legs remain evidence for 0.1.18
only (`check-e2e-logs.py the_lost_cities-e2e --strict` → `logs=22 ok=22`, all
`EXIT:` lines intact). The calibrated assertion awaiting the SDK is:

```
ctl command "execute in lostcities:lostcity run execute if block 8 249 0 minecraft:rail[shape=north_south]"
   -> {"chat":["Test passed"],"ok":true}
ctl command "execute in lostcities:lostcity run fill 0 248 0 16 253 16 minecraft:air replace minecraft:rail[shape=north_south]"
   -> {"chat":["Successfully filled 16 block(s)"],"ok":true}   # 15 in-chunk + 1 z=16 rim
ctl command "fill 0 248 0 16 253 16 minecraft:air replace minecraft:rail[shape=north_south]"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
RAILVERT_SELFTEST=1 -> inverted count expected 0 + EXIT:1
```

The 16 = 15 + 1 breakdown is byte-derived and differs from the end cap's 33 +
3 rim attribution: every `k` cell is at local x=8, so chunk (1,0)'s local x=0
(world x=16) is air; the extra cell comes from chunk (0,1)'s local z=0 (world
z=16), where the same 16-row rail column repeats. No `-client` rim cell from
x=16 contributes.

## Slice 21 — the twentieth part and the re-cut to pin `11cd443` (0.1.20)

This slice has three parts, in the order the brief fixed: **re-cut** the port to the campaign pin,
**re-verify** the already-authored family set in game on that pin, then **add** one genuine family
(`rails_vertical_water`).

### 1. Re-cut `0a875da` -> `11cd443` (0.1.19 -> 0.1.20)

`ports/tools/repin-port.sh the_lost_cities --bump patch --apply` (gate green first):

```
[native]
 game = "26.3"
-horizon = "0a875da91dbb0fdcb7ba8c42c11341aa229af51a"
+horizon = "11cd4438f756aa5ed1fb90802dfde0cf7a9e38be"
 mixins = "e59da9094f0c2fdda6c627fe9eff22dec6a906f0"
```

`version` moved `0.1.19 -> 0.1.20` in both `horizon-mod.toml` and `Cargo.toml`; the hand-wrapped
`description` is byte-identical (the script's targeted line edit). The move is strictly additive per
`ARCHITECTURE.md` §5, so no code change was needed for the pin itself.

### 2. The 0.1.19 family set re-verified on the new pin

The prerequisite recorded in the previous `## Next slice` (the launcher SDK outage) is **cleared**:
`launcher-game.sh` seeds the launcher's SDK index and a local signed channel, so the build no longer
needs GitHub's 404ing release path. The nineteen-part leg now runs and is green:

```
PASS: the lostcity dimension answered, all nineteen decoded parts authored their own blocks in it ...
EXIT:0
```

and the counterfactual is red as required (`SELFTEST=1` -> `FAIL: SELFTEST: the dimension answered;
the inverted assertion expected no answer` + `EXIT:1`). The `blocked(in-game-green: launcher-sdk-assets)`
state recorded for sections 15–20 is therefore **closed at this pin**; the vertical rail (slice 20) that
was authored but never played is proven in game below, in the new leg's chain.

### 3. The family — `parts/rails_vertical_water.json`

Read verbatim from the cached jar before any edit
(`ports/_shared/licence-cache/the-lost-cities.jar`, 1,414,750 B, sha `666cd25d…`):
**2,643 B**, sha256 `7e2f949d8e27a293b94a36e904d9c713750267900a12888ca68ad617f33bdfc5`, matching the
`## Next slice` measurement. `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, **6 slices**, 480
non-space cells, every row 16 chars. Byte census: `+` 80, `y` 238, `~` 143, `k` 15, `g` 2, `m` 1,
`T` 1. All 80 `+` cells sit at local (x=6, dy=3/4), (x=10, dy=3/4) and (x=8, dy=5), z=0..15 — measured,
not assumed.

Six of the seven chars are already carried verbatim by `RAILS_PALETTE_JSON`. The `+` char is **not** in
it; the jar's `palettes/glass_full.json` declares it verbatim as `{"char": "+", "block":
"minecraft:glass"}`, so `RAILS_VERTICAL_WATER_PALETTE_JSON` carries the seventeen rail entries
byte-identically (same order) **plus** that one entry. The shared rail palette is left untouched, so the
eighteen earlier rail parts cannot change — a unit test pins that (`…_palette_adds_only_the_plus_entry`).
The part is embedded byte-identically in `runtime::RAILS_VERTICAL_WATER_PART_JSON` as a raw literal
(no row contains the `"#` sequence that would close `r#"..."#`). No block id or char was invented.

**Placement:** y=242..247 (`RAILVERTWATER_BASE_Y`). There is no free six-layer band above y=248..253
inside the dimension's 256 height, so this is the only disjoint slot; the three rail bands are pairwise
disjoint — end cap 236..241, **water 242..247**, vertical rail 248..253.

**Red verbatim** (`evidence/the_lost_cities/repin-11cd443/rails-vertical-water-test-red.log`, before the
constants existed): `error[E0425]: cannot find value 'RAILS_VERTICAL_WATER_PART_JSON' in this scope`
(x2), `… 'RAILS_VERTICAL_WATER_PALETTE_JSON' …` (x2) — `error: could not compile 'the_lost_cities'
(lib test) due to 7 previous errors`. The three new tests then passed green: **48 passed / 0 failed**
(up from 45).

### The in-game defect this slice found (a stale binary, not a port defect)

The first default leg after the wiring failed at `execute if block 6 245 0 minecraft:glass` ->
`Test failed`, and a probe found **zero** glass anywhere in y=240..255 while the unit tests were green.
Cause: `launcher-game.sh build` compiled the new package into its own version tree but the **exported
game was still the 12:21 build**, whose source predates the part (`grep -c rail_vertical_water` on the
exported tree = 0). Re-running the build refreshed the export (5 references, 12:44) and the leg passed.
Recorded because it is the campaign's recurring class of trap: a run of the wrong binary reads exactly
like a code failure.

### In-game `ctl` transcript (0.1.20, pin 11cd443, seed 20261105)

```
ctl command "execute in lostcities:lostcity run execute if block 6 245 0 minecraft:glass"
   -> {"chat":["Test passed"],"ok":true}                       # one measured + cell, dy=3 -> y=245
ctl command "execute in lostcities:lostcity run fill 0 242 0 16 247 16 minecraft:air replace minecraft:glass"
   -> {"chat":["Successfully filled 85 block(s)"],"ok":true}    # 80 in-chunk + 5 from the z=16 rim
ctl command "fill 0 242 0 16 247 16 minecraft:air replace minecraft:glass"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
RAILVERTWATER_SELFTEST=1
   -> FAIL: RAILVERTWATER_SELFTEST: the part authored 85 glass block(s); the inverted assertion
      expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty decoded parts authored their own blocks in it (...)
EXIT:0
```

The **85** is byte-derived: 80 in-chunk `+` cells, plus the single z=16 rim of chunk (0,1) picked up by
the inclusive 17×17 window for every `+` column that repeats there. No x=16 rim contributes, because no
`+` sits at local x=16 (measured: the cell columns are x=6/8/10 only).

### Gate lines on the delivered 0.1.20 sha

```
$ cargo-horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.20 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  54538 bytes, SHA-256 5148ab683bc484b2f90dd7b5fac628f3c4112f6e21c35abb5f0080bf062893ea, unsigned

$ cargo-horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

`cargo test --offline` -> **48 passed / 0 failed**; `clippy --all-targets -- -D warnings` clean;
`fmt --check` clean. `check-e2e-logs.py the_lost_cities-e2e --strict` -> `logs=28 ok=28 missing-exit=0
bad-exit=0` (the 0.1.20 default + selftest legs are the two new logs in
`evidence/the_lost_cities/repin-11cd443/`).

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 22 — PR #1861 Rule 4 omission, Rule 3 notice, Rule 7 proof (0.1.21)

Reviewer items on #1861 (review 6040157988): (4) the generated Minecraft block
table at `data/lostcities/tags/block/easybreakable.json:4`, (3) the original MIT
copyright line at `LICENSE:3`, (7) launcher build evidence bound to the staged
digest. Pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3.

### The defect, named (file:lines)

`easybreakable.json` (13,695 B, 420 entries) was carried verbatim by
`tools/carry.py` (`TAGS`, formerly line 40) and packed in every archive
0.1.0–0.1.20. It is generated upstream: `LCBlockTags.java` (branch `1.21_neo`,
fetched 2026-12-10) streams `BuiltInRegistries.BLOCK` keeping
`defaultBlockState().getDestroySpeed(null, null) < 0.6f`, plus `#c:glass_blocks`
— which is why bedrock (-1) is a member and gravel (exactly 0.6) is not. No
code in `src/` consumed the tag (0 hits); the generator writes fixed parts and
never runs upstream's terrain-clearing pass.

### Derivation attempted, measured impossible, then omitted

The pin nominally supports runtime derivation at data load
(`KeysHost::block_keys` `host/keys.rs:55`; `block_state_default`
`host/block_states.rs:39`; `BlockStates::destroy_speed`
`block/block_states.rs:125`; `Hooks::data_pack_files`
`hooks/data_pack_files.rs:13`). A red-first derivation (pure
`is_easybreakable`/`easybreakable_tag_json` + the hook) plus three in-game
probes (`evidence/the_lost_cities/easybreakable-probe{,2,3}.log`) measured:

- the hook fires and the overlay path `tags/lostcities:block/...` merges
  (probe tag resolved);
- `block_keys()` + `name()` answer during `data_pack_files` (Reloading):
  probe3 encoded `rows > 100` and the dirt probe matched;
- every `block_state_default`/`destroy_speed` read answers `None` there
  (probe2 encoded the no-speeds branch; the pushed document matched nothing).
  Engine side needs `pack.assets.registry.state(state)` + generation facts
  (`native_block_states.rs:229-232`), unpublished during reload preparation.

So the set cannot be derived at the only phase files can be contributed:
`blocked(no-block-metadata-at-data-load)`, and the feature is **omitted** per
the reviewer's "or omit the affected behavior". The hook and helpers were
removed again; `tools/carry.py` now bans the path (red first:
`easybreakable-carry-red.log` exit 1 while carried; green: 8 carried files,
5 verbatim tags). The archive holds 16 entries — no generated table.

### Rule 3 and Rule 7

- `LICENSE:3` now restores upstream's line verbatim, `Copyright (c) 2017`
  (upstream names no holder; same branch's `LICENSE`), with the port's notice
  alongside at line 4. `LICENSE-NOTICE.md` records the verbatim line and its
  source and covers the upstream parts/palettes/variants embedded in
  `src/runtime.rs`.
- Rule 7 (same run): launcher log `native-11cd443-3ba97287672c built and
  selected for its instance` + `native build nightly-2026-12-06-11cd443 on
  11cd443: the_lost_cities 0.1.21`
  (`evidence/the_lost_cities/repin-11cd443/launcher-build-031.log`), and its
  same-run `native-mods-031.json`: horizon `11cd4438…`, mixins `e59da909…`,
  rust `1.99.1`, profile `optimized`, target `client`, mod `the_lost_cities`
  `0.1.21` (launcher source sha256 `86adc2a9…`; the staged archive digest is
  `bea49ee0…` below and in the tag's `RECEIPT.md`).

### Evidence (0.1.21, pin 11cd443)

Delivered `the_lost_cities.hmod` **52,859 B**, SHA-256
`bea49ee03f338e4684710cd1e65fcf5432d7fae58af390ecbd0858b9a61c4bd4`, 16 entries
(5 tags + 2 loot + lang + manifest/Cargo/LICENSE×2/README/src×2/uses.json; no
`easybreakable.json`). `cargo test --offline` → **48 passed / 0 failed**;
clippy `-D warnings` clean; rustfmt clean; `cargo horizon-mod check` →
*156 API items, Made for 11cd443*; `fits --build 11cd443…` → **`made for`**;
`verify-sdk-package.py the_lost_cities` → **1/1**. Derivation-attempt logs
(`sdk-*-030.log`, launcher tag `native-11cd443-b11c159c1aea`) are retained as
the attempt record; the final logs are the `-031` set. One exit-10 launcher
collision (another port's native build) was retried green.

```
ctl command "execute if block 50 80 50 #lostcities:easybreakable"
   -> {"chat":["Unknown block tag 'lostcities:easybreakable'",…]}   # bedrock, formerly a member
ctl command "execute if block 51 80 50 #lostcities:easybreakable"
   -> {"chat":["Unknown block tag 'lostcities:easybreakable'",…]}   # dirt (0.5), formerly a member
ctl command "execute if block 50 80 50 #lostcities:notbreakable"
   -> {"chat":["Test passed"]}                                       # same game, carried tag resolves
EASYBREAKABLE_SELFTEST=1 -> FAIL: EASYBREAKABLE_SELFTEST: #lostcities:easybreakable is absent …
   the inverted assertion expected the tag to match + EXIT:1
PASS: … #lostcities:notbreakable matched bedrock, #lostcities:easybreakable is absent
(the generated table is omitted), and both carried loot tables yielded items
EXIT:0
```

Logs: `evidence/the_lost_cities/repin-11cd443/e2e-0.1.21-{default,easybreakable-selftest}.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 23 — the twenty-first part, water-filled horizontal rail (0.1.22)

### The part as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
verified before any edit — `evidence/the_lost_cities/rails-horizontal-water-gate.log`):
`data/lostcities/lostcities/parts/rails_horizontal_water.json`, **2,643 B**, sha256
`f7f9d9c23a4384f26905a6b1c14ff7c8a2051ef0fd99f041059c3564f4c17278`. It is `xsize: 16`,
`zsize: 16`, `refpalette: "rails"`, **6 slices**, every row 16 chars.

**Correction record (the artefact wins):** the dispatch brief said 480 cells and
the previous `## Next slice` said 998 non-space cells; both are wrong. The measured
non-space census is **864** = `+` 144 + `y` 334 + `~` 336 + `e` 45 + `f` 3 + `g` 2
(the 480 is the vertical-water part's count, carried into the brief by mistake).
All 144 `+` cells sit at (dy=3, dz=3/11), (dy=4, dz=3/11) and (dy=5, dz=5..9),
x=0..15 — 16 per (dy,dz) group; the first is at (0,3,3), nine sit at local x=0 and
none at local z=0 (byte-derived, and pinned by the new unit tests). Embedded
byte-identically in `runtime::RAILS_HORIZONTAL_WATER_PART_JSON` — verified by sha256
in the source after the fmt fixes and again **inside the packed archive**. It is a
raw string literal: no row contains the `"#` sequence that would close `r#"..."#`.

Five of the six chars (`y`/`~`/`e`/`f`/`g`) are already declared verbatim in the
carried `runtime::RAILS_PALETTE_JSON`; the `+` char is absent from it and is the
jar's `palettes/glass_full.json` entry `{"char": "+", "block": "minecraft:glass"}`
that slice 21 merged onto the rail palette. This slice reuses that merged palette
verbatim as `runtime::RAILS_HORIZONTAL_WATER_PALETTE_JSON` (an alias of
`RAILS_VERTICAL_WATER_PALETTE_JSON`, the slice-17 precedent), so **no new id or
palette entry is introduced and the shared rail palette is untouched** — a unit
test pins the alias equality, the shared palette's lack of `+`, and that the part
refuses to decode against the shared palette.

**Band gate (before coding, in the gate log above):** y=24..29 is free — above the
three-way split's y=18..23 (and the descent's y=4..21) and below the rail bend's
y=36..41; no other decoded part's span covers it. `lib.rs` lays the part at
y=24 (`RAILHORZWATER_BASE_Y`) and unions its block ids into the same one-time
`block_key` request. No new decoder form, SDK API or manifest key: `variant`,
`frompalette`, weighted `blocks` and generic multi-layer bounds already exist.

### Red verbatim

`evidence/the_lost_cities/rails-horizontal-water-test-red.log`, before the part
existed: six `error[E0425]: cannot find value` —
`RAILS_HORIZONTAL_WATER_PART_JSON` (x3, with the *similarly named constant
`RAILS_HORIZONTAL_END_PART_JSON`* hint) and `RAILS_HORIZONTAL_WATER_PALETTE_JSON`
(x3, with the `RAILS_VERTICAL_WATER_PALETTE_JSON` hint) —
`error: could not compile 'the_lost_cities' (lib test) due to 6 previous errors`,
build-slot exit **101**. The three new tests then passed green: **51 passed /
0 failed** (up from 48), including
`rails_horizontal_water_tests::rails_horizontal_water_plus_resolves_to_144_glass_blocks`,
which pins the artefact's 144 glass cells at their exact (dy,dz) groups, the
864-cell census, the 45 `e` / 3 `f` / 2 `g` / 336 `~` counts, and the differential
that the vertical-water part writes 80 glass cells with the same merged entry.

### Both gate lines on the delivered 0.1.22 sha

```
$ cargo horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.22 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  55188 bytes, SHA-256 5b69ef27b5b52679864a858e3d8e56575023f3008d57b5d1c734e63028e55e6d, unsigned

$ cargo horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

Delivered `the_lost_cities.hmod` **55,188 B**, SHA-256
`5b69ef27b5b52679864a858e3d8e56575023f3008d57b5d1c734e63028e55e6d`, 16 entries.
`cargo test --offline` → **51 passed / 0 failed**; clippy `-D warnings` clean;
rustfmt clean; `tools/carry.py --check` OK (8 carried files);
`verify-sdk-package.py the_lost_cities` → **1/1**. Both runs used
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`. No local type or variant
named `Block`/`Item` was introduced (the `fits` false-fail trap).

### Harness note

`BUILD_LOCAL=1` was set for the package build, the check/fits step and the
launcher build only (the remote runner has no signed SDK for those steps, as in
slice 22); the test/clippy/fmt steps forwarded to the remote runner with no
`BUILD_LOCAL`. The launcher build (`launcher-build-032.log`) printed
`native-11cd443-ead16fe24048 built and selected for its instance` and
`native build nightly-2026-12-06-11cd443 on 11cd443: the_lost_cities 0.1.22`;
its same-run `native-mods-032.json` names horizon `11cd4438…`, mixins
`e59da909…`, rust `1.99.1`, profile `optimized`, target `client`, mod
`the_lost_cities` `0.1.22` (launcher source sha256 `fda2dee2…`). The exported
tree was checked fresh before the leg (`RAILHORZWATER` present in its
`src/lib.rs` — the slice-21 stale-export trap does not recur).

### In-game `ctl` transcript — the new leg (0.1.22)

```
ctl command "execute in lostcities:lostcity run execute if block 0 27 3 minecraft:glass"
   -> {"chat":["Test passed"],"ok":true}                       # first + cell, dy=3 -> y=27
ctl command "execute in lostcities:lostcity run fill 0 24 0 16 29 16 minecraft:air replace minecraft:glass"
   -> {"chat":["Successfully filled 153 block(s)"],"ok":true}   # 144 in-chunk + 9 x=16 rim
ctl command "fill 0 24 0 16 29 16 minecraft:air replace minecraft:glass"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
RAILHORZWATER_SELFTEST=1
   -> FAIL: RAILHORZWATER_SELFTEST: the part authored 153 glass block(s); the inverted
      assertion expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty-one decoded parts authored their own
      blocks in it (...) EXIT:0
```

The **153** is byte-derived and was verified by simulating the inclusive 17x17
window over the part bytes before coding (gate log): 144 in-chunk `+` cells plus
the nine local-x=0 cells picked up at world x=16 from chunk (1,0); no `+` sits at
local z=0, so there is no z=16 rim. All twenty earlier legs were re-run against
0.1.22 in the same default leg and stayed green;
`check-e2e-logs.py the_lost_cities --strict` → `logs=8 ok=8` (the 0.1.22 default
and inverted legs are the two new logs in `evidence/the_lost_cities/repin-11cd443/`),
and `the_lost_cities-e2e --strict` → `logs=28 ok=28`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 24 — the twenty-second, two-layer station part (0.1.23)

### The part and its palette as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
verified before any edit — `evidence/the_lost_cities/station-open-gate.log`):
`data/lostcities/lostcities/parts/station_open.json`, **931 B**, sha256
`43a165596ee109a9df267ecd177d068cfd1b774ba70e12d8c1d0a82be75cfc45` — re-derived
from the jar bytes myself; it matches the previous `## Next slice` measurement
exactly (the slice-23 brief census had been wrong twice, so nothing was
trusted). It is `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, **2 slices**,
every row 16 chars, 512 non-space cells. Exact census: `y` 350, `Q` 112,
`e` 45, `f` 3, `g` 2. All 112 `Q` cells sit in slice 1 at dz=1..3 and 11..14,
x=0..15; seven sit at local x=0 and none at local z=0 — read from the bytes,
and pinned by the new unit tests. Embedded byte-identically in
`runtime::STATION_OPEN_PART_JSON` — verified by sha256 in the source after
rustfmt and again **inside the packed archive**. It is a raw string literal:
no row contains the `"#` sequence that would close `r#"..."#`.

Four of the five chars (`y`/`e`/`f`/`g`) are already declared verbatim in the
carried `runtime::RAILS_PALETTE_JSON`; `Q` is absent from it and is the jar's
`palettes/default.json` entry `{"char": "Q", "block": "minecraft:quartz_block",
"damaged": "minecraft:iron_bars"}` (2,516 B, sha `5223e560…`, read in the gate
log). This slice adds that one verbatim entry on a merged station palette
(`runtime::STATION_OPEN_PALETTE_JSON` = the seventeen rail entries
byte-identically plus `Q`): **the shared rail palette is untouched**, pinned
by a unit test asserting the shared palette has no `Q` entry, the merged one
is exactly base+1, the `Q` entry's block/damaged fields verbatim, and that
the part refuses to decode against the shared palette. No block id or char
was invented.

**Band gate (in the gate log above):** y=30..31 is free — above the
water-filled horizontal rail's y=24..29 and below the rail bend's y=36..41;
no other decoded part's span covers it. `lib.rs` lays the part at y=30
(`STATIONOPEN_BASE_Y`) and unions its block ids into the same one-time
`block_key` request. No new decoder form, SDK API or manifest key:
`variant`, `frompalette`, weighted `blocks` and generic multi-layer bounds
already exist.

### Red verbatim

`evidence/the_lost_cities/station-open-test-red.log`, before the part or its
palette existed: five `error[E0425]: cannot find value` —
`STATION_OPEN_PART_JSON` (x3, with rustc's similarly-named-constant hints) and
`STATION_OPEN_PALETTE_JSON` (x2) —
`error: could not compile 'the_lost_cities' (lib test) due to 5 previous errors`,
build-slot exit **101**. The three new tests then passed green: **54 passed /
0 failed** (up from 51), including
`station_open_tests::station_open_q_resolves_to_112_quartz_blocks`, which pins
the artefact's 112 `Q` cells at their exact (dy=1, dz) groups, the 512-cell
census, the 45 `e` / 3 `f` / 2 `g` counts, and the differential that the
second building writes only 3 quartz blocks with the same verbatim entry.

### Both gate lines on the delivered 0.1.23 sha

```
$ cargo horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.23 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  56752 bytes, SHA-256 2964c61215fa299b9713f59ff52d1b7e3744c69aefec88457932558e863f7ed2, unsigned

$ cargo horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

Delivered `the_lost_cities.hmod` **56,752 B**, SHA-256
`2964c61215fa299b9713f59ff52d1b7e3744c69aefec88457932558e863f7ed2`, 16 entries.
`cargo test --offline` → **54 passed / 0 failed**; clippy `-D warnings` clean;
rustfmt clean; `tools/carry.py --check` OK (8 carried files);
`verify-sdk-package.py the_lost_cities` → **1/1**. Both runs used
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`. No local type or variant
named `Block`/`Item` was introduced (the `fits` false-fail trap).

### Harness note

`BUILD_LOCAL=1` was set for the package build, the check/fits step and the
launcher build only (the remote runner has no signed SDK for those steps, as
in slices 22–23); the test/clippy/fmt steps forwarded to the remote runner
with no `BUILD_LOCAL`. The README was updated to 0.1.23 **before** the final
package build (the archive carries it, so `verify-sdk-package.py`'s
"package matches the tree" check stays honest), the launcher was rebuilt on
those final bytes (`launcher-build-033.log`: `native-11cd443-0710304fe91d built
and selected`, `the_lost_cities 0.1.23`; same-run `native-mods-033.json`), the
exported tree was checked fresh (`STATIONOPEN` present in its `src/lib.rs`),
and both e2e legs below ran on that build. (An earlier 0.1.23 build,
56,548 B `3747a8e2…`, was superseded by the README-inclusive rebuild before
any e2e leg was recorded against the final bytes; both legs were re-run.)

### In-game `ctl` transcript — the new leg (0.1.23)

```
ctl command "execute in lostcities:lostcity run execute if block 0 31 1 minecraft:quartz_block"
   -> {"chat":["Test passed"],"ok":true}                       # first Q cell, dy=1 -> y=31
ctl command "execute in lostcities:lostcity run fill 0 30 0 16 31 16 minecraft:air replace minecraft:quartz_block"
   -> {"chat":["Successfully filled 119 block(s)"],"ok":true}   # 112 in-chunk + 7 x=16 rim
ctl command "fill 0 30 0 16 31 16 minecraft:air replace minecraft:quartz_block"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
STATIONOPEN_SELFTEST=1
   -> FAIL: STATIONOPEN_SELFTEST: the part authored 119 quartz block(s); the inverted
      assertion expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty-two decoded parts authored their own
      blocks in it (...) EXIT:0
```

The **119** is byte-derived and was verified by simulating the inclusive
17x17 window over the part bytes before coding (gate log): 112 in-chunk `Q`
cells plus the seven local-x=0 cells picked up at world x=16 from chunk (1,0);
no `Q` sits at local z=0, so there is no z=16 rim. All twenty-one earlier
legs were re-run against 0.1.23 in the same default leg and stayed green;
the two new logs are `evidence/the_lost_cities/repin-11cd443/
e2e-0.1.23-{default,stationopen-selftest}.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 25 — the twenty-third, one-layer street bend (0.1.24)

### The part and its palette as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
verified before any edit — `evidence/the_lost_cities/street-bend-gate.log`):
`data/lostcities/lostcities/parts/street_bend.json`, **478 B**, sha256
`a0dd1fb25b7156b4f7d927a3dd05ac8c1e599cca90389da83d9db4b996d3e770` — re-derived
from the jar bytes myself; it matches the previous `## Next slice` measurement
exactly (the slice-23 brief census had been wrong twice, so nothing was
trusted). It is `xsize: 16`, `zsize: 16`, no `refpalette`, **1 slice**,
every row 16 chars, 256 non-space cells. Exact census: `S` 128, `b` 128.
Eight `S` cells sit at local x=0 and eight at local z=0; the (0,0) corner
is `b`; the first `S` cell is at (4,0,0) — read from the bytes, and pinned
by the new unit tests. Embedded byte-identically in
`runtime::STREET_BEND_PART_JSON` — verified by sha256 in the source after
rustfmt and again **inside the packed archive**. It is a raw string literal:
no row contains the `"#` sequence that would close `r#"..."#`.

Both chars are already declared verbatim in the carried
`runtime::STREET_PALETTE_JSON`: `S` →
`minecraft:smooth_stone_slab[type=double]` with `damaged:
minecraft:iron_bars`, and `b` → `minecraft:structure_void` (both from the
jar's `palettes/default.json`, 2,516 B, sha `5223e560…`, read in the gate
log). So this slice adds **only the part bytes**: no new id, palette entry,
decoder form, SDK API or manifest key, and the shared street palette is
untouched. No block id or char was invented.

**Band gate (in the gate log above):** y=32 is free — above the station
part's y=30..31 and below the rail bend's y=36..41; no other decoded part's
span covers it. `lib.rs` lays the part at y=32 (`STREETBEND_BASE_Y`) and
unions its block ids into the same one-time `block_key` request. No new
decoder form, SDK API or manifest key: `variant`, `frompalette`, weighted
`blocks` and generic multi-layer bounds already exist.

### Red verbatim

`evidence/the_lost_cities/street-bend-test-red.log`, before the part
existed: two `error[E0425]: cannot find value 'STREET_BEND_PART_JSON' in
this scope` (at the one-layer shape assertion and at the double-slab
resolver, each with rustc's *similarly named constant `STREET_PART_JSON`*
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 2
previous errors`, build-slot exit **101**. The two new tests then passed
green: **56 passed / 0 failed** (up from 54), including
`street_bend_tests::street_bend_s_resolves_to_128_double_slabs`, which pins
the artefact's 128 `S` / 128 `b` counts, the `type=double` property on
every slab, and the differential that the straight street writes the same
128 double slabs at its own band.

### Both gate lines on the delivered 0.1.24 sha

```
$ cargo horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.24 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  57997 bytes, SHA-256 a1f1b835be0d6e0afc305169d82c65bee88c9e3376eea2cc5f2714a4d1cdb4e3, unsigned

$ cargo horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

Delivered `the_lost_cities.hmod` **57,997 B**, SHA-256
`a1f1b835be0d6e0afc305169d82c65bee88c9e3376eea2cc5f2714a4d1cdb4e3`, 16 entries.
`cargo test --offline` → **56 passed / 0 failed**; clippy `-D warnings` clean;
rustfmt clean; `tools/carry.py --check` OK (8 carried files);
`verify-sdk-package.py the_lost_cities` → **1/1**. Both runs used
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`. No local type or variant
named `Block`/`Item` was introduced (the `fits` false-fail trap).

### Harness note

`BUILD_LOCAL=1` was set for the package build, the check/fits step and the
launcher build only (the remote runner has no signed SDK for those steps, as
in slices 22–24); the test/clippy/fmt steps forwarded to the remote runner
with no `BUILD_LOCAL`. The README was updated to 0.1.24 **before** the final
package build (the archive carries it, so `verify-sdk-package.py`'s
"package matches the tree" check stays honest), the launcher was rebuilt on
those final bytes (`launcher-build-034.log`: `native-11cd443-13c34814055e built
and selected`, `the_lost_cities 0.1.24`; same-run `native-mods-034.json`), the
exported tree was checked fresh (`STREETBEND` present in its `src/lib.rs`),
and both e2e legs below ran on that build. The forwarded `cargo fmt` again
did not pull results back (slice 24's fact): its one-line diff was applied
locally and the re-check is clean.

### In-game `ctl` transcript — the new leg (0.1.24)

```
ctl command "execute in lostcities:lostcity run execute if block 4 32 0 minecraft:smooth_stone_slab[type=double]"
   -> {"chat":["Test passed"],"ok":true}                       # first S cell, dy=0 -> y=32
ctl command "execute in lostcities:lostcity run fill 0 32 0 16 32 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["Successfully filled 144 block(s)"],"ok":true}   # 128 in-chunk + 8 x=16 rim + 8 z=16 rim
ctl command "fill 0 32 0 16 32 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
STREETBEND_SELFTEST=1
   -> FAIL: STREETBEND_SELFTEST: the part authored 144 smooth stone slab(s); the inverted
      assertion expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty-three decoded parts authored their own
      blocks in it (...) EXIT:0
```

The **144** is byte-derived and was verified by simulating the inclusive
17x17 window over the part bytes before coding (gate log): 128 in-chunk `S`
cells plus the eight local-x=0 cells picked up at world x=16 from chunk
(1,0) and the eight local-z=0 cells at world z=16 from chunk (0,1); the
(16,16) corner is chunk (1,1)'s local (0,0), which is `b`, so the corner
adds nothing. All twenty-two earlier legs were re-run against 0.1.24 in the
same default leg and stayed green; the two new logs are
`evidence/the_lost_cities/repin-11cd443/
e2e-0.1.24-{default,streetbend-selftest}.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 26 — the twenty-fourth, one-layer street end (0.1.25)

### The part and its palette as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
re-derived before any edit in this session —
`evidence/the_lost_cities/street-end-gate.log`):
`data/lostcities/lostcities/parts/street_end.json`, **478 B**, sha256
`9c4941698e275e8445aede1a628b216c23affe66dbff33aca9225568f3a31bfa`.
It is `xsize: 16`, `zsize: 16`, no `refpalette`, **1 slice**, every row
16 chars, 256 non-space cells. Exact census: `S` 96, `b` 160. Eight `S`
cells sit at local x=0 and none at local z=0; the (0,0) corner is `b`;
the first `S` cell is at (0,0,4) — byte-derived, and pinned by the new
unit tests. Embedded byte-identically (verified by sha256 in this
session) in `runtime::STREET_END_PART_JSON` as a raw string literal.

Both chars are already declared verbatim in the carried
`runtime::STREET_PALETTE_JSON`: `S` →
`minecraft:smooth_stone_slab[type=double]` with `damaged:
minecraft:iron_bars`, and `b` → `minecraft:structure_void` (both from the
jar's `palettes/default.json`, 2,516 B, sha `5223e560…`). So this slice
adds **only the part bytes**: no new id, palette entry, decoder form,
SDK API or manifest key, and the shared street palette is untouched.

**Band gate:** y=33 is free — above the street bend (y=32..32) and below
the rail bend (y=36..41); no other decoded part's span covers it.
`lib.rs` lays the part at y=33 (`STREETEND_BASE_Y`) and unions its block
ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/street-end-test-red.log`, before the part
existed: two `error[E0425]: cannot find value 'STREET_END_PART_JSON' in
this scope` (at the one-layer shape assertion and at the double-slab
resolver, each with rustc's *similarly named constant
`STREET_BEND_PART_JSON`* hint) — `error: could not compile
'the_lost_cities' (lib test) due to 2 previous errors`, build-slot exit
**101**. The partial work was left by a prior agent that died on region
errors; its gate/red/test/clippy/fmt/package logs (035 set) were kept
and re-verified this session, not redone. The two new tests then passed
green: **58 passed / 0 failed** (up from 56), including
`street_end_tests::street_end_s_resolves_to_96_double_slabs`, which pins
the artefact's 96 `S` / 160 `b` counts, the `type=double` property on
every slab, and the differential that the straight street writes 128
double slabs at its own band.

### Both gate lines on the delivered 0.1.25 sha

```
$ cargo horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.25 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  58525 bytes, SHA-256 e6d5df68c3d364bf263cca7c9640d907117ad9310eca8970093e4465911b9218, unsigned

$ cargo horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

Delivered `the_lost_cities.hmod` **58,525 B**, SHA-256
`e6d5df68c3d364bf263cca7c9640d907117ad9310eca8970093e4465911b9218`, 16
entries. `cargo test --offline` → **58 passed / 0 failed** (035 log);
clippy `-D warnings` clean; rustfmt clean; `tools/carry.py --check` OK
(8 carried files); `verify-sdk-package.py the_lost_cities` → **1/1**
(`sdk-verify-035.log`). Both check/fits runs used
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`. No local type or
variant named `Block`/`Item` was introduced (the `fits` false-fail trap).

### Harness note

`BUILD_LOCAL=1` was set for the check/fits step and the launcher build
only (the remote runner has no signed SDK for those steps, as in slices
22–25); the forwarded test/clippy/fmt/package steps (035 logs) ran with
no `BUILD_LOCAL`. The README was updated to 0.1.25 **before** the final
package build, so the archive carries it and `verify-sdk-package.py`'s
"package matches the tree" check stays honest. The launcher was rebuilt
on those final bytes (`launcher-build-035.log`:
`native-11cd443-5d8a003fe623 built and selected`, `the_lost_cities
0.1.25`; same-run `native-mods-035.json`), the exported tree was checked
fresh (`STREETEND` present), and both e2e legs below ran on that build
through `build-slot.sh e2e` (kept local for `--offscreen`).

### In-game `ctl` transcript — the new leg (0.1.25)

```
ctl command "execute in lostcities:lostcity run execute if block 0 33 4 minecraft:smooth_stone_slab[type=double]"
   -> {"chat":["Test passed"],"ok":true}                       # first S cell, dy=0 -> y=33
ctl command "execute in lostcities:lostcity run fill 0 33 0 16 33 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["Successfully filled 104 block(s)"],"ok":true}   # 96 in-chunk + 8 x=16 rim + 0 z=16 rim
ctl command "fill 0 33 0 16 33 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
STREETEND_SELFTEST=1
   -> FAIL: STREETEND_SELFTEST: the part authored 104 smooth stone slab(s); the inverted
      assertion expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty-four decoded parts authored their own
      blocks in it (...) EXIT:0
```

The **104** is byte-derived and was re-simulated this session over the
jar bytes before the leg (see the gate derivation): 96 in-chunk `S`
cells plus the eight local-x=0 cells picked up at world x=16 from chunk
(1,0); no `S` sits at local z=0 and the (0,0) corner is `b`, so there is
no z=16 rim and no corner contribution. All twenty-three earlier legs
were re-run against 0.1.25 in the same default leg and stayed green;
the two new logs are
`evidence/the_lost_cities/repin-11cd443/
e2e-0.1.25-{default,streetend-selftest}.log`. Changelog 0.1.25: adds the
twenty-fourth decoded part (`street_end`); no palette, decoder, API or
manifest change.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 27 — the twenty-fifth, one-layer street T (0.1.26)

### The part and its palette as read from the cached jar (source first)

Read verbatim from `ports/_shared/licence-cache/the-lost-cities.jar`
(1,414,750 B, sha `666cd25d4915a2204693968d0052bbd78ea2e8df98c3537bad3943c078164bfd`,
re-derived before any edit — `evidence/the_lost_cities/street-t-gate.log`):
`data/lostcities/lostcities/parts/street_t.json`, **478 B**, sha256
`4e9e85c292f507b74e7861b5ec685583bb1945c3241a13b0630338a60179030e`.
It is `xsize: 16`, `zsize: 16`, no `refpalette`, **1 slice**, every row
16 chars, 256 non-space cells. Exact census: `S` 160, `b` 96. Eight `S`
cells sit at local x=0 and eight at local z=0; the (0,0) corner is `b`;
the first `S` cell is at (4,0,0) — byte-derived, and pinned by the new
unit tests. Embedded byte-identically (verified by sha256 against the
jar bytes) in `runtime::STREET_T_PART_JSON` as a raw string literal.

Both chars are already declared verbatim in the carried
`runtime::STREET_PALETTE_JSON`: `S` →
`minecraft:smooth_stone_slab[type=double]` with `damaged:
minecraft:iron_bars`, and `b` → `minecraft:structure_void` (both from the
jar's `palettes/default.json`, 2,516 B, sha `5223e560…`). So this slice
adds **only the part bytes**: no new id, palette entry, decoder form,
SDK API or manifest key, and the shared street palette is untouched.

**Band gate:** y=34 is free — above the street end (y=33..33) and below
the rail bend (y=36..41); no other decoded part's span covers it.
`lib.rs` lays the part at y=34 (`STREETT_BASE_Y`) and unions its block
ids into the same one-time `block_key` request.

### Red verbatim

`evidence/the_lost_cities/street-t-test-red.log`, before the part
existed: two `error[E0425]: cannot find value 'STREET_T_PART_JSON' in
this scope` (at the one-layer shape assertion and at the double-slab
resolver, each with rustc's *similarly named constant `STREET_PART_JSON`*
hint) — `error: could not compile 'the_lost_cities' (lib test) due to 2
previous errors`, build-slot exit **101**. The two new tests then passed
green: **60 passed / 0 failed** (up from 58), including
`street_t_tests::street_t_s_resolves_to_160_double_slabs`, which pins
the artefact's 160 `S` / 96 `b` counts, the `type=double` property on
every slab, and the differential that the straight street writes 128
double slabs at its own band.

### Both gate lines on the delivered 0.1.26 sha

```
$ cargo horizon-mod check ports/the_lost_cities/the_lost_cities.hmod
the_lost_cities 0.1.26 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  58936 bytes, SHA-256 d11d0e53334997ebd276bd092bd1cd33bab26f08931635cb21f7d6379d6de775, unsigned

$ cargo horizon-mod fits ports/the_lost_cities/the_lost_cities.hmod --build 11cd443
The Lost Cities:
11cd443  made for
```

Delivered `the_lost_cities.hmod` **58,936 B**, SHA-256
`d11d0e53334997ebd276bd092bd1cd33bab26f08931635cb21f7d6379d6de775`, 16
entries. `cargo test --offline` → **60 passed / 0 failed** (036 log);
clippy `-D warnings` clean; rustfmt clean; `tools/carry.py --check` OK
(8 carried files); `verify-sdk-package.py the_lost_cities` → **1/1**
(`sdk-verify-036.log`). Both check/fits runs used
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`. No local type or
variant named `Block`/`Item` was introduced (the `fits` false-fail trap).

### Harness note

`BUILD_LOCAL=1` was set for the package build, the check/fits step and
the launcher build only (the remote runner has no signed SDK for those
steps, as in slices 22–26); the forwarded test/clippy/fmt steps ran with
no `BUILD_LOCAL`. The README was updated to 0.1.26 **before** the final
package build, so the archive carries it and `verify-sdk-package.py`'s
"package matches the tree" check stays honest. The launcher was rebuilt
on those final bytes (`launcher-build-036.log`:
`native-11cd443-07aa35b88508 built and selected`, `the_lost_cities
0.1.26`; same-run `native-mods-036.json`), the exported tree was checked
fresh (`STREETT` present), and both e2e legs below ran on that build
through `build-slot.sh e2e` (kept local for `--offscreen`). Two
launcher attempts first exited 10 (a concurrent `bettermineshafts`
native build held the launcher lock); the third attempt, blocking on a
slot, built green.

### In-game `ctl` transcript — the new leg (0.1.26)

```
ctl command "execute in lostcities:lostcity run execute if block 4 34 0 minecraft:smooth_stone_slab[type=double]"
   -> {"chat":["Test passed"],"ok":true}                       # first S cell, dy=0 -> y=34
ctl command "execute in lostcities:lostcity run fill 0 34 0 16 34 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["Successfully filled 176 block(s)"],"ok":true}   # 160 in-chunk + 8 x=16 rim + 8 z=16 rim
ctl command "fill 0 34 0 16 34 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["No blocks were filled"],"ok":true}             # vanilla-noise control = 0
STREETT_SELFTEST=1
   -> FAIL: STREETT_SELFTEST: the part authored 176 smooth stone slab(s); the inverted
      assertion expected 0
   -> EXIT:1
PASS: the lostcity dimension answered, all twenty-five decoded parts authored their own
      blocks in it (...) EXIT:0
```

The **176** is byte-derived and was re-simulated this session over the
jar bytes before the leg (see the gate derivation): 160 in-chunk `S`
cells plus the eight local-x=0 cells picked up at world x=16 from chunk
(1,0) and the eight local-z=0 cells at world z=16 from chunk (0,1); the
(16,16) corner cell is chunk (1,1)'s local (0,0), which is `b`, so the
corner adds nothing. All twenty-four earlier legs were re-run against
0.1.26 in the same default leg and stayed green; the two new logs are
`evidence/the_lost_cities/repin-11cd443/
e2e-0.1.26-{default,street-t-selftest}.log`. Changelog 0.1.26: adds the
twenty-fifth decoded part (`street_t`); no palette, decoder, API or
manifest change.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Gaps / blocked symbols (measured, not guessed)

- **`configured-feature-not-registered`** — the two carried `worldgen/feature/*.json`
  name custom Java feature types `lostcities:lostcity` and `lostcities:spheres`, and
  the two `neoforge/biome_modifier/*.json` add those features to overworld biomes.
  `surface.json` has **0** matches for `register_feature`, `configured_feature` or
  `PlacementModifier`; `mod_content.rs:1892-1904` bundles mod features into
  `worldgen/features.json`, whose decoder uses a fixed vanilla type set, so a
  `lostcities:` type is skipped. The biome modifiers are inert until a feature id
  exists. The feature JSONs are carried for provenance but are **not** claimed as
  working features; the biome modifiers are not packed (adding a feature id the
  game cannot decode is a load-time refusal).
- **`blocked(no-block-metadata-at-data-load)`** — deriving
  `lostcities:easybreakable` at runtime needs destroy speeds during
  `Hooks::data_pack_files` (Reloading), the only phase a derived file can be
  contributed. Measured in game at pin `11cd443`: `block_keys()` answers
  (>100 rows, names resolve) but `block_state_default`/`destroy_speed` answer
  `None` for every block (`evidence/the_lost_cities/easybreakable-probe2.log`,
  `easybreakable-probe3.log`). The tag is therefore omitted, not carried
  (Rule 4). Re-check when a pin publishes block facts during reload
  preparation.
- **`blocked(level_reset:R11)`** — the Java mod's `mixin` classes replace
  **vanilla's three levels** with cities. The pin has 0 matches for
  `levels_reset`/`RuntimeLevels::reset_vanilla`, and R11 refuses a
  `[native] level_reset` manifest key (`var/autopilot/PLAN.md`, 2026-11-24).
  Slice 2's measured gate above proves this does not block a chunk generator on
  the mod's **own** registered level; it still blocks vanilla-level replacement,
  which this port does not attempt. The nightly `f1bb66f353cf…` adds the surface
  but is not our pin.
- **`blocked(no-city-data-decoder)`** — of the 322
  `data/lostcities/lostcities/*.json` files (private
  `parts`/`buildings`/`palettes`/`multibuildings`/… schema; the pin's
  `mod_content.rs` worldgen bundle names only vanilla kinds), the port writes a
  clean-room decoder and decodes **twenty-five parts** (`street_straight`,
  `building1_1`, `rails_horizontal`, `rails_bend`, `rails_3split`, `rails_down2`, `rails_down1`, `building1_2`, `center00_1`,
  `shopping_open01_1`, `stairsnormal`, `stairsbig`, `building1_3`, `center00_2`,
  `library10_2`, `rail_dungeon1`, `rail_dungeon2`, `rails_horizontal_end`,
  `rails_vertical`, `rails_vertical_water`, `rails_horizontal_water`, `station_open`, `street_bend`, `street_end`, `street_t`) plus their
  palette/variant entries. The jar holds **207** part JSON files, so the **other
  182 parts**, 38 buildings,
  31 palettes, 15 multibuildings, 12 variants, 6 scattered and all
  `citystyles`/`styles`/`worldstyles` are still blocked — no decoder was written
  for them.
- **`blocked(no-structure-type-for-cities)`** — `StructuresRegistrar` exists, but
  the jar has **no** `worldgen/structure/*.json` for a jigsaw the SDK could start;
  the cities are assembled by Java code. Registering an empty `StructureType` would
  be an invented structure, so none is registered.
- **Not in the artefact:** no item, block, model, recipe, advancement, biome or
  structure files (census above).
- **Deferred:** the remaining 182 parts, the spheres and the other rail-dungeon
  parts, the config GUI/18 GUI textures, the editor/commands/network classes.

## Upstream defects fixed

1. **The two loot tables' entries say `"type": "item"`** (1.21.1) while 26.3's
   loot decoder matches `"minecraft:item"` in both `expand` and `create`
   (`crates/horizon-world/src/loot.rs:1837`, `:1874` of the pinned staged source).
   Measured in game before the fix: `/loot give @p loot lostcities:chests/lostcitychest`
   answered **`Dropped 0 items`** (`ports/_shared/evidence/the_lost_cities/loot-probe.log`)
   and the inventory stayed empty — the data decoded but every entry was skipped.
   `tools/carry.py::upgrade_loot` rewrites that one field to `"minecraft:item"`;
   after the fix the same command answers **`Dropped 3–4 items`** for both tables
   in the e2e. Everything else in the tables (rolls, weights, `modifier`
   functions with `minecraft:`-qualified types) is already 26.3-shaped. A user
   now gets the chest's contents; the only change is the entry type spelling.

## Coverage table

| Family in the jar | State | Evidence / reason |
|---|---|---|
| `lostcities:lostcity` dimension + its dimension type | **tested** | `register_dimension` from the jar's 18 values (Rust unit test); in-game `execute in lostcities:lostcity run say` → `LC_DIM_PRESENT`, plus a block written/read in that level |
| city chunk generator (part `street_straight` + 2 palette entries) | **tested** | clean-room decoder + 5 unit tests; `register_chunk_generator`; fill-replace of the palette's slab in the generated level → **136 blocks**, vanilla-noise Overworld control → **0**, `CITY_SELFTEST=1` inverts → `EXIT:1` |
| block tags (5 carried files) | **tested** | verbatim carry + data contract (`tools/carry.py --check`, 8 files); `#lostcities:notbreakable` matches bedrock in game, unknown tag id refused |
| `lostcities:easybreakable` block tag | not ported — `blocked(no-block-metadata-at-data-load)` | the jar's table is generated from Minecraft's registry (destroy speed < 0.6 over every block, upstream `LCBlockTags` datagen), so since 0.1.21 it is omitted from the archive (Rule 4, PR #1861) and `tools/carry.py --check` bans the path; runtime derivation was built and measured impossible at this pin — during `data_pack_files` (Reloading) `block_keys()`/`name()` answer but every `block_state_default`/`destroy_speed` read is `None` (probes `easybreakable-probe{,2,3}.log`); in game the tag is refused as unknown for bedrock/dirt/glass while `#lostcities:notbreakable` matches bedrock, and `EASYBREAKABLE_SELFTEST=1` → `EXIT:1` |
| chest loot tables (2 files) | **tested** | shape fix + data contract; both tables yield 3–4 items in game, unknown loot id refused |
| language file (`en_us.json`) | carried | verbatim, data contract; no in-game text assertion (the key is a generator name, not surfaced by the pin) |
| custom features (2) + biome modifiers (2) | `blocked(configured-feature-not-registered)` | 0 API matches for a feature/placement registrar; not packed |
| vanilla terrain replacement / city mixins | `blocked(level_reset:R11)` | `surface.json` 0 matches; R11 refuses the manifest key; only the mod's own level is generated, not vanilla's |
| 322 internal generator JSON files | 25 parts decoded / 182 `blocked(no-city-data-decoder)` | clean-room decoder for `street_straight`, the six-layer `building1_1`, the six-layer `rails_horizontal`, the six-layer `rails_bend`, the six-layer `rails_3split`, the eighteen-layer `rails_down2`, the twelve-layer `rails_down1`, the six-layer `building1_2`, the six-layer `center00_1`, the six-layer `shopping_open01_1`, the seven-layer 6x11 `stairsnormal`, the seven-layer 6x12 `stairsbig`, the six-layer `building1_3`, the six-layer `center00_2`, the six-layer `library10_2`, the six-layer `rail_dungeon1`, the six-layer `rail_dungeon2`, the six-layer `rails_horizontal_end`, the six-layer `rails_vertical`, the six-layer `rails_vertical_water`, the six-layer `rails_horizontal_water`, the two-layer `station_open`, the one-layer `street_bend`, the one-layer `street_end` and the one-layer `street_t`, with `variant`/`frompalette`/weighted/multi-layer support (207 part JSON files in the jar); the other 182 parts and all buildings/palettes/multibuildings have no decoder; not packed |
| horizontal rail line (`parts/rails_horizontal.json` + `palettes/rails.json`) | **tested** | 45 east-west rails + 3 powered rails decoded from the artefact's ids; laid at y=54; in-game fill-replace of `minecraft:rail` at y=50..64 → **48 blocks**, vanilla-noise Overworld → **0**, `RAILS_SELFTEST=1` → `EXIT:1` |
| rail bend (`parts/rails_bend.json` + `palettes/rails.json`) | **tested** | 9 north_south + 2 powered north_south + 1 north_west + 1 south_west + 14 east_west + 2 powered east_west rails decoded from the artefact's ids; laid at y=36; in-game fill-replace of `minecraft:rail[shape=north_south]` at y=30..44 → **10 blocks** (9 in-chunk + 1 from the inclusive 17×17 window), vanilla-noise Overworld → **0**, `BEND_SELFTEST=1` → `EXIT:1` |
| three-way rail split (`parts/rails_3split.json` + `palettes/rails.json`) | **tested** | 1 north_east + 1 south_east + 9 north_south + 2 powered north_south + 26 east_west + 4 powered east_west rails decoded from the artefact's ids (byte-identical part, sha `b0c8bd61…`); laid at y=18; in-game fill-replace of `minecraft:rail[shape=north_east]` at y=12..26 → **1 block**, vanilla-noise Overworld → **0**, `SPLIT_SELFTEST=1` → `EXIT:1` |
| eighteen-layer rail descent (`parts/rails_down2.json` + `palettes/rails.json`) | **tested** | 21 `j` ascending_east + 15 `i` powered ascending_east + 12 `f` powered east_west rails (7,779-byte part, sha `f2f6eba…`, byte-identical); laid at y=4..21; in-game fill-replace of `minecraft:rail[shape=ascending_east]` at y=0..24 → **21 blocks**, vanilla-noise Overworld → **0**, `DOWN2_SELFTEST=1` → `EXIT:1` |
| twelve-layer first rail descent (`parts/rails_down1.json` + merged palette) | **tested** | 30 `:` iron_bars + 26 `_` bottom slabs decoded from the artefact's ids (5,211-byte part, sha `822a38fa…`, byte-identical; two `palettes/default.json` entries added verbatim); laid at y=100..111; in-game fill-replace of `minecraft:iron_bars` at y=96..112 → **>0 blocks**, vanilla-noise Overworld → **0**, `DOWN1_SELFTEST=1` → `EXIT:1` |
| second six-layer building (`parts/building1_2.json` + merged palette) | **tested** | 3 `Q` quartz_block + 2 `:` iron_bars decoded from the artefact's ids (2,618-byte part, sha `b2130f36…`, byte-identical; two `palettes/default.json` entries added verbatim); laid at y=116..121; in-game fill-replace of `minecraft:quartz_block` at y=112..122 → **>0 blocks**, vanilla-noise Overworld → **0**, `BUILDING12_SELFTEST=1` → `EXIT:1` |
| nine-layer city centre (`parts/center00_1.json` + merged palette) | **tested** | 12 `)` quartz_stairs + 107 `Q` quartz_block + 97 `S` double slabs decoded from the artefact's ids (2,618-byte part, sha `5ade2e79…`, byte-identical escaped literal; three `palettes/default.json` entries added verbatim, `)` the only new block id); laid at y=128..133; in-game fill-replace of `minecraft:quartz_stairs` at y=124..134 → **12 blocks**, vanilla-noise Overworld → **0**, `CENTER001_SELFTEST=1` → `EXIT:1` |
| six-layer shopping-open front (`parts/shopping_open01_1.json` + merged palette) | **tested** | 12 `w` cobblestone_walls decoded from the artefact's verbatim `palettes/default.json` entry (2,697-byte part, sha `c16f5ff…`, byte-identical raw literal with a private `meta` key the decoder ignores); laid at y=140..145; in-game fill-replace of `minecraft:cobblestone_wall` at y=136..150 → **18 blocks** (12 in-part plus neighbours in the inclusive 17×17 window), vanilla-noise Overworld → **0**, `SHOPPING1_SELFTEST=1` → `EXIT:1` |
| seven-layer stone stair (`parts/stairsnormal.json` + verbatim palette entries) | **tested** | 24 `/` stone_stairs + 12 `_` bottom slabs decoded from the artefact's verbatim `palettes/default.json` entries (1,484-byte part, sha `c6d17e44…`, byte-identical raw literal with a private `meta` key the decoder ignores; `x` resolves through the jar stonebrick variant); laid at y=152..158; in-game fill-replace of `minecraft:stone_stairs` at y=152..158 → **28 blocks** (24 in-part plus neighbours in the inclusive 17×17 window), vanilla-noise Overworld → **0**, `STAIRS_SELFTEST=1` → `EXIT:1` |
| seven-layer large stone stair (`parts/stairsbig.json` + the same verbatim palette entries) | **tested** | 36 `/` stone_stairs + 12 `_` bottom slabs decoded from the artefact's bytes against the already-carried `STAIRSNORMAL_PALETTE_JSON` (1,596-byte part, sha `ae9dc82a…`, byte-identical raw literal with a private `meta` key the decoder ignores); laid at y=164..170, the disjoint band above the earlier stair; in-game fill-replace of `minecraft:stone_stairs` at y=164..170 → **42 blocks** (36 in-part plus neighbours in the inclusive 17×17 window), vanilla-noise Overworld → **0**, `STAIRSBIG_SELFTEST=1` → `EXIT:1` |
| third six-layer building (`parts/building1_3.json` + merged palette) | **tested** | 168 `W` `minecraft:water` + 30 `:` iron_bars + 186 `a` glass decoded from the artefact's ids (2,618-byte part, sha `93cd0a5b…`, byte-identical escaped literal with every brick row beginning `"#`; one `W`→water entry copied verbatim from `palettes/common.json` into the carried building palette); laid at y=176..181; in-game fill-replace of `minecraft:water` at y=176..181 → **168 blocks**, vanilla-noise Overworld → **0**, `BUILDING13_SELFTEST=1` → `EXIT:1` |
| second six-layer city centre (`parts/center00_2.json` + merged palette) | **tested** | 2 `C` north-facing `minecraft:chest` + 6 spawner (`5` `1` + `1` `4`) + 107 `Q` quartz_block + 97 `S` double slabs + 12 `)` quartz stairs decoded from the artefact's ids (2,618-byte part, sha `3fdc948a…`, byte-identical escaped literal; two `palettes/common.json` entries `C`→chest and `4`→spawner copied verbatim into the carried centre palette); laid at y=188..193; in-game fill-replace of `minecraft:chest` at y=188..193 → **>0 blocks** (2 in-part cells), vanilla-noise Overworld → **0**, `CENTER002_SELFTEST=1` → `EXIT:1` |
| six-layer library (`parts/library10_2.json` + merged palette) | **tested** | 6 `.` `minecraft:oak_fence` + 6 `-` `minecraft:oak_pressure_plate` + 144 `Q` quartz_block + 75 `a` glass + 56 `S` double slabs + 30 `L` bookshelves + 2 `T` wall torches + 361 brick-variant cells decoded from the artefact's ids (2,618-byte part, sha `e52c4556…`, byte-identical escaped literal; two `palettes/common.json` entries `.`→fence and `-`→pressure plate copied verbatim onto the carried centre palette); laid at y=200..205; in-game fill-replace of both ids at y=200..205 → **6 + 6 blocks**, vanilla-noise control → **0 + 0**, property-exact read-backs at (5,201,7)/(5,202,7) → `Test passed`, `LIBRARY1002_SELFTEST=1` → `EXIT:1`. The plate fill runs before the fence fill because each plate sits on a fence and removing the support drops it (harness fact, not a port defect) |
| six-layer rail dungeon (`parts/rail_dungeon1.json` + merged palette) | **tested** | 17 `!` `minecraft:iron_block` (the jar's weighted diamond/gold/emerald/iron list resolved deterministically), 382 `~` structure_void + 4 `C` chest + 6 spawner + 1,127 stonebrick-variant cells decoded from the artefact's ids (2,643-byte part, sha `1216e334…`, byte-identical raw literal with `refpalette: rails`; the one new `!` weighted entry copied verbatim from `palettes/common.json` onto the carried centre palette plus its two rail `y`/`~` entries); laid at y=212..217; in-game fill-replace of `minecraft:iron_block` at y=212..217 → **17 blocks**, vanilla-noise Overworld → **0**, property-exact read-back at (10,214,6) → `Test passed`, `RAILDUNGEON1_SELFTEST=1` → `EXIT:1` |
| second six-layer rail dungeon (`parts/rail_dungeon2.json` + the same verbatim palette) | **tested** | 3 `!` `minecraft:iron_block` cells at (9,2,8)/(9,2,9)/(9,2,10), 2 `F` `minecraft:cobweb` cells, 380 `~` structure_void + 3 spawner + 1,148 stonebrick-variant cells decoded from the artefact's ids (2,643-byte part, sha `6b5081f1…`, byte-identical raw literal with `refpalette: rails`; it reuses the first dungeon's 19-entry palette verbatim, so **no new id**); laid at y=224..229, the disjoint band above rail_dungeon1's y=212..217; in-game fill-replace of `minecraft:iron_block` at y=224..229 → **exactly 3 blocks** (vs 17 already cleared in the lower band), vanilla-noise Overworld → **0**, property-exact read-back at (9,226,8) → `Test passed`, `RAILDUNGEON2_SELFTEST=1` → `EXIT:1` |
| six-layer rail end cap (`parts/rails_horizontal_end.json` + the same verbatim rail palette) | **tested** | 33 `e` `minecraft:rail[shape=east_west]` + 3 `f` powered east-west rails + 2 `g` redstone torches + 1 `T` wall torch + 314 `~` structure_void + 589 stonebrick-variant cells decoded from the artefact's ids (2,643-byte part, sha `6e302fa0…`, byte-identical raw literal with `refpalette: rails`; all six chars are already carried by `RAILS_PALETTE_JSON`, so **no new id or palette entry**); laid at y=236..241, the disjoint band above rail_dungeon2's y=224..229; in-game fill-replace of `minecraft:rail` at y=236..241 → **36 blocks** (33 in-chunk + 3 from the inclusive 17×17 window's x=16 rim, calibrated against the lower line's 48 = 45 + 3), vanilla-noise Overworld → **0**, property-exact read-back at (0,237,5) → `Test passed`, `RAILEND_SELFTEST=1` → `EXIT:1` |
| six-layer vertical rail (`parts/rails_vertical.json` + the same verbatim rail palette) | **tested** | 15 `k` `minecraft:rail[shape=north_south]` + 1 `m` powered north_south + 2 `g` redstone torches + 1 `T` wall torch + 143 `~` structure_void + 318 stonebrick-variant cells decoded from the artefact's ids (2,643-byte part, sha `2390fcb9…`, byte-identical raw literal with `refpalette: rails`; all six chars already carried by `RAILS_PALETTE_JSON`, so **no new id or palette entry**); laid at y=248..253; **re-verified in game on pin 11cd443** — in-game fill-replace of `minecraft:rail[shape=north_south]` at y=248..253 → **16 blocks** (15 in-chunk `k` cells + 1 z=16 rim from chunk (0,1), every `k` cell at local x=8), vanilla-noise Overworld → **0**, property-exact read-back at (8,249,0) → `Test passed`, `RAILVERT_SELFTEST=1` → `EXIT:1` |
| six-layer water-filled vertical rail (`parts/rails_vertical_water.json` + merged palette) | **tested** | 80 `+` `minecraft:glass` + 15 `k` north_south rails + 1 `m` powered north_south + 2 `g` redstone torches + 1 `T` wall torch + 143 `~` structure_void + 238 stonebrick-variant cells decoded from the artefact's ids (2,643-byte part, sha `7e2f949d…`, byte-identical raw literal with `refpalette: rails`; the one new `+` entry copied verbatim from the jar's `palettes/glass_full.json`, with a unit test proving the rail palette itself is untouched); laid at y=242..247, disjoint from the end cap's 236..241 and the vertical rail's 248..253; in-game fill-replace of `minecraft:glass` at y=242..247 → **85 blocks** (80 in-chunk `+` cells + 5 z=16 rim cells from chunk (0,1); the cell columns are local x=6/8/10, so no x=16 rim), vanilla-noise Overworld → **0**, property-exact read-back at (6,245,0) → `Test passed`, `RAILVERTWATER_SELFTEST=1` → `FAIL` + `EXIT:1` |
| six-layer water-filled horizontal rail (`parts/rails_horizontal_water.json` + the same merged glass palette) | **tested** | 144 `+` `minecraft:glass` + 45 `e` east_west rails + 3 `f` powered east_west rails + 2 `g` redstone torches + 336 `~` structure_void + 334 stonebrick-variant cells (864 non-space) decoded from the artefact's ids (2,643-byte part, sha `f7f9d9c2…`, byte-identical raw literal with `refpalette: rails`; five chars already carried by `RAILS_PALETTE_JSON` and `+` reused verbatim via the slice-21 merged palette alias, so **no new id or palette entry** and the shared rail palette is untouched, pinned by unit tests); laid at y=24..29, the free band between the split (18..23) and the bend (36..41); in-game fill-replace of `minecraft:glass` at y=24..29 → **153 blocks** (144 in-chunk `+` cells + 9 x=16 rim cells from chunk (1,0); no `+` at local z=0, so no z=16 rim — byte-simulated before coding), vanilla-noise Overworld → **0**, read-back at (0,27,3) → `Test passed`, `RAILHORZWATER_SELFTEST=1` → `FAIL` + `EXIT:1` |
| two-layer station part (`parts/station_open.json` + merged station palette) | **tested** | 112 `Q` `minecraft:quartz_block` + 45 `e` east_west rails + 3 `f` powered east_west rails + 2 `g` redstone torches + 350 stonebrick-variant cells (512 non-space) decoded from the artefact's ids (931-byte part, sha `43a16559…`, byte-identical raw literal with `refpalette: rails`; four chars already carried by `RAILS_PALETTE_JSON` and the one `Q` entry copied verbatim from `palettes/default.json` onto a merged station palette, so the shared rail palette is untouched, pinned by unit tests); laid at y=30..31, the free band between the horizontal-water part (24..29) and the bend (36..41); in-game fill-replace of `minecraft:quartz_block` at y=30..31 → **119 blocks** (112 in-chunk `Q` cells + 7 x=16 rim cells from chunk (1,0); no `Q` at local z=0, so no z=16 rim — byte-simulated before coding), vanilla-noise Overworld → **0**, read-back at (0,31,1) → `Test passed`, `STATIONOPEN_SELFTEST=1` → `FAIL` + `EXIT:1` |
| one-layer street bend (`parts/street_bend.json` + the carried street palette) | **tested** | 128 `S` `minecraft:smooth_stone_slab[type=double]` + 128 `b` structure_void cells (256 non-space) decoded from the artefact's ids (478-byte part, sha `a0dd1fb2…`, byte-identical raw literal with no `refpalette`; both chars already carried verbatim by `STREET_PALETTE_JSON`, so **no new id or palette entry**); laid at y=32, the free band between the station part (30..31) and the bend (36..41); in-game fill-replace of `minecraft:smooth_stone_slab` at y=32 → **144 blocks** (128 in-chunk `S` cells + 8 x=16 rim cells from chunk (1,0) + 8 z=16 rim cells from chunk (0,1); the (16,16) corner cell is `b` — byte-simulated before coding), vanilla-noise Overworld → **0**, read-back at (4,32,0) → `Test passed`, `STREETBEND_SELFTEST=1` → `FAIL` + `EXIT:1` |
| one-layer street end (`parts/street_end.json` + the carried street palette) | **tested** | 96 `S` `minecraft:smooth_stone_slab[type=double]` + 160 `b` structure_void cells (256 non-space) decoded from the artefact's ids (478-byte part, sha `9c494169…`, byte-identical raw literal with no `refpalette`; both chars already carried verbatim by `STREET_PALETTE_JSON`, so **no new id or palette entry**); laid at y=33, the free band between the street bend (32..32) and the rail bend (36..41); in-game fill-replace of `minecraft:smooth_stone_slab` at y=33 → **104 blocks** (96 in-chunk `S` cells + 8 x=16 rim cells from chunk (1,0); no `S` at local z=0 and the (0,0) corner is `b` — byte-simulated before coding), vanilla-noise Overworld → **0**, read-back at (0,33,4) → `Test passed`, `STREETEND_SELFTEST=1` → `FAIL` + `EXIT:1` |
| one-layer street T (`parts/street_t.json` + the carried street palette) | **tested** | 160 `S` `minecraft:smooth_stone_slab[type=double]` + 96 `b` structure_void cells (256 non-space) decoded from the artefact's ids (478-byte part, sha `4e9e85c2…`, byte-identical raw literal with no `refpalette`; both chars already carried verbatim by `STREET_PALETTE_JSON`, so **no new id or palette entry**); laid at y=34, the free band between the street end (33..33) and the rail bend (36..41); in-game fill-replace of `minecraft:smooth_stone_slab` at y=34 → **176 blocks** (160 in-chunk `S` cells + 8 x=16 rim cells from chunk (1,0) + 8 z=16 rim cells from chunk (0,1); the (0,0) corner is `b` — byte-simulated before coding), vanilla-noise Overworld → **0**, read-back at (4,34,0) → `Test passed`, `STREETT_SELFTEST=1` → `FAIL` + `EXIT:1` |
| structure types assembled in Java | `blocked(no-structure-type-for-cities)` | no carried structure JSON for a jigsaw; none invented |
| 5 legacy `.lang` files, 18 GUI textures, Java classes, editor/commands/GUI | not ported (out of tier) | no carried art; no equivalent hook or screen at this pin |
| items/blocks/models/recipes/advancements/biomes | not in artefact | census above |

## Verification (fresh, 2026-11-25, version 0.1.19)

Pin `0a875da…`, mixins `e59da909…`, package **`the_lost_cities.hmod` 52,526 B,
SHA-256 `430e4555c7992814f775dfda23608d3b21cb091e14d47e78a291ee83215068f3`,
17 entries**. Full table in [`VALIDATION.md`](VALIDATION.md). The game leg is
**`blocked(in-game-green: launcher-sdk-assets)`** for this version; the 22 e2e
logs below are the 0.1.18 run, retained as the last green in-game evidence.

- `tools/carry.py --check` green against the final tree (9 carried, 2 loot tables
  shape-upgraded); `check-recipe-types.py`/`check-manifest-deps.py` clean (no
  recipe type; only vanilla block ids named in code).
- Slices 1–19 were each red first: the dimension-contract tests, slice 2's 11
  unresolved decoder symbols, slice 3's 11 unresolved variant/building symbols,
  slice 4's 3 unresolved rail symbols, slice 5's 2 unresolved
  `RAILS_BEND_PART_JSON`, slice 6's 2 unresolved `RAILS_3SPLIT_PART_JSON`,
  slice 7's 2 unresolved `RAILS_DOWN2_PART_JSON`, slice 8's 3 unresolved
  `RAILS_DOWN1_PART_JSON`/`RAILS_DOWN1_PALETTE_JSON`, slice 9's 3 unresolved
  `BUILDING_1_2_PART_JSON`/`BUILDING_1_2_PALETTE_JSON`, slice 10's 3 unresolved
  `CENTER00_1_PART_JSON`/`CENTER00_1_PALETTE_JSON`, slice 11's 3 unresolved
  `SHOPPING_OPEN01_1_PART_JSON`/`SHOPPING_OPEN01_1_PALETTE_JSON`, slice 12's
  3 unresolved `STAIRSNORMAL_PART_JSON`/`STAIRSNORMAL_PALETTE_JSON`, slice
  13's 2 unresolved `STAIRSBIG_PART_JSON`, slice 14's 3 unresolved
  `BUILDING_1_3_PART_JSON`/`BUILDING_1_3_PALETTE_JSON`, slice 15's 3
  unresolved `CENTER00_2_PART_JSON`/`CENTER00_2_PALETTE_JSON` and slice 16's 3
  unresolved `LIBRARY_10_2_PART_JSON`/`LIBRARY_10_2_PALETTE_JSON` and slice 17's
  3 unresolved `RAIL_DUNGEON1_PART_JSON`/`RAIL_DUNGEON1_PALETTE_JSON` and slice
  18's 3 unresolved `RAIL_DUNGEON2_PART_JSON`/`RAIL_DUNGEON2_PALETTE_JSON`,
  slice 19's 2 unresolved `RAILS_HORIZONTAL_END_PART_JSON` and slice 20's 2
  unresolved `RAILS_VERTICAL_PART_JSON` symbols above.
  Final suite: **45 passed / 0 failed**; `cargo clippy --all-targets -- -D
  warnings` clean (0 warnings); `rustfmt --check` clean. `sdk-test.log`
  regenerated for 0.1.19 **after** the final build.
- `cargo horizon-mod check` on the package: *0.1.19,
  native-1/0a875da…, 52,526 bytes, sha 430e4555…*. No new API item or SDK
  surface was needed (132 API items).
- `fits --build <full 0a875da sha>`: **`made for`**. `fits --build <full 0b14f8a
  sha>`: **`fits`** — the chunk-generator registrar and `DimensionSettings`
  exist in both cached builds (only the Rust decoder and embedded jar data are
  ours), so the second green line is honest. Both runs used
  `HORIZON_SDK_BASE=.sdk-mirror` (a local mirror of the signed in-tree SDK
  assets) and full 40-hex build shas. No local type or variant named
  `Block`/`Item` was introduced (the false-fail trap).
- Launcher native build for 0.1.19: **`blocked(in-game-green: launcher-sdk-assets)`**.
  Every route ended with the verbatim error
  `error: The mod tools for the Nov 20 update were refused: missing SDK assets: runtime-x86_64-unknown-linux-gnu.tar.xz`
  — forwarded step (exit 127, script absent on the remote), local
  `launcher-game.sh build` (`BUILD_LOCAL=1` for that step only, three attempts),
  a retry after clearing the stale `mods.incoming/the_lost_cities` dir, a clean
  staged-source build through the new `tools/build-game.sh`, and a direct
  `native-build --json` probe. The shared offline cache repair was checked and
  its stamps/files are intact, but the launcher still refused. No native tag
  was produced for 0.1.19 and **no in-game result is claimed**. See
  `evidence/the_lost_cities/rails-vertical-in-game-blocked.log`. All Rust
  test/check/clippy/fmt/build/fits steps forwarded to AdLf-PC with no
  `BUILD_LOCAL`.
- `verify-sdk-package.py the_lost_cities` → **1/1** (incl. "package matches the
  tree" — README/manifest/Cargo/src edited before the final build, and the
  2,643-byte `rails_vertical` part verified byte-identically (sha
  `2390fcb9…`) inside the packed archive);
  `check-e2e-logs.py the_lost_cities-e2e --strict` →
  `logs=22 ok=22 missing-exit=0 bad-exit=0`;
  `check-skills.py --notes ports/the_lost_cities --strict` → PASS;
  `tools/carry.py --check` → 9 carried; `check-recipe-types.py`/`check-manifest-deps.py`
  clean. All 22 logged legs were run against **0.1.18** with `E2E_TMP` taken from
  `launcher-game.sh env` (`/home/adlf/.cache/horizon-e2e/scratch`, not `/tmp`),
  each blocking in its own slot until `EXIT:`. That version's default leg
  authored **36** east-west rails at y=236..241 (33 in-chunk + 3 rim) with a
  property-exact `Test passed` read-back at (0,237,5), and 0 on the vanilla-noise
  control. No 0.1.19 game leg ran, so none of those logs proves 0.1.19.

### In-game `ctl` transcript (0.1.18; The End + lostcity, seed 20261105, offscreen, creative — retained as the last green game evidence)

```
vanilla control: execute in lostcities:lostcity run say LC_DIM_PRESENT
   -> {"chat":["Unknown dimension 'lostcities:lostcity'"],"ok":true}
ctl command "execute in lostcities:lostcity run say LC_DIM_PRESENT"
   -> {"chat":["[Player…] LC_DIM_PRESENT"],"ok":true}
ctl command "execute in lostcities:lostcity run forceload add -1 -1 1 1"
ctl command "execute in lostcities:lostcity run setblock 0 70 0 minecraft:stone"
ctl command "execute in lostcities:lostcity run fill 0 70 0 0 70 0 minecraft:air replace minecraft:stone"
   -> {"chat":["Successfully filled 1 block(s)"],"ok":true}
ctl command "execute in lostcities:lostcity run fill 0 60 0 16 90 16 minecraft:air replace minecraft:smooth_stone_slab"
   -> {"chat":["Successfully filled 136 block(s)"],"ok":true}   # generator-authored
ctl command "fill 0 60 0 16 90 16 minecraft:air replace minecraft:smooth_stone_slab"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 70 0 16 84 16 minecraft:air replace minecraft:bookshelf"
   -> {"chat":["Successfully filled 4 block(s)"],"ok":true}     # six-layer building's L char
ctl command "fill 0 70 0 16 84 16 minecraft:air replace minecraft:bookshelf"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 50 0 16 64 16 minecraft:air replace minecraft:rail"
   -> {"chat":["Successfully filled 48 block(s)"],"ok":true}    # rail line's e char at y=54..59
ctl command "fill 0 50 0 16 64 16 minecraft:air replace minecraft:rail"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 30 0 16 44 16 minecraft:air replace minecraft:rail[shape=north_south]"
   -> {"chat":["Successfully filled 10 block(s)"],"ok":true}    # bend's k char at y=36..41
ctl command "fill 0 30 0 16 44 16 minecraft:air replace minecraft:rail[shape=north_south]"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 12 0 16 26 16 minecraft:air replace minecraft:rail[shape=north_east]"
   -> {"chat":["Successfully filled 1 block(s)"],"ok":true}     # split's n char at y=18..23
ctl command "fill 0 12 0 16 26 16 minecraft:air replace minecraft:rail[shape=north_east]"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 0 0 16 24 16 minecraft:air replace minecraft:rail[shape=ascending_east]"
   -> {"chat":["Successfully filled 21 block(s)"],"ok":true}    # descent's j char at y=4..21
ctl command "fill 0 0 0 16 24 16 minecraft:air replace minecraft:rail[shape=ascending_east]"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 96 0 16 112 16 minecraft:air replace minecraft:iron_bars"
   -> {"chat":["Successfully filled 30 block(s)"],"ok":true}    # first descent's : char at y=100..111
ctl command "fill 0 96 0 16 112 16 minecraft:air replace minecraft:iron_bars"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 112 0 16 122 16 minecraft:air replace minecraft:quartz_block"
   -> {"chat":["Successfully filled 3 block(s)"],"ok":true}     # second building's Q char at y=116..121
ctl command "fill 0 112 0 16 122 16 minecraft:air replace minecraft:quartz_block"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 124 0 16 134 16 minecraft:air replace minecraft:quartz_stairs"
   -> {"chat":["Successfully filled 12 block(s)"],"ok":true}    # city centre's ) char at y=128..133
ctl command "fill 0 124 0 16 134 16 minecraft:air replace minecraft:quartz_stairs"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 136 0 16 150 16 minecraft:air replace minecraft:cobblestone_wall"
   -> {"chat":["Successfully filled 18 block(s)"],"ok":true}    # shopping part's w char at y=140..145
ctl command "fill 0 136 0 16 150 16 minecraft:air replace minecraft:cobblestone_wall"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 152 0 16 158 16 minecraft:air replace minecraft:stone_stairs"
   -> {"chat":["Successfully filled 28 block(s)"],"ok":true}    # stair part's / char at y=152..158
ctl command "fill 0 152 0 16 158 16 minecraft:air replace minecraft:stone_stairs"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 164 0 16 170 16 minecraft:air replace minecraft:stone_stairs"
   -> {"chat":["Successfully filled 42 block(s)"],"ok":true}    # large stair's / char at y=164..170 (36 in-part)
ctl command "fill 0 164 0 16 170 16 minecraft:air replace minecraft:stone_stairs"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 176 0 16 181 16 minecraft:air replace minecraft:water"
   -> {"chat":["Successfully filled 168 block(s)"],"ok":true}   # third building's W char at y=176..181
ctl command "fill 0 176 0 16 181 16 minecraft:air replace minecraft:water"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run execute if block 3 189 11 minecraft:chest[facing=north]"
   -> {"chat":["Test passed"],"ok":true}                        # second centre's C char, property-exact
ctl command "execute in lostcities:lostcity run fill 0 188 0 16 193 16 minecraft:air replace minecraft:chest"
   -> {"chat":["Successfully filled 2 block(s)"],"ok":true}     # second centre's C char at y=188..193
ctl command "fill 0 188 0 16 193 16 minecraft:air replace minecraft:chest"  # Overworld console
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run execute if block 5 201 7 minecraft:oak_fence"
   -> {"chat":["Test passed"],"ok":true}                        # library's . char, property-exact
ctl command "execute in lostcities:lostcity run execute if block 5 202 7 minecraft:oak_pressure_plate"
   -> {"chat":["Test passed"],"ok":true}                        # library's - char sits on the fence
ctl command "execute in lostcities:lostcity run fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_pressure_plate"
   -> {"chat":["Successfully filled 6 block(s)"],"ok":true}     # plate fill first (support order)
ctl command "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_pressure_plate"
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_fence"
   -> {"chat":["Successfully filled 6 block(s)"],"ok":true}     # library's . char at y=200..205
ctl command "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_fence"
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run execute if block 10 214 6 minecraft:iron_block"
   -> {"chat":["Test passed"],"ok":true}                        # rail dungeon's ! char at y=214
ctl command "execute in lostcities:lostcity run fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["Successfully filled 17 block(s)"],"ok":true}    # all seventeen ! cells
ctl command "fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run execute if block 9 226 8 minecraft:iron_block"
   -> {"chat":["Test passed"],"ok":true}                        # second rail dungeon's ! char at y=226
ctl command "execute in lostcities:lostcity run fill 0 224 0 16 229 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["Successfully filled 3 block(s)"],"ok":true}     # exactly three ! cells in the upper band
ctl command "fill 0 224 0 16 229 16 minecraft:air replace minecraft:iron_block"
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute in lostcities:lostcity run execute if block 0 237 5 minecraft:rail[shape=east_west]"
   -> {"chat":["Test passed"],"ok":true}       # rail end cap's e char at base+1
ctl command "execute in lostcities:lostcity run fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail"
   -> {"chat":["Successfully filled 36 block(s)"],"ok":true}  # 33 in-chunk + 3 rim
ctl command "fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail"
   -> {"chat":["No blocks were filled"],"ok":true}              # vanilla-noise control = 0
ctl command "execute if block 50 80 50 #lostcities:notbreakable"
   -> {"chat":["Test passed"],"ok":true}
ctl command "execute if block 50 80 50 #lostcities:no_such_tag"
   -> "Unknown block tag 'lostcities:no_such_tag'"
ctl command "loot give @p loot lostcities:chests/lostcitychest"  -> Dropped 2 items
ctl command "loot give @p loot lostcities:chests/raildungeonchest" -> Dropped 2 items
ctl command "loot give @p loot lostcities:chests/no_such_table"
   -> "Can't find element '…' in registry 'minecraft:loot_table'"
PASS: the lostcity dimension answered, all eighteen decoded parts authored their own blocks
      in it (136 slabs at y=90, 4 bookshelves at y=72, 48 east_west rails at y=54..59,
      10 north_south rails at y=36..41, 1 north_east rail at y=18..23, 21
      ascending_east rails at y=4..21, 30 iron bars at y=100..111, 3 quartz
      blocks at y=116..121, 12 quartz stairs at y=128..133, 18 cobblestone
      walls at y=140..145, 28 stone stairs at y=152..158, 42 stone stairs
      at y=164..170, 168 water blocks at y=176..181, 2 north-facing chests
      at y=188..193, 6 oak fences + 6 oak pressure plates at y=200..205,
      17 iron blocks at y=212..217, 3 iron blocks at y=224..229 and 36
      east-west rails at y=236..241 — each 0 on vanilla noise),
      #lostcities:notbreakable matched bedrock, and both carried loot tables
      yielded items
EXIT:0
```

Fail-capable legs: the same leg on the **unmodded control game** ends
`FAIL: the registered dimension did not answer … Unknown dimension` + `EXIT:1`;
`SELFTEST=1` (invert the dimension assertion) ends
`FAIL: SELFTEST: the dimension answered` + `EXIT:1`; `TAG_SELFTEST=1` ends
`FAIL: TAG_SELFTEST: the tag matched` + `EXIT:1`; `CITY_SELFTEST=1` ends
`FAIL: CITY_SELFTEST: the generator authored 136 slab(s); the inverted assertion
expected 0` + `EXIT:1`; `BUILDING_SELFTEST=1` ends
`FAIL: BUILDING_SELFTEST: the building authored 4 bookshelf(s); the inverted
assertion expected 0` + `EXIT:1`; `RAILS_SELFTEST=1` ends
`FAIL: RAILS_SELFTEST: the rail part authored 48 rail(s); the inverted assertion
expected 0` + `EXIT:1`; `BEND_SELFTEST=1` ends
`FAIL: BEND_SELFTEST: the bend authored 10 north_south rail(s); the inverted
assertion expected 0` + `EXIT:1`; `SPLIT_SELFTEST=1` ends
`FAIL: SPLIT_SELFTEST: the split authored 1 north_east rail(s); the inverted
assertion expected 0` + `EXIT:1`; `DOWN2_SELFTEST=1` ends
`FAIL: DOWN2_SELFTEST: the descent authored 21 ascending_east rail(s); the
inverted assertion expected 0` + `EXIT:1`; `DOWN1_SELFTEST=1` ends
`FAIL: DOWN1_SELFTEST: the first descent authored 30 iron-bar(s); the inverted
assertion expected 0` + `EXIT:1`; `BUILDING12_SELFTEST=1` ends
`FAIL: BUILDING12_SELFTEST: the part authored 3 quartz block(s); the inverted
assertion expected 0` + `EXIT:1`; `CENTER001_SELFTEST=1` ends
`FAIL: CENTER001_SELFTEST: the part authored 12 quartz staircase(s); the inverted
assertion expected 0` + `EXIT:1`; `SHOPPING1_SELFTEST=1` ends
`FAIL: SHOPPING1_SELFTEST: the part authored 18 cobblestone wall(s); the inverted
assertion expected 0` + `EXIT:1`; `STAIRS_SELFTEST=1` ends
`FAIL: STAIRS_SELFTEST: the part authored 28 stone stair(s); the inverted
assertion expected 0` + `EXIT:1`; `STAIRSBIG_SELFTEST=1` ends
`FAIL: STAIRSBIG_SELFTEST: the part authored 42 stone stair(s); the inverted
assertion expected 0` + `EXIT:1`; `BUILDING13_SELFTEST=1` ends
`FAIL: BUILDING13_SELFTEST: the part authored 168 water block(s); the inverted
assertion expected 0` + `EXIT:1`; `CENTER002_SELFTEST=1` ends
`FAIL: CENTER002_SELFTEST: the part authored 2 chest block(s); the inverted
assertion expected 0` + `EXIT:1`; `LIBRARY1002_SELFTEST=1` ends
`FAIL: LIBRARY1002_SELFTEST: the part authored 6 oak-fence block(s); the inverted
assertion expected 0` + `EXIT:1`; `RAILDUNGEON1_SELFTEST=1` ends
`FAIL: RAILDUNGEON1_SELFTEST: the part authored 17 iron block(s); the inverted
assertion expected 0` + `EXIT:1`; `RAILDUNGEON2_SELFTEST=1` ends
`FAIL: RAILDUNGEON2_SELFTEST: the part authored 3 iron block(s); the inverted
assertion expected 0` + `EXIT:1`; `RAILEND_SELFTEST=1` ends
`FAIL: RAILEND_SELFTEST: the part authored 36 rail(s); the inverted assertion
expected 0` + `EXIT:1`. The pre-fix loot counterfactual
(`Dropped 0 items`) is preserved in `the_lost_cities/loot-probe.log`.
Logs: `ports/_shared/evidence/the_lost_cities-e2e/e2e{,-control,-selftest,-tag-selftest,-city-selftest,-building-selftest,-rails-selftest,-bend-selftest,-split-selftest,-down2-selftest,-down1-selftest,-building12-selftest,-center001-selftest,-shopping1-selftest,-stairs-selftest,-stairsbig-selftest,-building13-selftest,-center002-selftest,-library1002-selftest,-raildungeon1-selftest,-raildungeon2-selftest,-railend-selftest}.log`;
the 0.1.2 logs are retired to `retired-0.1.2/`.


## Next slice

**Family:** decode `parts/street_all.json`, the one-layer all-directions
street sibling of the decoded `street_straight`/`street_bend`/`street_end`/
`street_t` (its `S`/`b` chars are the street palette's again). Measured from
the cached jar before this proposal (jar sha `666cd25d…`, re-measured
2026-12-10): **478 B**, sha256
`7844aaac310ee17773acf98136c06b763e99a3458c8d55fedd4494534c63c239`;
`xsize: 16`, `zsize: 16`, no `refpalette`, **1 slice**, 256 non-space cells.
Exact census: `S` 192, `b` 64. Both chars are already carried verbatim by
`STREET_PALETTE_JSON`, so this slice adds **only the part bytes**: no new
palette entry, decoder form, SDK API or manifest key. Red first: a
`street_all_tests` module whose 1-layer/256-cell shape assertion and 192-cell
double-slab assertion reference the missing `STREET_ALL_PART_JSON` must fail
to compile.

**Gap line:** the coverage table above, *"25 parts decoded / 182
`blocked(no-city-data-decoder)` … the other 182 parts and all
buildings/palettes/multibuildings have no decoder"*. The new slice moves the
count to 26 / 181 (207 part JSON files measured in the jar).

**Tier fit:** `deep` worldgen; the registrar/`ChunkAccess` surface and the
generic decoder are proven by slices 2–27. Lay the part at y=35
(`STREETALL_BASE_Y`, one layer spanning y=35..35), the free band between the
street T (y=34..34) and the rail bend (y=36..41); bands stay disjoint.
Its `S` cells write the same double-slab id the street writes at y=90
(already cleared by the city leg), so the assertion is a count in a disjoint
height band.

**Concrete `ctl` assertion:** run
`ctl command "execute in lostcities:lostcity run fill 0 35 0 16 35 16 minecraft:air replace minecraft:smooth_stone_slab"`
and assert a parsed count of exactly **208** — 192 in-chunk `S` cells plus
**8** picked up by the inclusive 17x17 window from local x=0 and **8** from
local z=0 (the corner cell is `b`; byte-derived by simulating the window
over the part as slice 27 did; re-derive in the gate log before coding).
Read one `S` cell back with
`ctl command "execute in lostcities:lostcity run execute if block 4 35 0 minecraft:smooth_stone_slab[type=double]"`
(`Test passed`, first `S` cell at dy=0 → y=35). Repeat the fill on the
vanilla-noise Overworld control and assert `No blocks were filled`, then
`STREETALL_SELFTEST=1` inverts the count and ends `EXIT:1`. The 0.1.26
default and inverted legs stay green.
