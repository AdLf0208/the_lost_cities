# The Lost Cities — a Horizon 26.3 port

> Generate cities all over the world. Upstream: **McJty**,
> <https://github.com/McJtyMods/LostCities> (MIT).
> The cached artefact is The Lost Cities `26.3-12.0.2` for NeoForge.

This is a **clean-room Rust rewrite** of The Lost Cities for Horizon (Minecraft
Java 26.3), pinned to SDK `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` and
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. It is a first
publication at version **0.1.0**; the city-generator slice shipped as **0.1.1**, the
second multi-layer building part as **0.1.2**, the horizontal rail line as **0.1.3**,
the rail bend as **0.1.4**, the three-way rail split as **0.1.5**, the
eighteen-layer rail descent as **0.1.6**, the twelve-layer first rail descent
as **0.1.7**, the second six-layer building part as **0.1.8**, the six-layer
city centre as **0.1.9**, the six-layer shopping-open front as **0.1.10**, the
seven-layer stone stair as **0.1.11**, the seven-layer large stone stair as
**0.1.12**, the third six-layer building part as **0.1.13** and the second
six-layer city centre as **0.1.14**, the six-layer library part as **0.1.15**
and the six-layer rail-dungeon part as **0.1.16**, the second six-layer
rail-dungeon part as **0.1.17**, the six-layer rail end cap as **0.1.18**,
the six-layer vertical rail as **0.1.19**, the six-layer water-filled vertical
rail as **0.1.20**, the Rule 4/3/7 fix as **0.1.21**, and the six-layer
water-filled horizontal rail as **0.1.22**, the two-layer station part as
**0.1.23**, the one-layer street-bend part as **0.1.24**, and the
one-layer street-end part as **0.1.25**, and the
one-layer street-T part as **0.1.26**, re-cut to pin `7ec3f5b` as **0.1.27** (no behaviour change),
the one-layer street-all part as **0.1.28**, the six-layer fourth
building part as **0.1.29**, the six-layer fifth building part as **0.1.30**,
the six-layer sixth building part as **0.1.31**, the six-layer seventh
building part as **0.1.32**, the six-layer eighth building part as **0.1.33**, the six-layer ninth
building part as **0.1.34**, the second building family's first part as
**0.1.35**, the second building family's second part as **0.1.36**, the
second building family's third part as **0.1.37**, and the second building
family's fourth part as **0.1.38**, and the third building family's first
part as **0.1.39**, and the third building family's second part as **0.1.40**,
the third building family's third part as **0.1.41**, the third building
family's fourth part as **0.1.42**, and the fourth building family's first
part as **0.1.43**, the fourth building family's second part as
**0.1.44**, and the fourth building family's third part as **0.1.45**,
and the fourth building family's fourth part as **0.1.46**, and the
fifth building family's first part as **0.1.47**, and the fifth building
family's second part as **0.1.48**, and the fifth building family's third
part as **0.1.49**, and the fifth building family's fourth part as **0.1.50**,
and the third city-centre variant as **0.1.51**, and the second centre
family's first part as **0.1.52**, and the second centre family's second part
as **0.1.53**, and the third centre family's first part as **0.1.54**, and the
third centre family's second part as **0.1.55**, and the third centre
family's third part as **0.1.56**, and the third centre family's fourth part
as **0.1.57**, the fourth centre family's first part as **0.1.58**, the
second library part as **0.1.59**, and the third library part as **0.1.60**.

## What this version implements

- Carries the mod's five authored block tags (`lostcities:lights`, `notbreakable`,
  `foliage`, `needspoi`, `rotatable`) verbatim from the jar. The sixth jar tag,
  `lostcities:easybreakable`, is a table generated from Minecraft's built-in
  registry (upstream datagen: every block whose destroy speed is < 0.6), so it
  is omitted since 0.1.21: deriving it at data load was measured impossible at
  this pin (destroy-speed reads answer `None` during `data_pack_files`), and
  the archive contains no generated table
  (`blocked(no-block-metadata-at-data-load)` in `notes.md`).
- Carries the two chest loot tables (`lostcitychest`, `raildungeonchest`) and the
  `en_us.json` language file. The loot tables need one 26.3 entry-type fix
  (`"item"` → `"minecraft:item"`), recorded under *Upstream defects fixed* in
  `notes.md`; both yield 3–4 items in game.
- Registers the **`lostcities:lostcity` dimension** from the jar's
  `dimension_type/lostcity.json` values through `Registrar::register_dimension`
  (min_y 0, height 256, ambient light 0, the jar's sky/fog/cloud colours and
  spawn rules). The jar's dimension namespace is declared in the manifest's
  `namespaces` so the carried tags load.
- **A deterministic city chunk generator** (0.1.1): the dimension's generator
  id is `lostcities:lostcity`, registered with `Registrar::register_chunk_generator`.
  A clean-room JSON decoder in `src/runtime.rs` reads the jar's
  `parts/street_straight.json` with its `S`/`b` palette entries, and
  `build_terrain` lays that 16x16 part across the level at y=90 with no vanilla
  stages. Registering a chunk generator needs no `[native] level_reset` manifest
  key: that key is only for resetting vanilla levels, which this port does not
  do (R11 gate passes — see `notes.md`).
- **A second, six-layer building part** (0.1.2): `parts/building1_1.json`
  (16x16, six slices) is decoded with a merged palette copied from
  `bricks_standard`, `common`, `glass_full` and `glass_side_variant_bricks` — the
  groups `styles/standard.json` selects together — and laid at y=72. Its `#`
  char is a `{"variant":"stonebrick"}` entry resolved through the jar's
  `variants/stonebrick.json`, and `@` uses the jar's `frompalette` form. The
  decoder now handles `variant`, `frompalette`, weighted `blocks` and multi-layer
  bounds; no new SDK API or manifest key is used.
- **A third, six-layer horizontal rail line** (0.1.3): `parts/rails_horizontal.json`
  (16x16, six slices, non-space chars `T`/`e`/`f`/`g`/`y`/`~`) is decoded with a
  palette carried verbatim from `palettes/rails.json` (all twelve rail entries),
  `y` from `palettes/default.json` (a `variant: stonebrick`) and `T`/`g`/`~`/space
  from `palettes/common.json`, and laid at y=54. The artefact's `e` is
  `minecraft:rail[shape=east_west]` and its `f` is
  `minecraft:powered_rail[powered=true,shape=east_west]`; the brief's illustrative
  ids were wrong and were not used. The in-game assertion fill-replaces
  `minecraft:rail` at y=50..64, where vanilla noise fills nothing.
- **A fourth, six-layer rail bend** (0.1.4): `parts/rails_bend.json`
  (16x16, six slices, `refpalette: "rails"`) is decoded with the same verbatim
  `palettes/rails.json` entries and laid at y=36. Its `k`/`r`/`s`/`m` chars
  resolve to `minecraft:rail[shape=north_south]`, `rail[shape=north_west]`,
  `rail[shape=south_west]` and `powered_rail[powered=true,shape=north_south]`
  — rail shapes no other decoded part writes. The in-game assertion fill-replaces
  `rail[shape=north_south]` at y=30..44, where vanilla noise fills nothing.
  This time the brief's example ids matched the artefact; they were checked
  against the jar before the carry.

- **A fifth, six-layer three-way rail split** (0.1.5): `parts/rails_3split.json`
   (16x16, six slices, `refpalette: "rails"`, embedded byte-identically from the
   cached jar, sha256 `b0c8bd61…`) is decoded with the same verbatim
   `palettes/rails.json` entries and laid at y=18. Its `n`/`q` chars resolve to
   `minecraft:rail[shape=north_east]` and `rail[shape=south_east]` — the two rail
   shapes none of the other four decoded parts writes. The in-game assertion
   fill-replaces `rail[shape=north_east]` at y=12..26, where vanilla noise fills
   nothing. No new decoder form, SDK API or manifest key was needed.

