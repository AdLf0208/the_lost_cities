//! The Lost Cities for Horizon 26.3 — the one `impl Hooks` at the crate root.
//!
//! Slice 1 registers the `lostcities:lostcity` dimension from the jar's
//! `dimension_type` values and carries its block tags, loot tables and language
//! file. Slice 2 attaches a deterministic city `ChunkGenerator` to that same
//! dimension: one jar part (`street_straight`) decoded by [`runtime`] into
//! placements, written through the pin's `ChunkAccess` API. All pure values and
//! the JSON decoder live in [`runtime`]; this file is only typed glue to the SDK.
use std::collections::HashMap;

use mod_api::{
    self, BiomeSourceKind, BlockKey, ChunkAccess, ChunkGenerator, DimensionSettings, Hooks,
    Registrar, RegistrationContext, VanillaStages,
};

mod runtime;

/// The name shared by the registered generator and the dimension's generator
/// id. The jar's own dimension file names its custom generator
/// `lostcities:lostcity`; it is manifest-owned, so the pin accepts it.
const CITY_GENERATOR: &str = "lostcities:lostcity";

/// The y at which the street part is laid. Above the Overworld noise surface,
/// so a vanilla-noise control at this y finds no city blocks.
const CITY_BASE_Y: i32 = 90;

/// The second building part is laid below the street. Its six slices span
/// y=72..77, inside the in-game fill window (70..84); the street never writes a
/// bookshelf, so the building's `L` char is the differential assertion.
const BUILDING_BASE_Y: i32 = 72;

/// The third part — the horizontal rail line — is laid below the building. Its
/// six slices span y=54..59, inside the rail fill window (50..64); neither the
/// street nor the building writes a rail, so `minecraft:rail` is differential.
const RAILS_BASE_Y: i32 = 54;

/// The fourth part — the rail bend — is laid below the horizontal line. Its six
/// slices span y=36..41, inside the bend fill window (30..44). It is the only
/// decoded part that writes `north_south` rails: the horizontal line writes
/// `east_west`, so a `north_south` count in the level is the in-game assertion.
const BEND_BASE_Y: i32 = 36;

/// The fifth part — the three-way rail split — is laid below the bend. Its six
/// slices span y=18..23, inside the split fill window (12..26). It is the only
/// decoded part that writes the `north_east` and `south_east` rail shapes: the
/// horizontal line writes `east_west`, the bend `north_south`/`north_west`/
/// `south_west`, so an `north_east` count in the level is the in-game assertion.
const SPLIT_BASE_Y: i32 = 18;

/// The sixth part — the eighteen-layer rail descent — is laid below the split.
/// Its 18 slices span y=4..21, inside the descent fill window (0..24). It is the
/// only decoded part that writes the `ascending_east` rail shapes: the other
/// five write east_west, north_south, north_west, south_west, north_east and
/// south_east, so an `ascending_east` count in the level is the in-game assertion.
const DOWN2_BASE_Y: i32 = 4;

/// The seventh part — the twelve-layer first rail descent — is laid above the
/// street (y=90), at y=100..111. The dimension's min_y=0 leaves no room below
/// the 18-layer descent's y=4..21, so the only free sealed band is above it.
/// Its `:` char resolves to `minecraft:iron_bars`, which no other decoded part
/// writes (their palettes only name iron bars as a `damaged` field), so an
/// iron-bar count at y=96..112 is the in-game assertion.
const DOWN1_BASE_Y: i32 = 100;

/// The eighth part — the second six-layer building — is laid above the first
/// descent at y=116..121, the next sealed band inside the dimension's 256
/// height (the street at 90 and the first descent at 100..111 are below it).
/// Its `Q` char resolves to `minecraft:quartz_block` from `palettes/default.json`,
/// which no other decoded part writes, so a quartz count at y=112..122 is the
/// in-game assertion.
const BUILDING12_BASE_Y: i32 = 116;

/// The ninth part — the six-layer city centre — is laid above the second
/// building at y=128..133, the next sealed band inside the dimension's 256
/// height. Its `)` char resolves to `minecraft:quartz_stairs[facing=south,
/// half=bottom,shape=straight]` from `palettes/default.json`, which no other
/// decoded part writes, so a quartz-stairs count at y=124..134 is the in-game
/// assertion.
const CENTER001_BASE_Y: i32 = 128;

/// The tenth part — the six-layer shopping-open front — is laid above the city
/// centre at y=140..145, the next sealed band inside the dimension's 256 height.
/// Its `w` char resolves to `minecraft:cobblestone_wall` from
/// `palettes/default.json`, which no other decoded part writes, so a
/// cobblestone-wall count at y=136..150 is the in-game assertion.
const SHOPPING1_BASE_Y: i32 = 140;

/// The eleventh part — the seven-layer stone stair — is laid above the shopping
/// front at y=152..158, the next sealed band inside the dimension's 256 height.
/// Its `/` char resolves to `minecraft:stone_stairs[facing=west,half=bottom,
/// shape=straight]` from `palettes/default.json`, which no other decoded part
/// writes, so a stone-stairs count at y=152..158 is the in-game assertion. Its
/// footprint is 6x11 rather than 16x16; the decoder's generic bounds already
/// validate each row against `xsize` and each slice against `zsize`.
const STAIRSNORMAL_BASE_Y: i32 = 152;

/// The twelfth part — the seven-layer large stone stair — is laid above the
/// first stair at y=164..170, the next sealed band inside the dimension's 256
/// height. It shares `/` = stone stairs with `stairsnormal`, so the in-game
/// assertion is a **disjoint height band** (164..170, not the earlier 152..158)
/// rather than a new block id: 36 `/` cells here versus 24 in the earlier part.
/// Its footprint is 6x12; the decoder's generic bounds already validate it.
const STAIRSBIG_BASE_Y: i32 = 164;

/// The thirteenth part — the third six-layer building — is laid above the
/// large stair at y=176..181, the next sealed band inside the dimension's 256
/// height. Its `W` char resolves to `minecraft:water` from the jar's
/// `palettes/common.json`, which no other decoded part writes, so a water count
/// at y=176..181 is the in-game assertion. Its 16x16 footprint needs no new
/// decoder form or SDK key.
const BUILDING13_BASE_Y: i32 = 176;

/// The fourteenth part — a second six-layer city centre — is laid above the
/// third building at y=188..193, the next sealed band inside the dimension's
/// 256 height. Its `C` char resolves to `minecraft:chest[facing=north]` from
/// the jar's `palettes/common.json`, which no other decoded part writes, so a
/// chest count at y=188..193 is the in-game assertion. Its 16x16 footprint
/// needs no new decoder form or SDK key.
const CENTER002_BASE_Y: i32 = 188;

/// The fifteenth part — a six-layer library — is laid above the second city
/// centre at y=200..205, the next sealed band inside the dimension's 256 height.
/// Its `.` and `-` chars resolve to `minecraft:oak_fence` and
/// `minecraft:oak_pressure_plate` from the jar's `palettes/common.json`, two
/// block ids no other decoded part writes, so their counts at y=200..205 are
/// the in-game assertion. Its 16x16 footprint needs no new decoder form or SDK
/// key.
const LIBRARY1002_BASE_Y: i32 = 200;

/// The sixteenth part — a six-layer rail dungeon — is laid above the library
/// at y=212..217, the next sealed band inside the dimension's 256 height. Its
/// `!` char is `palettes/common.json`'s weighted treasure list, which the
/// decoder's deterministic pick resolves to `minecraft:iron_block`, an id no
/// other decoded part writes, so an iron-block count at y=212..217 is the
/// in-game assertion. Its 16x16 footprint needs no new decoder form or SDK key.
const RAILDUNGEON1_BASE_Y: i32 = 212;

/// The seventeenth part — the second six-layer rail dungeon — is laid above
/// rail_dungeon1 at y=224..229, the next sealed band inside the dimension's 256
/// height. Its `!` char resolves the same jar weighted treasure list to
/// `minecraft:iron_block`, so the in-game assertion is a **disjoint height
/// band**: exactly three iron blocks at y=224..229 versus the first dungeon's
/// seventeen at y=212..217. Its 16x16 footprint needs no new decoder form or
/// SDK key.
const RAILDUNGEON2_BASE_Y: i32 = 224;

/// The eighteenth part — the end-cap sibling of the horizontal rail line — is
/// laid above rail_dungeon2 at y=236..241, the next sealed band inside the
/// dimension's 256 height. Its `e` char resolves through the same verbatim
/// `palettes/rails.json` entry to `minecraft:rail[shape=east_west]`, which the
/// lower horizontal line also writes, so the in-game assertion is a count in a
/// disjoint height band: 33 in-chunk cells here versus 45 there. Its 16x16
/// footprint needs no new decoder form or SDK key.
const RAILEND_BASE_Y: i32 = 236;

/// The nineteenth part — the vertical sibling of the horizontal rail line — is
/// laid above the end cap at y=248..253, the last sealed band inside the
/// dimension's 256 height (y=236..241 is the end cap above). Its `k` char
/// resolves through the same verbatim `palettes/rails.json` entry to
/// `minecraft:rail[shape=north_south]`, which the lower rail bend also writes,
/// so the in-game assertion is a count in a disjoint height band: 15 in-chunk
/// cells here versus 9 there. Its 16x16 footprint needs no new decoder form or
/// SDK key.
const RAILVERT_BASE_Y: i32 = 248;

/// The twentieth part — the water-filled sibling of the vertical rail — is laid
/// at y=242..247, the sealed six-layer band between the rail end cap (y=236..241)
/// and the vertical rail (y=248..253). There is no free six-layer band above
/// y=248..253 inside the dimension's 256 height, so this is the only disjoint
/// placement; all three bands stay pairwise disjoint. Its `+` char is the one id
/// no other decoded part writes (`minecraft:glass`), so the in-game assertion is
/// both a new block id and a disjoint height band.
const RAILVERTWATER_BASE_Y: i32 = 242;

/// The twenty-first part — the water-filled sibling of the horizontal rail
/// line — is laid at y=24..29, the free six-layer band between the three-way
/// split (y=18..23, above the descent's y=4..21) and the rail bend
/// (y=36..41). Its `+` char resolves through the merged glass palette to
/// `minecraft:glass`, the same id the vertical-water part writes at
/// y=242..247, so the in-game assertion is a count in a disjoint height
/// band: 144 in-chunk `+` cells here, plus the nine local-x=0 cells the
/// inclusive 17x17 fill window picks up at world x=16 (none at local z=0).
const RAILHORZWATER_BASE_Y: i32 = 24;

/// The twenty-second part — the two-layer station sibling of the horizontal
/// rail line — is laid at y=30..31, the free band between the water-filled
/// horizontal rail (y=24..29) and the rail bend (y=36..41). Its `Q` char
/// resolves through the merged station palette to `minecraft:quartz_block`,
/// an id earlier parts write only at y=116..121 and above (already cleared by
/// their legs), so the in-game assertion is an exact count in this disjoint
/// height band: 112 in-chunk `Q` cells plus the seven local-x=0 cells the
/// inclusive 17x17 fill window picks up at world x=16 (none at local z=0).
const STATIONOPEN_BASE_Y: i32 = 30;

/// The twenty-third part — the one-layer street-bend sibling of the
/// straight street — is laid at y=32, the free band between the station
/// part (y=30..31) and the rail bend (y=36..41). Its `S` char resolves
/// through the carried street palette to
/// `minecraft:smooth_stone_slab[type=double]`, the same id the straight
/// street writes at y=90, so the in-game assertion is an exact count in
/// this disjoint height band: 128 in-chunk `S` cells plus eight local-x=0
/// cells and eight local-z=0 cells the inclusive 17x17 fill window picks
/// up at world x=16/z=16 (the (0,0) corner is `b`, so it adds nothing).
const STREETBEND_BASE_Y: i32 = 32;

/// The twenty-fourth part — the one-layer street-end sibling of the
/// straight street — is laid at y=33, the free band between the
/// street bend (y=32..32) and the rail bend (y=36..41). Its `S` char
/// resolves through the carried street palette to
/// `minecraft:smooth_stone_slab[type=double]`, the same id the straight
/// street writes at y=90, so the in-game assertion is an exact count in
/// this disjoint height band: 96 in-chunk `S` cells plus eight local-x=0
/// cells the inclusive 17x17 fill window picks up at world x=16 (none at
/// local z=0, and the (0,0) corner is `b`, so it adds nothing).
const STREETEND_BASE_Y: i32 = 33;

/// The twenty-fifth part — the one-layer street-T sibling of the
/// straight street — is laid at y=34, the free band between the
/// street end (y=33..33) and the rail bend (y=36..41). Its `S` char
/// resolves through the carried street palette to
/// `minecraft:smooth_stone_slab[type=double]`, the same id the straight
/// street writes at y=90, so the in-game assertion is an exact count in
/// this disjoint height band: 160 in-chunk `S` cells plus eight local-x=0
/// cells and eight local-z=0 cells the inclusive 17x17 fill window picks
/// up at world x=16/z=16 (the (0,0) corner is `b`, so it adds nothing).
const STREETT_BASE_Y: i32 = 34;

/// The twenty-sixth part — the one-layer street-all sibling of the
/// straight street — is laid at y=35, the free band between the
/// street T (y=34..34) and the rail bend (y=36..41). Its `S` char
/// resolves through the carried street palette to
/// `minecraft:smooth_stone_slab[type=double]`, the same id the straight
/// street writes at y=90, so the in-game assertion is an exact count in
/// this disjoint height band: 192 in-chunk `S` cells plus eight local-x=0
/// cells and eight local-z=0 cells the inclusive 17x17 fill window picks
/// up at world x=16/z=16 (the (0,0) corner is `b`, so it adds nothing).
const STREETALL_BASE_Y: i32 = 35;

/// The twenty-seventh part — the fourth six-layer building — is laid at
/// y=42, the free band between the rail bend (y=36..41) and the
/// horizontal rail line (y=54..59). Its chars resolve through the
/// carried building1_3 palette (variant stonebrick, glass, ladder,
/// spawner, wall torch); the in-game assertion is the exact ladder
/// count in this disjoint height band: the six `l` cells at (7, 0..5, 9)
/// and no rim contribution, because no ladder cell sits at local x=0
/// or z=0.
const BUILDING14_BASE_Y: i32 = 42;

/// The twenty-eighth part — the fifth six-layer building — is laid at y=48,
/// the free band between the fourth building (y=42..47) and the horizontal
/// rail line (y=54..59). Its `X` char resolves to
/// `minecraft:infested_stone_bricks` (from the standard style's
/// `bricks_standard` palette, carried deterministically) and its one `C`
/// char to `minecraft:chest[facing=north]` (already carried by the second
/// city centre's palette); neither id is written by any other decoded
/// part. The in-game assertion is the exact chest count in this disjoint
/// height band: the one `C` cell at (7, dy 1, 11), no rim contribution
/// because no chest cell sits at local x=0 or z=0.
const BUILDING15_BASE_Y: i32 = 48;

/// The twenty-ninth part — the sixth six-layer building — is laid at y=60,
/// the free band between the horizontal rail line (y=54..59) and the first
/// building (y=72..77). Every char is already carried verbatim by the shared
/// building palette, so only the part bytes are new; the in-game assertion
/// is the exact ladder count in this disjoint height band: the six `l`
/// cells at (7, 0..5, 9) and no rim contribution, because no ladder cell
/// sits at local x=0 or z=0.
const BUILDING16_BASE_Y: i32 = 60;

