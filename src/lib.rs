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

#[derive(Default)]
struct Mod;

/// The stateless city generator: the twenty-five decoded parts plus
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
            .map(|p| p.block.clone())
            .collect();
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