- **A sixth, eighteen-layer rail descent** (0.1.6): `parts/rails_down2.json`
   (16x16, **18 slices**, `refpalette: "rails"`, embedded byte-identically from
   the cached jar, sha256 `f2f6eba…`) is decoded with the same verbatim
   `palettes/rails.json` entries and laid at y=4. Its `j`/`i` chars resolve to
   `minecraft:rail[shape=ascending_east]` and
   `minecraft:powered_rail[powered=true,shape=ascending_east]` — shapes none of
   the other five decoded parts writes. The in-game assertion fill-replaces
   `rail[shape=ascending_east]` at y=0..24, where vanilla noise fills nothing.
   The decoder's layer bound is generic, so no new decoder form, SDK API or
   manifest key was needed.

- **A seventh, twelve-layer first rail descent** (0.1.7): `parts/rails_down1.json`
    (16x16, **12 slices**, 911 non-space cells, `refpalette: "rails"`, embedded
    byte-identically from the cached jar, sha256 `822a38fa…`) is decoded with a
    merged palette that adds the two `palettes/default.json` entries absent from
    the rail palette — `:` → `minecraft:iron_bars` and `_` →
    `minecraft:smooth_stone_slab[type=bottom]` — carried verbatim. It is laid at
    y=100..111, above the street, since min_y=0 leaves no room below the 18-layer
    descent's y=4..21. Iron bars are written by no other decoded part (their
    palettes only name it as a `damaged` field, which the decoder does not place),
    so the in-game assertion fill-replaces `minecraft:iron_bars` at y=96..112;
    vanilla noise fills nothing. No new decoder form, SDK API or manifest key.

- **An eighth, six-layer second building** (0.1.8): `parts/building1_2.json`
    (16x16, six slices, 998 non-space cells, embedded byte-identically from the
    cached jar, sha256 `b2130f36…`) is decoded with a merged palette that adds
    the two `palettes/default.json` entries absent from the building palette —
    `Q` → `minecraft:quartz_block` and `:` → `minecraft:iron_bars` — carried
    verbatim. It is laid at y=116..121, above the first descent. Quartz is
    written by no other decoded part, so the in-game assertion fill-replaces
    `minecraft:quartz_block` at y=112..122; vanilla noise fills nothing. No new
    decoder form, SDK API or manifest key.

- **A ninth, six-layer city centre** (0.1.9): `parts/center00_1.json`
    (16x16, six slices, 680 non-space cells, embedded byte-identically from the
    cached jar, sha256 `5ade2e79…`) is decoded with a merged palette that adds
    three `palettes/default.json` entries to the standard building groups —
    `Q` → `minecraft:quartz_block`, `S` → `minecraft:smooth_stone_slab[type=double]`
    and the one new `)` → `minecraft:quartz_stairs[facing=south,half=bottom,
    shape=straight]`, all carried verbatim. It is laid at y=128..133, above the
    second building. Quartz stairs are written by no other decoded part, so the
    in-game assertion fill-replaces `minecraft:quartz_stairs` at y=124..134;
    vanilla noise fills nothing. The part is embedded as an escaped string
    literal because each brick row begins `"#`, which would close a raw
    `r#"..."#` string. No new decoder form, SDK API or manifest key.

- **A tenth, six-layer shopping-open front** (0.1.10): `parts/shopping_open01_1.json`
    (16x16, six slices, 12 non-space cells, embedded byte-identically from the
    cached jar, sha256 `c16f5ff…`) is decoded with a palette carrying the single
    `w` → `minecraft:cobblestone_wall` entry copied verbatim from
    `palettes/default.json`. Its private `meta` key is ignored by the decoder like
    any other unknown key. It is laid at y=140..145, above the city centre.
    Cobblestone walls are written by no other decoded part, so the in-game
    assertion fill-replaces `minecraft:cobblestone_wall` at y=136..150; vanilla
    noise fills nothing. No new decoder form, SDK API or manifest key.

## What it does **not** implement

- **An eleventh, seven-layer stone stair** (0.1.11): `parts/stairsnormal.json`
  (6x11, seven slices, 138 non-space cells: `x` 102, `/` 24, `_` 12, embedded
  byte-identically from the jar, sha256 `c6d17e44…`) is decoded with a palette
  carrying three `palettes/default.json` entries verbatim — `x` is the jar's
  `variant: stonebrick` entry, `_` the bottom smooth-stone slab and the one new
  `/` → `minecraft:stone_stairs[facing=west,half=bottom,shape=straight]`. It is
  laid at y=152..158, above the shopping front. Stone stairs are written by no
  other decoded part, so the in-game assertion fill-replaces
  `minecraft:stone_stairs` at y=152..158; vanilla noise fills nothing. The
  generic decoder bounds already validate a non-16 footprint, so no new decoder
  form, SDK API or manifest key was needed.

- **A twelfth, seven-layer large stone stair** (0.1.12): `parts/stairsbig.json`
  (6x12, seven slices, 180 non-space cells: `x` 132, `/` 36, `_` 12, embedded
  byte-identically from the jar, sha256 `ae9dc82a…`) is decoded against the
  **same verbatim `STAIRSNORMAL_PALETTE_JSON`** — all three chars were already
  declared by the earlier stair part, so only the part bytes are new. It is laid
  at y=164..170, above the first stair. Because it shares the
  `minecraft:stone_stairs` id, the in-game assertion fill-replaces that id in
  the **disjoint** y=164..170 band (36 `/` cells, versus 24 in the earlier
  part's y=152..158 band); vanilla noise fills nothing. No new decoder form,
  SDK API or manifest key was needed.

- **A thirteenth, six-layer third building part** (0.1.13):
  `parts/building1_3.json` (16x16, six slices, 1,206 non-space cells: `#` 784,
  `a` 186, `W` 168, `:` 30, `@` 24, `l` 6, `L` 3, `F` 2, `1` 2, `T` 1, embedded
  byte-identically from the jar, sha256 `93cd0a5b…`) is decoded against a merged
  palette that adds one entry copied from `palettes/common.json`, `W` →
  `minecraft:water`, to the already-carried building palette. It is laid at
  y=176..181, above the large stair. Water is placed by no other decoded part,
  so the in-game assertion fill-replaces `minecraft:water` at y=176..181, with
  the vanilla-noise Overworld as control. No new decoder form, SDK API or
  manifest key was needed.

- **A fourteenth, six-layer second city centre** (0.1.14):
  `parts/center00_2.json` (16x16, six slices, 771 non-space cells: `#` 420,
  `a` 126, `Q` 107, `S` 97, `)` 12, `1` 5, `C` 2, `4` 1, `T` 1, embedded
  byte-identically from the jar, sha256 `3fdc948a…`) is decoded against a merged
  palette that adds two entries copied verbatim from `palettes/common.json`:
  `C` → `minecraft:chest[facing=north]` (its `loot` field ignored like `mob`)
  and `4` → `minecraft:spawner` (the block id already placed by `1`). It is laid
  at y=188..193, above the third building. A chest is placed by no other decoded
  part, so the in-game assertion fill-replaces `minecraft:chest` at y=188..193,
  with the vanilla-noise Overworld as control and `CENTER002_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key was needed.

- **A fifteenth, six-layer library** (0.1.15):
  `parts/library10_2.json` (16x16, six slices, 680 non-space cells: `#` 361,
  `Q` 144, `a` 75, `S` 56, `L` 30, `-` 6, `.` 6, `T` 2, embedded
  byte-identically from the jar, sha256 `e52c4556…`) is decoded against a merged
  palette that adds two entries copied verbatim from `palettes/common.json`:
  `.` → `minecraft:oak_fence` and `-` → `minecraft:oak_pressure_plate`. It is
  laid at y=200..205, above the second city centre. Neither block is placed by
  any other decoded part, so the in-game assertion fill-replaces both ids at
  y=200..205 (with a property-exact fence read-back at (5,201,7)), with the
  vanilla-noise Overworld as control and `LIBRARY1002_SELFTEST=1` inverting the
  fence count. No new decoder form, SDK API or manifest key was needed.