/// The thirtieth part - the seventh six-layer building - is laid at y=66,
/// the free band between the sixth building (y=60..65) and the big building
/// (y=72..77). Every char is already carried verbatim by the shared building
/// palette, so only the part bytes are new; the in-game assertion is the
/// exact ladder count in this disjoint height band: the six `l` cells at
/// (7, 0..5, 9) and no rim contribution, because no ladder cell sits at
/// local x=0 or z=0.
const BUILDING17_BASE_Y: i32 = 66;

/// The thirty-first part - the eighth six-layer building - is laid at y=78,
/// the free band between the big building (y=72..77) and the street (y=90).
/// Every char is already carried verbatim by the shared building palette, so
/// only the part bytes are new; the in-game assertion is the exact iron-bars
/// count in this disjoint height band: the fifteen `:` cells at
/// (10..14, dy 1..3, 6) and no rim contribution, because no iron-bars cell
/// sits at local x=0 or z=0.
const BUILDING18_BASE_Y: i32 = 78;

/// The thirty-second part - the ninth six-layer building - is laid at y=84,
/// the free band between the eighth building (y=78..83) and the street (y=90).
/// Its `X` and `C` chars are not declared by the shared building1_3 palette;
/// both are already carried verbatim by `BUILDING_1_5_PALETTE_JSON`
/// (infested stone bricks and a north-facing chest), so the part decodes
/// against that merged palette by alias and no shared palette changes. The
/// in-game assertion is the exact infested-stone-bricks count in this disjoint
/// height band: seven `X` cells at dy 0..1, no rim contribution because no `X`
/// cell sits at local x=0 or z=0.
const BUILDING19_BASE_Y: i32 = 84;

/// The thirty-third part - the first part of the second building family - is
/// laid at y=122, the free six-layer band between the second building
/// (y=116..121) and the first city centre (y=128..133). Its `$` char resolves
/// through a new merged palette to
/// `minecraft:smooth_stone_slab[type=double]`, the same id the street writes at
/// y=90, so the in-game assertion is an exact count in this disjoint height
/// band: forty in-chunk `$` cells plus ten local-x=0 and ten local-z=0 rim
/// cells the inclusive 17x17 fill window picks up (no corner is `$`) = 60.
const BUILDING21_BASE_Y: i32 = 122;

/// The thirty-fourth part - the second part of the second building family - is
/// laid at y=134, the free six-layer band between the first city centre
/// (y=128..133) and the shopping-open front (y=140..145). Its `#`/`a`/`$`/`l`
/// chars come from the merged `BUILDING_2_1_PALETTE_JSON` and its `F`/`1`/`C`/`T`
/// from the shared `BUILDING_1_5_PALETTE_JSON`; the merged
/// `BUILDING_2_2_PALETTE_JSON` declares each once by alias and no shared palette
/// changes. The in-game assertion is the exact double-slab count in this
/// disjoint height band: forty in-chunk `$` cells plus ten local-x=0 and ten
/// local-z=0 rim cells the inclusive 17x17 fill window picks up (no corner is
/// `$`) = 60.
const BUILDING22_BASE_Y: i32 = 134;

/// The thirty-fifth part - the third part of the second building family - is
/// laid at y=146, the free six-layer band between the shopping-open front
/// (y=140..145) and the stone stair (y=152..158). Its `#`/`a`/`$`/`l` chars
/// come from the merged `BUILDING_2_1_PALETTE_JSON` and its
/// `F`/`1`/`C`/`T`/`L` from the shared `BUILDING_1_5_PALETTE_JSON`; the merged
/// `BUILDING_2_3_PALETTE_JSON` declares each once by alias and no shared
/// palette changes. The in-game assertion is the exact double-slab count in
/// this disjoint height band: forty in-chunk `$` cells plus ten local-x=0 and
/// ten local-z=0 rim cells the inclusive 17x17 fill window picks up (no corner
/// is `$`) = 60.
const BUILDING23_BASE_Y: i32 = 146;

/// The thirty-sixth part - the fourth part of the second building family - is
/// laid at y=206, the free six-layer band between the library (y=200..205) and
/// the first rail dungeon (y=212..217). Its `#`/`a`/`$`/`l` chars come from
/// the merged `BUILDING_2_1_PALETTE_JSON` and its `*`/`:`/`1`/`F`/`T` from the
/// shared `BUILDING_1_5_PALETTE_JSON`; the merged
/// `BUILDING_2_4_PALETTE_JSON` declares each once by alias and no shared
/// palette changes. The in-game assertion is the exact double-slab count in
/// this disjoint height band: forty in-chunk `$` cells plus ten local-x=0 and
/// ten local-z=0 rim cells the inclusive 17x17 fill window picks up (no corner
/// is `$`) = 60.
const BUILDING24_BASE_Y: i32 = 206;

/// The thirty-seventh part - the first part of the third building family - is
/// laid at y=218, the free six-layer band between the first rail dungeon
/// (y=212..217) and the second (y=224..229). Its `#`/`a`/`l` chars come from
/// the merged `BUILDING_2_1_PALETTE_JSON` and its `T` from the shared
/// `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_3_1_PALETTE_JSON`
/// declares each once by alias and no shared palette changes. The in-game
/// assertion is the exact ladder count in this disjoint height band: the six
/// `l` cells are the column (7, dy 0..5, 9), no rim, so the inclusive 17x17
/// fill window counts exactly 6.
const BUILDING31_BASE_Y: i32 = 218;

/// The thirty-eighth part - the second part of the third building family - is
/// laid at y=230, the first free six-layer band above the second rail dungeon
/// (y=224..229) and below the rail end cap (y=236..241). Its `#`/`a`/`l` chars
/// come from the merged `BUILDING_2_1_PALETTE_JSON` and its `:`/`1`/`F`/`T`
/// from the shared `BUILDING_1_5_PALETTE_JSON`; the merged
/// `BUILDING_3_2_PALETTE_JSON` declares each once by alias and no shared
/// palette changes. The in-game assertion is the exact ladder count in this
/// disjoint height band: the six `l` cells are the column (7, dy 0..5, 9), no
/// rim, so the inclusive 17x17 fill window counts exactly 6.
const BUILDING32_BASE_Y: i32 = 230;

/// The thirty-ninth part - the third part of the third building family - is
/// laid at y=182, the first exactly-six free six-layer band re-derived against
/// all thirty-eight existing parts (above y=235 only 254..255 remains, two
/// layers, so no six-layer slot exists there). Its `#`/`a`/`l` chars come from
/// the merged `BUILDING_2_1_PALETTE_JSON` and its `F`/`L`/`T` from the shared
/// `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_3_3_PALETTE_JSON` declares
/// each once by alias and no shared palette changes. The in-game assertion is
/// the exact ladder count in this disjoint height band: the six `l` cells are
/// the column (7, dy 0..5, 9), no rim, so the inclusive 17x17 fill window
/// counts exactly 6.
const BUILDING33_BASE_Y: i32 = 182;

/// The fortieth part - the fourth and last part of the third building family -
/// is laid at y=194, the only exactly-six free band left after 182..187
/// (re-derived against all thirty-nine existing parts; between center00_2's
/// 188..193 and library10_2's 200..205). Its `#`/`a`/`l` chars come from the
/// merged `BUILDING_2_1_PALETTE_JSON`, its `1`/`C`/`F`/`T` from the shared
/// `BUILDING_1_5_PALETTE_JSON` and its `%` (a weighted cobweb/air entry) from
/// the jar's `palettes/common.json`; the merged `BUILDING_3_4_PALETTE_JSON`
/// declares each once by alias and no shared palette changes. The in-game
/// assertion is the exact ladder count in this disjoint height band: the six
/// `l` cells are the column (7, dy 0..5, 9), no rim, so the inclusive 17x17
/// fill window counts exactly 6.
const BUILDING34_BASE_Y: i32 = 194;

/// The forty-first part - the first part of the fourth building family - is
/// laid at y=91, the bottom six layers of the first free run with at least six
/// layers (91..99), re-derived against all forty existing parts: no
/// exactly-six free run remains, so this one leaves 97..99 free. Its `#`/`a`
/// chars come from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `1`/`C`/`F`/`T`/`:`/`*` from
/// `BUILDING_1_5_PALETTE_JSON`, and its `c`/`d` (stone-brick stairs,
/// south/bottom and north/top) from the jar's `palettes/default.json`; the
/// merged `BUILDING_4_1_PALETTE_JSON` declares each once by alias and no
/// shared palette changes. The in-game assertion is the exact stair count in
/// this height band: 18 cells (12 `c` + 6 `d`) and no rim, so the inclusive
/// 17x17 fill window counts exactly 18; (10,91,13) and (10,92,9) are the
/// property read-back cells.
const BUILDING41_BASE_Y: i32 = 91;

/// The forty-second part - the second part of the fourth building family - is
/// laid at y=158. The full forty-one-part base-y table re-derived at this gate
/// has no free run with six layers (free runs 0..3, 97..99, 112..115,
/// 159..163, 171..175, 254..255), so this part shares one layer: y=158 with
/// `stairsnormal` (152..158), whose counted id is `minecraft:stone_stairs` -
/// this part authors `minecraft:stone_brick_stairs`, a different id, and the
/// full re-simulation of every e2e band leaves every existing count unchanged.
/// Its `#`/`a` chars come from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `1`/`C`/`F`/`T`/`:` from
/// `BUILDING_1_5_PALETTE_JSON`, and its `c`/`d` (stone-brick stairs,
/// south/bottom and north/top) from the jar's `palettes/default.json`; the
/// merged `BUILDING_4_2_PALETTE_JSON` declares each once by alias and no
/// shared palette changes. The in-game assertion is the exact stair count in
/// this height band: 18 cells (12 `c` + 6 `d`) and no rim, so the inclusive
/// 17x17 fill window counts exactly 18; (10,158,13) and (10,159,9) are the
/// property read-back cells.
const BUILDING42_BASE_Y: i32 = 158;

/// The forty-third part - the third part of the fourth building family - is
/// laid at y=171. No six-layer free run remains (free runs 0..3, 97..99,
/// 112..115, 171..175, 254..255), so this part shares exactly one layer:
/// y=176 with `building13` (176..181), whose counted id is
/// `minecraft:water` - this part authors no water - and whose slice 0
/// authors no `minecraft:stone_brick_stairs`, this part's counted id; the
/// full re-simulation of every e2e band leaves every existing count
/// unchanged. Its `#`/`a` chars come from `BUILDING_2_1_PALETTE_JSON`, `S`
/// from `STREET_PALETTE_JSON`, `F`/`:` from `BUILDING_1_5_PALETTE_JSON`, and
/// its `Q`/`c`/`d` (quartz block; stone-brick stairs, south/bottom and
/// north/top) from the jar's `palettes/default.json`; the merged
/// `BUILDING_4_3_PALETTE_JSON` declares each once by alias and no shared
/// palette changes. The in-game assertion is the exact stair count in
/// this height band: 18 cells (12 `c` + 6 `d`) and no rim, so the inclusive
/// 17x17 fill window counts exactly 18; (10,171,13) and (10,172,9) are the
/// property read-back cells.
const BUILDING43_BASE_Y: i32 = 171;

/// The forty-fourth part - the fourth and last part of the fourth building
/// family - is laid at y=0. No six-layer free run remains (free runs 0..3,
/// 97..99, 112..115, 254..255), so this part shares the two layers y=4..5 with
/// `rails_down2` (4..21), whose counted id is
/// `minecraft:rail[shape=ascending_east]` - this part authors no rail; the
/// full re-simulation of every e2e band leaves every existing count
/// unchanged. Its `#`/`a` chars come from `BUILDING_2_1_PALETTE_JSON`, `S`
/// from `STREET_PALETTE_JSON`, `F`/`:`/`T` from `BUILDING_1_5_PALETTE_JSON`,
/// and its `c`/`d` (stone-brick stairs, south/bottom and north/top) from the
/// jar's `palettes/default.json`; the merged `BUILDING_4_4_PALETTE_JSON`
/// declares each once by alias and no shared palette changes. The in-game
/// assertion is the exact stair count in this height band: 18 cells (12 `c` +
/// 6 `d`) and no rim, so the inclusive 17x17 fill window counts exactly 18;
/// (10,0,13) and (10,1,9) are the property read-back cells.
const BUILDING44_BASE_Y: i32 = 0;

/// The forty-fifth part - the first part of the fifth building family - is
/// laid at y=110. The full forty-four-part base-y table re-derived at this
/// gate has no free run with six layers (free runs 97..99, 112..115,
/// 254..255), so this part shares the two layers y=110..111 with
/// `rails_down1` (100..111), whose counted id is `minecraft:iron_bars` -
/// this part authors no iron bar - and fills the four free layers 112..115;
/// the full re-simulation of every e2e band leaves every existing count
/// unchanged. Its `#`/`a`/`l` chars come from `BUILDING_2_1_PALETTE_JSON`,
/// its `D`/`F`/`L`/`T` from `BUILDING_1_5_PALETTE_JSON`, its `=`/`_` from the
/// jar's `palettes/default.json` and its `K`/`-`/`.` from the jar's
/// `palettes/common.json`; the merged `BUILDING_5_1_PALETTE_JSON` declares
/// each once by alias and no shared palette changes. The in-game assertion is
/// the exact ladder count in this height band: the six `l` cells are the
/// column (7, dy 0..5, 9), no rim, so the inclusive 17x17 fill window counts
/// exactly 6; (7,110,9) and (7,115,9) are the property read-back cells.
const BUILDING51_BASE_Y: i32 = 110;

/// The forty-sixth part - the second part of the fifth building family - is
/// laid at y=97. The full forty-five-part base-y table re-derived at this
/// gate has no free run with six layers (free runs 97..99 and 254..255), so
/// this part fills the three free layers 97..99 and shares y=100..102 with
/// `rails_down1` (100..111), whose counted id is `minecraft:iron_bars` -
/// this part authors no iron bar - and the full re-simulation of every e2e
/// band leaves every existing count unchanged. All seven of its chars are
/// declared verbatim by `BUILDING_5_1_PALETTE_JSON`, so no palette entry is
/// introduced and no shared palette changes. The in-game assertion is the
/// exact ladder count in this height band: the six `l` cells are the column
/// (7, dy 0..5, 9), no rim, so the inclusive 17x17 fill window counts exactly
/// 6; (7,97,9) and (7,102,9) are the property read-back cells.
const BUILDING52_BASE_Y: i32 = 97;

/// The forty-seventh part - the third part of the fifth building family - is
/// laid at y=250. The full forty-six-part base-y table re-derived at this
/// gate has no free run with six layers (free runs 254..255), so this part
/// shares the four layers y=250..253 with `rails_vertical` (248..253), whose
/// counted id is `minecraft:rail[shape=north_south]` - this part authors no
/// rail - and fills the two free layers 254..255; a full re-simulation of
/// every e2e band (rim rule included) leaves every existing count unchanged,
/// and its own ladder window is empty before it and exactly six after it.
/// All nine of its chars (`#` `a` `=` `_` `l` `F` `T` `-` `.`) are declared
/// verbatim by `BUILDING_5_1_PALETTE_JSON`, so no palette entry is introduced
/// and no shared palette changes. The in-game assertion is the exact ladder
/// count in this height band: the six `l` cells are the column (7, dy 0..5,
/// 9), no rim, so the inclusive 17x17 fill window counts exactly 6;
/// (7,250,9) and (7,255,9) are the property read-back cells.
const BUILDING53_BASE_Y: i32 = 250;