- **A sixteenth, six-layer rail-dungeon part** (0.1.16):
  `parts/rail_dungeon1.json` (16x16, six slices, 1,536 non-space cells: `y` 1127,
  `~` 382, `!` 17, `C` 4, `1` 3, `4` 3, embedded byte-identically from the jar,
  sha256 `1216e334…`) is decoded against the carried centre palette plus the
  part's `refpalette: rails` `y`/`~` entries and one new weighted entry copied
  verbatim from `palettes/common.json`: `!` → diamond 15 / gold 20 / emerald
  15 / iron 1000, which the decoder resolves deterministically to
  `minecraft:iron_block`. It is laid at y=212..217, above the library. Iron
  blocks are placed by no other decoded part, so the in-game assertion
  fill-replaces `minecraft:iron_block` at y=212..217 with a property-exact
  read-back at (10,214,6), the vanilla-noise Overworld as control and
  `RAILDUNGEON1_SELFTEST=1` inverting the count. No new decoder form, SDK API
  or manifest key was needed.

- **A seventeenth, six-layer second rail-dungeon part** (0.1.17):
   `parts/rail_dungeon2.json` (16x16, six slices, 1,536 non-space cells: `y` 1148,
   `~` 380, `1` 3, `!` 3, `F` 2, embedded byte-identically from the jar,
   sha256 `6b5081f1…`) uses the same merged rail-dungeon palette as 0.1.16 — its
   `y`/`~` come from `refpalette: rails`, its `1`/`F`/`!` from the verbatim
   `palettes/common.json` entries (spawner; the weighted furniture list resolving
   to `minecraft:cobweb`; the weighted treasure list resolving deterministically
   to `minecraft:iron_block`) — so no new id or palette entry is introduced. The
   three `!` cells at (9,2,8)/(9,2,9)/(9,2,10) resolve to iron blocks. It is laid
   at y=224..229, a band disjoint from the first dungeon's y=212..217; the
   in-game assertion fill-replaces `minecraft:iron_block` there and requires
   exactly **3** blocks (versus 17 in the lower band, already cleared by the
   earlier leg), with a property-exact read-back at (9,226,8), the vanilla-noise
   Overworld as control and `RAILDUNGEON2_SELFTEST=1` inverting the count. No new
   decoder form, SDK API or manifest key was needed.

- **An eighteenth, six-layer rail end cap** (0.1.18):
  `parts/rails_horizontal_end.json` (16x16, six slices, 942 non-space cells: `y` 589,
  `~` 314, `e` 33, `f` 3, `g` 2, `T` 1, embedded byte-identically from the jar,
  sha256 `6e302fa0…`) uses the **same verbatim `RAILS_PALETTE_JSON`** as the
  lower rail line — all six of its chars are already carried, so no new id or
  palette entry is introduced. It is laid at y=236..241, a band disjoint from
  the horizontal line's y=54..59; the in-game assertion fill-replaces
  `minecraft:rail` there and requires exactly **36** blocks (33 in-chunk `e`
  cells plus 3 from the inclusive 17x17 fill window's x=16 rim, calibrated
  against the lower line's 48 = 45 + 3), with a property-exact read-back at
  (0,237,5), the vanilla-noise Overworld as control and `RAILEND_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key was needed.

- **A nineteenth, six-layer vertical rail** (0.1.19):
  `parts/rails_vertical.json` (16x16, six slices, 480 non-space cells: `y` 318,
  `~` 143, `k` 15, `g` 2, `m` 1, `T` 1, embedded byte-identically from the jar,
  sha256 `2390fcb9…`) uses the **same verbatim `RAILS_PALETTE_JSON`** as the
  horizontal parts — all six chars are already carried, so no new id or palette
  entry is introduced. It is laid at y=248..253, the last sealed band above the
  end cap; the in-game assertion fill-replaces
  `minecraft:rail[shape=north_south]` there and requires exactly **16** blocks
  (15 in-chunk `k` cells plus 1 from the inclusive 17x17 fill window's z=16 rim
  of chunk (0,1), since every `k` cell is at local x=8), with a property-exact
  read-back at (8,249,0), the vanilla-noise Overworld as control and
  `RAILVERT_SELFTEST=1` inverting the count. Its in-game leg is currently
  `blocked(in-game-green: launcher-sdk-assets)` — the unit and package gates are
  green but the launcher cannot fetch the pinned mod tools upstream.
  No new decoder form, SDK API or manifest key was needed.

- **A twentieth, six-layer water-filled vertical rail** (0.1.20):
  `parts/rails_vertical_water.json` (16x16, six slices, 480 non-space cells:
  `+` 80, `y` 238, `~` 143, `k` 15, `g` 2, `m` 1, `T` 1, embedded
  byte-identically from the jar, sha256 `7e2f949d…`) adds the one verbatim
  `palettes/glass_full.json` entry `+` → `minecraft:glass` on a merged palette;
  the shared rail palette is untouched. It is laid at y=242..247, between the
  end cap and the vertical rail; its in-game leg was re-verified on pin
  `11cd443` (85 glass blocks in the inclusive window).

- **A twenty-first, six-layer water-filled horizontal rail** (0.1.22):
  `parts/rails_horizontal_water.json` (16x16, six slices, 864 non-space cells:
  `+` 144, `y` 334, `~` 336, `e` 45, `f` 3, `g` 2, embedded byte-identically
  from the jar, sha256 `f7f9d9c2…`) reuses that merged glass palette verbatim
  as an alias — no new id or palette entry, and the shared rail palette stays
  untouched (a unit test pins both). It is laid at y=24..29, the free band
  between the three-way split (y=18..23) and the rail bend (y=36..41); the
  in-game assertion fill-replaces `minecraft:glass` there and requires exactly
  **153** blocks (144 in-chunk `+` cells plus 9 from the inclusive 17x17
  window's x=16 rim; no `+` sits at local z=0), with a read-back at (0,27,3),
  the vanilla-noise Overworld as control and `RAILHORZWATER_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key was needed.

- **A twenty-second, two-layer station part** (0.1.23):
  `parts/station_open.json` (16x16, two slices, 512 non-space cells:
  `Q` 112, `y` 350, `e` 45, `f` 3, `g` 2, embedded byte-identically from the
  jar, sha256 `43a16559…`) adds the one verbatim `palettes/default.json` entry
  `Q` → `minecraft:quartz_block` on a merged station palette; the shared rail
  palette stays untouched (a unit test pins both, and that the part refuses to
  decode against the shared palette). It is laid at y=30..31, the free band
  between the horizontal-water part (y=24..29) and the rail bend (y=36..41);
  the in-game assertion fill-replaces `minecraft:quartz_block` there and
  requires exactly **119** blocks (112 in-chunk `Q` cells plus 7 from the
  inclusive 17x17 window's x=16 rim; no `Q` sits at local z=0), with a
  read-back at (0,31,1), the vanilla-noise Overworld as control and
  `STATIONOPEN_SELFTEST=1` inverting the count. No new decoder form, SDK API
  or manifest key was needed.

- **A twenty-third, one-layer street-bend part** (0.1.24):
  `parts/street_bend.json` (16x16, one slice, 256 non-space cells:
  `S` 128, `b` 128, embedded byte-identically from the jar, sha256
  `a0dd1fb2…`) reuses the carried street palette verbatim — no new id or
  palette entry. It is laid at y=32, the free band between the station
  part (y=30..31) and the rail bend (y=36..41); the in-game assertion
  fill-replaces `minecraft:smooth_stone_slab` there and requires exactly
  **144** blocks (128 in-chunk `S` cells plus 8 from the inclusive 17x17
  window's x=16 rim and 8 from its z=16 rim; the (0,0) corner is `b`),
  with a read-back at (4,32,0), the vanilla-noise Overworld as control
  and `STREETBEND_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A twenty-fourth, one-layer street-end part** (0.1.25):
  `parts/street_end.json` (16x16, one slice, 256 non-space cells:
  `S` 96, `b` 160, embedded byte-identically from the jar, sha256
  `9c494169…`) reuses the carried street palette verbatim — no new id or
  palette entry. It is laid at y=33, the free band between the street
  bend (y=32..32) and the rail bend (y=36..41); the in-game assertion
  fill-replaces `minecraft:smooth_stone_slab` there and requires exactly
  **104** blocks (96 in-chunk `S` cells plus 8 from the inclusive 17x17
  window's x=16 rim; no `S` at local z=0 and the (0,0) corner is `b`),
  with a read-back at (0,33,4), the vanilla-noise Overworld as control
  and `STREETEND_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A twenty-fifth, one-layer street-T part** (0.1.26):
  `parts/street_t.json` (16x16, one slice, 256 non-space cells:
  `S` 160, `b` 96, embedded byte-identically from the jar, sha256
  `4e9e85c2…`) reuses the carried street palette verbatim — no new id or
  palette entry. It is laid at y=34, the free band between the street
  end (y=33..33) and the rail bend (y=36..41); the in-game assertion
  fill-replaces `minecraft:smooth_stone_slab` there and requires exactly
  **176** blocks (160 in-chunk `S` cells plus 8 from the inclusive 17x17
  window's x=16 rim and 8 from its z=16 rim; the (0,0) corner is `b`),
  with a read-back at (4,34,0), the vanilla-noise Overworld as control
  and `STREETT_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A twenty-sixth, one-layer street-all part** (0.1.28):
  `parts/street_all.json` (16x16, one slice, 256 non-space cells:
  `S` 192, `b` 64, embedded byte-identically from the jar, sha256
  `7844aaac…`) reuses the carried street palette verbatim — no new id or
  palette entry. It is laid at y=35, the free band between the street
  T (y=34..34) and the rail bend (y=36..41); the in-game assertion
  fill-replaces `minecraft:smooth_stone_slab` there and requires exactly
  **208** blocks (192 in-chunk `S` cells plus 8 from the inclusive 17x17
  window's x=16 rim and 8 from its z=16 rim; the (0,0) corner is `b`),
  with a read-back at (4,35,0), the vanilla-noise Overworld as control
  and `STREETALL_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A twenty-seventh, six-layer fourth building part** (0.1.29):
  `parts/building1_4.json` (16x16, six slices, 1,026 non-space cells:
  `#` 843, `a` 147, `@` 24, `l` 6, `F` 3, `T` 1, `1` 2, embedded
  byte-identically from the jar, sha256 `1378ec07…`) reuses the carried
  building1_3 palette verbatim — no new id or palette entry. It is laid
  at y=42, the free band between the rail bend (y=36..41) and the rail
  line (y=54..59); the in-game assertion fill-replaces
  `minecraft:ladder` there and requires exactly **6** blocks (the six
  `l` cells at (7, dy 0..5, 9); no ladder at local x=0/z=0, so the
  inclusive 17x17 window adds no rim), with a read-back at (7,42,9),
  the vanilla-noise Overworld as control and `BUILDING14_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key
  was needed.

- **A twenty-eighth, six-layer fifth building part** (0.1.30):
  `parts/building1_5.json` (16x16, six slices, 1,016 non-space cells:
  `#` 815, `X` 6, `a` 144, `@` 24, `Q` 12, `l` 6, `L` 4, `1` 2, `C` 1,
  `F` 1, `T` 1, embedded byte-identically from the jar, sha256
  `f552e53e…`). Its two chars outside the carried building1_3 palette
  are merged into a new palette without touching the shared one: `X`
  from the standard style's `bricks_standard` palette
  (`minecraft:infested_stone_bricks`; the Java generator picks one of
  four bricks palettes at random, the port keeps the standard one
  deterministically) and `C` from `palettes/common.json`
  (`minecraft:chest[facing=north]`). It is laid at y=48, the free band
  between the fourth building (y=42..47) and the rail line (y=54..59);
  the in-game assertion fill-replaces `minecraft:chest` there and
  requires exactly **1** block (the one `C` cell at (7, dy 1, 11); no
  chest at local x=0/z=0, so the inclusive 17x17 window adds no rim),
  with a read-back at (7,49,11), the vanilla-noise Overworld as control
  and `BUILDING15_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A twenty-ninth, six-layer sixth building part** (0.1.31):
  `parts/building1_6.json` (16x16, six slices, 1,021 non-space cells:
  `#` 843, `a` 144, `@` 24, `l` 6, `T` 2, `F` 1, `:` 1, embedded
  byte-identically from the jar, sha256 `543942fa…`) reuses the carried
  building1_3 palette verbatim — no new id or palette entry. It is laid
  at y=60, the free band between the rail line (y=54..59) and the first
  building (y=72..77); the in-game assertion fill-replaces
  `minecraft:ladder` there and requires exactly **6** blocks (the six
  `l` cells at (7, dy 0..5, 9); no ladder at local x=0/z=0, so the
  inclusive 17x17 window adds no rim), with a read-back at (7,60,9),
  the vanilla-noise Overworld as control and `BUILDING16_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key
  was needed.

- **A thirtieth, six-layer seventh building part** (0.1.32):
  `parts/building1_7.json` (16x16, six slices, 1,028 non-space cells:
  `#` 848, `a` 144, `@` 24, `L` 4, `l` 6, `F` 1, `T` 1, embedded
  byte-identically from the jar, sha256 `4b783c33…`) reuses the carried
  building1_3 palette verbatim — no new id or palette entry. It is laid
  at y=66, the free band between the sixth building (y=60..65) and the
  first building (y=72..77); the in-game assertion fill-replaces
  `minecraft:ladder` there and requires exactly **6** blocks (the six
  `l` cells at (7, dy 0..5, 9); no ladder at local x=0/z=0, so the
  inclusive 17x17 window adds no rim), with a read-back at (7,66,9),
  the vanilla-noise Overworld as control and `BUILDING17_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key
  was needed.

- **A thirty-first, six-layer eighth building part** (0.1.33):
  `parts/building1_8.json` (16x16, six slices, 1,010 non-space cells:
  `#` 777, `a` 144, `Q` 44, `@` 24, `:` 15, `l` 6, embedded
  byte-identically from the jar, sha256 `e60fb19d…`) reuses the carried
  building1_3 palette verbatim — no new id or palette entry. It is laid
  at y=78, the free band between the big building (y=72..77) and the
  street (y=90); the in-game assertion fill-replaces
  `minecraft:iron_bars` there and requires exactly **15** blocks (the
  fifteen `:` cells at (10..14, dy 1..3, 6); no iron-bars cell at local
  x=0/z=0, so the inclusive 17x17 window adds no rim), with a read-back
  at (10,79,6), the vanilla-noise Overworld as control and
  `BUILDING18_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **A thirty-second, six-layer ninth building part** (0.1.34):
  `parts/building1_9.json` (16x16, six slices, 1,036 non-space cells:
  `#` 839, `a` 144, `@` 24, `X` 7, `l` 6, `:` 6, `L` 3, `F` 2, `1` 2,
  `T` 2, `C` 1, embedded byte-identically from the jar, sha256
  `403753e5…`) reuses the merged building1_5 palette by alias — `X`
  infested stone bricks and `C` chest are the two chars the carried
  building1_3 palette does not declare, and no shared palette changes.
  It is laid at y=84, the free band between the eighth building
  (y=78..83) and the street (y=90); the in-game assertion fill-replaces
  `minecraft:infested_stone_bricks` there and requires exactly **7**
  blocks (seven `X` cells at dy 0..1; no `X` cell at local x=0/z=0, so
  the inclusive 17x17 window adds no rim), with a read-back at
  (4,84,10), the vanilla-noise Overworld as control and
  `BUILDING19_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **The second building family's first part** (0.1.35):
  `parts/building2_1.json` (16x16, six slices, 960 non-space cells:
  `#` 834, `a` 80, `$` 40, `l` 6, embedded byte-identically from the jar,
  sha256 `6756bbfc…`) carries the one `$` char no carried palette declares:
  the jar's `palettes/bricks_standard.json` says
  `minecraft:smooth_stone_slab[type=double]`, copied verbatim into a new
  four-entry merged palette while every shared palette stays untouched.
  It is laid at y=122, the free band between the second building
  (y=116..121) and the first city centre (y=128..133); the in-game
  assertion fill-replaces `minecraft:smooth_stone_slab` there and requires
  exactly **60** blocks (the forty `$` cells are slice 0's border ring:
  10 at local x=0 and 10 at local z=0 with no corner, so the inclusive
  17x17 window adds 10+10), with a read-back at (1,122,0), the
  vanilla-noise Overworld as control and `BUILDING21_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key was
  needed.

- **The second building family's second part** (0.1.36):
  `parts/building2_2.json` (16x16, six slices, 1,014 non-space cells:
  `#` 880, `a` 80, `$` 40, `l` 6, `F` 4, `1` 2, `C` 1, `T` 1, embedded
  byte-identically from the jar, sha256 `2a9651eb…`) merges the two carried
  palettes by alias: `#`/`a`/`$`/`l` from the second family's merged palette
  and `F`/`1`/`C`/`T` from the merged building1_5 palette, each entry copied
  verbatim and declared once, every shared palette untouched. It is laid at
  y=134, the free band between the first city centre (y=128..133) and the
  shopping-open front (y=140..145); the in-game assertion fill-replaces
  `minecraft:smooth_stone_slab` there and requires exactly **60** blocks
  (the forty `$` cells are slice 0's border ring: 10 at local x=0 and 10 at
  local z=0 with no corner, so the inclusive 17x17 window adds 10+10), with
  a read-back at (1,134,0), the vanilla-noise Overworld as control and
  `BUILDING22_SELFTEST=1` inverting the count. No new decoder form, SDK API
  or manifest key was needed.