/// The forty-eighth part - the fourth and last part of the fifth building
/// family - is laid at y=6. The full forty-seven-part base-y table re-derived
/// at this gate is occupied 256 of 256 (no free run at all), so this part
/// shares all six layers y=6..11 with `rails_down2` (4..21), whose counted id
/// is `minecraft:rail[shape=ascending_east]` - this part authors no rail - and
/// the full re-simulation of every e2e band leaves every existing count
/// unchanged, while its own ladder window is empty before it and exactly six
/// after it. All six of its chars (`#` `a` `=` `_` `l` `T`) are declared
/// verbatim by `BUILDING_5_1_PALETTE_JSON`, so no palette entry is introduced
/// and no shared palette changes. The in-game assertion is the exact ladder
/// count in this height band: the six `l` cells are the column (7, dy 0..5,
/// 9), no rim, so the inclusive 17x17 fill window counts exactly 6;
/// (7,6,9) and (7,11,9) are the property read-back cells.
const BUILDING54_BASE_Y: i32 = 6;

/// The forty-ninth part - the third and last city-centre variant - is laid at
/// y=12. The full forty-eight-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=12..17 are
/// shared with `rails_down2` (4..21), whose counted id is
/// `minecraft:rail[shape=ascending_east]` - this part authors no rail - and
/// the full re-simulation of every e2e band leaves every existing count
/// unchanged, while its own quartz-stair window is empty before it and exactly
/// twelve after it. Every one of its chars (`#` `a` `Q` `S` `)` `F` `T`) is
/// declared verbatim by `CENTER00_2_PALETTE_JSON` (reused as an alias), so no
/// palette entry is introduced and no shared palette changes. The in-game
/// assertion is the exact quartz-stair count in this height band: the twelve
/// `)` cells sit at x=13/14, z=9..14, no rim, so the inclusive 17x17 fill
/// window counts exactly 12; (13,12,14) and (14,17,13) are the property
/// read-back cells.
const CENTER003_BASE_Y: i32 = 12;

/// The fiftieth part - the first of the second city-centre family - is laid at
/// y=18. The full forty-nine-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=18..23 are
/// shared with `rails_3split` (18..23) and `rails_down2` (4..21), whose counted
/// ids are rails this part does not author, and the full re-simulation of every
/// e2e band leaves every existing count unchanged, while its own glass window
/// is empty before it and exactly 120 after it (96 in-chunk + 24 rim at local
/// x=0). Every one of its chars (`#` `S` `Q` `a` `T`) is declared verbatim by
/// `CENTER00_1_PALETTE_JSON` (reused as an alias), so no palette entry is
/// introduced and no shared palette changes. The in-game assertion is the exact
/// glass count in this height band; (6,18,15) and (8,23,15) are the read-back
/// cells.
const CENTER011_BASE_Y: i32 = 18;

/// The fifty-first part - the second of the second centre family - is laid at
/// y=188. The full fifty-part base-y table re-derived at this gate is occupied
/// 256 of 256 (no free run at all), so all six layers y=188..193 are shared
/// with `center00_2` (188..193), whose counted id is `minecraft:chest` - this
/// part authors no chest - and the full re-simulation of every e2e band leaves
/// every existing count unchanged (50 windows), while its own iron-bars window
/// is empty before it and exactly 72 after it. Its palette is the carried
/// first-centre palette plus the one `+` glass entry and the one `:` iron-bars
/// entry, so no shared palette changes. The in-game assertion is the exact
/// iron-bars count in this height band: no `:` cell sits on the rim, so the
/// inclusive 17x17 fill window counts exactly 72; (8,189,1) and (12,192,11)
/// are the read-back cells and (2,188,0) the property-exact double slab.
const CENTER012_BASE_Y: i32 = 188;

/// The fifty-second part - the first of the third centre family - is laid at
/// y=48. The full fifty-one-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=48..53 are
/// shared with `building15` (48..53), whose counted id is a chest - this part
/// authors no chest - and the full re-simulation of every e2e band leaves every
/// existing count unchanged (51 windows), while its own slab window is empty
/// before it and exactly 109 after it (102 in-chunk + 7 rim at local x=0, no
/// `S` cell at local z=0). Every one of its chars (`#` `a` `Q` `S`) is declared
/// verbatim by `CENTER00_1_PALETTE_JSON` (reused as an alias), so no palette
/// entry is introduced and no shared palette changes. The in-game assertion is
/// the exact double-slab count in this height band; (7,48,1) and (13,48,15) are
/// the property-exact read-back cells.
const CENTER101_BASE_Y: i32 = 48;

/// The fifty-third part - the second of the third centre family - is laid at
/// y=48. The full fifty-two-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=48..53 are
/// shared with `building15` (48..53), whose counted id is a chest this part
/// does not author, and with `center10_1`, whose slab window stays exactly 109
/// because every center10_1 `#`/`Q`/`S`/`a` cell is also a center10_2 cell of
/// the same char (measured superset); the full re-simulation of every e2e band
/// leaves every existing count unchanged (52 windows), while its own spawner
/// window is empty before it and exactly 2 after it. Its six chars (`#` `a`
/// `+` `1` `Q` `S`) are declared verbatim by `CENTER01_2_PALETTE_JSON` (reused
/// as an alias), so no palette entry is introduced and no shared palette
/// changes. The in-game assertion is the exact spawner count in this height
/// band; the two `1` cells (5,49,7) and (7,49,8) are the read-back cells.
const CENTER102_BASE_Y: i32 = 48;

/// The fifty-fourth part - the third of the third centre family - is laid at
/// y=48. The full fifty-three-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=48..53 are
/// shared with `building15` (48..53), whose counted id is a chest this part
/// does not author, and with the third centre family's first and second parts;
/// the full re-simulation of every e2e band leaves every existing count
/// unchanged (53 windows), while its own iron-bars window is empty before it
/// and exactly 64 after it (none on the rim). All seven chars (`#` `a` `+` `:`
/// `Q` `S` `T`) are declared verbatim by `CENTER01_2_PALETTE_JSON` (reused as
/// an alias), so no palette entry is introduced and no shared palette changes.
/// The in-game assertion is the exact iron-bars count in this height band; the
/// two `T` wall torches (3,50,4) and (9,50,4) are the property-exact read-back
/// cells.
const CENTER103_BASE_Y: i32 = 48;

/// The fifty-fifth part - the fourth of the third centre family - is laid at
/// y=158. The full fifty-four-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=158..163 are
/// shared with the stair part (its last layer y=158; counted id stone stairs)
/// and the fourth building family's second part (158..163; counted id
/// stone-brick stairs), neither of which this part authors; the full
/// re-simulation of every e2e band leaves every existing count unchanged
/// (54 windows), while its own quartz window is empty before it and exactly
/// 109 after it (102 in-chunk + 7 rim at local x=0, no `Q` cell at local z=0).
/// Its `#` `a` `+` `Q` `S` `T` chars come from `CENTER01_2_PALETTE_JSON` and its
/// `4`/`C` from `CENTER00_2_PALETTE_JSON`, merged into
/// `CENTER10_4_PALETTE_JSON`; no shared palette changes. The in-game assertion
/// is the exact quartz count in this height band; (6,158,1) is a quartz
/// read-back cell and (7,160,4) a property-exact wall torch.
const CENTER104_BASE_Y: i32 = 158;

/// The fifty-sixth part - the first of the fourth centre family - is laid at
/// y=165. The full fifty-five-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so all six layers y=165..170 are
/// shared with the large stone stair (164..170), whose counted id is stone
/// stairs - this part authors none - and the full re-simulation of every e2e
/// band leaves every existing count unchanged (55 windows), while its own
/// iron-bars window is empty before it and exactly 69 after it (44 in-chunk +
/// 12 rim at local x=0 + 12 rim at local z=0, the corner cell counted once
/// more). Every char (`#` `:` `Q` `S` `a`) is declared verbatim by
/// `CENTER01_2_PALETTE_JSON` (reused as an alias), so no palette entry is
/// introduced and no shared palette changes. The in-game assertion is the
/// exact iron-bars count in this height band; (0,166,0) and (1,165,0) are
/// read-back cells and (0,165,0) is the property-exact double slab.
const CENTER111_BASE_Y: i32 = 165;

/// The fifty-seventh part - the second of the library family - is laid at
/// y=238. The full fifty-six-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all), so the band shares four layers
/// with the rail end cap (236..241) and two with the water-filled vertical rail
/// (242..247), whose counted ids (rails, glass) this part does not author in
/// their windows; the full re-simulation of every e2e band leaves every
/// existing count unchanged (56 windows), while its own bookshelf window is
/// empty before it and exactly 84 after it (no rim cell contributes). Its `%`
/// weighted cobweb/air entry comes from the jar's `palettes/common.json`
/// (carried verbatim by `BUILDING_3_4_PALETTE_JSON`) and is appended to
/// `CENTER00_2_PALETTE_JSON`, which declares every other char; no shared
/// palette changes. The in-game assertion is the exact bookshelf count in this
/// height band; (5,239,4) is a bookshelf read-back, (11,239,8) a
/// property-exact north-facing chest and (11,239,6) a weighted `%` cell that
/// resolves to air.
const LIBRARY1003_BASE_Y: i32 = 238;

/// The fifty-eighth part - the third of the library family - is laid at
/// y=238, the same band as `library10_3`, because the jar's
/// `library10_4.json` is byte-identical to it (2,618 B, sha256
/// `ed29c078…`). The full fifty-seven-part base-y table re-derived at this
/// gate is occupied 256 of 256 (no free run at all), and of the 251
/// candidate bases exactly one - 238 - leaves every one of the 57 existing
/// e2e windows unchanged; every other base changes exactly one asserted
/// window (measured, `ports/_shared/evidence/the_lost_cities/library1004/`).
/// The identical copies write the same cells (0 overwritten), so the band is
/// shared with its twin and the two rail parts, whose counted ids (rails,
/// glass) this part does not author in their windows. The in-game leg asserts
/// the band invariant on quartz, an id the earlier library leg does not
/// consume: exactly 187 since the seventh library part was approved at write
/// position 54 (156 + its 31 in-window cells; before it 144 in-chunk + 12 at
/// local x=0), read back at
/// (0,238,4), with the north-facing chest at (11,239,8) property-exact.
const LIBRARY1004_BASE_Y: i32 = 238;

/// The fifty-ninth part - the fourth of the library family - is laid at
/// y=152 and is written **before** its band partners instead of last. Every
/// append-order base changes at least one existing asserted window (the full
/// fifty-eight-part re-simulation over the inclusive 17x17 rim rule: the
/// minimum is one window, e.g. base 238 lowers the bookshelf count 84 -> 57
/// and base 152 lowers the stone-stairs count 28 -> 4), so this port writes
/// `library10_5` first and lets the partners keep their cells; with that
/// order base 152 is one of 37 bases that leaves all 58 existing windows
/// unchanged (measured, `ports/_shared/evidence/the_lost_cities/library1005/`).
/// The band shares all six layers y=152..157 with the normal stone stair
/// (152..158), whose counted id is stone stairs - this part authors none -
/// and its own bookshelf window is empty before it and exactly 33 after it
/// (no rim cell contributes), with the four north-facing chests at
/// (5,153,7)/(7,153,7)/(7,153,9)/(8,153,11), the north-facing wall torch at
/// (3,154,3) and the four weighted `%` cells (all air) surviving. Its chars
/// are all declared by the carried merged library palette, so it reuses
/// `LIBRARY_10_5_PALETTE_JSON` verbatim and no shared palette changes.
const LIBRARY1005_BASE_Y: i32 = 152;

/// The sixtieth part - the fifth of the library family - is laid at y=212 as
/// the **last writer**. The full fifty-nine-part base-y table re-derived at
/// this gate is occupied 256 of 256 (no free run at all). The placement was
/// decided by the sequential harness simulation (fills applied in order, every
/// `execute if block` read-back checked when it runs): base 188 overwrites the
/// second centre family's second part's double-slab read-back at (2,188,0)
/// (hosted run 50551760785 failed exactly there), and no position at 188 keeps
/// every read-back; base 212 as last writer keeps every old read-back, every
/// exact fill count and all 36 of its own bookshelf cells (measured,
/// `ports/_shared/evidence/the_lost_cities/library1001/harness_sim.py`). Its
/// six layers are shared with the first rail dungeon (212..217), whose counted
/// id (iron block) this part does not author in its read-back cells. Its `#`
/// `Q` `a` `S` `L` `T` `%` chars are all declared by the carried merged
/// library palette, so it reuses `LIBRARY_10_1_PALETTE_JSON` verbatim and no
/// shared palette changes. The in-game assertion is the exact bookshelf count
/// in this height band; the double slab at (0,212,1) and the two weighted `%`
/// cells (both air) are the read-backs.
const LIBRARY1001_BASE_Y: i32 = 212;

/// The sixty-first part - the sixth of the library family - is laid at y=238 as
/// the **fifty-eighth writer** (after `library10_3`, before `library10_4` and
/// `library10_1`). The full sixty-part base-y table re-derived at this gate is
/// occupied 256 of 256 (no free run at all) and the exact sequential harness
/// simulation - four chunk copies, so the 17x17 fill window's rim copies are
/// counted as the game counts them, every fill count and every `execute if
/// block` read-back checked when it runs - admits exactly the five write
/// positions 54..58 at base 238 and no other pair (measured,
/// `ports/_shared/evidence/the_lost_cities/library1101/`). The band is shared
/// with `library10_3`, `library10_4` and the two rail parts; the earlier
/// library fills consume the band's bookshelf and quartz before this part's
/// leg, so the leg asserts the band's surviving double-slab invariant: the
/// fill-replace count is exactly 58 (28 of them this part's, the rest
/// partners'), read back property-exact at (13,238,1), with the weighted `%`
/// cells at (6,242,5)/(7,242,7) resolving to air. Its chars are all declared
/// by the carried merged library palette, so it reuses
/// `LIBRARY_11_1_PALETTE_JSON` verbatim and no shared palette changes.
const LIBRARY1101_BASE_Y: i32 = 238;

/// The sixty-second part - the seventh of the library family - is laid at
/// y=238 at write position 54 (after `center10_2`, before `center10_3`). The
/// exact four-chunk sequential simulation over all 62 write positions x 251
/// bases finds no placement that keeps every existing assertion (the stack is
/// saturated: 256 of 256 layers occupied), so the orchestrator ruling of
/// 2026-12-20 approves the closest candidate: exactly one shared-band literal
/// changes (`l1004`'s quartz fill 156 -> 187), every read-back stays intact,
/// and 583 of this part's 708 cells survive - its 32 bookshelves (all on cells
/// the earlier library parts already author as bookshelf) and the band's only
/// cobweb at (7,242,6). Its chars are all declared by the carried merged
/// library palette, so it reuses `LIBRARY_11_2_PALETTE_JSON` verbatim and no
/// shared palette changes.
const LIBRARY1102_BASE_Y: i32 = 238;