- **The second building family's third part** (0.1.37):
  `parts/building2_3.json` (16x16, six slices, 1,025 non-space cells:
  `#` 886, `a` 83, `$` 40, `l` 6, `1` 2, `C` 1, `F` 2, `L` 3, `T` 2, embedded
  byte-identically from the jar, sha256 `399c89fc…`) extends the merged
  palette by alias with `L` (`minecraft:bookshelf`) from the merged
  building1_5 palette while `#`/`a`/`$`/`l` come from the second family's
  merged palette, each entry copied verbatim and declared once, every shared
  palette untouched. It is laid at y=146, the free band between the
  shopping-open front (y=140..145) and the stone stair (y=152..158); the
  in-game assertion fill-replaces `minecraft:smooth_stone_slab` there and
  requires exactly **60** blocks (the forty `$` cells are slice 0's border
  ring: 10 at local x=0 and 10 at local z=0 with no corner, so the inclusive
  17x17 window adds 10+10), with a read-back at (1,146,0), the vanilla-noise
  Overworld as control and `BUILDING23_SELFTEST=1` inverting the count. No
  new decoder form, SDK API or manifest key was needed.

- **The second building family's fourth part** (0.1.38):
  `parts/building2_4.json` (16x16, six slices, 1,009 non-space cells:
  `#` 850, `a` 80, `$` 40, `l` 6, `*` 2, `1` 2, `:` 26, `F` 2, `T` 1, embedded
  byte-identically from the jar, sha256 `8f7a5f24…`) extends the merged
  palette by alias with `*` (`minecraft:potted_cactus`) and `:`
  (`minecraft:iron_bars`) from the merged building1_5 palette while
  `#`/`a`/`$`/`l` come from the second family's merged palette, each entry
  copied verbatim and declared once, every shared palette untouched. It is
  laid at y=206, the free band between the library (y=200..205) and the
  first rail dungeon (y=212..217); the in-game assertion fill-replaces
  `minecraft:smooth_stone_slab` there and requires exactly **60** blocks
  (the forty `$` cells are slice 0's border ring: 10 at local x=0 and 10 at
  local z=0 with no corner, so the inclusive 17x17 window adds 10+10), with
  a read-back at (1,206,0), the vanilla-noise Overworld as control and
  `BUILDING24_SELFTEST=1` inverting the count. No new decoder form, SDK API
  or manifest key was needed.

- **The third building family's first part** (0.1.39):
  `parts/building3_1.json` (16x16, six slices, 925 non-space cells:
  `#` 846, `a` 72, `l` 6, `T` 1, embedded byte-identically from the jar,
  sha256 `9237b1e0…`) merges `#`/`a`/`l` from the second family's merged
  palette and `T` (`minecraft:wall_torch[facing=north]`) from the merged
  building1_5 palette, each entry copied verbatim and declared once, every
  shared palette untouched. It is laid at y=218, the free band between the
  two rail dungeons (y=212..217 and y=224..229); the in-game assertion
  fill-replaces `minecraft:ladder` there and requires exactly **6** blocks
  (the six `l` cells are the column (7, dy 0..5, 9), none on the rim, so the
  inclusive 17x17 window adds nothing), with a read-back at (7,218,9), the
  vanilla-noise Overworld as control and `BUILDING31_SELFTEST=1` inverting
  the count. No new decoder form, SDK API or manifest key was needed.

- **The third building family's second part** (0.1.40):
  `parts/building3_2.json` (16x16, six slices, 977 non-space cells:
  `#` 877, `a` 72, `:` 18, `l` 6, `1` 2, `F` 1, `T` 1, embedded byte-identically
  from the jar, sha256 `ca2d07e3…`) merges `#`/`a`/`l` from the second family's
  merged palette and `:`/`1`/`F`/`T` from the merged building1_5 palette, each
  entry copied verbatim and declared once, every shared palette untouched. It
  is laid at y=230, the first free band above the second rail dungeon
  (y=224..229) and below the rail end cap (y=236..241); the in-game assertion
  fill-replaces `minecraft:ladder` there and requires exactly **6** blocks
  (the six `l` cells are the column (7, dy 0..5, 9), none on the rim, so the
  inclusive 17x17 window adds nothing), with a read-back at (7,230,9), the
  vanilla-noise Overworld as control and `BUILDING32_SELFTEST=1` inverting
  the count. No new decoder form, SDK API or manifest key was needed.

- **The third building family's third part** (0.1.41):
  `parts/building3_3.json` (16x16, six slices, 971 non-space cells:
  `#` 882, `a` 76, `F` 4, `L` 1, `T` 2, `l` 6, embedded byte-identically
  from the jar, sha256 `4e6332c4…`) merges `#`/`a`/`l` from the second family's
  merged palette and `F`/`L`/`T` from the merged building1_5 palette, each
  entry copied verbatim and declared once, every shared palette untouched. It
  is laid at y=182, the first exactly-six free band re-derived against all
  thirty-eight existing parts (above y=235 only 254..255 remains, two layers);
  the in-game assertion fill-replaces `minecraft:ladder` there and requires
  exactly **6** blocks (the six `l` cells are the column (7, dy 0..5, 9), none
  on the rim, so the inclusive 17x17 window adds nothing), with a read-back at
  (7,182,9), the vanilla-noise Overworld as control and
  `BUILDING33_SELFTEST=1` inverting the count. No new decoder form, SDK API or
  manifest key was needed.

- **The third building family's fourth part** (0.1.42):
  `parts/building3_4.json` (16x16, six slices, 992 non-space cells:
  `#` 903, `a` 72, `1` 2, `l` 6, `F` 2, `C` 1, `T` 2, `%` 4, embedded
  byte-identically from the jar, sha256 `de687789…`) merges `#`/`a`/`l` from
  the second family's merged palette, `1`/`C`/`F`/`T` from the merged
  building1_5 palette, and the new `%` (a weighted cobweb/air entry) verbatim
  from the jar's `palettes/common.json`, each entry copied verbatim and
  declared once, every shared palette untouched. It is laid at y=194, the
  only exactly-six free band left after 182..187 (between the second city
  centre's y=188..193 and the library's y=200..205); the in-game assertion
  fill-replaces `minecraft:ladder` there and requires exactly **6** blocks
  (the six `l` cells are the column (7, dy 0..5, 9), none on the rim, so the
  inclusive 17x17 window adds nothing), with a read-back at (7,194,9), the
  vanilla-noise Overworld as control and `BUILDING34_SELFTEST=1` inverting
  the count. No new decoder form, SDK API or manifest key was needed.

- **The fourth building family's first part** (0.1.43):
  `parts/building4_1.json` (16x16, six slices, 1,012 non-space cells:
  `#` 741, `a` 120, `S` 115, `c` 12, `:` 11, `d` 6, `*` 2, `F` 2, `1` 1,
  `C` 1, `T` 1, embedded byte-identically from the jar, sha256 `71ae1ecc…`)
  merges `#`/`a` from the second family's merged palette, `S` from the street
  palette, `1`/`C`/`F`/`T`/`:`/`*` from the merged building1_5 palette, and the
  new `c`/`d` (stone-brick stairs, south/bottom/straight and
  north/top/straight) verbatim from the jar's `palettes/default.json`, each
  entry copied verbatim and declared once, every shared palette untouched. It
  is laid at y=91, the bottom six layers of the first free run with at least
  six layers (91..99) re-derived against all forty existing parts (no
  exactly-six run remains); the in-game assertion fill-replaces
  `minecraft:stone_brick_stairs` there and requires exactly **18** blocks (the
  twelve `c` + six `d` cells, none on the rim, so the inclusive 17x17 window
  adds nothing), with read-backs at (10,91,13) and (10,92,9), the
  vanilla-noise Overworld as control and `BUILDING41_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fourth building family's second part** (0.1.44):
  `parts/building4_2.json` (16x16, six slices, 993 non-space cells:
  `#` 719, `a` 128, `S` 112, `c` 12, `:` 8, `d` 6, `F` 4, `T` 2, `1` 1,
  `C` 1, embedded byte-identically from the jar, sha256 `4ad3449e…`)
  merges `#`/`a` from the second family's merged palette, `S` from the street
  palette, `1`/`C`/`F`/`T`/`:` from the merged building1_5 palette, and the
  same `c`/`d` (stone-brick stairs, south/bottom/straight and
  north/top/straight) verbatim from the jar's `palettes/default.json`, each
  entry copied verbatim and declared once, every shared palette untouched. The
  full forty-one-part base-y table re-derived at this gate has no free run
  with six layers, so it is laid at y=158, one layer shared with the stair
  part's 152..158 band (whose counted id is `minecraft:stone_stairs`, not the
  stairs this part authors); a full re-simulation of every e2e band shows no
  existing count changes. The in-game assertion fill-replaces
  `minecraft:stone_brick_stairs` there and requires exactly **18** blocks (the
  twelve `c` + six `d` cells, none on the rim, so the inclusive 17x17 window
  adds nothing), with read-backs at (10,158,13) and (10,159,9), the
  vanilla-noise Overworld as control and `BUILDING42_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fourth building family's third part** (0.1.45):
  `parts/building4_3.json` (16x16, six slices, 992 non-space cells:
  `#` 706, `a` 120, `S` 112, `Q` 24, `c` 12, `:` 8, `d` 6, `F` 4, embedded
  byte-identically from the jar, sha256 `155bf779…`)
  merges `#`/`a` from the second family's merged palette, `S` from the street
  palette, `F`/`:` from the merged building1_5 palette, and `Q`/`c`/`d`
  (quartz block; stone-brick stairs, south/bottom/straight and
  north/top/straight) verbatim from the jar's `palettes/default.json`, each
  entry copied verbatim and declared once, every shared palette untouched. The
  full forty-two-part base-y table re-derived at this gate has no free run
  with six layers, so it is laid at y=171, exactly one layer shared with
  building13's 176..181 band (whose counted id is `minecraft:water`, which
  this part does not author, and whose bottom slice authors no stone-brick
  stairs); a full re-simulation of every e2e band shows no existing count
  changes. The in-game assertion fill-replaces
  `minecraft:stone_brick_stairs` there and requires exactly **18** blocks (the
  twelve `c` + six `d` cells, none on the rim, so the inclusive 17x17 window
  adds nothing), with read-backs at (10,171,13) and (10,172,9), the
  vanilla-noise Overworld as control and `BUILDING43_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fourth building family's fourth part** (0.1.46):
  `parts/building4_4.json` (16x16, six slices, 998 non-space cells:
  `#` 707, `a` 120, `S` 112, `:` 38, `c` 12, `d` 6, `F` 2, `T` 1, embedded
  byte-identically from the jar, sha256 `e9ea73e1…`)
  merges `#`/`a` from the second family's merged palette, `S` from the street
  palette, `F`/`:`/`T` from the merged building1_5 palette, and the
  `c`/`d` (stone-brick stairs, south/bottom/straight and
  north/top/straight) verbatim from the jar's `palettes/default.json`, each
  entry copied verbatim and declared once, every shared palette untouched. The
  full forty-three-part base-y table re-derived at this gate has no free run
  with six layers, so it is laid at y=0, two layers shared with the rail
  descent's 4..21 band (whose counted id is `minecraft:rail`, which this part
  does not author); a full re-simulation of every e2e band shows no existing
  count changes. The in-game assertion fill-replaces
  `minecraft:stone_brick_stairs` there and requires exactly **18** blocks (the
  twelve `c` + six `d` cells, none on the rim, so the inclusive 17x17 window
  adds nothing), with read-backs at (10,0,13) and (10,1,9), the
  vanilla-noise Overworld as control and `BUILDING44_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fifth building family's first part** (0.1.47):
  `parts/building5_1.json` (16x16, six slices, 876 non-space cells:
  `#` 724, `a` 72, `=` 24, `_` 24, `D` 6, `K` 6, `l` 6, `L` 4, `T` 4, `F` 2,
  `-` 2, `.` 2, embedded
  byte-identically from the jar, sha256 `3d6162b3…`)
  merges `#`/`a`/`l` from the second family's merged palette, `D`/`F`/`L`/`T`
  from the merged building1_5 palette, `=`/`_` (bottom smooth-stone slabs)
  verbatim from the jar's `palettes/default.json`, and `K`/`-`/`.`
  (weighted poppy/dandelion, oak pressure plate, oak fence) verbatim from the
  jar's `palettes/common.json`, each
  entry copied verbatim and declared once, every shared palette untouched. The
  full forty-four-part base-y table re-derived at this gate has no free run
  with six layers, so it is laid at y=110, two layers shared with the first
  rail descent's 100..111 band (whose counted id is `minecraft:iron_bars`,
  which this part does not author) plus the four free layers 112..115; a full
  re-simulation of every e2e band shows no existing count changes. The in-game
  assertion fill-replaces `minecraft:ladder` there and requires exactly **6**
  blocks (the `l` column (7, dy 0..5, 9), none on the rim, so the inclusive
  17x17 window adds nothing), with read-backs at (7,110,9) and (7,115,9), the
  vanilla-noise Overworld as control and `BUILDING51_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fifth building family's second part** (0.1.48):
  `parts/building5_2.json` (16x16, six slices, 881 non-space cells:
  `#` 748, `a` 72, `=` 24, `_` 24, `l` 6, `F` 4, `T` 3, embedded
  byte-identically from the jar, sha256 `17b1e005…`)
  declares all seven of its chars (`#` `a` `=` `_` `l` `F` `T`) verbatim in
  the carried fifth-family merged palette, so no palette entry is introduced
  and every shared palette stays untouched. The
  full forty-five-part base-y table re-derived at this gate has no free run
  with six layers, so it is laid at y=97, three layers shared with the first
  rail descent's 100..111 band (whose counted id is `minecraft:iron_bars`,
  which this part does not author) plus the three free layers 97..99; a full
  re-simulation of every e2e band shows no existing count changes. The in-game
  assertion fill-replaces `minecraft:ladder` there and requires exactly **6**
  blocks (the `l` column (7, dy 0..5, 9), none on the rim, so the inclusive
  17x17 window adds nothing), with read-backs at (7,97,9) and (7,102,9), the
  vanilla-noise Overworld as control and `BUILDING52_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The fifth building family's third part** (0.1.49):
  `parts/building5_3.json` (16x16, six slices, 900 non-space cells:
  `#` 742, `a` 88, `=` 24, `_` 24, `l` 6, `F` 4, `T` 4, `-` 4, `.` 4,
  embedded byte-identically from the jar, sha256 `8978ef22…`)
  declares all nine of its chars verbatim in the carried fifth-family merged
  palette, so no palette entry is introduced and every shared palette stays
  untouched. The full forty-six-part base-y table re-derived at this gate
  has no free run with six layers, so it is laid at y=250, four layers
  shared with the vertical rail's 248..253 band (whose counted id is a rail,
  which this part does not author) plus the two free layers 254..255; a full
  re-simulation of every e2e band shows no existing count changes, and its
  own ladder window is empty before it. The in-game assertion fill-replaces
  `minecraft:ladder` there and requires exactly **6** blocks (the `l` column
  (7, dy 0..5, 9), none on the rim, so the inclusive 17x17 window adds
  nothing), with read-backs at (7,250,9) and (7,255,9), the vanilla-noise
  Overworld as control and `BUILDING53_SELFTEST=1` inverting the count. No
  new decoder form, SDK API or manifest key was needed.