/// The sixty-third part - the eighth of the library family - is laid at y=238
/// at write position 60 (after `library11_1`, before `library10_4`). The exact
/// four-chunk sequential simulation over all 63 write positions x 251 bases
/// admits 33 clean pairs with every existing read-back and every exact fill
/// count unchanged; the library band's pairs leave 561 of this part's 697
/// cells surviving and need no shared-band literal update (unlike the seventh
/// library part). Its `w` and `:` chars are not declared by the carried merged
/// library palette, so `LIBRARY_00_1_PALETTE_JSON` is that document plus the
/// two entries from the jar's `default.json`; no shared palette changes.
const LIBRARY0001_BASE_Y: i32 = 238;

/// The sixty-fourth part - the ninth of the library family - is laid at y=238
/// at write position 61 (after `library00_1`, before `library10_4`). The exact
/// four-chunk sequential simulation over all 64 write positions x 251 bases
/// admits five clean pairs (positions 55-58 and 61, all at base 238) with
/// every existing read-back and every exact fill count unchanged; position 61
/// leaves 515 of this part's 691 cells surviving, the best of the five. All
/// seven of its chars are declared by the carried merged library palette, so
/// `LIBRARY_01_1_PALETTE_JSON` is that document verbatim and no shared palette
/// changes.
const LIBRARY0101_BASE_Y: i32 = 238;

/// The sixty-fifth part - the tenth of the library family - is laid at y=224
/// as the **last writer** (write position 64, after `library1001`). The exact
/// four-chunk sequential simulation over all 65 write positions x 251 bases
/// admits seven clean pairs (positions 55-58 and 62-64, all at base 224) with
/// every existing read-back and every exact fill count unchanged; base 224 is
/// the first base in the scan that keeps the whole harness intact, and the
/// part's 676 cells all survive there. The band is the rail dungeon's
/// (224..229), whose counted iron block this part does not author. Its `*`
/// char resolves to `minecraft:potted_cactus`, a block id no other part in the
/// window authors, so the in-game assertion is the exact potted-cactus count.
/// All six of its chars are declared by the carried merged library palette,
/// so `LIBRARY_01_2_PALETTE_JSON` is that document verbatim and no shared
/// palette changes.
const LIBRARY0102_BASE_Y: i32 = 224;

/// The sixty-sixth part - the eleventh of the library family - is laid at
/// y=231 as the **last writer** (write position 65, after `library0102`). The
/// band is saturated (256 of 256 base-y layers occupied), so the exact
/// four-chunk sequential simulation over all 66 write positions x 251 bases
/// admits no clean pair; the standing ruling's single approved fill-count
/// update applies: the third building family's second part's ladder fill moves
/// 6 -> 5 (this part overwrites exactly one of its ladders), with every
/// read-back intact and all 726 of this part's cells surviving. Its `T` cell
/// resolves to a north-facing wall torch at (7,233,12) - air in the 65-part
/// world - and its 18 `L` cells are the only bookshelves in the window, so the
/// in-game assertion is that property-exact read-back plus the exact
/// bookshelf count. Its `:` char is the one char the carried merged library
/// palette does not declare, so `LIBRARY_01_3_PALETTE_JSON` is that document
/// plus the jar's `default.json` entry; no shared palette changes.
const LIBRARY0103_BASE_Y: i32 = 231;

/// The sixty-seventh part - the first of the remaining street family - is laid
/// at y=203 as the **last writer** (write position 66, after `library0103`).
/// The band is saturated (256 of 256 base-y layers occupied), so the exact
/// four-chunk sequential simulation over all 67 write positions x 251 bases
/// decides the placement: (66, 203) is one of its clean pairs - every existing
/// read-back and every exact fill count unchanged - and the sparsest one (41
/// partner cells in the part's 16x16 layer), with all 64 of its `S` cells
/// surviving. Its `S` cells occupy local x=4..11 / z=4..11, so no rim copy
/// counts in the 17x17 window: the in-game slab fill is exactly 64, read back
/// property-exact at (4,203,4) - a cell the 66-part world does not hold as a
/// slab. Both chars `b`/`S` are declared by the carried street palette, so
/// `STREET_PALETTE_JSON` is reused verbatim and no shared palette changes.
const STREETNONE_BASE_Y: i32 = 203;

/// The sixty-eighth part - the second of the remaining street family - is laid
/// at y=204 as the **last writer** (write position 67, after `street_none`).
/// The band is saturated (256 of 256 base-y layers occupied), so the exact
/// four-chunk sequential simulation over all 68 write positions x 251 bases
/// decides the placement: (67, 204) is one of its clean pairs - every existing
/// read-back and every exact fill count unchanged - and the sparsest one (31
/// partner cells in the part's 16x16 layer), with all 60 of its `S` cells
/// surviving. Its `S` ring touches every rim (16 cells at x=0, 16 at z=0, one
/// corner), so the 17x17 window counts 60+16+16+1: the in-game slab fill is
/// exactly 93, read back property-exact at (0,204,0) - a cell the 67-part world
/// does not hold as a slab. `B` is not declared by the carried street palette,
/// so `STREET_FULL_PALETTE_JSON` merges the jar's `default.json` entry and no
/// shared palette changes.
const STREETFULL_BASE_Y: i32 = 204;

/// The sixty-ninth part - the third of the remaining street family - is laid
/// at y=219 as the **last writer** (write position 68, after `street_full`).
/// The band is saturated (256 of 256 base-y layers occupied) and the exact
/// four-chunk sequential simulation over all 69 write positions x 251 bases
/// admits no clean pair, so the standing ruling's single approved fill-count
/// update applies: the third building family's first part's ladder fill moves
/// 6 -> 1 (this part overwrites five of its ladders), with every read-back
/// intact and all 512 `S` + 48 `_` cells surviving. Its `S` runs start at
/// local x=0 in all 8 rows of all 7 slices, so the 17x17x7 window counts
/// 512 + 48 + 56 = 616; the property-exact read-back at (0,219,4) is a cell
/// the 68-part world does not hold as a double slab. `_` is not declared by
/// the carried street palette, so `STREET_STAIR_PALETTE_JSON` merges the
/// jar's `default.json` entry and no shared palette changes.
const STREETSTAIR_BASE_Y: i32 = 219;

/// The seventieth part - the first of the nine large-street family - is laid
/// at y=103 as the **last writer** (write position 69, after `street_stair`).
/// The band is saturated (256 of 256 base-y layers occupied), so the exact
/// four-chunk sequential simulation over all 70 write positions x 251 bases
/// decides the placement: (69, 103) is one of its clean pairs - every existing
/// read-back and every exact fill count unchanged - and the sparsest one (36
/// partner cells in the part's 16x16 layer), with all 192 `l` and 4 `q` cells
/// surviving. Its `l` cells are the interior only (no cell at local x=0 or
/// z=0), so no rim copy counts in the 17x17 window: the in-game slab fill is
/// exactly 192, read back property-exact at (1,103,1) - a cell the 69-part
/// world does not hold as a slab. `l`/`q` are the jar `street_large.json`
/// entries its `refpalette` names and `b` the carried street border, merged in
/// `STREET_LARGE_NONE_PALETTE_JSON`; no shared palette changes.
const STREETLARGENONE_BASE_Y: i32 = 103;

/// The seventy-first part (the second of the nine large-street family) is
/// laid at y=219 as the **last writer** (write position 70, after
/// `street_large_none`). The band is saturated (256 of 256 base-y layers
/// occupied) and the exact four-chunk sequential simulation over all 71 write
/// positions x 251 bases admits four clean pairs, all at base 219, but every
/// one is vacuous: `street_stair`'s own slab fill consumes this part whole, so
/// its selftest would have nothing to invert (0 surviving slab cells). The
/// only one-update candidates with surviving cells sit at base 103, where the
/// down-1 iron-bar fill would go 30 -> 0 and its selftest could no longer fail,
/// which is exactly the case the standing ruling forbids. Base 219 therefore
/// keeps the part's 128 quartz cells (the wall the street_stair fill never
/// touches) and the approved single fill-count update moves `street_stair`'s
/// slab fill 616 -> 936 (320 of this part's 852 slab cells): still non-zero,
/// so that selftest stays able to fail. The quartz read-back at (0,219,7) is
/// fail-capable (no quartz there in the 70-part world) and the 17x7x2 window
/// quartz fill counts 128 + 14 x-rim = 142. `l`/`q` are the jar
/// `street_large.json` entries its `refpalette` names, `b` the carried street
/// border and `_` the jar `default.json` bottom slab, merged in
/// `STREET_LARGE_STAIR_PALETTE_JSON`; no shared palette changes.
const STREETLARGESTAIR_BASE_Y: i32 = 219;

/// The seventy-second part (the third of the nine large-street family) is laid
/// at y=105 as the **last writer** (write position 71, after
/// `street_large_stair`). The band is saturated (256 of 256 base-y layers
/// occupied) and the exact four-chunk sequential simulation over all 72 write
/// positions x 251 bases admits 139 clean pairs; (71, 105) is one of them,
/// with every existing read-back and exact fill count unchanged and all 192
/// `l` plus 32 `q` cells surviving every fill (56 partner cells in its layer).
/// Its `l` cells have 12 at local x=0, none at z=0 or the corner, so the 17x17
/// window slab fill is exactly 204 = 192 + 12. The read-back at (0,105,1) is
/// fail-capable (the 71-part world holds no double slab there). `l`/`q` are
/// the jar `street_large.json` entries its `refpalette` names and `b` the
/// carried street border, merged in `STREET_LARGE_STRAIGHT_PALETTE_JSON`; no
/// shared palette changes and no shared-band fill-count update is needed.
const STREETLARGESTRAIGHT_BASE_Y: i32 = 105;

/// The seventy-third part (the fourth of the nine large-street family) is laid
/// at y=244 as the **last writer** (write position 72, after
/// `street_large_straight`). The band is saturated (256 of 256 base-y layers
/// occupied) and the exact four-chunk sequential simulation over all 73 write
/// positions x 251 bases admits 182 clean pairs; (72, 244) is one of them, with
/// every existing read-back and exact fill count unchanged and all 192 `l`
/// plus 60 `q` cells surviving every fill (80 partner cells in its layer, none
/// of them slabs or quartz; the camera column five cells above the part is open,
/// unlike the denser bases). Its `q` cross-street has 2 cells at local x=0 and
/// 2 at z=0 (none at the corner), so the 17x17 window quartz fill is exactly
/// 64 = 60 + 2 + 2; the read-back at (7,244,0) is fail-capable (the 72-part
/// world holds no quartz there). `l`/`q` are the jar `street_large.json`
/// entries its `refpalette` names and `b` the carried street border, merged in
/// `STREET_LARGE_FULL_PALETTE_JSON`; no shared palette changes and no
/// shared-band fill-count update is needed.
const STREETLARGEFULL_BASE_Y: i32 = 244;

/// The seventy-fourth part (the fifth of the nine large-street family, the
/// byte-identical twin of `street_large_full`) is laid at y=163 as the **last
/// writer** (write position 73, after `street_large_full`). The band is
/// saturated (256 of 256 base-y layers occupied) and the exact four-chunk
/// sequential simulation over all 74 write positions x 251 bases admits 223
/// clean pairs; (73, 163) is one of them, with every existing read-back and
/// exact fill count unchanged and all 192 `l` plus 60 `q` cells surviving every
/// fill (256 partner cells in its layer, every one overwritten by this last
/// writer). It is the only clean base whose camera column (5,164..168,7) is
/// clear (`camera-rank.log`), which is why the denser base is taken. Its `q`
/// cross-street has 2 cells at local x=0 and 2 at z=0 (none at the corner), so
/// the 17x17 window quartz fill is exactly 64 = 60 + 2 + 2; the read-back at
/// (7,163,0) is fail-capable (the 73-part world holds glass there). `l`/`q` are
/// the jar `street_large.json` entries its `refpalette` names and `b` the
/// carried street border, merged in `STREET_LARGE_ALL_PALETTE_JSON`; no shared
/// palette changes and no shared-band fill-count update is needed.
const STREETLARGEALL_BASE_Y: i32 = 163;

/// The seventy-fifth part (the sixth of the nine large-street family, the
/// family's first corner shape) is laid at y=162 as the **last writer** (write
/// position 74, after `street_large_all`). The band is saturated (256 of 256
/// base-y layers occupied) and the exact four-chunk sequential simulation over
/// all 75 write positions x 251 bases admits 261 clean pairs; (74, 162) is one
/// of them, with every existing read-back and exact fill count unchanged and
/// all 156 `l` plus 32 `q` cells surviving every fill (253 partner cells in its
/// layer, every one overwritten by this last writer). It is the only clean
/// base at the last write position whose camera column (5,163..167,7) is clear
/// (`camera-rank.log`). Its `q` bend has 2 cells at local x=0 and 2 at z=0
/// (none at the corner), so the 17x17 window quartz fill is exactly
/// 36 = 32 + 2 + 2 and the slab window 180 = 156 + 12 + 12; the read-back at
/// (7,162,0) is fail-capable (the 74-part world holds no quartz there).
/// `l`/`q` are the jar `street_large.json` entries its `refpalette` names and
/// `b` the carried street border, merged in `STREET_LARGE_BEND_PALETTE_JSON`;
/// no shared palette changes and no shared-band fill-count update is needed.
const STREETLARGEBEND_BASE_Y: i32 = 162;

/// The seventy-sixth part (the seventh of the nine large-street family, the
/// family's end shape) is laid at y=161 as the **last writer** (write
/// position 75, after `street_large_bend`). The band is saturated (256 of 256
/// base-y layers occupied) and the exact four-chunk sequential simulation over
/// all 76 write positions x 251 bases admits 292 clean pairs; (75, 161) is one
/// of them, with every existing read-back and exact fill count unchanged and
/// all 182 `l` plus 28 `q` cells surviving every fill. It is the only clean
/// base at the last write position whose camera column (5,162..166,7) is
/// clear (`camera-rank.log`). Its two `q` rows have 2 cells at local x=0 and
/// none at z=0 or the corner, so the 17x17 window quartz fill is exactly
/// 30 = 28 + 2 and the slab window 194 = 182 + 12; the read-back at (7,161,7)
/// is fail-capable (the 75-part world holds no quartz there). `l`/`q` are the
/// jar `street_large.json` entries its `refpalette` names and `b` the carried
/// street border, merged in `STREET_LARGE_END_PALETTE_JSON`; no shared
/// palette changes and no shared-band fill-count update is needed.
const STREETLARGEEND_BASE_Y: i32 = 161;

#[derive(Default)]
struct Mod;