- **The fifth building family's fourth part** (0.1.50):
  `parts/building5_4.json` (16x16, six slices, 844 non-space cells:
  `#` 714, `a` 72, `=` 24, `_` 24, `l` 6, `T` 4,
  embedded byte-identically from the jar, sha256 `c740e5cf…`)
  declares all six of its chars verbatim in the carried fifth-family merged
  palette, so no palette entry is introduced and every shared palette stays
  untouched. The full forty-seven-part base-y table re-derived at this gate
  is occupied 256 of 256 (no free run at all), so it is laid at y=6, all six
  layers shared with the rail descent's 4..21 band (whose counted id is an
  ascending-east rail, which this part does not author); a full re-simulation
  of every e2e band shows no existing count changes, and its own ladder
  window is empty before it. The in-game assertion fill-replaces
  `minecraft:ladder` there and requires exactly **6** blocks (the `l` column
  (7, dy 0..5, 9), none on the rim, so the inclusive 17x17 window adds
  nothing), with read-backs at (7,6,9) and (7,11,9), the vanilla-noise
  Overworld as control and `BUILDING54_SELFTEST=1` inverting the count. No
  new decoder form, SDK API or manifest key was needed.

- **The third city-centre variant** (0.1.51):
  `parts/center00_3.json` (16x16, six slices, 771 non-space cells:
  `#` 426, `a` 126, `Q` 107, `S` 97, `)` 12, `F` 2, `T` 1, embedded
  byte-identically from the jar, sha256 `37672a78…`)
  declares all seven of its chars verbatim in the carried second-centre
  palette (reused as an alias), so no palette entry is introduced and every
  shared palette stays untouched. The full forty-eight-part base-y table
  re-derived at this gate is occupied 256 of 256 (no free run at all), so it
  is laid at y=12, all six layers shared with the rail descent's 4..21 band
  (whose counted id is an ascending-east rail, which this part does not
  author); a full re-simulation of every e2e band shows no existing count
  changes, and its own quartz-stair window is empty before it. The in-game
  assertion fill-replaces `minecraft:quartz_stairs` there and requires exactly
  **12** blocks (none on the rim, so the inclusive 17x17 window adds
  nothing), with read-backs at (13,12,14) and (14,17,13), the vanilla-noise
  Overworld as control and `CENTER003_SELFTEST=1` inverting the count. No new
  decoder form, SDK API or manifest key was needed.

- **The second centre family's first part** (0.1.52):
  `parts/center01_1.json` (16x16, six slices, 649 non-space cells:
  `#` 348, `a` 96, `Q` 102, `S` 102, `T` 1, embedded byte-identically from
  the jar, sha256 `38de46ac…`) declares all five of its chars verbatim in the
  carried first-centre palette (reused as an alias), so no palette entry is
  introduced and every shared palette stays untouched. The full
  forty-nine-part base-y table re-derived at this gate is occupied 256 of 256
  (no free run at all), so it is laid at y=18, all six layers shared with the
  three-way rail split's 18..23 band and four with the rail descent's 4..21
  (whose counted ids are rails this part does not author); a full
  re-simulation of every e2e band shows no existing count changes, and its own
  glass window is empty before it. The in-game assertion fill-replaces
  `minecraft:glass` there and requires exactly **120** blocks (96 in-chunk
  plus 24 counted twice on the local x=0 rim), with read-backs at (6,18,15)
  and (8,23,15), the vanilla-noise Overworld as control and
  `CENTER011_SELFTEST=1` inverting the count. No new decoder form, SDK API or
  manifest key was needed.

- **The second centre family's second part** (0.1.53):
  `parts/center01_2.json` (16x16, six slices, 975 non-space cells:
  `#` 504, `+` 96, `:` 72, `Q` 102, `S` 102, `T` 3, `a` 96, embedded
  byte-identically from the jar, sha256 `c1e303dd…`) merges the carried
  first-centre palette with the one `+` glass entry from `glass_full.json`
  and the one `:` iron-bars entry from `default.json`, so no shared palette
  changes. The full fifty-part base-y table re-derived at this gate is
  occupied 256 of 256 (no free run at all), so it is laid at y=188, all six
  layers shared with the second city centre's 188..193 band (whose counted
  id is a chest, which this part does not author); a full re-simulation of
  every e2e band shows no existing count changes, and its own iron-bars
  window is empty before it. The in-game assertion fill-replaces
  `minecraft:iron_bars` there and requires exactly **72** blocks (none on the
  rim), with read-backs at (8,189,1) and (12,192,11) plus the property-exact
  double slab at (2,188,0), the vanilla-noise Overworld as control and
  `CENTER012_SELFTEST=1` inverting the count. No new decoder form, SDK API or
  manifest key was needed.

- **The third centre family's first part** (0.1.54):
  `parts/center10_1.json` (16x16, six slices, 648 non-space cells:
  `#` 348, `Q` 102, `S` 102, `a` 96, embedded byte-identically from the jar,
  sha256 `02b37ee8…`) reuses the carried first-centre palette verbatim - all
  four chars are declared there - so no shared palette changes. The full
  fifty-one-part base-y table re-derived at this gate is occupied 256 of 256
  (no free run at all), so it is laid at y=48, all six layers shared with the
  fifth building's 48..53 band (whose counted id is a chest, which this part
  does not author); a full re-simulation of every e2e band shows no existing
  count changes, and its own double-slab window is empty before it. The
  in-game assertion fill-replaces `minecraft:smooth_stone_slab` there and
  requires exactly **109** blocks (102 in-chunk plus 7 on the rim at local
  x=0), with property-exact read-backs at (7,48,1) and (13,48,15), the
  vanilla-noise Overworld as control and `CENTER101_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The third centre family's second part** (0.1.55):
  `parts/center10_2.json` (16x16, six slices, 816 non-space cells:
  `#` 348, `a` 96 glass, `+` 88 glass, `1` 2 spawners, `Q` 180, `S` 102,
  embedded byte-identically from the jar, sha256 `9a5a80e0…`) reuses the
  carried second-centre palette verbatim - all six chars are declared there
  (its `1` spawner entry comes from the first-centre palette; the `+` glass
  entry was merged for the second centre family's second part) - so no shared
  palette changes. The full fifty-two-part base-y table re-derived at this
  gate is occupied 256 of 256 (no free run at all), so it is laid at y=48, all
  six layers shared with the fifth building's 48..53 band (whose counted id is
  a chest, which this part does not author) and with the third centre family's
  first part, whose double-slab window stays exactly 109 because every
  center10_1 slab cell is also a center10_2 slab cell; a full re-simulation of
  every e2e band shows no existing count changes, and its own spawner window
  is empty before it. The in-game assertion fill-replaces `minecraft:spawner`
  there and requires exactly **2** blocks (none on the rim), with id-exact
  read-backs at (5,49,7) and (7,49,8) (spawners have no state properties), the
  vanilla-noise Overworld as control and `CENTER102_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The third centre family's third part** (0.1.56):
  `parts/center10_3.json` (16x16, six slices, 914 non-space cells:
  `#` 468, `a` 96 glass, `+` 80 glass, `:` 64 iron bars, `Q` 102, `S` 102,
  `T` 2 wall torches, embedded byte-identically from the jar, sha256
  `a4cd67ef…`) reuses the carried second-centre palette verbatim - all seven
  chars are declared there - so no shared palette changes. The full
  fifty-three-part base-y table re-derived at this gate is occupied 256 of 256
  (no free run at all), so it is laid at y=48, all six layers shared with the
  fifth building's 48..53 band (whose counted id is a chest, which this part
  does not author) and with the third centre family's first two parts; a full
  re-simulation of every e2e band shows no existing count changes, and its own
  iron-bars window is empty before it. The in-game assertion fill-replaces
  `minecraft:iron_bars` there and requires exactly **64** blocks (none on the
  rim), with property-exact read-backs at (3,50,4) and (9,50,4) (both
  `minecraft:wall_torch[facing=north]`), the vanilla-noise Overworld as
  control and `CENTER103_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **The third centre family's fourth part** (0.1.57):
  `parts/center10_4.json` (16x16, six slices, 786 non-space cells:
  `#` 428, `a` 96 glass, `+` 50 glass, `4` 2 spawners, `C` 4 chests, `Q` 102,
  `S` 102, `T` 2 wall torches, embedded byte-identically from the jar, sha256
  `aba2a829…`) merges the carried second-centre palette (every shared
  declaration byte-identical) with the two entries only the second city centre
  declares - `4` spawner and `C` north-facing chest - so no shared palette
  changes. The full fifty-four-part base-y table re-derived at this gate is
  occupied 256 of 256 (no free run at all), so it is laid at y=158, sharing
  layers with the stair part's last layer (y=158, counted id stone stairs) and
  the fourth building family's second part (158..163, counted id stone-brick
  stairs), neither of which it authors; a full re-simulation of every e2e band
  shows no existing count changes, and its own quartz window is empty before
  it. The in-game assertion fill-replaces `minecraft:quartz_block` there and
  requires exactly **109** blocks (102 in-chunk plus 7 on the rim at local
  x=0), with property-exact read-backs at (6,158,1) and (7,160,4) (the latter
  `minecraft:wall_torch[facing=north]`), the vanilla-noise Overworld as
  control and `CENTER104_SELFTEST=1` inverting the count. No new decoder form,
  SDK API or manifest key was needed.

- **The fourth centre family's first part** (0.1.58):
  `parts/center11_1.json` (16x16, six slices, 492 non-space cells:
  `#` 248, `:` 44 iron bars, `Q` 52, `S` 52, `a` 96 glass, embedded
  byte-identically from the jar, sha256 `bf82d424…`) reuses the carried
  second-centre palette verbatim - all five chars are declared there - so no
  shared palette changes. The full fifty-five-part base-y table re-derived at
  this gate is occupied 256 of 256 (no free run at all), so it is laid at
  y=165, all six layers shared with the large stone stair's 164..170 band
  (whose counted id is stone stairs, which this part does not author); a full
  re-simulation of every e2e band shows no existing count changes, and its own
  iron-bars window is empty before it. The in-game assertion fill-replaces
  `minecraft:iron_bars` there and requires exactly **69** blocks (44 in-chunk
  plus 12 at local x=0 plus 12 at local z=0, the corner cell counted once
  more), with read-backs at (0,166,0) (iron bars), (1,165,0) (quartz),
  (0,165,0) (a property-exact double slab) and (15,165,6) (glass), the
  vanilla-noise control outside the mod's level and `CENTER111_SELFTEST=1`
  inverting the count. No new decoder form, SDK API or manifest key was
  needed.

- **The second library part** (0.1.59):
  `parts/library10_3.json` (16x16, six slices, 727 non-space cells:
  `#` 361, `Q` 144, `L` 84 bookshelves, `a` 75 glass, `S` 56, `%` 4 weighted
  cobweb/air, `T` 2, `C` 1 chest, embedded byte-identically from the jar,
  sha256 `ed29c078…`) keeps the carried second-centre palette byte-identically
  and appends only the `%` weighted entry (`minecraft:cobweb` 40 /
  `minecraft:air` 1000) from `palettes/common.json`, which
  `BUILDING_3_4_PALETTE_JSON` already carries - no shared palette changes. The
  full fifty-six-part base-y table re-derived at this gate is occupied 256 of
  256 (no free run at all), so it is laid at y=238, sharing four layers with
  the rail end cap's 236..241 band and two with the water-filled vertical
  rail's 242..247 band (whose counted ids are rails and glass, which this part
  does not author in their windows); a full re-simulation of every e2e band
  shows no existing count changes, and its own bookshelf window is empty
  before it. The in-game assertion fill-replaces `minecraft:bookshelf` there
  and requires exactly **84** blocks (no rim cell), with read-backs at
  (5,239,4) (bookshelf), (11,239,8) (a property-exact north-facing chest) and
  (11,239,6) (a weighted `%` cell that resolves to air), the vanilla-noise
  control outside the mod's level and `LIBRARY1003_SELFTEST=1` inverting the
  count. No new decoder form, SDK API or manifest key was needed.

- **The third library part** (0.1.60):
  `parts/library10_4.json` (16x16, six slices, 727 non-space cells:
  `#` 361, `Q` 144, `L` 84 bookshelves, `a` 75 glass, `S` 56, `%` 4 weighted
  cobweb/air, `T` 2, `C` 1 chest; measured byte-identical to `library10_3`,
  sha256 `ed29c078…`, embedded byte-identically from the jar) reuses the
  carried second-centre palette plus the `%` entry verbatim - no shared
  palette changes. The full fifty-seven-part base-y table re-derived at this
  gate is occupied 256 of 256, and of the 251 candidate bases exactly one -
  238, the band its twin already holds - leaves every existing e2e window
  unchanged (every other base changes exactly one asserted window); the
  identical copies write the same cells, so the band is shared with
  `library10_3` and the two rail parts. The in-game assertion fill-replaces
  `minecraft:quartz_block` there and requires exactly **156** blocks
  (144 in-chunk plus 12 at local x=0), with read-backs at (0,238,4) (quartz)
  and (11,239,8) (a property-exact north-facing chest), the vanilla-noise
  control and `LIBRARY1004_SELFTEST=1` inverting the count. No new decoder
  form, SDK API or manifest key was needed.

- **The other 150 parts, 38 buildings, 31 palettes, 15 multibuildings, the
  spheres and the remaining rail-dungeon parts, and Java-assembled structures**
  — still `blocked(no-city-data-decoder)` / `blocked(no-structure-type-for-cities)`:
  this port decodes exactly fifty-eight parts (of 207 part files in the jar) and
  the palette entries they use.
- **Replacing vanilla terrain in the Overworld** — `blocked(level_reset:R11)`:
  the Java mod's mixins replace vanilla levels; the pin has no `levels_reset`
  surface and R11 refuses the manifest key. This port generates cities only in
  its own registered `lostcities:lostcity` level.
- **The `lostcities:lostcity` and `lostcities:spheres` features and their two
  biome modifiers** — `configured-feature-not-registered`: the pin has no
  feature/placement-modifier registrar (0 API matches), so those data files are
  deliberately not packed.
- The config GUI, its 18 textures, the editor/commands/network classes — out of
  tier for this port.

## Install

Build with `cargo horizon-mod build` against the pinned SDK and install the
resulting `the_lost_cities.hmod` with a Horizon launcher using the same pin.
See `notes.md` for the full jar inventory, the measured registrar surface, the
coverage table and the verification evidence; `PROVENANCE.md` accounts for
every carried byte.

## Layout

```
horizon-mod.toml       flat SDK manifest (api = "0.2", [native] pins, namespaces)
Cargo.toml             SDK-only dependency (registry rule R9)
src/lib.rs             the one impl Hooks: dimension + city chunk generator
src/runtime.rs         pure dimension facts, JSON part/palette decoder + tests
data/lostcities/       carried tags and loot tables
assets/lostcities/     carried language file
tools/carry.py         jar -> 26.3 carry and its --check data contract
tools/e2e.sh           in-game, fail-capable assertions
```