/// The stateless city generator: the seventy-six decoded parts plus
/// process-stable block keys, requested once at registration. Two worldgen workers may fill
/// neighbouring chunks at once, so nothing here is mutable.
struct CityGenerator {
    street: Vec<runtime::Placement>,
    building: Vec<runtime::Placement>,
    rails: Vec<runtime::Placement>,
    bend: Vec<runtime::Placement>,
    split: Vec<runtime::Placement>,
    down2: Vec<runtime::Placement>,
    down1: Vec<runtime::Placement>,
    building12: Vec<runtime::Placement>,
    center001: Vec<runtime::Placement>,
    shopping1: Vec<runtime::Placement>,
    stairsnormal: Vec<runtime::Placement>,
    stairsbig: Vec<runtime::Placement>,
    building13: Vec<runtime::Placement>,
    center002: Vec<runtime::Placement>,
    library1002: Vec<runtime::Placement>,
    rail_dungeon1: Vec<runtime::Placement>,
    rail_dungeon2: Vec<runtime::Placement>,
    rail_end: Vec<runtime::Placement>,
    rail_vertical: Vec<runtime::Placement>,
    rail_vertical_water: Vec<runtime::Placement>,
    rail_horizontal_water: Vec<runtime::Placement>,
    station_open: Vec<runtime::Placement>,
    street_bend: Vec<runtime::Placement>,
    street_end: Vec<runtime::Placement>,
    street_t: Vec<runtime::Placement>,
    street_all: Vec<runtime::Placement>,
    building14: Vec<runtime::Placement>,
    building15: Vec<runtime::Placement>,
    building16: Vec<runtime::Placement>,
    building17: Vec<runtime::Placement>,
    building18: Vec<runtime::Placement>,
    building19: Vec<runtime::Placement>,
    building21: Vec<runtime::Placement>,
    building22: Vec<runtime::Placement>,
    building23: Vec<runtime::Placement>,
    building24: Vec<runtime::Placement>,
    building31: Vec<runtime::Placement>,
    building32: Vec<runtime::Placement>,
    building33: Vec<runtime::Placement>,
    building34: Vec<runtime::Placement>,
    building41: Vec<runtime::Placement>,
    building42: Vec<runtime::Placement>,
    building43: Vec<runtime::Placement>,
    building44: Vec<runtime::Placement>,
    building51: Vec<runtime::Placement>,
    building52: Vec<runtime::Placement>,
    building53: Vec<runtime::Placement>,
    building54: Vec<runtime::Placement>,
    center003: Vec<runtime::Placement>,
    center011: Vec<runtime::Placement>,
    center012: Vec<runtime::Placement>,
    center101: Vec<runtime::Placement>,
    center102: Vec<runtime::Placement>,
    center103: Vec<runtime::Placement>,
    center104: Vec<runtime::Placement>,
    center111: Vec<runtime::Placement>,
    library1003: Vec<runtime::Placement>,
    library1004: Vec<runtime::Placement>,
    library1101: Vec<runtime::Placement>,
    library1005: Vec<runtime::Placement>,
    library1001: Vec<runtime::Placement>,
    library1102: Vec<runtime::Placement>,
    library0001: Vec<runtime::Placement>,
    library0101: Vec<runtime::Placement>,
    library0102: Vec<runtime::Placement>,
    library0103: Vec<runtime::Placement>,
    street_none: Vec<runtime::Placement>,
    street_full: Vec<runtime::Placement>,
    street_stair: Vec<runtime::Placement>,
    street_large_none: Vec<runtime::Placement>,
    street_large_stair: Vec<runtime::Placement>,
    street_large_straight: Vec<runtime::Placement>,
    street_large_full: Vec<runtime::Placement>,
    street_large_all: Vec<runtime::Placement>,
    street_large_bend: Vec<runtime::Placement>,
    street_large_end: Vec<runtime::Placement>,
    keys: HashMap<String, BlockKey>,
}

impl CityGenerator {
    /// Write one decoded part into the chunk at its own base y.
    fn write_part(
        &self,
        chunk: &mut dyn ChunkAccess,
        placements: &[runtime::Placement],
        base_y: i32,
    ) {
        let pos = chunk.pos();
        for place in placements {
            let Some(&key) = self.keys.get(&place.block) else {
                continue;
            };
            let state = if place.properties.is_empty() {
                chunk.state(key)
            } else {
                let properties: Vec<(&str, &str)> = place
                    .properties
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                chunk.state_with(key, &properties)
            };
            let world = [
                pos.x.saturating_mul(16).saturating_add(place.dx as i32),
                base_y.saturating_add(place.dy as i32),
                pos.z.saturating_mul(16).saturating_add(place.dz as i32),
            ];
            chunk.set_block(world, state);
        }
    }
}

impl ChunkGenerator for CityGenerator {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        if chunk.level() != CITY_GENERATOR {
            return;
        }
        // Written first: every append-order base changes an existing asserted
        // window, while first-write at y=152 leaves all 58 windows unchanged
        // and keeps the part's own bookshelf/chest/torch cells (see
        // `LIBRARY1005_BASE_Y`).
        self.write_part(chunk, &self.library1005, LIBRARY1005_BASE_Y);
        self.write_part(chunk, &self.street, CITY_BASE_Y);
        self.write_part(chunk, &self.building, BUILDING_BASE_Y);
        self.write_part(chunk, &self.rails, RAILS_BASE_Y);
        self.write_part(chunk, &self.bend, BEND_BASE_Y);
        self.write_part(chunk, &self.split, SPLIT_BASE_Y);
        self.write_part(chunk, &self.down2, DOWN2_BASE_Y);
        self.write_part(chunk, &self.down1, DOWN1_BASE_Y);
        self.write_part(chunk, &self.building12, BUILDING12_BASE_Y);
        self.write_part(chunk, &self.center001, CENTER001_BASE_Y);
        self.write_part(chunk, &self.shopping1, SHOPPING1_BASE_Y);
        self.write_part(chunk, &self.stairsnormal, STAIRSNORMAL_BASE_Y);
        self.write_part(chunk, &self.stairsbig, STAIRSBIG_BASE_Y);
        self.write_part(chunk, &self.building13, BUILDING13_BASE_Y);
        self.write_part(chunk, &self.center002, CENTER002_BASE_Y);
        self.write_part(chunk, &self.library1002, LIBRARY1002_BASE_Y);
        self.write_part(chunk, &self.rail_dungeon1, RAILDUNGEON1_BASE_Y);
        self.write_part(chunk, &self.rail_dungeon2, RAILDUNGEON2_BASE_Y);
        self.write_part(chunk, &self.rail_end, RAILEND_BASE_Y);
        self.write_part(chunk, &self.rail_vertical, RAILVERT_BASE_Y);
        self.write_part(chunk, &self.rail_vertical_water, RAILVERTWATER_BASE_Y);
        self.write_part(chunk, &self.rail_horizontal_water, RAILHORZWATER_BASE_Y);
        self.write_part(chunk, &self.station_open, STATIONOPEN_BASE_Y);
        self.write_part(chunk, &self.street_bend, STREETBEND_BASE_Y);
        self.write_part(chunk, &self.street_end, STREETEND_BASE_Y);
        self.write_part(chunk, &self.street_t, STREETT_BASE_Y);
        self.write_part(chunk, &self.street_all, STREETALL_BASE_Y);
        self.write_part(chunk, &self.building14, BUILDING14_BASE_Y);
        self.write_part(chunk, &self.building15, BUILDING15_BASE_Y);
        self.write_part(chunk, &self.building16, BUILDING16_BASE_Y);
        self.write_part(chunk, &self.building17, BUILDING17_BASE_Y);
        self.write_part(chunk, &self.building18, BUILDING18_BASE_Y);
        self.write_part(chunk, &self.building19, BUILDING19_BASE_Y);
        self.write_part(chunk, &self.building21, BUILDING21_BASE_Y);
        self.write_part(chunk, &self.building22, BUILDING22_BASE_Y);
        self.write_part(chunk, &self.building23, BUILDING23_BASE_Y);
        self.write_part(chunk, &self.building24, BUILDING24_BASE_Y);
        self.write_part(chunk, &self.building31, BUILDING31_BASE_Y);
        self.write_part(chunk, &self.building32, BUILDING32_BASE_Y);
        self.write_part(chunk, &self.building33, BUILDING33_BASE_Y);
        self.write_part(chunk, &self.building34, BUILDING34_BASE_Y);
        self.write_part(chunk, &self.building41, BUILDING41_BASE_Y);
        self.write_part(chunk, &self.building42, BUILDING42_BASE_Y);
        self.write_part(chunk, &self.building43, BUILDING43_BASE_Y);
        self.write_part(chunk, &self.building44, BUILDING44_BASE_Y);
        self.write_part(chunk, &self.building51, BUILDING51_BASE_Y);
        self.write_part(chunk, &self.building52, BUILDING52_BASE_Y);
        self.write_part(chunk, &self.building53, BUILDING53_BASE_Y);
        self.write_part(chunk, &self.building54, BUILDING54_BASE_Y);
        self.write_part(chunk, &self.center003, CENTER003_BASE_Y);
        self.write_part(chunk, &self.center011, CENTER011_BASE_Y);
        self.write_part(chunk, &self.center012, CENTER012_BASE_Y);
        self.write_part(chunk, &self.center101, CENTER101_BASE_Y);
        self.write_part(chunk, &self.center102, CENTER102_BASE_Y);
        self.write_part(chunk, &self.library1102, LIBRARY1102_BASE_Y);
        self.write_part(chunk, &self.center103, CENTER103_BASE_Y);
        self.write_part(chunk, &self.center104, CENTER104_BASE_Y);
        self.write_part(chunk, &self.center111, CENTER111_BASE_Y);
        self.write_part(chunk, &self.library1003, LIBRARY1003_BASE_Y);
        self.write_part(chunk, &self.library1101, LIBRARY1101_BASE_Y);
        // Written at position 60 under the exact four-chunk simulation (see
        // `LIBRARY0001_BASE_Y`): every existing read-back and exact fill count
        // is unchanged at y=238.
        self.write_part(chunk, &self.library0001, LIBRARY0001_BASE_Y);
        // Written at position 61 under the exact four-chunk simulation (see
        // `LIBRARY0101_BASE_Y`): every existing read-back and exact fill count
        // is unchanged at y=238.
        self.write_part(chunk, &self.library0101, LIBRARY0101_BASE_Y);
        self.write_part(chunk, &self.library1004, LIBRARY1004_BASE_Y);
        self.write_part(chunk, &self.library1001, LIBRARY1001_BASE_Y);
        // The last writer, at base 224 under the exact four-chunk simulation
        // (see `LIBRARY0102_BASE_Y`): every existing read-back and exact fill
        // count is unchanged.
        self.write_part(chunk, &self.library0102, LIBRARY0102_BASE_Y);
        // The new last writer, at base 231 under the exact four-chunk
        // simulation (see `LIBRARY0103_BASE_Y`): the one approved fill-count
        // update and every read-back are stated there.
        self.write_part(chunk, &self.library0103, LIBRARY0103_BASE_Y);
        // The last writer, at base 203 under the exact four-chunk simulation
        // (see `STREETNONE_BASE_Y`): a clean pair with every read-back and
        // every exact fill count unchanged.
        self.write_part(chunk, &self.street_none, STREETNONE_BASE_Y);
        // The last writer, at base 204 under the exact four-chunk simulation
        // (see `STREETFULL_BASE_Y`): a clean pair with every read-back and
        // every exact fill count unchanged.
        self.write_part(chunk, &self.street_full, STREETFULL_BASE_Y);
        // The new last writer, at base 219 under the exact four-chunk
        // simulation (see `STREETSTAIR_BASE_Y`): the one approved fill-count
        // update and every read-back are stated there.
        self.write_part(chunk, &self.street_stair, STREETSTAIR_BASE_Y);
        // The provisional last writer (see `STREETLARGENONE_BASE_Y`).
        self.write_part(chunk, &self.street_large_none, STREETLARGENONE_BASE_Y);
        // The new last writer (see `STREETLARGESTAIR_BASE_Y`): the one approved
        // fill-count update and every read-back are stated there.
        self.write_part(chunk, &self.street_large_stair, STREETLARGESTAIR_BASE_Y);
        // The last writer (see `STREETLARGESTRAIGHT_BASE_Y`): a clean pair with
        // every read-back and every exact fill count unchanged.
        self.write_part(
            chunk,
            &self.street_large_straight,
            STREETLARGESTRAIGHT_BASE_Y,
        );
        // The last writer (see `STREETLARGEFULL_BASE_Y`): a clean pair with
        // every read-back and every exact fill count unchanged.
        self.write_part(chunk, &self.street_large_full, STREETLARGEFULL_BASE_Y);
        // The new last writer (see `STREETLARGEALL_BASE_Y`): a clean pair with
        // every read-back and every exact fill count unchanged.
        self.write_part(chunk, &self.street_large_all, STREETLARGEALL_BASE_Y);
        // The new last writer (see `STREETLARGEBEND_BASE_Y`): a clean pair with
        // every read-back and every exact fill count unchanged.
        self.write_part(chunk, &self.street_large_bend, STREETLARGEBEND_BASE_Y);
        // The new last writer (see `STREETLARGEEND_BASE_Y`): a clean pair with
        // every read-back and every exact fill count unchanged.
        self.write_part(chunk, &self.street_large_end, STREETLARGEEND_BASE_Y);
    }

    fn vanilla_stages(&self) -> VanillaStages {
        // The parts are the level's whole terrain: no vanilla surface, carvers,
        // structures or features are applied over them.
        VanillaStages::default()
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        let street = runtime::decode_city(runtime::STREET_PART_JSON, runtime::STREET_PALETTE_JSON)
            .expect("the embedded street part and palette decode");
        // The building's `#` char is a `variant` palette entry; resolve it
        // through the jar's variants/stonebrick.json before decoding.
        let variants =
            runtime::VariantTable::from_files(&[("stonebrick", runtime::STONEBRICK_VARIANT_JSON)])
                .expect("the embedded jar variant decodes");
        let building = runtime::decode_city_with_variants(
            runtime::BUILDING_PART_JSON,
            runtime::BUILDING_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building part and merged palette decode");
        // The rail part's `y` char is the same jar `variant: stonebrick` entry,
        // so the variant table built above resolves it too. Its `e`/`f` chars
        // come from `palettes/rails.json` through the part's `refpalette`.
        let rails = runtime::decode_city_with_variants(
            runtime::RAILS_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail part and merged palette decode");
        // The bend reuses the same jar `palettes/rails.json` entries and the
        // same stonebrick variant as the horizontal line; only its part bytes
        // are new. Its `k`/`r`/`s`/`m` chars resolve to rail shapes no other
        // decoded part writes.
        let bend = runtime::decode_city_with_variants(
            runtime::RAILS_BEND_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail bend part and merged palette decode");
        // The split reuses the same jar `palettes/rails.json` entries (including
        // the `n`/`q` north_east/south_east shapes no other part writes) and the
        // same stonebrick variant; only its part bytes are new.
        let split = runtime::decode_city_with_variants(
            runtime::RAILS_3SPLIT_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail split part and merged palette decode");
        // The descent reuses the same jar `palettes/rails.json` entries — in
        // particular `j`/`i`, the ascending_east rail shapes no other decoded
        // part writes — and the same stonebrick variant; its 18 slices span a
        // taller y range than the earlier six-layer parts.
        let down2 = runtime::decode_city_with_variants(
            runtime::RAILS_DOWN2_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail descent part and merged palette decode");
        // The first descent reuses the same jar `palettes/rails.json` entries —
        // in particular `j`, the ascending_east rail — and the same stonebrick
        // variant. Its `:`/`_` chars are the two `palettes/default.json` entries
        // absent from the plain rail palette, carried in a merged palette below.
        let down1 = runtime::decode_city_with_variants(
            runtime::RAILS_DOWN1_PART_JSON,
            runtime::RAILS_DOWN1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded first descent part and merged palette decode");
        // The eighth part is the second six-layer building. Its `#`/`a`/`@`
        // chars use the standard building palette and stonebrick variant above;
        // `Q` and `:` are the two `palettes/default.json` entries added to its
        // merged palette (quartz_block and iron_bars). No new decoder form, SDK
        // API or manifest key is needed.
        let building12 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_2_PART_JSON,
            runtime::BUILDING_1_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded second building part and merged palette decode");
        // The ninth part is the city centre. Its `#`/`a` chars use the standard
        // building palette and stonebrick variant above; `Q`, `S` and the one
        // new `)` char are three `palettes/default.json` entries added to its
        // merged palette (quartz_block, double smooth-stone slab and the south
        // quartz stairs). No new decoder form, SDK API or manifest key is needed.
        let center001 = runtime::decode_city_with_variants(
            runtime::CENTER00_1_PART_JSON,
            runtime::CENTER00_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded city-centre part and merged palette decode");
        // The tenth part is the six-layer shopping-open front. Its only char is
        // `w`, the verbatim `palettes/default.json` entry `minecraft:cobblestone_wall`
        // carried in its merged palette; no decoder form, SDK API or manifest key
        // is new. Its twelve cells occupy y=140..145 above the city centre.
        let shopping1 = runtime::decode_city_with_variants(
            runtime::SHOPPING_OPEN01_1_PART_JSON,
            runtime::SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping-open part and merged palette decode");
        // The eleventh part is the seven-layer stone stair. Its `x` char uses
        // the same jar stonebrick variant; `_` and the one new `/` char are the
        // three `palettes/default.json` entries carried verbatim in its merged
        // palette. Its 6x11 footprint needs no new decoder form or SDK key.
        let stairsnormal = runtime::decode_city_with_variants(
            runtime::STAIRSNORMAL_PART_JSON,
            runtime::STAIRSNORMAL_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded stairsnormal part and merged palette decode");
        // The twelfth part is the seven-layer large stone stair. Its `x`, `/`
        // and `_` chars are exactly the three entries already carried verbatim
        // in `STAIRSNORMAL_PALETTE_JSON`, so only its part bytes are new; it is
        // laid at y=164..170, a band disjoint from the earlier stair's y=152..158.
        let stairsbig = runtime::decode_city_with_variants(
            runtime::STAIRSBIG_PART_JSON,
            runtime::STAIRSNORMAL_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded stairsbig part and verbatim stair palette decode");
        // The thirteenth part is the third six-layer building. Its `#`/`a`/`@`
        // chars use the merged building palette and stonebrick variant above;
        // `W` is the one new id, copied verbatim from `palettes/common.json`
        // (minecraft:water) into its merged palette. `:` is the already-carried
        // iron-bars entry from `palettes/default.json`. No decoder form, SDK
        // API or manifest key is new; it is laid at y=176..181.
        let building13 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_3_PART_JSON,
            runtime::BUILDING_1_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded third building part and merged palette decode");
        // The fourteenth part is the second city centre. Its `#`/`a`/`Q`/`S`/`)`
        // chars use the carried centre palette and stonebrick variant; `1`, `4`
        // and `C` are three `palettes/common.json` entries (spawner twice and
        // the one new id, a north-facing chest) added to its merged palette.
        // No decoder form, SDK API or manifest key is new; it is laid at
        // y=188..193.
        let center002 = runtime::decode_city_with_variants(
            runtime::CENTER00_2_PART_JSON,
            runtime::CENTER00_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded second city-centre part and merged palette decode");
        // The fifteenth part is the six-layer library. Its `#`/`a`/`Q`/`S`/`L`/
        // `T` chars use the carried centre palette and stonebrick variant; `.`
        // and `-` are two more `palettes/common.json` entries (oak fence and
        // oak pressure plate) added to its merged palette. No decoder form,
        // SDK API or manifest key is new; it is laid at y=200..205.
        let library1002 = runtime::decode_city_with_variants(
            runtime::LIBRARY_10_2_PART_JSON,
            runtime::LIBRARY_10_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library part and merged palette decode");
        // The sixteenth part is the six-layer rail dungeon. Its `#`/`a`/`Q`/
        // `S`/`C`/`1`/`4` chars use the carried centre palette and stonebrick
        // variant; `y`/`~` come from the part's `refpalette: rails` entries and
        // `!` is the new weighted treasure entry copied verbatim from
        // `palettes/common.json`. No decoder form, SDK API or manifest key is
        // new; it is laid at y=212..217.
        let rail_dungeon1 = runtime::decode_city_with_variants(
            runtime::RAIL_DUNGEON1_PART_JSON,
            runtime::RAIL_DUNGEON1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail dungeon part and merged palette decode");
        // The seventeenth part is the second six-layer rail dungeon. All five of
        // its chars (`y`/`~` from `refpalette: rails`, `1`/`F`/`!` from
        // `palettes/common.json`) are already carried verbatim in the first
        // dungeon's merged palette, so only the part bytes are new. Laid at
        // y=224..229, disjoint from the first dungeon's y=212..217.
        let rail_dungeon2 = runtime::decode_city_with_variants(
            runtime::RAIL_DUNGEON2_PART_JSON,
            runtime::RAIL_DUNGEON2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded second rail dungeon part and palette decode");
        // The eighteenth part is the six-layer rail end cap. All six of its
        // chars (`y`/`~`, `e`/`f`, `g`, `T`) are already carried verbatim in
        // `RAILS_PALETTE_JSON`, so only the 2,643-byte part is new. It is laid
        // at y=236..241, disjoint from the lower rail line's y=54..59.
        let rail_end = runtime::decode_city_with_variants(
            runtime::RAILS_HORIZONTAL_END_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail end part and verbatim rail palette decode");
        // The nineteenth part is the six-layer vertical rail. All six of its
        // chars (`y`/`~`, `k`, `m`, `g`, `T`) are already carried verbatim in
        // `RAILS_PALETTE_JSON`, so only the 2,643-byte part is new. It is laid
        // at y=248..253, above the end cap's y=236..241.
        let rail_vertical = runtime::decode_city_with_variants(
            runtime::RAILS_VERTICAL_PART_JSON,
            runtime::RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded vertical rail part and verbatim rail palette decode");
        // The twentieth part is the six-layer water-filled vertical rail. Six of
        // its seven chars are already carried verbatim in `RAILS_PALETTE_JSON`;
        // the `+` char is not, and the jar's `palettes/glass_full.json` declares it
        // `minecraft:glass`, which the merged palette appends. It is laid at
        // y=242..247, between the end cap and the vertical rail.
        let rail_vertical_water = runtime::decode_city_with_variants(
            runtime::RAILS_VERTICAL_WATER_PART_JSON,
            runtime::RAILS_VERTICAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded vertical-water part and merged rail palette decode");
        // The twenty-first part is the six-layer water-filled horizontal rail.
        // Five of its six chars are already carried verbatim in
        // `RAILS_PALETTE_JSON`; the `+` char reuses slice 21's merged palette
        // verbatim (the alias carries the one `minecraft:glass` entry), so no
        // shared palette changes. It is laid at y=24..29, between the split
        // (y=18..23) and the bend (y=36..41).
        let rail_horizontal_water = runtime::decode_city_with_variants(
            runtime::RAILS_HORIZONTAL_WATER_PART_JSON,
            runtime::RAILS_HORIZONTAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded horizontal-water part and merged rail palette decode");
        // The twenty-second part is the two-layer station sibling of the
        // horizontal rail line. Four of its five chars are already carried
        // verbatim in `RAILS_PALETTE_JSON`; the `Q` char is not, and the jar's
        // `palettes/default.json` declares it `minecraft:quartz_block`, which
        // the merged station palette appends. It is laid at y=30..31, between
        // the horizontal-water part (y=24..29) and the bend (y=36..41).
        let station_open = runtime::decode_city_with_variants(
            runtime::STATION_OPEN_PART_JSON,
            runtime::STATION_OPEN_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded station part and merged station palette decode");
        // The twenty-third part is the one-layer street-bend sibling of
        // the straight street. Both of its chars (`S`/`b`) are already
        // carried verbatim in `STREET_PALETTE_JSON`, so only its part
        // bytes are new. It is laid at y=32..32, between the station
        // part (y=30..31) and the bend (y=36..41).
        let street_bend =
            runtime::decode_city(runtime::STREET_BEND_PART_JSON, runtime::STREET_PALETTE_JSON)
                .expect("the embedded street-bend part and street palette decode");
        // The twenty-fourth part is the one-layer street-end sibling of
        // the straight street. Both of its chars (`S`/`b`) are already
        // carried verbatim in `STREET_PALETTE_JSON`, so only its part
        // bytes are new. It is laid at y=33..33, between the street
        // bend (y=32..32) and the bend (y=36..41).
        let street_end =
            runtime::decode_city(runtime::STREET_END_PART_JSON, runtime::STREET_PALETTE_JSON)
                .expect("the embedded street-end part and street palette decode");
        // The twenty-fifth part is the one-layer street-T sibling of
        // the straight street. Both of its chars (`S`/`b`) are already
        // carried verbatim in `STREET_PALETTE_JSON`, so only its part
        // bytes are new. It is laid at y=34..34, between the street
        // end (y=33..33) and the bend (y=36..41).
        let street_t =
            runtime::decode_city(runtime::STREET_T_PART_JSON, runtime::STREET_PALETTE_JSON)
                .expect("the embedded street-T part and street palette decode");
        // The twenty-sixth part is the one-layer street-all sibling of
        // the straight street. Both of its chars (`S`/`b`) are already
        // carried verbatim in `STREET_PALETTE_JSON`, so only its part
        // bytes are new. It is laid at y=35..35, between the street
        // T (y=34..34) and the bend (y=36..41).
        let street_all =
            runtime::decode_city(runtime::STREET_ALL_PART_JSON, runtime::STREET_PALETTE_JSON)
                .expect("the embedded street-all part and street palette decode");
        // The twenty-seventh part is the fourth six-layer building.
        // Every char is already carried verbatim in
        // `BUILDING_1_3_PALETTE_JSON`, so only its part bytes are new.
        // It is laid at y=42..47, between the bend (y=36..41) and the
        // horizontal rail line (y=54..59).
        let building14 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_4_PART_JSON,
            runtime::BUILDING_1_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_4 part and merged palette decode");
        // The twenty-eighth part is the fifth six-layer building. Its
        // `#`/`a`/`@`/`l`/`L`/`Q`/`1`/`F`/`T` chars use the carried
        // building1_3 palette and stonebrick variant; `X` and `C` are the
        // two chars that palette does not declare, carried verbatim in the
        // merged `BUILDING_1_5_PALETTE_JSON` (infested stone bricks from
        // bricks_standard, the chest from common). It is laid at y=48..53,
        // between the fourth building (y=42..47) and the rail line
        // (y=54..59).
        let building15 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_5_PART_JSON,
            runtime::BUILDING_1_5_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_5 part and merged palette decode");
        // The twenty-ninth part is the sixth six-layer building. Every char
        // is already declared verbatim in the carried building1_3 palette,
        // so it decodes against it unchanged; only the part bytes are new.
        // It is laid at y=60..65, between the horizontal rail line
        // (y=54..59) and the first building (y=72..77).
        let building16 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_6_PART_JSON,
            runtime::BUILDING_1_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_6 part and carried palette decode");
        // The thirtieth part is the seventh six-layer building. Every char
        // is already declared verbatim in the carried building1_3 palette,
        // so it decodes against it unchanged; only the part bytes are new.
        // It is laid at y=66..71, between the sixth building (y=60..65)
        // and the big building (y=72..77).
        let building17 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_7_PART_JSON,
            runtime::BUILDING_1_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_7 part and carried palette decode");
        // The thirty-first part is the eighth six-layer building. Every char
        // is already declared verbatim in the carried building1_3 palette,
        // so it decodes against it unchanged; only the part bytes are new.
        // It is laid at y=78..83, between the big building (y=72..77) and
        // the street (y=90).
        let building18 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_8_PART_JSON,
            runtime::BUILDING_1_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_8 part and carried palette decode");
        // The thirty-second part is the ninth six-layer building. Its `X`/`C`
        // chars are not declared by the carried building1_3 palette; both are
        // already carried verbatim by the merged `BUILDING_1_5_PALETTE_JSON`
        // (infested stone bricks, north-facing chest), so it decodes against
        // that palette by alias and no shared palette changes. It is laid at
        // y=84..89, between the eighth building (y=78..83) and the street (y=90).
        let building19 = runtime::decode_city_with_variants(
            runtime::BUILDING_1_9_PART_JSON,
            runtime::BUILDING_1_5_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building1_9 part and aliased palette decode");
        // The thirty-third part is the first part of the second building
        // family. Its `#`/`a`/`l` chars are already carried verbatim by the
        // standard palettes; `$` is the one char no carried palette declares,
        // copied from `palettes/bricks_standard.json` into its own merged
        // palette (`minecraft:smooth_stone_slab[type=double]`). No shared
        // palette changes. It is laid at y=122..127, between the second
        // building (y=116..121) and the first city centre (y=128..133).
        let building21 = runtime::decode_city_with_variants(
            runtime::BUILDING_2_1_PART_JSON,
            runtime::BUILDING_2_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building2_1 part and merged palette decode");
        // The thirty-fourth part is the second part of the second building
        // family. Its `#`/`a`/`$`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and `F`/`1`/`C`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_2_2_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=134..139, between the first city centre (y=128..133) and the
        // shopping-open front (y=140..145).
        let building22 = runtime::decode_city_with_variants(
            runtime::BUILDING_2_2_PART_JSON,
            runtime::BUILDING_2_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building2_2 part and merged palette decode");
        // The thirty-fifth part is the third part of the second building
        // family. Its `#`/`a`/`$`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and `F`/`1`/`C`/`T`/`L` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_2_3_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=146..151, between the shopping-open front (y=140..145) and the
        // stone stair (y=152..158).
        let building23 = runtime::decode_city_with_variants(
            runtime::BUILDING_2_3_PART_JSON,
            runtime::BUILDING_2_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building2_3 part and merged palette decode");
        // The thirty-sixth part is the fourth part of the second building
        // family. Its `#`/`a`/`$`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and `*`/`:`/`1`/`F`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_2_4_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=206..211, between the library (y=200..205) and the first rail
        // dungeon (y=212..217).
        let building24 = runtime::decode_city_with_variants(
            runtime::BUILDING_2_4_PART_JSON,
            runtime::BUILDING_2_4_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building2_4 part and merged palette decode");
        // The thirty-seventh part is the first part of the third building
        // family. Its `#`/`a`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and its `T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_3_1_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=218..223, between the two rail dungeons (y=212..217 and
        // y=224..229).
        let building31 = runtime::decode_city_with_variants(
            runtime::BUILDING_3_1_PART_JSON,
            runtime::BUILDING_3_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building3_1 part and merged palette decode");
        // The thirty-eighth part is the second part of the third building
        // family. Its `#`/`a`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and its `:`/`1`/`F`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_3_2_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=230..235, between the second rail dungeon (y=224..229) and the
        // rail end cap (y=236..241).
        let building32 = runtime::decode_city_with_variants(
            runtime::BUILDING_3_2_PART_JSON,
            runtime::BUILDING_3_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building3_2 part and merged palette decode");
        // The thirty-ninth part is the third part of the third building
        // family. Its `#`/`a`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON` and its `F`/`L`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`; the merged `BUILDING_3_3_PALETTE_JSON`
        // declares each once by alias and no shared palette changes. It is laid
        // at y=182..187, the first exactly-six free band below the occupied
        // ones (above y=235 only 254..255 remains, two layers).
        let building33 = runtime::decode_city_with_variants(
            runtime::BUILDING_3_3_PART_JSON,
            runtime::BUILDING_3_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building3_3 part and merged palette decode");

        // The fortieth part is the fourth and last part of the third building
        // family. Its `#`/`a`/`l` chars are carried by the merged
        // `BUILDING_2_1_PALETTE_JSON`, its `1`/`C`/`F`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`, and its `%` (a weighted cobweb/air
        // entry) is copied verbatim from the jar's `common.json`; the merged
        // `BUILDING_3_4_PALETTE_JSON` declares each once by alias and no
        // shared palette changes. It is laid at y=194..199, the only
        // exactly-six free band left (between center00_2's 188..193 and
        // library10_2's 200..205).
        let building34 = runtime::decode_city_with_variants(
            runtime::BUILDING_3_4_PART_JSON,
            runtime::BUILDING_3_4_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building3_4 part and merged palette decode");

        // The forty-first part is the first part of the fourth building
        // family. Its `#`/`a` chars are carried by
        // `BUILDING_2_1_PALETTE_JSON`, its `S` by `STREET_PALETTE_JSON`, its
        // `1`/`C`/`F`/`T`/`:`/`*` by the shared `BUILDING_1_5_PALETTE_JSON`,
        // and its `c`/`d` (stone-brick stairs, south/bottom and north/top) are
        // the jar's `palettes/default.json` entries no carried palette
        // declares; the merged `BUILDING_4_1_PALETTE_JSON` declares each once
        // by alias and no shared palette changes. It is laid at y=91..96, the
        // bottom of the first free run with at least six layers (91..99).
        let building41 = runtime::decode_city_with_variants(
            runtime::BUILDING_4_1_PART_JSON,
            runtime::BUILDING_4_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building4_1 part and merged palette decode");

        // The forty-second part is the second part of the fourth building
        // family. Its `#`/`a` chars are carried by
        // `BUILDING_2_1_PALETTE_JSON`, its `S` by `STREET_PALETTE_JSON`, its
        // `1`/`C`/`F`/`T`/`:` by the shared `BUILDING_1_5_PALETTE_JSON`,
        // and its `c`/`d` (stone-brick stairs, south/bottom and north/top) are
        // the jar's `palettes/default.json` entries no carried palette
        // declares; the merged `BUILDING_4_2_PALETTE_JSON` declares each once
        // by alias and no shared palette changes. It is laid at y=158..163,
        // one layer shared with stairsnormal's 152..158 (a different counted
        // id; no six-layer free run exists at this pin).
        let building42 = runtime::decode_city_with_variants(
            runtime::BUILDING_4_2_PART_JSON,
            runtime::BUILDING_4_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building4_2 part and merged palette decode");

        // The forty-third part is the third part of the fourth building
        // family. Its `#`/`a` chars are carried by
        // `BUILDING_2_1_PALETTE_JSON`, its `S` by `STREET_PALETTE_JSON`, its
        // `F`/`:` by the shared `BUILDING_1_5_PALETTE_JSON`, and its
        // `Q`/`c`/`d` (quartz block; stone-brick stairs, south/bottom and
        // north/top) are the jar's `palettes/default.json` entries no carried
        // palette declares; the merged `BUILDING_4_3_PALETTE_JSON` declares
        // each once by alias and no shared palette changes. It is laid at
        // y=171..176, one layer shared with building13's 176..181 (whose
        // counted id is water, which this part does not author; no six-layer
        // free run exists at this pin).
        let building43 = runtime::decode_city_with_variants(
            runtime::BUILDING_4_3_PART_JSON,
            runtime::BUILDING_4_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building4_3 part and merged palette decode");

        // The forty-fourth part is the fourth and last part of the fourth
        // building family. Its `#`/`a` chars are carried by
        // `BUILDING_2_1_PALETTE_JSON`, its `S` by `STREET_PALETTE_JSON`, its
        // `F`/`:`/`T` by the shared `BUILDING_1_5_PALETTE_JSON`, and its
        // `c`/`d` (stone-brick stairs, south/bottom and north/top) are the
        // jar's `palettes/default.json` entries no carried palette declares;
        // the merged `BUILDING_4_4_PALETTE_JSON` declares each once by alias
        // and no shared palette changes. It is laid at y=0..5, sharing the two
        // layers y=4..5 with rails_down2's 4..21 (whose counted id is a rail,
        // which this part does not author; no six-layer free run exists at
        // this pin).
        let building44 = runtime::decode_city_with_variants(
            runtime::BUILDING_4_4_PART_JSON,
            runtime::BUILDING_4_4_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building4_4 part and merged palette decode");

        // The forty-fifth part is the first part of the fifth building
        // family. Its `#`/`a`/`l` chars are carried by
        // `BUILDING_2_1_PALETTE_JSON`, its `D`/`F`/`L`/`T` by the shared
        // `BUILDING_1_5_PALETTE_JSON`, its `=`/`_` are the jar's
        // `palettes/default.json` entries and its `K`/`-`/`.` the jar's
        // `palettes/common.json` entries no carried palette declares; the
        // merged `BUILDING_5_1_PALETTE_JSON` declares each once by alias and
        // no shared palette changes. It is laid at y=110..115, sharing the two
        // layers y=110..111 with rails_down1's 100..111 (whose counted id is
        // iron bars, which this part does not author; no six-layer free run
        // exists at this pin).
        let building51 = runtime::decode_city_with_variants(
            runtime::BUILDING_5_1_PART_JSON,
            runtime::BUILDING_5_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building5_1 part and merged palette decode");

        // The forty-sixth part is the second part of the fifth building
        // family. All seven of its chars are declared verbatim by
        // `BUILDING_5_1_PALETTE_JSON`, so no palette entry is introduced and
        // no shared palette changes. It is laid at y=97..102, sharing the
        // three layers y=100..102 with rails_down1's 100..111 (whose counted
        // id is iron bars, which this part does not author; no six-layer free
        // run exists at this pin).
        let building52 = runtime::decode_city_with_variants(
            runtime::BUILDING_5_2_PART_JSON,
            runtime::BUILDING_5_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building5_2 part and carried palette decode");

        // The forty-seventh part is the third part of the fifth building
        // family. All nine of its chars are declared verbatim by
        // `BUILDING_5_1_PALETTE_JSON`, so no palette entry is introduced and
        // no shared palette changes. It is laid at y=250..255, sharing the
        // four layers y=250..253 with rails_vertical's 248..253 (whose
        // counted id is a rail, which this part does not author) plus the
        // two free layers 254..255; no six-layer free run exists at this pin.
        let building53 = runtime::decode_city_with_variants(
            runtime::BUILDING_5_3_PART_JSON,
            runtime::BUILDING_5_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building5_3 part and carried palette decode");

        // The forty-eighth part is the fourth and last part of the fifth
        // building family. All six of its chars are declared verbatim by
        // `BUILDING_5_1_PALETTE_JSON`, so no palette entry is introduced and
        // no shared palette changes. It is laid at y=6..11, sharing all six
        // layers with rails_down2's 4..21 (whose counted id is an ascending
        // east rail, which this part does not author; no free run exists at
        // this pin).
        let building54 = runtime::decode_city_with_variants(
            runtime::BUILDING_5_4_PART_JSON,
            runtime::BUILDING_5_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded building5_4 part and carried palette decode");

        // The forty-ninth part is the third and last city-centre variant. All
        // seven of its chars are declared verbatim by `CENTER00_2_PALETTE_JSON`
        // (reused as an alias), so no palette entry is introduced and no shared
        // palette changes. It is laid at y=12..17, sharing all six layers with
        // rails_down2's 4..21 (whose counted id is an ascending-east rail, which
        // this part does not author; no free run exists at this pin). Its twelve
        // `)` cells duplicate the two earlier centres' cells, so the in-game
        // assertion is the disjoint band's exact count.
        let center003 = runtime::decode_city_with_variants(
            runtime::CENTER00_3_PART_JSON,
            runtime::CENTER00_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center00_3 part and carried palette decode");

        // The fiftieth part is the first of the second city-centre family. All
        // five of its chars are declared verbatim by `CENTER00_1_PALETTE_JSON`
        // (reused as an alias), so no palette entry is introduced and no shared
        // palette changes. It is laid at y=18..23, sharing all six layers with
        // rails_3split's 18..23 and four with rails_down2's 4..21 (whose counted
        // ids are rails this part does not author; no free run exists at this
        // pin). Its 96 `a` glass cells span all six layers, so the in-game
        // assertion is the disjoint band's exact count.
        let center011 = runtime::decode_city_with_variants(
            runtime::CENTER01_1_PART_JSON,
            runtime::CENTER01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center01_1 part and carried palette decode");

        // The fifty-first part is the second of the second centre family. Its
        // `#`/`Q`/`S`/`T`/`a` chars are carried by the first-centre palette; the
        // `+` glass and `:` iron-bars chars are the two entries no centre
        // palette declares, merged verbatim from `glass_full.json` and
        // `default.json` in its own palette, so no shared palette changes. It
        // is laid at y=188..193, all six layers shared with the second city
        // centre (whose counted id is a chest this part does not author; no
        // free run exists at this pin). Its iron bars are the in-game assertion
        // because that window is empty before it.
        let center012 = runtime::decode_city_with_variants(
            runtime::CENTER01_2_PART_JSON,
            runtime::CENTER01_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center01_2 part and merged palette decode");

        // The fifty-second part is the first of the third centre family. Its
        // `#`/`Q`/`S`/`a` chars are all declared verbatim by
        // `CENTER00_1_PALETTE_JSON` (reused as an alias), so no palette entry
        // is introduced and no shared palette changes. It is laid at y=48..53,
        // all six layers shared with the fifth building (whose counted id is a
        // chest this part does not author; no free run exists at this pin). Its
        // double slabs are the in-game assertion because that window is empty
        // before it.
        let center101 = runtime::decode_city_with_variants(
            runtime::CENTER10_1_PART_JSON,
            runtime::CENTER10_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center10_1 part and carried palette decode");

        // The fifty-third part is the second of the third centre family. Its
        // six chars (`#` `a` `+` `1` `Q` `S`) are all declared verbatim by
        // `CENTER01_2_PALETTE_JSON` (reused as an alias), so no palette entry
        // is introduced and no shared palette changes. It is laid at y=48..53,
        // all six layers shared with the fifth building and the third centre
        // family's first part (no free run exists at this pin); the full
        // re-simulation keeps every existing count unchanged. Its spawners are
        // the in-game assertion because that window is empty before it.
        let center102 = runtime::decode_city_with_variants(
            runtime::CENTER10_2_PART_JSON,
            runtime::CENTER10_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center10_2 part and carried palette decode");

        // The fifty-fourth part is the third of the third centre family. Its
        // seven chars (`#` `a` `+` `:` `Q` `S` `T`) are all declared verbatim by
        // `CENTER01_2_PALETTE_JSON` (reused as an alias), so no palette entry
        // is introduced and no shared palette changes. It is laid at y=48..53,
        // all six layers shared with the fifth building and the third centre
        // family's first two parts (no free run exists at this pin); the full
        // re-simulation keeps every existing count unchanged. Its iron bars are
        // the in-game assertion because that window is empty before it.
        let center103 = runtime::decode_city_with_variants(
            runtime::CENTER10_3_PART_JSON,
            runtime::CENTER10_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center10_3 part and carried palette decode");

        // The fifty-fifth part is the fourth of the third centre family. Its
        // `#` `a` `+` `Q` `S` `T` chars are declared verbatim by
        // `CENTER01_2_PALETTE_JSON`, and its `4` spawner / `C` chest only by
        // `CENTER00_2_PALETTE_JSON`, so `CENTER10_4_PALETTE_JSON` merges the
        // two without touching either shared palette. It is laid at y=158..163,
        // all six layers shared with the stair part's last layer and the fourth
        // building family's second part (no free run exists at this pin); the
        // full re-simulation keeps every existing count unchanged. Its quartz
        // is the in-game assertion because that window is empty before it.
        let center104 = runtime::decode_city_with_variants(
            runtime::CENTER10_4_PART_JSON,
            runtime::CENTER10_4_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center10_4 part and merged palette decode");

        // The fifty-sixth part is the first of the fourth centre family. Its
        // five chars (`#` `:` `Q` `S` `a`) are all declared verbatim by
        // `CENTER01_2_PALETTE_JSON` (reused as an alias), so no palette entry
        // is introduced and no shared palette changes. It is laid at y=165..170,
        // all six layers shared with the large stone stair (164..170; no free
        // run exists at this pin); the full re-simulation keeps every existing
        // count unchanged. Its iron bars are the in-game assertion because that
        // window is empty before it.
        let center111 = runtime::decode_city_with_variants(
            runtime::CENTER11_1_PART_JSON,
            runtime::CENTER11_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded center11_1 part and carried palette decode");

        // The fifty-seventh part is the second of the library family. Its `%`
        // weighted cobweb/air entry is the only char not declared by
        // `CENTER00_2_PALETTE_JSON`, so `LIBRARY_10_3_PALETTE_JSON` appends that
        // one entry verbatim (from `BUILDING_3_4_PALETTE_JSON`) without touching
        // any shared palette. It is laid at y=238..243, sharing four layers with
        // the rail end cap and two with the water-filled vertical rail (no free
        // run exists at this pin); the full re-simulation keeps every existing
        // count unchanged. Its bookshelves are the in-game assertion because
        // that window is empty before it.
        let library1003 = runtime::decode_city_with_variants(
            runtime::LIBRARY_10_3_PART_JSON,
            runtime::LIBRARY_10_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library10_3 part and merged palette decode");

        // The fifty-eighth part is the third of the library family. The jar's
        // `library10_4.json` is byte-identical to `library10_3` (2,618 B,
        // sha256 `ed29c078…`), so it reuses the carried palette verbatim and
        // introduces no entry. The full fifty-seven-part base-y table is
        // occupied 256 of 256; base 238 is the only one of the 251 candidate
        // bases whose re-simulation changes none of the 57 existing windows
        // (every other base changes exactly one asserted window), so it is
        // laid at y=238..243, sharing the band with its twin and the two rail
        // parts. The two identical copies write the same cells (0 overwritten),
        // so the in-game leg asserts the band invariant on an id the earlier
        // library leg does not consume (quartz 156 = 144 in-chunk + 12 at
        // local x=0).
        let library1004 = runtime::decode_city_with_variants(
            runtime::LIBRARY_10_4_PART_JSON,
            runtime::LIBRARY_10_4_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library10_4 part and carried palette decode");

        // The sixty-first part is the sixth of the library family. Its chars
        // are all declared by the carried merged library palette, so it
        // reuses it verbatim and introduces no entry. The exact sequential
        // simulation (rim copies included) admits only base 238 with write
        // positions 54..58; it is written 58th - after `library10_3`, before
        // `library10_4` and `library10_1` - sharing the library band with
        // them and the two rail parts (see `LIBRARY1101_BASE_Y`).
        let library1101 = runtime::decode_city_with_variants(
            runtime::LIBRARY_11_1_PART_JSON,
            runtime::LIBRARY_11_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library11_1 part and carried palette decode");

        // The fifty-ninth part is the fourth of the library family. Its chars
        // are all declared by the carried merged library palette, so it
        // reuses it verbatim and introduces no entry. Every append-order base
        // changes an asserted window, so it is written before the band
        // partners (see `LIBRARY1005_BASE_Y`); at y=152..157 the full
        // re-simulation keeps all 58 existing counts unchanged and its
        // bookshelf window is empty before it and exactly 33 after it.
        let library1005 = runtime::decode_city_with_variants(
            runtime::LIBRARY_10_5_PART_JSON,
            runtime::LIBRARY_10_5_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library10_5 part and carried palette decode");

        // The sixtieth part is the fifth of the library family. Its chars
        // are all declared by the carried merged library palette, so it
        // reuses it verbatim and introduces no entry. It is written last:
        // the sequential harness simulation (fills in order, every read-back
        // checked when it runs) admits base 212 as last writer while base 188
        // overwrites a partner's double-slab read-back (see
        // `LIBRARY1001_BASE_Y`); its six layers are shared with the first rail
        // dungeon, whose counted id it does not author in its read-back cells,
        // and its bookshelf window is empty before it and exactly 36 after it.
        let library1001 = runtime::decode_city_with_variants(
            runtime::LIBRARY_10_1_PART_JSON,
            runtime::LIBRARY_10_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library10_1 part and carried palette decode");

        // The sixty-second part is the seventh of the library family. Its
        // chars are all declared by the carried merged library palette, so it
        // reuses it verbatim and introduces no entry. Under the orchestrator
        // ruling of 2026-12-20 it is written at position 54 (after center10_2,
        // before center10_3) at y=238: the exact sequential simulation admits
        // no placement that keeps every old assertion, and this candidate
        // changes exactly one shared-band literal (`l1004` 156 -> 187) with
        // every read-back intact (see `LIBRARY1102_BASE_Y`).
        let library1102 = runtime::decode_city_with_variants(
            runtime::LIBRARY_11_2_PART_JSON,
            runtime::LIBRARY_11_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library11_2 part and carried palette decode");

        // The sixty-third part is the eighth of the library family. Its `w`
        // and `:` chars are not in the carried merged library palette, so it
        // uses its own merged palette (that document plus the two entries from
        // the jar's default.json); no shared palette changes. It is written at
        // position 60 / y=238 under the exact sequential simulation (see
        // `LIBRARY0001_BASE_Y`).
        let library0001 = runtime::decode_city_with_variants(
            runtime::LIBRARY_00_1_PART_JSON,
            runtime::LIBRARY_00_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library00_1 part and merged palette decode");

        // The sixty-fourth part is the ninth of the library family. Every char
        // is declared by the carried merged library palette, so it reuses
        // `LIBRARY_01_1_PALETTE_JSON` verbatim and no shared palette changes.
        // It is written at position 61 / y=238 under the exact sequential
        // simulation (see `LIBRARY0101_BASE_Y`).
        let library0101 = runtime::decode_city_with_variants(
            runtime::LIBRARY_01_1_PART_JSON,
            runtime::LIBRARY_01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library01_1 part and carried palette decode");

        // The sixty-fifth part is the tenth of the library family. Every char
        // is declared by the carried merged library palette, so it reuses
        // `LIBRARY_01_2_PALETTE_JSON` verbatim and no shared palette changes.
        // It is the last writer at y=224 under the exact sequential simulation
        // (see `LIBRARY0102_BASE_Y`).
        let library0102 = runtime::decode_city_with_variants(
            runtime::LIBRARY_01_2_PART_JSON,
            runtime::LIBRARY_01_2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library01_2 part and carried palette decode");

        // The sixty-sixth part is the eleventh of the library family. Its `:`
        // char is not declared by the carried merged library palette, so
        // `LIBRARY_01_3_PALETTE_JSON` merges the jar's default.json entry and
        // no shared palette changes. It is the last writer at y=231 under the
        // exact sequential simulation (see `LIBRARY0103_BASE_Y`).
        let library0103 = runtime::decode_city_with_variants(
            runtime::LIBRARY_01_3_PART_JSON,
            runtime::LIBRARY_01_3_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded library01_3 part and merged palette decode");

        // The sixty-seventh part is the first of the remaining street family.
        // Both of its chars (`b`/`S`) are declared by the carried street
        // palette, so no palette entry is introduced; it is the last writer at
        // y=203 under the exact sequential simulation (see `STREETNONE_BASE_Y`).
        let street_none =
            runtime::decode_city(runtime::STREET_NONE_PART_JSON, runtime::STREET_PALETTE_JSON)
                .expect("the embedded street_none part and carried street palette decode");

        // The sixty-eighth part is the second of the remaining street family.
        // `B` is not declared by the carried street palette, so
        // `STREET_FULL_PALETTE_JSON` merges the jar's default.json entry and no
        // shared palette changes; it is the last writer at y=204 under the
        // exact sequential simulation (see `STREETFULL_BASE_Y`).
        let street_full = runtime::decode_city(
            runtime::STREET_FULL_PART_JSON,
            runtime::STREET_FULL_PALETTE_JSON,
        )
        .expect("the embedded street_full part and merged street palette decode");

        // The sixty-ninth part is the third of the remaining street family.
        // `_` is not declared by the carried street palette, so
        // `STREET_STAIR_PALETTE_JSON` merges the jar's default.json entry and
        // no shared palette changes; it is the last writer at y=219 under the
        // exact sequential simulation (see `STREETSTAIR_BASE_Y`).
        let street_stair = runtime::decode_city(
            runtime::STREET_STAIR_PART_JSON,
            runtime::STREET_STAIR_PALETTE_JSON,
        )
        .expect("the embedded street_stair part and merged street palette decode");

        // The seventieth part is the first of the nine large-street family. Its
        // `l`/`q` chars come from the jar `street_large.json` its `refpalette`
        // names, and `b` from the carried street palette, merged in
        // `STREET_LARGE_NONE_PALETTE_JSON`; no shared palette changes.
        let street_large_none = runtime::decode_city(
            runtime::STREET_LARGE_NONE_PART_JSON,
            runtime::STREET_LARGE_NONE_PALETTE_JSON,
        )
        .expect("the embedded street_large_none part and merged palette decode");

        // The seventy-first part is the second of the nine large-street family.
        // Its `l`/`q` chars come from the jar `street_large.json` its
        // `refpalette` names, `b` from the carried street palette and `_` from
        // the jar `default.json`, merged in `STREET_LARGE_STAIR_PALETTE_JSON`;
        // no shared palette changes.
        let street_large_stair = runtime::decode_city(
            runtime::STREET_LARGE_STAIR_PART_JSON,
            runtime::STREET_LARGE_STAIR_PALETTE_JSON,
        )
        .expect("the embedded street_large_stair part and merged palette decode");

        // The seventy-second part is the third of the nine large-street family.
        // Its `l`/`q` chars come from the jar `street_large.json` its
        // `refpalette` names and `b` from the carried street palette, merged in
        // `STREET_LARGE_STRAIGHT_PALETTE_JSON`; no shared palette changes.
        let street_large_straight = runtime::decode_city(
            runtime::STREET_LARGE_STRAIGHT_PART_JSON,
            runtime::STREET_LARGE_STRAIGHT_PALETTE_JSON,
        )
        .expect("the embedded street_large_straight part and merged palette decode");

        // The seventy-third part is the fourth of the nine large-street family.
        // Its `l`/`q` chars come from the jar `street_large.json` its
        // `refpalette` names and `b` from the carried street palette, merged in
        // `STREET_LARGE_FULL_PALETTE_JSON`; no shared palette changes.
        let street_large_full = runtime::decode_city(
            runtime::STREET_LARGE_FULL_PART_JSON,
            runtime::STREET_LARGE_FULL_PALETTE_JSON,
        )
        .expect("the embedded street_large_full part and merged palette decode");

        // The seventy-fourth part is the fifth of the nine large-street family,
        // the byte-identical twin of `street_large_full`. Its `l`/`q` chars come
        // from the jar `street_large.json` its `refpalette` names and `b` from the
        // carried street palette, merged in `STREET_LARGE_ALL_PALETTE_JSON`; no
        // shared palette changes.
        let street_large_all = runtime::decode_city(
            runtime::STREET_LARGE_ALL_PART_JSON,
            runtime::STREET_LARGE_ALL_PALETTE_JSON,
        )
        .expect("the embedded street_large_all part and merged palette decode");

        // The seventy-fifth part is the sixth of the nine large-street family,
        // the family's first corner shape. Its `l`/`q` chars come from the jar
        // `street_large.json` its `refpalette` names and `b` from the carried
        // street palette, merged in `STREET_LARGE_BEND_PALETTE_JSON`; no shared
        // palette changes.
        let street_large_bend = runtime::decode_city(
            runtime::STREET_LARGE_BEND_PART_JSON,
            runtime::STREET_LARGE_BEND_PALETTE_JSON,
        )
        .expect("the embedded street_large_bend part and merged palette decode");

        // The seventy-sixth part is the seventh of the nine large-street family,
        // the family's end shape. Its `l`/`q` chars come from the jar
        // `street_large.json` its `refpalette` names and `b` from the carried
        // street palette, merged in `STREET_LARGE_END_PALETTE_JSON`; no shared
        // palette changes.
        let street_large_end = runtime::decode_city(
            runtime::STREET_LARGE_END_PART_JSON,
            runtime::STREET_LARGE_END_PALETTE_JSON,
        )
        .expect("the embedded street_large_end part and merged palette decode");

        // Request each distinct block id once. The registrar checks it against
        // the game's registry at load; an unknown id refuses the mod by name.
        let mut blocks: Vec<String> = street
            .iter()
            .chain(building.iter())
            .chain(rails.iter())
            .chain(bend.iter())
            .chain(split.iter())
            .chain(down2.iter())
            .chain(down1.iter())
            .chain(building12.iter())
            .chain(center001.iter())
            .chain(shopping1.iter())
            .chain(stairsnormal.iter())
            .chain(stairsbig.iter())
            .chain(building13.iter())
            .chain(center002.iter())
            .chain(library1002.iter())
            .chain(rail_dungeon1.iter())
            .chain(rail_dungeon2.iter())
            .chain(rail_end.iter())
            .chain(rail_vertical.iter())
            .chain(rail_vertical_water.iter())
            .chain(rail_horizontal_water.iter())
            .chain(station_open.iter())
            .chain(street_bend.iter())
            .chain(street_end.iter())
            .chain(street_t.iter())
            .chain(street_all.iter())
            .chain(building14.iter())
            .chain(building15.iter())
            .chain(building16.iter())
            .chain(building17.iter())
            .chain(building18.iter())
            .chain(building19.iter())
            .chain(building21.iter())
            .chain(building22.iter())
            .chain(building23.iter())
            .chain(building24.iter())
            .chain(building31.iter())
            .chain(building32.iter())
            .chain(building33.iter())
            .chain(building34.iter())
            .chain(building41.iter())
            .chain(building42.iter())
            .chain(building43.iter())
            .chain(building44.iter())
            .chain(building51.iter())
            .chain(building52.iter())
            .chain(building53.iter())
            .chain(building54.iter())
            .chain(center003.iter())
            .chain(center011.iter())
            .chain(center012.iter())
            .chain(center101.iter())
            .chain(center102.iter())
            .chain(center103.iter())
            .chain(center104.iter())
            .chain(center111.iter())
            .chain(library1003.iter())
            .chain(library1004.iter())
            .chain(library1101.iter())
            .chain(library1005.iter())
            .chain(library1001.iter())
            .chain(library1102.iter())
            .chain(library0001.iter())
            .map(|p| p.block.clone())
            .collect();
        // One more `.chain` in the expression above pushed the auto-trait solver
        // past its recursion limit in the native build (E0275 on the deep
        // `Chain<...>` type), so the ninth library part extends the collected
        // list instead of deepening the chain.
        blocks.extend(library0101.iter().map(|p| p.block.clone()));
        blocks.extend(library0102.iter().map(|p| p.block.clone()));
        blocks.extend(library0103.iter().map(|p| p.block.clone()));
        blocks.extend(street_none.iter().map(|p| p.block.clone()));
        blocks.extend(street_full.iter().map(|p| p.block.clone()));
        blocks.extend(street_stair.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_none.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_stair.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_straight.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_full.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_all.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_bend.iter().map(|p| p.block.clone()));
        blocks.extend(street_large_end.iter().map(|p| p.block.clone()));
        blocks.sort();
        blocks.dedup();
        let keys = blocks
            .into_iter()
            .map(|id| {
                let key = registrar.block_key(&id);
                (id, key)
            })
            .collect();
        registrar.register_chunk_generator(
            CITY_GENERATOR,
            CityGenerator {
                street,
                building,
                rails,
                bend,
                split,
                down2,
                down1,
                building12,
                center001,
                shopping1,
                stairsnormal,
                stairsbig,
                building13,
                center002,
                library1002,
                rail_dungeon1,
                rail_dungeon2,
                rail_end,
                rail_vertical,
                rail_vertical_water,
                rail_horizontal_water,
                station_open,
                street_bend,
                street_end,
                street_t,
                street_all,
                building14,
                building15,
                building16,
                building17,
                building18,
                building19,
                building21,
                building22,
                building23,
                building24,
                building31,
                building32,
                building33,
                building34,
                building41,
                building42,
                building43,
                building44,
                building51,
                building52,
                building53,
                building54,
                center003,
                center011,
                center012,
                center101,
                center102,
                center103,
                center104,
                center111,
                library1003,
                library1004,
                library1101,
                library1005,
                library1001,
                library1102,
                library0001,
                library0101,
                library0102,
                library0103,
                street_none,
                street_full,
                street_stair,
                street_large_none,
                street_large_stair,
                street_large_straight,
                street_large_full,
                street_large_all,
                street_large_bend,
                street_large_end,
                keys,
            },
        );

        // The dimension type's values come from the jar's dimension_type file
        // (`runtime::dimension()`); only the generator and the biome source
        // change. The pin requires `Fixed` for a mod-owned chunk generator.
        let facts = runtime::dimension();
        let settings = DimensionSettings {
            min_y: facts.min_y,
            height: facts.height,
            logical_height: facts.logical_height,
            has_skylight: facts.has_skylight,
            has_ceiling: facts.has_ceiling,
            generator: CITY_GENERATOR.into(),
            noise_settings: facts.noise_settings.into(),
            biome: "minecraft:plains".into(),
            biome_source: BiomeSourceKind::Fixed,
            coordinate_scale: facts.coordinate_scale,
            ambient_light: facts.ambient_light,
            monster_spawn_light_level: facts.monster_spawn_light_level,
            monster_spawn_block_light_limit: facts.monster_spawn_block_light_limit,
            can_start_raid: facts.can_start_raid,
            respawn_anchor_works: facts.respawn_anchor_works,
            nether_portal_spawns_piglin: facts.nether_portal_spawns_piglin,
            sky_color: Some(facts.sky_color.into()),
            fog_color: Some(facts.fog_color.into()),
            cloud_height: Some(facts.cloud_height),
            ..DimensionSettings::default()
        };
        registrar.register_dimension(CITY_GENERATOR, settings);
    }
}
