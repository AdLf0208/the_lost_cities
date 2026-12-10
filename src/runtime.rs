//! Pure logic for The Lost Cities port: the values of the jar's
//! `data/lostcities/dimension_type/lostcity.json` and `dimension/lostcity.json`,
//! unpacked into plain data so they can be checked with `cargo test` alone.
//!
//! No `mod_api` or game types live here. `src/lib.rs` maps these facts into one
//! `DimensionSettings` and registers it as `lostcities:lostcity`.

/// The dimension values read from the jar (1.21.1 NeoForge `26.3-12.0.2`).
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionFacts {
    pub min_y: i32,
    pub height: i32,
    pub logical_height: i32,
    pub has_skylight: bool,
    pub has_ceiling: bool,
    pub coordinate_scale: f64,
    pub ambient_light: f32,
    pub monster_spawn_light_level: (i32, i32),
    pub monster_spawn_block_light_limit: i32,
    pub can_start_raid: bool,
    pub respawn_anchor_works: bool,
    pub nether_portal_spawns_piglin: bool,
    pub sky_color: &'static str,
    pub fog_color: &'static str,
    pub cloud_height: f32,
    pub generator: &'static str,
    pub noise_settings: &'static str,
    pub biome_preset: &'static str,
}

impl Default for DimensionFacts {
    fn default() -> Self {
        Self {
            min_y: 0,
            height: 0,
            logical_height: 0,
            has_skylight: false,
            has_ceiling: false,
            coordinate_scale: 0.0,
            ambient_light: 0.0,
            monster_spawn_light_level: (0, 0),
            monster_spawn_block_light_limit: 0,
            can_start_raid: false,
            respawn_anchor_works: false,
            nether_portal_spawns_piglin: false,
            sky_color: "",
            fog_color: "",
            cloud_height: 0.0,
            generator: "",
            noise_settings: "",
            biome_preset: "",
        }
    }
}

/// The jar's dimension facts, read from `dimension_type/lostcity.json` and
/// `dimension/lostcity.json`. The generator is the literal one the dimension
/// file declares; the Java mod's mixin replaces it with the city generator at
/// runtime, which this pin cannot express (`blocked(level_reset:R11)`).
#[must_use]
pub fn dimension() -> DimensionFacts {
    DimensionFacts {
        min_y: 0,
        height: 256,
        logical_height: 256,
        has_skylight: true,
        has_ceiling: false,
        coordinate_scale: 1.0,
        ambient_light: 0.0,
        // The jar declares a constant 2, represented as a degenerate range.
        monster_spawn_light_level: (2, 2),
        monster_spawn_block_light_limit: 2,
        can_start_raid: false,
        respawn_anchor_works: true,
        nether_portal_spawns_piglin: true,
        sky_color: "#78a7ff",
        fog_color: "#c0d8ff",
        cloud_height: 192.33,
        generator: "minecraft:noise",
        noise_settings: "minecraft:overworld",
        biome_preset: "minecraft:overworld",
    }
}

// --- City data decoder -----------------------------------------------------
//
// The jar's 322 `data/lostcities/lostcities/*.json` files use McJty's private
// `parts`/`palettes` schema, which the pin's `mod_content.rs` worldgen bundle
// does not decode (`blocked(no-city-data-decoder)`). This is a clean-room
// decoder for that schema, written from the observed JSON shape, not translated
// from Java. Slice 1 decodes exactly one part (`street_straight`) and the two
// palette entries it uses; the remaining 207 parts stay blocked.

/// A minimal JSON value, enough for the part/palette files. No dependency is
/// added (registry rule R9: the SDK path crate is the only dependency).
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_usize(&self) -> Option<usize> {
        match self {
            Json::Num(n) if *n >= 0.0 && n.fract() == 0.0 => Some(*n as usize),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn ws(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.pos += 1;
        }
    }

    fn byte(&mut self) -> Result<u8, String> {
        let b = *self.bytes.get(self.pos).ok_or("unexpected end of JSON")?;
        self.pos += 1;
        Ok(b)
    }

    fn expect(&mut self, want: u8) -> Result<(), String> {
        let got = self.byte()?;
        if got == want {
            Ok(())
        } else {
            Err(format!(
                "expected '{}' but found '{}' at {}",
                want as char,
                got as char,
                self.pos - 1
            ))
        }
    }

    fn literal(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(())
        } else {
            Err(format!("expected {word} at {}", self.pos))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let b = self.byte()?;
            match b {
                b'"' => break,
                b'\\' => {
                    let e = self.byte()?;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        _ => return Err(format!("unsupported JSON escape \\{}", e as char)),
                    }
                }
                _ => out.push(b),
            }
        }
        String::from_utf8(out).map_err(|_| "invalid UTF-8 in JSON string".to_string())
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E'))
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid JSON number".to_string())?;
        text.parse::<f64>()
            .map(Json::Num)
            .map_err(|_| format!("invalid JSON number: {text}"))
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self
            .bytes
            .get(self.pos)
            .copied()
            .ok_or("unexpected end of JSON")?
        {
            b'{' => {
                self.expect(b'{')?;
                let mut entries = Vec::new();
                self.ws();
                if self.bytes.get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    return Ok(Json::Obj(entries));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.ws();
                    self.expect(b':')?;
                    let value = self.value()?;
                    entries.push((key, value));
                    self.ws();
                    match self.byte()? {
                        b',' => continue,
                        b'}' => break,
                        other => {
                            return Err(format!(
                                "expected ',' or '}}' but found '{}'",
                                other as char
                            ));
                        }
                    }
                }
                Ok(Json::Obj(entries))
            }
            b'[' => {
                self.expect(b'[')?;
                let mut items = Vec::new();
                self.ws();
                if self.bytes.get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value()?);
                    self.ws();
                    match self.byte()? {
                        b',' => continue,
                        b']' => break,
                        other => {
                            return Err(format!(
                                "expected ',' or ']' but found '{}'",
                                other as char
                            ));
                        }
                    }
                }
                Ok(Json::Arr(items))
            }
            b'"' => self.string().map(Json::Str),
            b't' => {
                self.literal("true")?;
                Ok(Json::Bool(true))
            }
            b'f' => {
                self.literal("false")?;
                Ok(Json::Bool(false))
            }
            b'n' => {
                self.literal("null")?;
                Ok(Json::Null)
            }
            b'-' | b'0'..=b'9' => self.number(),
            other => Err(format!(
                "unexpected byte '{}' at {}",
                other as char, self.pos
            )),
        }
    }
}

/// Parse the small JSON subset the part and palette files use.
pub fn parse_json(input: &str) -> Result<Json, String> {
    let mut p = Parser::new(input);
    let value = p.value()?;
    p.ws();
    if p.pos != p.bytes.len() {
        return Err(format!(
            "{} trailing byte(s) after JSON",
            p.bytes.len() - p.pos
        ));
    }
    Ok(value)
}

/// One part: an `xsize` by `zsize` footprint of `slices` layers, bottom first.
/// Each layer holds exactly `zsize` rows of exactly `xsize` palette characters;
/// a space is air. Measured from `parts/street_straight.json` in the jar.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub xsize: usize,
    pub zsize: usize,
    pub slices: Vec<Vec<String>>,
}

impl Part {
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let xsize = value
            .get("xsize")
            .and_then(Json::as_usize)
            .ok_or("part: xsize must be a non-negative integer")?;
        let zsize = value
            .get("zsize")
            .and_then(Json::as_usize)
            .ok_or("part: zsize must be a non-negative integer")?;
        if xsize == 0 || zsize == 0 {
            return Err("part: xsize and zsize must both be positive".to_string());
        }
        let layers = value
            .get("slices")
            .and_then(Json::as_arr)
            .ok_or("part: slices must be an array")?;
        let mut slices = Vec::with_capacity(layers.len());
        for (y, layer) in layers.iter().enumerate() {
            let rows = layer
                .as_arr()
                .ok_or_else(|| format!("part: slice {y} is not an array"))?;
            if rows.len() != zsize {
                return Err(format!(
                    "part: slice {y} has {} row(s), expected zsize {zsize}",
                    rows.len()
                ));
            }
            let mut parsed = Vec::with_capacity(zsize);
            for (z, row) in rows.iter().enumerate() {
                let text = row
                    .as_str()
                    .ok_or_else(|| format!("part: slice {y} row {z} is not a string"))?;
                let width = text.chars().count();
                if width != xsize {
                    return Err(format!(
                        "part: slice {y} row {z} has {width} char(s), expected xsize {xsize}"
                    ));
                }
                parsed.push(text.to_string());
            }
            slices.push(parsed);
        }
        if slices.is_empty() {
            return Err("part: no slices".to_string());
        }
        Ok(Self {
            xsize,
            zsize,
            slices,
        })
    }

    /// Resolve every non-space cell into a placement. A char with no palette
    /// entry is an error: a silent skip would drop part of the city.
    pub fn placements(
        &self,
        palette: &Palette,
        variants: &VariantTable,
    ) -> Result<Vec<Placement>, String> {
        let mut out = Vec::new();
        for (y, layer) in self.slices.iter().enumerate() {
            for (z, row) in layer.iter().enumerate() {
                for (x, ch) in row.chars().enumerate() {
                    if ch == ' ' {
                        continue;
                    }
                    let salt =
                        ((x as u64) << 42) ^ ((y as u64) << 28) ^ ((z as u64) << 8) ^ (ch as u64);
                    let block = palette.resolve(ch, salt, variants).ok_or_else(|| {
                        format!("part: char '{ch}' at ({x},{y},{z}) has no palette entry")
                    })?;
                    let (id, properties) = split_block(&block);
                    out.push(Placement {
                        dx: x,
                        dy: y,
                        dz: z,
                        block: id.to_string(),
                        properties,
                    });
                }
            }
        }
        Ok(out)
    }
}

/// How one palette char resolves: one block, a weighted choice of blocks, a
/// named jar variant, or another char's resolved block (`frompalette`).
#[derive(Clone, Debug, PartialEq)]
pub enum PaletteEntry {
    Single(String),
    Weighted(Vec<(u32, String)>),
    Variant(String),
    FromPalette(char),
}

/// The `palette` array of one palette file, keyed by its single-character id.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub entries: Vec<(char, PaletteEntry)>,
}

impl Palette {
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let list = value
            .get("palette")
            .and_then(Json::as_arr)
            .ok_or("palette: missing palette array")?;
        let mut entries = Vec::new();
        for item in list {
            let text = item
                .get("char")
                .and_then(Json::as_str)
                .ok_or("palette: an entry has no char")?;
            let mut chars = text.chars();
            let ch = chars.next().ok_or("palette: an empty char")?;
            if chars.next().is_some() {
                return Err(format!("palette: char '{text}' is not one character"));
            }
            if let Some(block) = item.get("block").and_then(Json::as_str) {
                entries.push((ch, PaletteEntry::Single(block.to_string())));
            } else if let Some(blocks) = item.get("blocks").and_then(Json::as_arr) {
                entries.push((ch, PaletteEntry::Weighted(read_choices(blocks)?)));
            } else if let Some(name) = item.get("variant").and_then(Json::as_str) {
                entries.push((ch, PaletteEntry::Variant(name.to_string())));
            } else if let Some(from) = item.get("frompalette").and_then(Json::as_str) {
                let mut fc = from.chars();
                let fch = fc.next().ok_or("palette: empty frompalette")?;
                if fc.next().is_some() {
                    return Err(format!(
                        "palette: frompalette '{from}' is not one character"
                    ));
                }
                entries.push((ch, PaletteEntry::FromPalette(fch)));
            } else {
                return Err(format!(
                    "palette: char '{ch}' has neither block, blocks, variant nor frompalette"
                ));
            }
        }
        Ok(Self { entries })
    }

    /// Resolve `ch` to a block id, using `salt` for a stable weighted or variant
    /// pick. A `frompalette` entry follows another char, with a cycle bound.
    pub fn resolve(&self, ch: char, salt: u64, variants: &VariantTable) -> Option<String> {
        self.resolve_inner(ch, salt, variants, 0)
    }

    fn resolve_inner(
        &self,
        ch: char,
        salt: u64,
        variants: &VariantTable,
        depth: u8,
    ) -> Option<String> {
        if depth > 8 {
            return None;
        }
        let entry = self
            .entries
            .iter()
            .find(|(c, _)| *c == ch)
            .map(|(_, e)| e)?;
        match entry {
            PaletteEntry::Single(block) => Some(block.clone()),
            PaletteEntry::Weighted(choices) => pick_weighted(choices, salt).map(str::to_string),
            PaletteEntry::Variant(name) => variants.pick(name, salt).map(str::to_string),
            PaletteEntry::FromPalette(other) => {
                self.resolve_inner(*other, salt, variants, depth + 1)
            }
        }
    }
}

/// Read the jar's `{"random": N, "block": "..."}` weighted-block lists.
fn read_choices(blocks: &[Json]) -> Result<Vec<(u32, String)>, String> {
    let mut choices = Vec::with_capacity(blocks.len());
    for choice in blocks {
        let weight = choice
            .get("random")
            .and_then(Json::as_usize)
            .ok_or("palette: a weighted entry has no random weight")?;
        let block = choice
            .get("block")
            .and_then(Json::as_str)
            .ok_or("palette: a weighted entry has no block")?;
        choices.push((weight as u32, block.to_string()));
    }
    if choices.is_empty() {
        return Err("palette: a weighted list is empty".to_string());
    }
    Ok(choices)
}

/// A deterministic pick from a jar weighted-block list.
fn pick_weighted(choices: &[(u32, String)], salt: u64) -> Option<&str> {
    let total: u64 = choices.iter().map(|(w, _)| u64::from(*w)).sum();
    if total == 0 {
        return choices.first().map(|(_, b)| b.as_str());
    }
    let mut pick = (0xcbf2_9ce4_8422_2325_u64 ^ salt).wrapping_mul(0x0100_0000_01b3) % total;
    for (weight, block) in choices {
        if pick < u64::from(*weight) {
            return Some(block);
        }
        pick -= u64::from(*weight);
    }
    choices.last().map(|(_, b)| b.as_str())
}

/// The jar's `variants/<name>.json` files: each is a `{"blocks": [...]}` list,
/// keyed here by the file name a palette's `variant` field refers to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VariantTable {
    entries: Vec<(String, Vec<(u32, String)>)>,
}

impl VariantTable {
    pub fn from_files(files: &[(&str, &str)]) -> Result<Self, String> {
        let mut entries = Vec::with_capacity(files.len());
        for (name, json) in files {
            let value = parse_json(json)?;
            let blocks = value
                .get("blocks")
                .and_then(Json::as_arr)
                .ok_or_else(|| format!("variant '{name}': missing blocks array"))?;
            entries.push(((*name).to_string(), read_choices(blocks)?));
        }
        Ok(Self { entries })
    }

    fn pick(&self, name: &str, salt: u64) -> Option<&str> {
        let choices = self
            .entries
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, c)| c)?;
        pick_weighted(choices, salt)
    }
}

/// One block to write, relative to its part's footprint.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub dx: usize,
    pub dy: usize,
    pub dz: usize,
    pub block: String,
    pub properties: Vec<(String, String)>,
}

/// Split `minecraft:block[a=b,c=d]` into its id and property pairs.
pub fn split_block(text: &str) -> (&str, Vec<(String, String)>) {
    if let Some(open) = text.find('[') {
        let id = &text[..open];
        let body = text[open + 1..].trim_end_matches(']');
        let properties = body
            .split(',')
            .filter_map(|pair| {
                let mut parts = pair.splitn(2, '=');
                Some((parts.next()?.to_string(), parts.next()?.to_string()))
            })
            .collect();
        (id, properties)
    } else {
        (text, Vec::new())
    }
}

/// Decode one part with one palette into worldgen placements. The street part
/// has no variant entries, so an empty variant table is enough here.
pub fn decode_city(part_json: &str, palette_json: &str) -> Result<Vec<Placement>, String> {
    decode_city_with_variants(part_json, palette_json, &VariantTable::default())
}

/// Decode a part whose palette may contain `variant`/`frompalette` entries.
pub fn decode_city_with_variants(
    part_json: &str,
    palette_json: &str,
    variants: &VariantTable,
) -> Result<Vec<Placement>, String> {
    let part = Part::from_json(&parse_json(part_json)?)?;
    let palette = Palette::from_json(&parse_json(palette_json)?)?;
    part.placements(&palette, variants)
}

/// `parts/street_straight.json` from the cached jar, verbatim: a 16x16 single
/// layer whose middle eight rows are the street char `S` and whose borders are
/// `b`. Both chars are defined by `palettes/default.json` below.
pub const STREET_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// The `S` and `b` entries of `palettes/default.json`, verbatim (the `damaged`
/// field is carried for provenance; the decoder only needs `char` and `block`).
pub const STREET_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "S",
      "block": "minecraft:smooth_stone_slab[type=double]",
      "damaged": "minecraft:iron_bars"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_bend.json` from the cached jar, verbatim: a 16x16 single
/// layer whose `S` cells bend the street north and whose remaining cells
/// are `b`. Both chars are defined by `STREET_PALETTE_JSON` above, so
/// only the part bytes are new.
pub const STREET_BEND_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// `parts/street_end.json` from the cached jar, verbatim: a 16x16 single
/// layer whose `S` cells end the street and whose remaining cells
/// are `b`. Both chars are defined by `STREET_PALETTE_JSON` above, so
/// only the part bytes are new.
pub const STREET_END_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "SSSSSSSSSSSSbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// `parts/street_t.json` from the cached jar, verbatim: a 16x16 single
/// layer whose `S` cells form the street T and whose remaining cells
/// are `b`. Both chars are defined by `STREET_PALETTE_JSON` above, so
/// only the part bytes are new.
pub const STREET_T_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "SSSSSSSSSSSSSSSS",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// `variants/stonebrick.json` from the cached jar, verbatim. A `variant`
/// palette entry resolves through this weighted stone-brick list.
pub const STONEBRICK_VARIANT_JSON: &str = "{\n  \"blocks\": [\n    {\n      \"random\": 9,\n      \"block\": \"minecraft:cracked_stone_bricks\"\n    },\n    {\n      \"random\": 8,\n      \"block\": \"minecraft:mossy_stone_bricks\"\n    },\n    {\n      \"random\": 1000,\n      \"block\": \"minecraft:stone_bricks\"\n    }\n  ]\n}";

/// A one-cell part exercising only the `variant` entry form (bricks_standard
/// char `#`), for the red-first variant-resolution test.
#[cfg(test)]
pub const VARIANT_PART_JSON: &str = "{\"xsize\": 1, \"zsize\": 1, \"slices\": [[\"#\"]]}";
/// The `#` entry of `palettes/bricks_standard.json`, verbatim.
#[cfg(test)]
pub const VARIANT_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}]}";

/// `parts/building1_1.json` from the cached jar, verbatim: 16x16, six slices.
pub const BUILDING_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"##########1#####\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a  #        #  a\",\n      \"a  #F       #  a\",\n      \"@  #F      L#  @\",\n      \"a  #D      L#  a\",\n      \"a  #        #  a\",\n      \"a              a\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #   l    #  a\",\n      \"a  ##########  a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a     F        a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"@  #       L#  @\",\n      \"a  #*      L#  a\",\n      \"a  #        #  a\",\n      \"a              a\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #   l    #  a\",\n      \"a  ##########  a\",\n      \"a       T      a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"@  #        #  @\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #        #  a\",\n      \"a  #   l    #  a\",\n      \"a  ##########  a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the building part. Every entry is copied verbatim from
/// its jar source: `#` from bricks_standard (a `variant`), `a` from glass_full,
/// `@` from glass_side_variant_bricks (`frompalette: "#"`), and `1`/`T`/`F`/
/// `D`/`l`/`L`/`*`/space from common. `styles/standard.json` selects exactly
/// these palette groups together, so this is the jar's own char -> block map.
pub const BUILDING_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}]}";

/// `parts/rails_horizontal.json` from the cached jar, verbatim: 16x16, six
/// slices, `refpalette: "rails"`. The exact non-space chars are `T`, `e`, `f`,
/// `g`, `y`, `~` — the same set the brief names, read from the artefact first.
pub const RAILS_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~T~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ]
  ]
}"#;

/// Merged palette for the rail part. Every entry is copied verbatim from its
/// jar source: all twelve entries of `palettes/rails.json` (the part's
/// `refpalette`), `y` from `palettes/default.json` (a `variant: stonebrick`),
/// and `T`, `g`, `~`, space from `palettes/common.json`. The brief's example ids
/// were wrong — the artefact says `e` is `rail[shape=east_west]` and `f` is
/// `powered_rail[powered=true,shape=east_west]`; both are carried as written.
pub const RAILS_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"k\",\"block\": \"minecraft:rail[shape=north_south]\"},{\"char\": \"e\",\"block\": \"minecraft:rail[shape=east_west]\"},{\"char\": \"j\",\"block\": \"minecraft:rail[shape=ascending_east]\"},{\"char\": \"q\",\"block\": \"minecraft:rail[shape=south_east]\"},{\"char\": \"s\",\"block\": \"minecraft:rail[shape=south_west]\"},{\"char\": \"r\",\"block\": \"minecraft:rail[shape=north_west]\"},{\"char\": \"n\",\"block\": \"minecraft:rail[shape=north_east]\"},{\"char\": \"m\",\"block\": \"minecraft:powered_rail[powered=true,shape=north_south]\"},{\"char\": \"E\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_south]\"},{\"char\": \"H\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_north]\"},{\"char\": \"f\",\"block\": \"minecraft:powered_rail[powered=true,shape=east_west]\"},{\"char\": \"i\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_east]\"},{\"char\": \"y\",\"variant\": \"stonebrick\",\"damaged\": \"minecraft:iron_bars\"},{\"char\": \"T\",\"block\": \"minecraft:wall_torch[facing=north]\",\"torch\": true},{\"char\": \"g\",\"block\": \"minecraft:redstone_torch[lit=true]\"},{\"char\": \"~\",\"block\": \"minecraft:structure_void\"},{\"char\": \" \",\"block\": \"minecraft:air\"}]}";

/// `parts/rails_bend.json` from the cached jar, verbatim (2,643 B): 16x16, six
/// slices, `refpalette: "rails"`. Its exact non-space chars are `y`, `k`, `g`,
/// `m`, `e`, `f`, `r`, `s`, `~`. The brief's example ids were checked against the
/// artefact this time and match: `k` is north_south, `r` north_west, `s`
/// south_west and `m` powered north_south. No id or char was invented.
/// `parts/rails_horizontal_end.json` from the cached jar, verbatim (2,643 B,
/// sha256 `6e302fa0ba450e26eae406b1f9219817a5e5bd41cd46fbc11e32c5587d3cd529`):
/// 16x16, six slices, `refpalette: "rails"`, 942 non-space cells with the byte
/// census `y` 589 / `~` 314 / `e` 33 / `f` 3 / `g` 2 / `T` 1. All six chars are
/// already carried verbatim by `RAILS_PALETTE_JSON` above, so this part adds no
/// new id or palette entry. It is a raw string literal: no row contains the `"#`
/// sequence that would close `r#"..."#`.
pub const RAILS_HORIZONTAL_END_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "eeeeeeefeeeyyyye",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeyyyye",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeyyyye",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~T~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "~~~~~~~~~~~~~~~y",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ],
    [
      "y              y",
      "y              y",
      "y              y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y              y",
      "y              y",
      "y              y",
      "y               "
    ]
  ]
}"#;

pub const RAILS_BEND_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ],
    [
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "yyyyyyyykyy     ",
      "yyyyyyygmyy     ",
      "eeeeeeefryy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "eeeeeeefsyy     ",
      "yyyyyyygmyy     ",
      "yyyyyyyykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~yyy     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "yyyyyyy~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~yyy     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "yyyyyyy~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~yyy     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "~~~~~~~~~~y     ",
      "yyyyyyy~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "yyyyyyyyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ]
  ]
}"#;

/// `parts/rails_3split.json` from the cached jar, verbatim (2,643 B, sha256
/// `b0c8bd61...`): 16x16, six slices, `refpalette: "rails"`. Its exact non-space
/// chars are `y`, `k`, `g`, `m`, `n`, `f`, `e`, `q`, `~`, `T`; `n` and `q` are the
/// `rail[shape=north_east]` and `rail[shape=south_east]` entries of
/// `palettes/rails.json`, two shapes none of the first four parts writes. All
/// entries are copied byte-for-byte from the artefact, checked against its sha.
pub const RAILS_3SPLIT_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ],
    [
      "      yykyy     ",
      "      ygmgy     ",
      "      yykyy     ",
      "yyyyyyyykyyyyyyy",
      "yyyyyyyykyyyyyyy",
      "yyyyyyyynfeeeeee",
      "ygyyyyyyygyyyyyy",
      "efeeeeeeefeeeeee",
      "ygyyyyyyygyyyyyy",
      "yyyyyyyyqfeeeeee",
      "yyyyyyyykyyyyyyy",
      "yyyyyyyykyyyyyyy",
      "      yykyy     ",
      "      yykyy     ",
      "      ygmgy     ",
      "      yykyy     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~yyyyyy",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyy~~~yyyyyy",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~yyyyyy",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyy~~~yyyyyy",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "yyyyyyy~~~yyyyyy",
      "~~~T~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~T~~",
      "yyyyyyy~~~yyyyyy",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ]
  ]
}"#;

/// `parts/rails_down2.json` from the cached jar, verbatim (7,779 B, sha256
/// `f2f6ebabe2ae71dc6c094496de0b90ebda97415ecc619b7c7b8c78161e65be89`):
/// 16x16, **eighteen** slices, `refpalette: "rails"`. Its exact non-space chars
/// are `y` 504, `~` 420, `j` 21, `i` 15, `f` 12, `g` 6 (978 cells). `j` and `i`
/// are the `rail[shape=ascending_east]` and
/// `powered_rail[powered=true,shape=ascending_east]` entries of
/// `palettes/rails.json`, two shapes none of the first five decoded parts
/// writes. The bytes below are copied straight from the artefact, checked
/// against its sha; the palette/variant entries are the same verbatim tables
/// the earlier rail parts use. No id or char was invented.
pub const RAILS_DOWN2_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "                ",
      "                ",
      "                ",
      "yy              ",
      "yy              ",
      "yy              ",
      "yyy             ",
      "yy              ",
      "yyy             ",
      "yy              ",
      "yy              ",
      "yy              ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyy             ",
      "yyy             ",
      "fiy             ",
      "yyg             ",
      "fiy             ",
      "yyg             ",
      "fiy             ",
      "yyy             ",
      "yyy             ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyy            ",
      "~~yy            ",
      "~~iy            ",
      "~~yy            ",
      "~~iy            ",
      "~~yy            ",
      "~~iy            ",
      "~~yy            ",
      "yyyy            ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "yyyyy           ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyy          ",
      "~~~~yy          ",
      "~~~~jy          ",
      "~~~~yy          ",
      "~~~~jy          ",
      "~~~~yy          ",
      "~~~~jy          ",
      "~~~~yy          ",
      "yyyyyy          ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyy         ",
      "y~~~~yy         ",
      "y~~~~jy         ",
      "y~~~~yy         ",
      "y~~~~jy         ",
      "y~~~~yy         ",
      "y~~~~jy         ",
      "y~~~~yy         ",
      "yyyyyyy         ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      " yyyyyyy        ",
      " y~~~~yy        ",
      " y~~~~jy        ",
      " y~~~~yy        ",
      " y~~~~jy        ",
      " y~~~~yy        ",
      " y~~~~jy        ",
      " y~~~~yy        ",
      " yyyyyyy        ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "  yyyyyyy       ",
      "  y~~~~yy       ",
      "  y~~~~iy       ",
      "  y~~~~yyy      ",
      "  y~~~~iy       ",
      "  y~~~~yyy      ",
      "  y~~~~iy       ",
      "  y~~~~yy       ",
      "  yyyyyyy       ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "   yyyyyyy      ",
      "   y~~~~yy      ",
      "   y~~~~iy      ",
      "   y~~~~yg      ",
      "   y~~~~iy      ",
      "   y~~~~yg      ",
      "   y~~~~iy      ",
      "   y~~~~yy      ",
      "   yyyyyyy      ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "    yyyyyyy     ",
      "    y~~~~yy     ",
      "    y~~~~iy     ",
      "    y~~~~yy     ",
      "    y~~~~iy     ",
      "    y~~~~yy     ",
      "    y~~~~iy     ",
      "    y~~~~yy     ",
      "    yyyyyyy     ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "     yyyyyyy    ",
      "     y~~~~yy    ",
      "     y~~~~jy    ",
      "     y~~~~yy    ",
      "     y~~~~jy    ",
      "     y~~~~yy    ",
      "     y~~~~jy    ",
      "     y~~~~yy    ",
      "     yyyyyyy    ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "      yyyyyyy   ",
      "      y~~~~yy   ",
      "      y~~~~jy   ",
      "      y~~~~yy y ",
      "      y~~~~jy   ",
      "      y~~~~yy y ",
      "      y~~~~jy   ",
      "      y~~~~yy   ",
      "      yyyyyyy   ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "       yyyyyyyyy",
      "       y~~~~yyyy",
      "       y~~~~jyyy",
      "       y~~~~yygy",
      "       y~~~~jyyy",
      "       y~~~~yygy",
      "       y~~~~jyyy",
      "       y~~~~yyyy",
      "       yyyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "        yyyyyyyy",
      "        y~~~~yyy",
      "        y~~~~fff",
      "        y~~~~yyy",
      "        y~~~~fff",
      "        y~~~~yyy",
      "        y~~~~fff",
      "        y~~~~yyy",
      "        yyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "         yyyyyyy",
      "         y~~~~~~",
      "         y~~~~~~",
      "         y~~~~~~",
      "         y~~~~~~",
      "         y~~~~~~",
      "         y~~~~~~",
      "         y~~~~~~",
      "         yyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "          yyyyyy",
      "          y~~~~~",
      "          y~~~~~",
      "          y~~~~~",
      "          y~~~~~",
      "          y~~~~~",
      "          y~~~~~",
      "          y~~~~~",
      "          yyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "           yyyyy",
      "           y~~~~",
      "           y~~~~",
      "           y~~~~",
      "           y~~~~",
      "           y~~~~",
      "           y~~~~",
      "           y~~~~",
      "           yyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "            yyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ]
  ]
}"#;

/// `parts/rails_down1.json` from the cached jar, verbatim (5,211 B,
/// sha256 `822a38fa5420ab545f78248a216a937e0f1f8dc78d6a258ffbae45da8340411e`): 16x16, **twelve** slices, `refpalette: "rails"`. Its exact
/// non-space char census is `:` 30, `_` 26, `e` 27, `f` 3, `g` 2, `j` 18,
/// `y` 279, `~` 526 (911 cells). `:` and `_` are absent from
/// `palettes/rails.json`; both are copied verbatim from the jar's
/// `palettes/default.json` into `RAILS_DOWN1_PALETTE_JSON` below. No id or
/// char was invented — the bytes below are the artefact's, checked by sha256.
pub const RAILS_DOWN1_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "                ",
      "                ",
      "                ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "y               ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yy              ",
      "yy              ",
      "jy              ",
      "yy              ",
      "jy              ",
      "yy              ",
      "jy              ",
      "yy              ",
      "yy              ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyy             ",
      "~yy             ",
      "~jy             ",
      "~yy             ",
      "~jy             ",
      "~yy             ",
      "~jy             ",
      "~yy             ",
      "yyy             ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyy            ",
      "~~yy            ",
      "~~jy            ",
      "~~yy            ",
      "~~jy            ",
      "~~yy            ",
      "~~jy            ",
      "~~yy            ",
      "yyyy            ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "~~~jy           ",
      "~~~yy           ",
      "yyyyy           ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyy          ",
      "~~~~yy          ",
      "~~~~jy          ",
      "~~~~yy y        ",
      "~~~~jy          ",
      "~~~~yy y        ",
      "~~~~jy          ",
      "~~~~yy          ",
      "yyyyyy          ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyy         ",
      "y~~~~yyyyyyyyyyy",
      "y~~~~jyyyyyyyyyy",
      "y~~~~yygyyyyyyyy",
      "y~~~~jyyyyyyyyyy",
      "y~~~~yygyyyyyyyy",
      "y~~~~jyyyyyyyyyy",
      "y~~~~yyyyyyyyyyy",
      "yyyyyyy         ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "               y",
      "               y",
      "               y",
      " yyyyyy        y",
      " y~~~~yyyyyyyyyy",
      " y~~~~efeeeeeeee",
      " y~~~~yyyyyyyyyy",
      " y~~~~efeeeeeeee",
      " y~~~~yyyyyyyyyy",
      " y~~~~efeeeeeeee",
      " y~~~~yyyyyyyyyy",
      " yyyyyy        y",
      "               y",
      "               y",
      "               y",
      "               y"
    ],
    [
      "                ",
      "                ",
      "                ",
      " y::::y         ",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " y::::y         ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      " y::::y         ",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " :~~~~~~~~~~~~~~",
      " y::::y         ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      " y~~~~y         ",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " ~~~~~~~~~~~~~~~",
      " y~~~~y         ",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      " ______         ",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " _~~~~_~~~~~~~~~",
      " ______         ",
      "                ",
      "                ",
      "                ",
      "                "
    ]
  ]
}"#;

/// Merged palette for the first rail descent: every entry of the part's
/// `refpalette` (`palettes/rails.json`, carried verbatim in
/// `RAILS_PALETTE_JSON` above), plus the two entries the earlier rail parts
/// never needed, copied byte-for-byte from `palettes/default.json`:
/// `:` -> `minecraft:iron_bars` and `_` ->
/// `minecraft:smooth_stone_slab[type=bottom]`. `y` is the same jar
/// `variant: stonebrick` entry and `g`/`~`/space come from `palettes/common.json`
/// through the existing rail palette. No id or char was invented.
pub const RAILS_DOWN1_PALETTE_JSON: &str = "{\"palette\":[{\"char\":\"k\",\"block\":\"minecraft:rail[shape=north_south]\"},{\"char\":\"e\",\"block\":\"minecraft:rail[shape=east_west]\"},{\"char\":\"j\",\"block\":\"minecraft:rail[shape=ascending_east]\"},{\"char\":\"q\",\"block\":\"minecraft:rail[shape=south_east]\"},{\"char\":\"s\",\"block\":\"minecraft:rail[shape=south_west]\"},{\"char\":\"r\",\"block\":\"minecraft:rail[shape=north_west]\"},{\"char\":\"n\",\"block\":\"minecraft:rail[shape=north_east]\"},{\"char\":\"m\",\"block\":\"minecraft:powered_rail[powered=true,shape=north_south]\"},{\"char\":\"E\",\"block\":\"minecraft:powered_rail[powered=true,shape=ascending_south]\"},{\"char\":\"H\",\"block\":\"minecraft:powered_rail[powered=true,shape=ascending_north]\"},{\"char\":\"f\",\"block\":\"minecraft:powered_rail[powered=true,shape=east_west]\"},{\"char\":\"i\",\"block\":\"minecraft:powered_rail[powered=true,shape=ascending_east]\"},{\"char\":\"y\",\"variant\":\"stonebrick\",\"damaged\":\"minecraft:iron_bars\"},{\"char\":\"T\",\"block\":\"minecraft:wall_torch[facing=north]\",\"torch\":true},{\"char\":\"g\",\"block\":\"minecraft:redstone_torch[lit=true]\"},{\"char\":\"~\",\"block\":\"minecraft:structure_void\"},{\"char\":\" \",\"block\":\"minecraft:air\"},{\"char\":\":\",\"block\":\"minecraft:iron_bars\"},{\"char\":\"_\",\"block\":\"minecraft:smooth_stone_slab[type=bottom]\"}]}";

/// `parts/building1_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `b2130f36f887c90c4b1602f04e3d70bcff0835ac5b176b070ca78e94ff264f74`):
/// 16x16, six slices, 998 non-space cells. Its exact char census is `#` 812,
/// `a` 144, `@` 24, `l` 6, `Q` 3, `*` 2, `:` 2, `T` 2, `F` 2, `1` 1 — measured
/// from the artefact, not from the brief. `Q` is absent from every other
/// decoded part, so its `minecraft:quartz_block` is the clean differential.
pub const BUILDING_1_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"####1###########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a  F      QQQ  a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a             Fa\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a      l       a\",\n      \"a###########  #a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a         **   a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a    T l       a\",\n      \"a#::########  #a\",\n      \"a    T         a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a              a\",\n      \"a      l       a\",\n      \"a##############a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the second building part: every entry of the standard
/// building palette (`BUILDING_PALETTE_JSON`, the groups `styles/standard.json`
/// selects together) plus the two `palettes/default.json` entries this part
/// needs and the earlier building part never used: `Q` -> `minecraft:quartz_block`
/// (with its jar `damaged` field) and `:` -> `minecraft:iron_bars`, copied
/// verbatim from the jar. No id or char was invented.
pub const BUILDING_1_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}";

/// `parts/building1_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `93cd0a5bac82a1e54b838f70a2e5366db4d4e54f33f087271426050f26ef9974`):
/// 16x16, six slices, 1,206 non-space cells. Exact census: `#` 784, `a` 186,
/// `W` 168, `:` 30, `@` 24, `l` 6, `L` 3, `F` 2, `1` 2, `T` 1 — measured from
/// the bytes. The 168 `W` cells are at x=1..14, z=1..4 in slices 1..3 (56 per
/// slice). Written as an escaped literal because every brick row begins `"#`,
/// which would close a `r#"..."#` raw string immediately.
pub const BUILDING_1_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"@WWWWWWWWWWWWWW@\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aaaaaaaaaaaaaaaa\",\n      \"a              a\",\n      \"a              a\",\n      \"aL             a\",\n      \"aF     l       a\",\n      \"aF    ###::::::a\",\n      \"a      :       a\",\n      \"@      :   T   @\",\n      \"a      :       a\",\n      \"a      :       a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"@WWWWWWWWWWWWWW@\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aaaaaaaaaaaaaaaa\",\n      \"a              a\",\n      \"a              a\",\n      \"aL             a\",\n      \"a      l       a\",\n      \"a     ###::::::a\",\n      \"a      :       a\",\n      \"@      :       @\",\n      \"a      :       a\",\n      \"a      :       a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"@WWWWWWWWWWWWWW@\",\n      \"aWWWWWWWWWWWWWWa\",\n      \"aaaaaaaaaaaaaaaa\",\n      \"a              a\",\n      \"a              a\",\n      \"aL             a\",\n      \"a      l       a\",\n      \"a     ###::::::a\",\n      \"a      :       a\",\n      \"@      :       @\",\n      \"a      :       a\",\n      \"a      :       a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"##1#1###########\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the third building part: the exact
/// `BUILDING_1_2_PALETTE_JSON` entries (the standard building groups plus the
/// verbatim `palettes/default.json` entries `Q` -> quartz_block and `:` ->
/// iron_bars) plus one entry copied from the jar's `palettes/common.json`:
/// `W` -> `minecraft:water` (field names, order and values verbatim; only
/// insignificant whitespace normalised to the compact style of every other
/// carried entry). The part's other nine chars are all already carried; no
/// block id or char was invented. Water is placed by no other decoded part.
pub const BUILDING_1_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"W\", \"block\": \"minecraft:water\"}]}";

/// `parts/center00_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `5ade2e7903e012f38fb9e9559ccda6aa51ef4c9856d2d365b891c118acebdc54`):
/// 16x16, six slices, 680 non-space cells. Exact census: `#` 338, `a` 126,
/// `Q` 107, `S` 97, `)` 12 — measured from the artefact, not from the brief.
/// The `)` cells are at (x,y,z) (13,0,14), (14,0,14), (13,1,9), (14,1,9),
/// (13,2,10), (14,2,10), (13,3,11), (14,3,11), (13,4,12), (14,4,12),
/// (13,5,13), (14,5,13). Written as an escaped literal because each brick row
/// begins `"#`, which would close a `r#"..."#` raw string immediately.
pub const CENTER00_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"##SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \" #SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \"##SQSQSQSQSQS))Q\",\n      \"##QSQSQSQSQSQSQS\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a            )) \",\n      \"##          Q  Q\",\n      \" a          Q  Q\",\n      \" a          Q  Q\",\n      \" a          Q  Q\",\n      \"##          Q  Q\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##          a))a\",\n      \" a          a  a\",\n      \" a          a  a\",\n      \" a          a  a\",\n      \"##          a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##          a  a\",\n      \" a          a))a\",\n      \" a          a  a\",\n      \" a          a  a\",\n      \"##          a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##          a  a\",\n      \" a          a  a\",\n      \" a          a))a\",\n      \" a          a  a\",\n      \"##          a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"#############  #\",\n      \" ############  #\",\n      \" ############  #\",\n      \" ############))#\",\n      \"#############  #\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the city-centre part: the standard building groups
/// (`BUILDING_PALETTE_JSON`, selected together by `styles/standard.json`) plus
/// three entries copied verbatim from the jar's `palettes/default.json`: `Q` ->
/// `minecraft:quartz_block` (with its `damaged` field), `S` ->
/// `minecraft:smooth_stone_slab[type=double]` (with its `damaged` field), and
/// the one new entry `)` -> `minecraft:quartz_stairs[facing=south,half=bottom,
/// shape=straight]`. No id or char was invented.
pub const CENTER00_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}]}";

/// `parts/center00_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `3fdc948a024ae6100518f23c434137f27462b597a003f00cfd2e47ba9b99349e`): 16x16, six slices, 771 non-space cells. Exact census: `#` 420,
/// `a` 126, `Q` 107, `S` 97, `)` 12, `1` 5, `C` 2, `4` 1, `T` 1 — measured from
/// the bytes. The two `C` cells are at (x,y,z) (3,1,11) and (4,1,11); the one
/// `4` cell at (7,3,11). Written as an escaped literal because every brick row
/// begins `"#`, which would close a `r#"..."#` raw string immediately.
pub const CENTER00_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"##SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \" #SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \"##SQSQSQSQSQS))Q\",\n      \"##QSQSQSQSQSQSQS\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a            )) \",\n      \"#########   Q  Q\",\n      \" a CC #1#   Q  Q\",\n      \" a    #1#   Q  Q\",\n      \" a    #1#   Q  Q\",\n      \"### #####   Q  Q\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a    T          \",\n      \"#########   a))a\",\n      \" a    ###   a  a\",\n      \" a    ###   a  a\",\n      \" a    ###   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#########   a  a\",\n      \" a    #4#   a))a\",\n      \" a    #1#   a  a\",\n      \" a    #1#   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#########   a  a\",\n      \" a    ###   a  a\",\n      \" a    ###   a))a\",\n      \" a    ###   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"#############  #\",\n      \" ############  #\",\n      \" ############  #\",\n      \" ############))#\",\n      \"#############  #\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the second city-centre part: the exact
/// `CENTER00_1_PALETTE_JSON` entries (the standard building groups plus the
/// verbatim `palettes/default.json` entries `Q`, `S` and `)`) plus two entries
/// copied from the jar's `palettes/common.json`: `4` -> `minecraft:spawner`
/// (`mob: hardmobs`, the block id already placed by `1`) and the one new id
/// `C` -> `minecraft:chest[facing=north]` (`loot: chestloot`, ignored just like
/// `mob`). Field names, order and values verbatim; only insignificant
/// whitespace normalised to the compact style of every other carried entry.
pub const CENTER00_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}";

/// `parts/library10_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `e52c4556d19cf3eb5617161852cba5a0f632f7b5794a6acc3e888976d5fcc30b`):
/// 16x16, six slices, 680 non-space cells. Exact census: `#` 361, `Q` 144,
/// `a` 75, `S` 56, `L` 30, `-` 6, `.` 6, `T` 2 — measured from the bytes. The
/// six `.` cells are at (x,y,z) (5,1,7), (8,1,7), (11,1,7), (5,1,10), (8,1,10),
/// (11,1,10); the six `-` cells are the same x/z at y=2. Written as an escaped
/// literal because every brick row begins `"#`, which would close a raw string.
pub const LIBRARY_10_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"#############SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"     .  .  .   #\",\n      \"               a\",\n      \"               a\",\n      \"     .  .  .   a\",\n      \"               a\",\n      \"               #\",\n      \"     LLLLL     a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"    TLLLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"     -  -  -   #\",\n      \"               a\",\n      \"               a\",\n      \"     -  -  -   a\",\n      \"               a\",\n      \"               #\",\n      \"    TLLLLL     a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"     LLLLL     a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"################\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the library part: the exact `CENTER00_2_PALETTE_JSON`
/// entries (the standard building groups plus the verbatim `palettes/default.json`
/// entries `Q`, `S` and `)` and the `palettes/common.json` entries `4` and `C`)
/// plus two more entries copied from the jar's `palettes/common.json`:
/// `-` -> `minecraft:oak_pressure_plate` and `.` -> `minecraft:oak_fence`.
/// Field names, order and values verbatim; only insignificant whitespace
/// normalised to the compact style of every other carried entry.
pub const LIBRARY_10_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"-\", \"block\": \"minecraft:oak_pressure_plate\"}, {\"char\": \".\", \"block\": \"minecraft:oak_fence\"}]}";

/// `parts/shopping_open01_1.json` from the cached jar, verbatim (2,697 B, sha256
/// `c16f5ff65b9a32b168b8c5bb5edfbdaa970a994bc1434f4a35679b30b4a4ed5d`):
/// 16x16, six slices, a private `meta` key the decoder ignores. Its only non-space
/// char is `w` (12 cells at x=1, z=0 or 14, y=0..5); every other cell is air.
/// Written as a raw string: no row contains the `"#` sequence that would end it.
pub const SHOPPING_OPEN01_1_PART_JSON: &str = r#"{
  "meta": [
    {
      "key": "dontconnect",
      "boolean": true
    }
  ],
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ],
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ],
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ],
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ],
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ],
    [
      " w              ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      "                ",
      " w              ",
      "                "
    ]
  ]
}"#;

/// Merged palette for the shopping-open part: the single `w` entry copied
/// verbatim from the jar's `palettes/default.json` (`minecraft:cobblestone_wall`).
/// No other decoded part writes a cobblestone wall, so it is the clean in-game
/// differential. Spaces are air and are skipped by the decoder; no id invented.
pub const SHOPPING_OPEN01_1_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "w",
      "block": "minecraft:cobblestone_wall"
    }
  ]
}"#;

/// `parts/stairsnormal.json` from the cached jar, verbatim (1,484 B, sha256
/// `c6d17e44238f625378d2f8e474aba1a1ea48c755200ecd5214b3b75d9bb387bc`):
/// **6x11**, seven slices, 138 non-space cells (`x` 102, `/` 24, `_` 12). Its
/// private `meta` array (`z1`/`z2` integers) is carried byte-identically and
/// ignored by the decoder like any unknown key. Written as a raw string: no
/// row contains the `"#` sequence that would end `r#"..."#`.
pub const STAIRSNORMAL_PART_JSON: &str = r#"{
  "meta": [
    {
      "integer": 5,
      "key": "z1"
    },
    {
      "integer": 10,
      "key": "z2"
    }
  ],
  "xsize": 6,
  "zsize": 11,
  "slices": [
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxxxx",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxxx"
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxxx_",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxxx_"
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxx_ ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxxx_ "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "xxx_  ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xxx_  "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "xx_   ",
      "x/    ",
      "x/    ",
      "x/    ",
      "x/    ",
      "xx_   "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "x_    ",
      "/     ",
      "/     ",
      "/     ",
      "/     ",
      "x_    "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "_     ",
      "      ",
      "      ",
      "      ",
      "      ",
      "_     "
    ]
  ]
}"#;

/// Merged palette for the stair part: the three `palettes/default.json`
/// entries its chars need, each copied verbatim from that jar file — `x` is the
/// jar's `variant: stonebrick` entry (resolved through the same
/// `variants/stonebrick.json` as every earlier part), `_` is the bottom
/// smooth-stone slab and `/` is the one new id,
/// `minecraft:stone_stairs[facing=west,half=bottom,shape=straight]`. No other
/// decoded part writes a stone stair, so `/` is the clean in-game differential.
pub const STAIRSNORMAL_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "x",
      "variant": "stonebrick",
      "damaged": "minecraft:iron_bars"
    },
    {
      "char": "_",
      "block": "minecraft:smooth_stone_slab[type=bottom]"
    },
    {
      "char": "/",
      "block": "minecraft:stone_stairs[facing=west,half=bottom,shape=straight]"
    }
  ]
}"#;

/// `parts/stairsbig.json` from the cached jar, verbatim (1,596 B, sha256
/// `ae9dc82a2450c587cad447355021b5985549d4d17702de6e38b7b31a2cfe3a2c`):
/// **6x12**, seven slices, 180 non-space cells (`x` 132, `/` 36, `_` 12). Its
/// private `meta` array (`z1`/`z2` integers) is carried byte-identically and
/// ignored by the decoder like any unknown key. Written as a raw string: no
/// row contains the `"#` sequence that would end `r#"..."#`. All three chars
/// are already declared verbatim in `STAIRSNORMAL_PALETTE_JSON`, so only the
/// part bytes are new.
pub const STAIRSBIG_PART_JSON: &str = r#"{
  "meta": [
    {
      "integer": 4,
      "key": "z1"
    },
    {
      "integer": 11,
      "key": "z2"
    }
  ],
  "xsize": 6,
  "zsize": 12,
  "slices": [
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxxxx",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxx/",
      "xxxxxx"
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxxx_",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxx/ ",
      "xxxxx_"
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "xxxx_ ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxx/  ",
      "xxxx_ "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "xxx_  ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xx/   ",
      "xxx_  "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "xx_   ",
      "x/    ",
      "x/    ",
      "x/    ",
      "x/    ",
      "x/    ",
      "x/    ",
      "xx_   "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "x_    ",
      "/     ",
      "/     ",
      "/     ",
      "/     ",
      "/     ",
      "/     ",
      "x_    "
    ],
    [
      "      ",
      "      ",
      "      ",
      "      ",
      "_     ",
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "      ",
      "_     "
    ]
  ]
}"#;

/// `parts/rail_dungeon1.json` from the cached jar, verbatim: a 16x16
/// six-layer rail-dungeon part whose `!` char is the weighted treasure
/// list of `palettes/common.json`. Embedded byte-identically (2,643 B,
/// sha256 1216e3346e3be52eb2b5f93b39816e9f0305c45101fb393614f198d95204225c).
pub const RAIL_DUNGEON1_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y4yyyyyyyyyyyy1y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y4yyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "y1yyyyyyyyyyyy1y",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyy~~yyyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyyC~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyyC~~~~~~!!!yyy",
      "yyy~~~~~~~!!4yyy",
      "yyyC~~~~~~!!!yyy",
      "yyy~~~~~~~~~~yyy",
      "yyyC~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyyyyy~~yyyyyyyy"
    ],
    [
      "yyyyyy~~yyyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~!!!yyy",
      "yyy~~~~~~~!!!yyy",
      "yyy~~~~~~~!!!yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyyyyy~~yyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~yyyyyyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ]
  ]
}"#;

/// Merged palette for the rail-dungeon part: the sixteen verbatim
/// `CENTER00_2_PALETTE_JSON` entries plus the part's `refpalette: rails`
/// `y`/`~` entries (carried verbatim from `palettes/default.json` and
/// `palettes/common.json`) and the one new `!` weighted-entry copied from
/// `palettes/common.json` (diamond 15 / gold 20 / emerald 15 / iron 1000).
/// Field names, order and values are the jar's; only insignificant
/// whitespace is normalised.
pub const RAIL_DUNGEON1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"y\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"~\", \"block\": \"minecraft:structure_void\"}, {\"char\": \"!\", \"blocks\": [{\"random\": 15, \"block\": \"minecraft:diamond_block\"}, {\"random\": 20, \"block\": \"minecraft:gold_block\"}, {\"random\": 15, \"block\": \"minecraft:emerald_block\"}, {\"random\": 1000, \"block\": \"minecraft:iron_block\"}]}]}";

/// `parts/rail_dungeon2.json` from the cached jar, verbatim: a 16x16 six-layer
/// rail-dungeon part, the sibling of `rail_dungeon1`. Its `!` char resolves the
/// same weighted treasure list to `minecraft:iron_block`, so the in-game
/// differential is a disjoint height band, not a new block id. Embedded
/// byte-identically (2,643 B, sha256
/// `6b5081f14b4cbf30d5cc771c9bd3d5ed8ae82d8dad8b3bfa4190fb9b218bb2f5`).
pub const RAIL_DUNGEON2_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyy~~yyyyyyyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y1~~~yyy",
      "yyy~~~~~y!~~~yyy",
      "yyy~~~~~y!~~1yyy",
      "yyy~~~~~y!~~~yyy",
      "yyy~~~~~y1~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyyyyy~~yyyyyyyy"
    ],
    [
      "yyyyyy~~yyyyyyyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~~~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyyF~~~~y~~~~yyy",
      "yyyF~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyyyyy~~yyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyy~~~~~y~~~~yyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ]
  ]
}"#;

/// The merged palette for the second rail dungeon is the same verbatim set the
/// first one carries: `y`/`~` come from the part's `refpalette: rails` entries
/// (`palettes/default.json` and `palettes/common.json`), while `1`, `F` and `!`
/// are the `palettes/common.json` entries (spawner; the weighted furniture list
/// resolving to `minecraft:cobweb`; the weighted treasure list resolving to
/// `minecraft:iron_block`). Every char and id is already byte-copied in
/// `RAIL_DUNGEON1_PALETTE_JSON`, so no new palette entry is introduced here.
pub const RAIL_DUNGEON2_PALETTE_JSON: &str = RAIL_DUNGEON1_PALETTE_JSON;

/// `parts/rails_vertical.json` from the cached jar, verbatim (2,643 B,
/// sha256 `2390fcb999a78b728d23903adc4cc4877e142c31340e5564b8e4fb9f733fc2d6`):
/// 16x16, six slices, `refpalette: "rails"`, 480 non-space cells with the byte
/// census `y` 318 / `~` 143 / `k` 15 / `g` 2 / `m` 1 / `T` 1. All six chars are
/// already carried verbatim by `RAILS_PALETTE_JSON` above, so this part adds no
/// new id or palette entry. It is a raw string literal: no row contains the `"#
/// sequence that would close `r#"..."#`.
pub const RAILS_VERTICAL_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ],
    [
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      ygmgy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      yT~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ]
  ]
}"#;

/// The water-filled sibling of the vertical rail: `parts/rails_vertical_water.json`
/// in the cached jar (2,643 B, sha256
/// `7e2f949d8e27a293b94a36e904d9c713750267900a12888ca68ad617f33bdfc5`): 16x16,
/// six slices, `refpalette: "rails"`, 480 non-space cells with the byte census
/// `+` 80 / `y` 238 / `~` 143 / `k` 15 / `g` 2 / `m` 1 / `T` 1. Six of the seven
/// chars are already carried verbatim by `RAILS_PALETTE_JSON`; the `+` char is
/// **not** in it, and `palettes/glass_full.json` declares it verbatim as
/// `{"char": "+", "block": "minecraft:glass"}`, which
/// `RAILS_VERTICAL_WATER_PALETTE_JSON` appends. It is a raw string literal: no row
/// contains the `"#` sequence that would close `r#"..."#`.
pub const RAILS_VERTICAL_WATER_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     ",
      "      yyyyy     "
    ],
    [
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      ygmgy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     ",
      "      yykyy     "
    ],
    [
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      yT~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     ",
      "      y~~~y     "
    ],
    [
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     "
    ],
    [
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     ",
      "      +~~~+     "
    ],
    [
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     ",
      "      yy+yy     "
    ]
  ]
}"#;

/// `RAILS_PALETTE_JSON` (every entry byte-identical, in the same order) plus the one
/// verbatim entry the jar's `palettes/glass_full.json` supplies for `+`:
/// `{"char": "+", "block": "minecraft:glass"}`. The shared rail palette is left
/// untouched so the eighteen earlier rail parts cannot change; this merged constant
/// is what the vertical-water part decodes against.
pub const RAILS_VERTICAL_WATER_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"k\",\"block\": \"minecraft:rail[shape=north_south]\"},{\"char\": \"e\",\"block\": \"minecraft:rail[shape=east_west]\"},{\"char\": \"j\",\"block\": \"minecraft:rail[shape=ascending_east]\"},{\"char\": \"q\",\"block\": \"minecraft:rail[shape=south_east]\"},{\"char\": \"s\",\"block\": \"minecraft:rail[shape=south_west]\"},{\"char\": \"r\",\"block\": \"minecraft:rail[shape=north_west]\"},{\"char\": \"n\",\"block\": \"minecraft:rail[shape=north_east]\"},{\"char\": \"m\",\"block\": \"minecraft:powered_rail[powered=true,shape=north_south]\"},{\"char\": \"E\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_south]\"},{\"char\": \"H\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_north]\"},{\"char\": \"f\",\"block\": \"minecraft:powered_rail[powered=true,shape=east_west]\"},{\"char\": \"i\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_east]\"},{\"char\": \"y\",\"variant\": \"stonebrick\",\"damaged\": \"minecraft:iron_bars\"},{\"char\": \"T\",\"block\": \"minecraft:wall_torch[facing=north]\",\"torch\": true},{\"char\": \"g\",\"block\": \"minecraft:redstone_torch[lit=true]\"},{\"char\": \"~\",\"block\": \"minecraft:structure_void\"},{\"char\": \" \",\"block\": \"minecraft:air\"},{\"char\": \"+\",\"block\": \"minecraft:glass\"}]}";
/// The water-filled sibling of the horizontal rail line:
/// `parts/rails_horizontal_water.json` in the cached jar (2,643 B, sha256
/// `f7f9d9c23a4384f26905a6b1c14ff7c8a2051ef0fd99f041059c3564f4c17278`): 16x16,
/// six slices, `refpalette: "rails"`, 864 non-space cells with the byte census
/// `+` 144 / `y` 334 / `~` 336 / `e` 45 / `f` 3 / `g` 2. Five of the six chars
/// are already carried verbatim by `RAILS_PALETTE_JSON`; the `+` char is the
/// one verbatim `palettes/glass_full.json` entry (`minecraft:glass`) that the
/// merged `RAILS_VERTICAL_WATER_PALETTE_JSON` appends, so this part reuses
/// that merged palette verbatim (see the alias below) and the shared rail
/// palette stays untouched. It is a raw string literal: no row contains the
/// `"#` sequence that would close `r#"..."#`.
pub const RAILS_HORIZONTAL_WATER_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyyyyyyyyyyy",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "yyyyyyyyyyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "++++++++++++++++",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "++++++++++++++++",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "++++++++++++++++",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "~~~~~~~~~~~~~~~~",
      "++++++++++++++++",
      "                ",
      "                ",
      "                ",
      "                "
    ],
    [
      "                ",
      "                ",
      "                ",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "++++++++++++++++",
      "++++++++++++++++",
      "++++++++++++++++",
      "++++++++++++++++",
      "++++++++++++++++",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "                ",
      "                ",
      "                ",
      "                "
    ]
  ]
}"#;

/// The merged palette this part decodes against: slice 21's
/// `RAILS_VERTICAL_WATER_PALETTE_JSON` reused verbatim (the seventeen rail
/// entries byte-identically, plus the one `+` -> `minecraft:glass` entry).
/// Aliasing it, rather than folding `+` into the shared rail palette, keeps
/// the eighteen earlier rail parts byte-unchanged; a unit test pins that the
/// shared palette still has no `+` entry and that this part refuses to
/// decode against it.
pub const RAILS_HORIZONTAL_WATER_PALETTE_JSON: &str = RAILS_VERTICAL_WATER_PALETTE_JSON;

/// The station sibling of the horizontal rail line:
/// `parts/station_open.json` in the cached jar (931 B, sha256
/// `43a165596ee109a9df267ecd177d068cfd1b774ba70e12d8c1d0a82be75cfc45`): 16x16,
/// two slices, `refpalette: "rails"`, 512 non-space cells with the byte census
/// `Q` 112 / `y` 350 / `e` 45 / `f` 3 / `g` 2. Four of the five chars are
/// already carried verbatim by `RAILS_PALETTE_JSON`; the `Q` char is the
/// verbatim `palettes/default.json` entry (`minecraft:quartz_block`, with its
/// `damaged` field) that the merged station palette below appends, so the
/// shared rail palette stays untouched. It is a raw string literal: no row
/// contains the `"#` sequence that would close `r#"..."#`.
pub const STATION_OPEN_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "rails",
  "slices": [
    [
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy",
      "yyyyyyyyyyyyyyyy"
    ],
    [
      "yyyyyyyyyyyyyyyy",
      "QQQQQQQQQQQQQQQQ",
      "QQQQQQQQQQQQQQQQ",
      "QQQQQQQQQQQQQQQQ",
      "yyyyyyyyyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyygyyyyyyyy",
      "eeeeeeefeeeeeeee",
      "yyyyyyyyyyyyyyyy",
      "QQQQQQQQQQQQQQQQ",
      "QQQQQQQQQQQQQQQQ",
      "QQQQQQQQQQQQQQQQ",
      "QQQQQQQQQQQQQQQQ",
      "yyyyyyyyyyyyyyyy"
    ]
  ]
}"#;

/// `RAILS_PALETTE_JSON` (every entry byte-identical, in the same order) plus
/// the one verbatim entry the jar's `palettes/default.json` supplies for `Q`:
/// `{"char": "Q", "block": "minecraft:quartz_block", "damaged":
/// "minecraft:iron_bars"}`. The shared rail palette is left untouched so the
/// twenty-one earlier parts cannot change; this merged constant is what the
/// station part decodes against, and a unit test pins that.
pub const STATION_OPEN_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"k\",\"block\": \"minecraft:rail[shape=north_south]\"},{\"char\": \"e\",\"block\": \"minecraft:rail[shape=east_west]\"},{\"char\": \"j\",\"block\": \"minecraft:rail[shape=ascending_east]\"},{\"char\": \"q\",\"block\": \"minecraft:rail[shape=south_east]\"},{\"char\": \"s\",\"block\": \"minecraft:rail[shape=south_west]\"},{\"char\": \"r\",\"block\": \"minecraft:rail[shape=north_west]\"},{\"char\": \"n\",\"block\": \"minecraft:rail[shape=north_east]\"},{\"char\": \"m\",\"block\": \"minecraft:powered_rail[powered=true,shape=north_south]\"},{\"char\": \"E\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_south]\"},{\"char\": \"H\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_north]\"},{\"char\": \"f\",\"block\": \"minecraft:powered_rail[powered=true,shape=east_west]\"},{\"char\": \"i\",\"block\": \"minecraft:powered_rail[powered=true,shape=ascending_east]\"},{\"char\": \"y\",\"variant\": \"stonebrick\",\"damaged\": \"minecraft:iron_bars\"},{\"char\": \"T\",\"block\": \"minecraft:wall_torch[facing=north]\",\"torch\": true},{\"char\": \"g\",\"block\": \"minecraft:redstone_torch[lit=true]\"},{\"char\": \"~\",\"block\": \"minecraft:structure_void\"},{\"char\": \" \",\"block\": \"minecraft:air\"},{\"char\":\"Q\",\"block\":\"minecraft:quartz_block\",\"damaged\":\"minecraft:iron_bars\"}]}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimension_type_matches_the_carried_jar() {
        // Every value below is read verbatim from
        // `data/lostcities/dimension_type/lostcity.json` in the cached jar; the
        // generator triple is from `data/lostcities/dimension/lostcity.json`.
        let d = dimension();
        assert_eq!(d.min_y, 0, "wrong min_y");
        assert_eq!(d.height, 256, "wrong height");
        assert_eq!(d.logical_height, 256, "wrong logical_height");
        assert!(d.has_skylight, "wrong has_skylight");
        assert!(!d.has_ceiling, "wrong has_ceiling");
        assert_eq!(d.coordinate_scale, 1.0, "wrong coordinate_scale");
        assert_eq!(d.ambient_light, 0.0, "wrong ambient_light");
        // The jar's `monster_spawn_light_level` is the constant 2, not a range.
        assert_eq!(
            d.monster_spawn_light_level,
            (2, 2),
            "wrong spawn light level"
        );
        assert_eq!(
            d.monster_spawn_block_light_limit, 2,
            "wrong block light limit"
        );
        assert!(!d.can_start_raid, "wrong can_start_raid");
        assert!(d.respawn_anchor_works, "wrong respawn_anchor_works");
        assert!(
            d.nether_portal_spawns_piglin,
            "wrong nether_portal_spawns_piglin"
        );
        assert_eq!(d.sky_color, "#78a7ff", "wrong sky_color");
        assert_eq!(d.fog_color, "#c0d8ff", "wrong fog_color");
        assert_eq!(d.cloud_height, 192.33, "wrong cloud_height");
        assert_eq!(d.generator, "minecraft:noise", "wrong generator");
        assert_eq!(
            d.noise_settings, "minecraft:overworld",
            "wrong noise_settings"
        );
        assert_eq!(d.biome_preset, "minecraft:overworld", "wrong biome_preset");
    }

    #[test]
    fn dimension_height_is_a_multiple_of_16_in_the_jar() {
        let d = dimension();
        assert_eq!(
            d.height % 16,
            0,
            "the pin's DimensionSettings codec refuses this height"
        );
        assert!(
            d.height > 0 && d.logical_height <= d.height,
            "invalid dimension height"
        );
    }
}

#[cfg(test)]
mod decoder_tests {
    use super::*;

    // A part whose single row is one char short of its declared xsize.
    const SHORT_ROW: &str = r#"{"xsize":4,"zsize":1,"slices":[[ "abc" ]]}"#;
    // A part whose single slice has one row too few for its declared zsize.
    const SHORT_SLICE: &str = r#"{"xsize":4,"zsize":2,"slices":[[ "abcD" ]]}"#;
    // A part with a char the palette does not define.
    const UNMAPPED: &str = r#"{"xsize":4,"zsize":1,"slices":[[ "ab?D" ]]}"#;
    const TINY_PAL: &str = r#"{"palette":[{"char":"a","block":"minecraft:stone"},{"char":"b","block":"minecraft:stone"}]}"#;
    const WEIGHTED_PAL: &str = r#"{"palette":[{"char":"a","blocks":[{"random":32,"block":"minecraft:stone"},{"random":1000,"block":"minecraft:dirt"}]}]}"#;

    #[test]
    fn part_rejects_a_row_shorter_than_xsize() {
        let j = parse_json(SHORT_ROW).expect("test JSON parses");
        let err = Part::from_json(&j).expect_err("a short row must be refused");
        assert!(err.contains("expected xsize 4"), "wrong refusal: {err}");
    }

    #[test]
    fn part_rejects_a_slice_with_too_few_rows() {
        let j = parse_json(SHORT_SLICE).expect("test JSON parses");
        let err = Part::from_json(&j).expect_err("a short slice must be refused");
        assert!(err.contains("expected zsize 2"), "wrong refusal: {err}");
    }

    #[test]
    fn decode_refuses_a_char_absent_from_the_palette() {
        let err = decode_city(UNMAPPED, TINY_PAL)
            .expect_err("an unmapped char must be refused, not silently skipped");
        assert!(err.contains("no palette entry"), "wrong refusal: {err}");
    }

    #[test]
    fn embedded_street_part_decodes_to_the_palette_slab() {
        let placements = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar part decodes");
        // All 256 cells are non-space: 8 street rows of `S` and 8 border rows
        // of `b`. The street rows resolve to the double slab; the borders to
        // structure_void, exactly as `palettes/default.json` declares.
        assert_eq!(placements.len(), 256, "16 rows x 16 columns");
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            128,
            "8 street rows x 16 columns"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            128,
            "8 border rows x 16 columns"
        );
        assert!(placements.iter().all(|p| p.dy == 0));
        let street = placements
            .iter()
            .find(|p| p.block == "minecraft:smooth_stone_slab")
            .unwrap();
        assert!((4..12).contains(&street.dz));
        assert_eq!(
            street.properties,
            vec![("type".to_string(), "double".to_string())]
        );
    }

    #[test]
    fn weighted_palette_choice_is_deterministic() {
        let p = Palette::from_json(&parse_json(WEIGHTED_PAL).expect("test JSON parses"))
            .expect("weighted palette parses");
        let variants = VariantTable::default();
        for salt in 0..64 {
            let pick = p
                .resolve('a', salt, &variants)
                .expect("weighted char resolves");
            assert!(
                pick == "minecraft:stone" || pick == "minecraft:dirt",
                "unexpected weighted pick: {pick}"
            );
        }
    }

    #[test]
    fn block_properties_are_split_from_the_id() {
        let (id, props) = split_block("minecraft:redstone_torch[lit=true]");
        assert_eq!(id, "minecraft:redstone_torch");
        assert_eq!(props, vec![("lit".to_string(), "true".to_string())]);
    }
}

/// Slice 3: the second, multi-slice building part and the `variant` palette
/// entry form. Both are read from the cached jar; the tests are written before
/// the decoder/data exist so the gap is proved red first.
#[cfg(test)]
mod building_tests {
    use super::*;

    /// The jar's `variants/stonebrick.json` resolves a `variant` entry to a
    /// weighted choice of stone-brick family blocks — not a literal id.
    #[test]
    fn variant_entry_resolves_through_the_variant_table() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(VARIANT_PART_JSON, VARIANT_PALETTE_JSON, &variants)
                .expect("a 'variant' palette entry resolves");
        assert_eq!(placements.len(), 1, "one cell, one block");
        assert!(
            matches!(
                placements[0].block.as_str(),
                "minecraft:stone_bricks"
                    | "minecraft:cracked_stone_bricks"
                    | "minecraft:mossy_stone_bricks"
            ),
            "the variant must resolve to a stone-brick family block, got {}",
            placements[0].block
        );
    }

    /// The embedded building part is measured from the jar: 16x16 footprint,
    /// six slices, all rows the declared width. This is the multi-layer bound
    /// the single-slice street part never exercised.
    #[test]
    fn embedded_building_part_has_six_16x16_layers() {
        let part = Part::from_json(&parse_json(BUILDING_PART_JSON).expect("jar part parses"))
            .expect("jar part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the building has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The full building decodes with the merged jar palette: it contains the
    /// `L` -> bookshelf char (the in-game assertion), and placements span all
    /// six layers (dy 0 through 5).
    #[test]
    fn embedded_building_decodes_with_bookshelf_across_six_layers() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded jar building and merged palette decode");
        assert!(
            placements.iter().any(|p| p.block == "minecraft:bookshelf"),
            "the L char must resolve to the palette's bookshelf"
        );
        assert_eq!(
            placements.iter().map(|p| p.dy).min(),
            Some(0),
            "the first layer is layer 0"
        );
        assert_eq!(
            placements.iter().map(|p| p.dy).max(),
            Some(5),
            "six slices span dy 0..5"
        );
    }
}

/// Slice 4: the third part, the horizontal rail line. Written before any rail
/// data exists so the decoder gap is proved red first. Every id asserted below
/// is read from the cached jar, not from the brief's illustrative char list.
#[cfg(test)]
mod rails_tests {
    use super::*;

    /// The jar's `parts/rails_horizontal.json` is 16x16 with six slices. This
    /// is the bound the single-slice street never exercised in the rail family.
    #[test]
    fn embedded_rails_part_has_six_16x16_layers() {
        let part = Part::from_json(&parse_json(RAILS_PART_JSON).expect("jar rail part parses"))
            .expect("jar rail part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the rail part has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The rail chars resolve to the exact ids of `palettes/rails.json`. The
    /// brief's list (`e` = north_south, `f` = plain east_west rail) is wrong;
    /// the artefact says `e` = east_west rail and `f` = east_west powered rail.
    #[test]
    fn rail_chars_resolve_to_the_jar_rail_ids() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded jar rail part and merged palette decode");
        let rail = placements
            .iter()
            .find(|p| p.dx == 6 && p.dy == 1 && p.dz == 5)
            .expect("the e char at (6,1,5)");
        assert_eq!(rail.block, "minecraft:rail", "the e char is a rail");
        assert_eq!(
            rail.properties,
            vec![("shape".to_string(), "east_west".to_string())],
            "the e char is the east_west rail of palettes/rails.json"
        );
        let powered = placements
            .iter()
            .find(|p| p.dx == 7 && p.dy == 1 && p.dz == 5)
            .expect("the f char at (7,1,5)");
        assert_eq!(
            powered.block, "minecraft:powered_rail",
            "the f char is a powered rail"
        );
        assert_eq!(
            powered.properties,
            vec![
                ("powered".to_string(), "true".to_string()),
                ("shape".to_string(), "east_west".to_string())
            ],
            "the f char is the powered east_west rail of palettes/rails.json"
        );
        // The differential block id of the in-game assertion: 15 `e` cells in
        // each of the three rail rows of slice 1, no other part writes a rail.
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:rail")
                .count(),
            45,
            "three rows of 15 east_west rails"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:powered_rail")
                .count(),
            3,
            "one powered rail in each of the three rows"
        );
    }
}

/// Slice 5: the fourth part, the rail bend. These tests are written before the
/// part data exists so the gap is proved red first: `RAILS_BEND_PART_JSON` is
/// unresolved until the part is carried verbatim from the cached jar. Every id
/// and count below is read from the artefact, not from the brief.
#[cfg(test)]
mod bend_tests {
    use super::*;

    /// The jar's `parts/rails_bend.json` is 16x16 with six slices, all rows the
    /// declared width — the same multi-layer bound as the other two six-slice
    /// parts, checked against the bend's own bytes.
    #[test]
    fn embedded_bend_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(RAILS_BEND_PART_JSON).expect("jar bend part parses"))
                .expect("jar bend part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the bend has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The bend's rail chars resolve to the exact ids of `palettes/rails.json`:
    /// `k` north_south, `r` north_west, `s` south_west, `m` powered north_south,
    /// beside `e`/`f` east_west. The horizontal line writes only east_west
    /// rails, so a north_south count can only come from the bend — the
    /// differential the in-game assertion uses.
    #[test]
    fn bend_chars_resolve_to_the_jar_rail_shapes() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded jar bend part and merged palette decode");

        let shape = |dx: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == 1 && p.dz == dz)
                .expect("a slice-1 bend cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = shape(8, 0);
        assert_eq!(id, "minecraft:rail", "the k char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "north_south".to_string())],
            "the k char is palettes/rails.json north_south rail"
        );
        let (id, props) = shape(8, 5);
        assert_eq!(id, "minecraft:rail", "the r char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "north_west".to_string())],
            "the r char is palettes/rails.json north_west rail"
        );
        let (id, props) = shape(8, 9);
        assert_eq!(id, "minecraft:rail", "the s char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "south_west".to_string())],
            "the s char is palettes/rails.json south_west rail"
        );
        let (id, props) = shape(8, 4);
        assert_eq!(id, "minecraft:powered_rail", "the m char is a powered rail");
        assert_eq!(
            props,
            vec![
                ("powered".to_string(), "true".to_string()),
                ("shape".to_string(), "north_south".to_string())
            ],
            "the m char is palettes/rails.json powered north_south rail"
        );

        // Exact char counts of the artefact's slice 1, cross-checked against
        // the jar: 9 k, 2 m, 1 r, 1 s, 14 e, 2 f.
        let count = |block: &str, shape: &str| {
            placements
                .iter()
                .filter(|p| {
                    p.block == block && p.properties.iter().any(|(k, v)| k == "shape" && v == shape)
                })
                .count()
        };
        assert_eq!(count("minecraft:rail", "north_south"), 9, "nine k cells");
        assert_eq!(
            count("minecraft:powered_rail", "north_south"),
            2,
            "two m cells"
        );
        assert_eq!(count("minecraft:rail", "north_west"), 1, "one r cell");
        assert_eq!(count("minecraft:rail", "south_west"), 1, "one s cell");
        assert_eq!(count("minecraft:rail", "east_west"), 14, "fourteen e cells");
        assert_eq!(
            count("minecraft:powered_rail", "east_west"),
            2,
            "two f cells"
        );

        // Differential: the horizontal line writes east_west rails only, so
        // its decoded placements contain no north_south rail to confuse the
        // in-game fill assertion.
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        assert_eq!(
            horizontal
                .iter()
                .filter(|p| {
                    p.block == "minecraft:rail"
                        && p.properties
                            .iter()
                            .any(|(k, v)| k == "shape" && v == "north_south")
                })
                .count(),
            0,
            "the horizontal line must not write a north_south rail"
        );
    }
}

/// Slice 6: the fifth part, the three-way rail split. These tests are written
/// before the part data exists so the gap is proved red first:
/// `RAILS_3SPLIT_PART_JSON` is unresolved until the part is carried verbatim
/// from the cached jar. Every id and count below is read from the artefact —
/// in particular `n` = north_east and `q` = south_east from `palettes/rails.json`,
/// two shapes none of the first four decoded parts writes.
#[cfg(test)]
mod split_tests {
    use super::*;

    /// The jar's `parts/rails_3split.json` is 16x16 with six slices, all rows
    /// the declared width — the same multi-layer bound as the other parts.
    #[test]
    fn embedded_split_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(RAILS_3SPLIT_PART_JSON).expect("jar split part parses"))
                .expect("jar split part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the split has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The split's `n` and `q` chars resolve to the exact north_east and
    /// south_east rail ids of `palettes/rails.json` — the two shapes the in-game
    /// fill assertion detects, and which no other decoded part writes. Every
    /// count is the artefact's per-part census, not the whole filled window.
    #[test]
    fn split_chars_resolve_to_the_jar_rail_shapes() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded jar split part and merged palette decode");

        let shape = |dx: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == 1 && p.dz == dz)
                .expect("a slice-1 split cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = shape(8, 5);
        assert_eq!(id, "minecraft:rail", "the n char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "north_east".to_string())],
            "the n char is palettes/rails.json north_east rail"
        );
        let (id, props) = shape(8, 9);
        assert_eq!(id, "minecraft:rail", "the q char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "south_east".to_string())],
            "the q char is palettes/rails.json south_east rail"
        );

        // Exact per-part census of the artefact: 1 n, 1 q, 9 k, 2 m, 26 e,
        // 4 f, and no r (north_west) or s (south_west) char.
        let count = |block: &str, shape: &str| {
            placements
                .iter()
                .filter(|p| {
                    p.block == block && p.properties.iter().any(|(k, v)| k == "shape" && v == shape)
                })
                .count()
        };
        assert_eq!(count("minecraft:rail", "north_east"), 1, "one n cell");
        assert_eq!(count("minecraft:rail", "south_east"), 1, "one q cell");
        assert_eq!(count("minecraft:rail", "north_south"), 9, "nine k cells");
        assert_eq!(
            count("minecraft:powered_rail", "north_south"),
            2,
            "two m cells"
        );
        assert_eq!(
            count("minecraft:rail", "east_west"),
            26,
            "twenty-six e cells"
        );
        assert_eq!(
            count("minecraft:powered_rail", "east_west"),
            4,
            "four f cells"
        );
        assert_eq!(count("minecraft:rail", "north_west"), 0, "no r cells");
        assert_eq!(count("minecraft:rail", "south_west"), 0, "no s cells");

        // Differential: none of the first four decoded parts writes either
        // east-facing shape, so an in-game north_east/south_east rail count can
        // only come from this part.
        let has_east_shape = |ps: &[Placement]| {
            ps.iter().any(|p| {
                p.properties
                    .iter()
                    .any(|(k, v)| k == "shape" && (v == "north_east" || v == "south_east"))
            })
        };
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        assert!(
            !has_east_shape(&street),
            "the street must not write an east-facing rail"
        );
        assert!(
            !has_east_shape(&building),
            "the building must not write an east-facing rail"
        );
        assert!(
            !has_east_shape(&horizontal),
            "the horizontal line must not write an east-facing rail"
        );
        assert!(
            !has_east_shape(&bend),
            "the bend must not write an east-facing rail"
        );
    }
}

/// Slice 7: the sixth part, the eighteen-layer rail descent. These tests are
/// written before the part data exists so the gap is proved red first:
/// `RAILS_DOWN2_PART_JSON` is unresolved until the part is carried verbatim
/// from the cached jar. Every id and count below is read from the artefact —
/// in particular `j` = `rail[shape=ascending_east]` and `i` =
/// `powered_rail[powered=true,shape=ascending_east]` from `palettes/rails.json`,
/// two shapes none of the first five decoded parts writes.
#[cfg(test)]
mod down2_tests {
    use super::*;

    /// The jar's `parts/rails_down2.json` is 16x16 with eighteen slices, all
    /// rows the declared width — the same bound check as the other parts, just
    /// a taller stack spanning y=4..21 when laid at the sixth Y.
    #[test]
    fn embedded_down2_part_has_eighteen_16x16_layers() {
        let part =
            Part::from_json(&parse_json(RAILS_DOWN2_PART_JSON).expect("jar down2 part parses"))
                .expect("jar down2 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 18, "the descent has eighteen slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The descent's `j` and `i` chars resolve to the exact ascending_east rail
    /// ids of `palettes/rails.json` — the two shapes the in-game fill assertion
    /// detects, and which no other decoded part writes. Every count is the
    /// artefact's per-part census, not the whole filled window.
    #[test]
    fn down2_chars_resolve_to_the_jar_ascending_rail_shapes() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded jar down2 part and merged palette decode");

        let cell = |dx: usize, dy: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a down2 cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = cell(3, 3, 5);
        assert_eq!(id, "minecraft:rail", "the j char is a rail");
        assert_eq!(
            props,
            vec![("shape".to_string(), "ascending_east".to_string())],
            "the j char is palettes/rails.json ascending_east rail"
        );
        let (id, props) = cell(1, 1, 5);
        assert_eq!(id, "minecraft:powered_rail", "the i char is a powered rail");
        assert_eq!(
            props,
            vec![
                ("powered".to_string(), "true".to_string()),
                ("shape".to_string(), "ascending_east".to_string()),
            ],
            "the i char is palettes/rails.json powered ascending_east rail"
        );

        // Exact per-part census of the artefact's 978 non-space cells: 21 j,
        // 15 i, 12 f and 6 g. The y/~/space entries are already pinned by the
        // earlier parts' tests through the same variant/palette tables.
        let count = |block: &str, shape: &str| {
            placements
                .iter()
                .filter(|p| {
                    p.block == block && p.properties.iter().any(|(k, v)| k == "shape" && v == shape)
                })
                .count()
        };
        assert_eq!(
            count("minecraft:rail", "ascending_east"),
            21,
            "twenty-one j cells"
        );
        assert_eq!(
            count("minecraft:powered_rail", "ascending_east"),
            15,
            "fifteen i cells"
        );
        assert_eq!(
            count("minecraft:powered_rail", "east_west"),
            12,
            "twelve f cells"
        );

        // Differential: none of the first five decoded parts writes either
        // ascending_east shape, so an in-game ascending_east rail count can
        // only come from this part.
        let has_ascending_east = |ps: &[Placement]| {
            ps.iter().any(|p| {
                p.properties
                    .iter()
                    .any(|(k, v)| k == "shape" && v == "ascending_east")
            })
        };
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        for (name, ps) in [
            ("street", &street),
            ("building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
        ] {
            assert!(
                !has_ascending_east(ps),
                "the {name} must not write an ascending_east rail"
            );
        }
    }
}

/// Slice 8: the seventh part, the twelve-layer first rail descent. These tests
/// are written before the part data exists so the gap is proved red first:
/// `RAILS_DOWN1_PART_JSON` and `RAILS_DOWN1_PALETTE_JSON` are unresolved until
/// the part and its two extra palette entries are carried verbatim from the
/// cached jar. Every id and count below is read from the artefact — in
/// particular `:` = `minecraft:iron_bars` and `_` =
/// `minecraft:smooth_stone_slab[type=bottom]` from `palettes/default.json`, two
/// entries none of the earlier palettes place.
#[cfg(test)]
mod down1_tests {
    use super::*;

    /// The jar's `parts/rails_down1.json` is 16x16 with twelve slices, all rows
    /// the declared width — the same bound check as the other parts, but a
    /// different layer count from both the six-layer parts and the 18-layer
    /// descent laid below it.
    #[test]
    fn embedded_down1_part_has_twelve_16x16_layers() {
        let part =
            Part::from_json(&parse_json(RAILS_DOWN1_PART_JSON).expect("jar down1 part parses"))
                .expect("jar down1 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 12, "the first descent has twelve slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The descent's `:` and `_` chars resolve to the exact ids of
    /// `palettes/default.json` — the two entries absent from the carried rail
    /// palette. `iron_bars` is placed by no other decoded part (its palettes
    /// only name it as a `damaged` field, which the decoder does not place), so
    /// it is the clean in-game differential. Every count is the artefact's
    /// per-part census, not the whole filled window.
    #[test]
    fn down1_chars_resolve_to_the_jar_iron_bars_and_bottom_slab() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded jar down1 part and merged palette decode");

        let cell = |dx: usize, dy: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a down1 cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = cell(1, 8, 4);
        assert_eq!(id, "minecraft:iron_bars", "the : char is iron bars");
        assert!(
            props.is_empty(),
            "the : char has no state properties in palettes/default.json"
        );
        let (id, props) = cell(1, 11, 3);
        assert_eq!(
            id, "minecraft:smooth_stone_slab",
            "the _ char is a smooth stone slab"
        );
        assert_eq!(
            props,
            vec![("type".to_string(), "bottom".to_string())],
            "the _ char is the bottom slab of palettes/default.json"
        );

        // Exact per-part census of the artefact's 911 non-space cells: 30 `:`,
        // 26 `_`, 27 `e`, 3 `f`, 2 `g`, 18 `j`, 279 `y`, 526 `~`.
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:iron_bars"), 30, "thirty : cells");
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            26,
            "twenty-six _ cells"
        );

        // Differential: no other decoded part writes iron bars, so an in-game
        // iron-bar count at the seventh Y can only come from this part.
        let has_bars = |ps: &[Placement]| ps.iter().any(|p| p.block == "minecraft:iron_bars");
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        for (name, ps) in [
            ("street", &street),
            ("building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
        ] {
            assert!(!has_bars(ps), "the {name} must not write an iron bar");
        }
    }
}

/// Slice 9: the eighth part, the second six-layer building. These tests are
/// written before the part data exists so the gap is proved red first:
/// `BUILDING_1_2_PART_JSON` and `BUILDING_1_2_PALETTE_JSON` are unresolved until
/// the part and its two extra palette entries are carried verbatim from the jar.
/// Every id and count below is read from the artefact, not from the brief — in
/// particular `Q` = `minecraft:quartz_block` from `palettes/default.json`, which
/// no other decoded part writes.
#[cfg(test)]
mod building1_2_tests {
    use super::*;

    /// The jar's `parts/building1_2.json` is 16x16 with six slices, all rows the
    /// declared width — the same bound check as the first building part.
    #[test]
    fn embedded_building12_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_2_PART_JSON).expect("jar building1_2 part parses"),
        )
        .expect("jar building1_2 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the second building has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The second building's `Q` and `:` chars resolve to the exact ids of
    /// `palettes/default.json` — the two entries absent from the carried
    /// building palette. Quartz is placed by no other decoded part, so it is
    /// the clean in-game differential. Every count is the artefact's per-part
    /// census (998 non-space cells), not the whole filled window.
    #[test]
    fn building12_chars_resolve_to_the_jar_quartz_block() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_2 part and merged palette decode");

        let cell = |dx: usize, dy: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a building1_2 cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = cell(10, 1, 1);
        assert_eq!(id, "minecraft:quartz_block", "the Q char is a quartz block");
        assert!(
            props.is_empty(),
            "the Q char has no state properties in palettes/default.json"
        );
        let (id, props) = cell(2, 2, 10);
        assert_eq!(id, "minecraft:iron_bars", "the : char is iron bars");
        assert!(
            props.is_empty(),
            "the : char has no state properties in palettes/default.json"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:quartz_block"), 3, "three Q cells");
        assert_eq!(count("minecraft:iron_bars"), 2, "two : cells");

        // Differential: none of the first seven decoded parts writes a quartz
        // block, so an in-game quartz count at the eighth Y can only come from
        // this part.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:quartz_block"),
                "the {name} must not write a quartz block"
            );
        }
    }
}

/// Slice 10: the ninth part, the six-layer city centre. These tests are
/// written before the part data exists so the gap is proved red first:
/// `CENTER00_1_PART_JSON` and `CENTER00_1_PALETTE_JSON` are unresolved until
/// the part and its extra `palettes/default.json` entries are carried verbatim
/// from the cached jar. Every id and count below is read from the artefact, not
/// from the brief — in particular `)` = `minecraft:quartz_stairs[facing=south,
/// half=bottom,shape=straight]`, which no other decoded part writes.
#[cfg(test)]
mod center00_1_tests {
    use super::*;

    /// The jar's `parts/center00_1.json` is 16x16 with six slices, all rows the
    /// declared width — the same bound check as the other six-layer parts.
    #[test]
    fn embedded_center001_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER00_1_PART_JSON).expect("jar center00_1 part parses"))
                .expect("jar center00_1 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the city centre has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The centre's `)` char resolves to the exact quartz-stairs id of
    /// `palettes/default.json`, a block written by no other decoded part, so an
    /// in-game quartz-stairs count at the ninth Y can only come from this part.
    /// Every count is the artefact's per-part census (680 non-space cells).
    #[test]
    fn center001_chars_resolve_to_the_jar_quartz_stairs() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded jar center00_1 part and merged palette decode");

        let cell = |dx: usize, dy: usize, dz: usize| -> (String, Vec<(String, String)>) {
            let p = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center00_1 cell at the expected coordinate");
            (p.block.clone(), p.properties.clone())
        };
        let (id, props) = cell(13, 0, 14);
        assert_eq!(id, "minecraft:quartz_stairs", "the ) char is quartz stairs");
        assert_eq!(
            props,
            vec![
                ("facing".to_string(), "south".to_string()),
                ("half".to_string(), "bottom".to_string()),
                ("shape".to_string(), "straight".to_string()),
            ],
            "the ) char is palettes/default.json's south-facing quartz stairs"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:quartz_stairs"), 12, "twelve ) cells");
        assert_eq!(count("minecraft:quartz_block"), 107, "107 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 97, "97 S cells");

        // Differential: none of the first eight decoded parts writes a quartz
        // stair, so the in-game fill at the ninth Y cannot be confused by them.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:quartz_stairs"),
                "the {name} must not write a quartz stair"
            );
        }
    }
}

/// Slice 11: the tenth part, the six-layer shopping-open front. These tests are
/// written before the part data exists so the gap is proved red first:
/// `SHOPPING_OPEN01_1_PART_JSON` and `SHOPPING_OPEN01_1_PALETTE_JSON` are
/// unresolved until the part and its verbatim `palettes/default.json` entry are
/// carried from the jar. Every id and count below is read from the artefact — in
/// particular `w` = `minecraft:cobblestone_wall`, which no other decoded part
/// writes (its palettes never name a wall).
#[cfg(test)]
mod shopping_open01_1_tests {
    use super::*;

    /// The jar's `parts/shopping_open01_1.json` is 16x16 with six slices, all
    /// rows the declared width — the same bound check as the other six-layer
    /// parts. It carries a private `meta` key the decoder ignores.
    #[test]
    fn embedded_shopping1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(SHOPPING_OPEN01_1_PART_JSON).expect("jar shopping_open01_1 part parses"),
        )
        .expect("jar shopping_open01_1 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the shopping part has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The part's twelve `w` cells (x=1, z=0 or 14, y=0..5) resolve to the
    /// exact `minecraft:cobblestone_wall` id of `palettes/default.json`, a block
    /// no other decoded part writes, so an in-game cobblestone-wall count at
    /// the tenth Y can only come from this part. Every count is the artefact's
    /// per-part census, not the whole filled window.
    #[test]
    fn shopping1_chars_resolve_to_the_jar_cobblestone_wall() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar shopping part and merged palette decode");

        let cell = placements
            .iter()
            .find(|p| p.dx == 1 && p.dy == 0 && p.dz == 0)
            .expect("a w cell at (1,0,0)");
        assert_eq!(
            cell.block, "minecraft:cobblestone_wall",
            "the w char is a cobblestone wall"
        );
        assert!(
            cell.properties.is_empty(),
            "the w char has no state properties in palettes/default.json"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:cobblestone_wall"), 12, "twelve w cells");
        assert_eq!(placements.len(), 12, "only the twelve w cells are placed");

        // Differential: none of the first nine decoded parts writes a cobblestone
        // wall, so the in-game fill at the tenth Y cannot be confused by them.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:cobblestone_wall"),
                "the {name} must not write a cobblestone wall"
            );
        }
    }
}

/// Slice 12: the eleventh part, the seven-layer stone stair. These tests are
/// written before the part data exists so the gap is proved red first:
/// `STAIRSNORMAL_PART_JSON` and `STAIRSNORMAL_PALETTE_JSON` are unresolved until
/// the part and its three verbatim `palettes/default.json` entries are carried
/// from the jar. Every id and count below is read from the artefact — in
/// particular `/` = `minecraft:stone_stairs[facing=west,half=bottom,shape=straight]`,
/// which no other decoded part writes.
#[cfg(test)]
mod stairsnormal_tests {
    use super::*;

    /// The jar's `parts/stairsnormal.json` is 6x11 with seven slices, every row
    /// six chars and every slice eleven rows — a non-16 footprint the generic
    /// bound check must still accept. Its private `meta` key is ignored.
    #[test]
    fn embedded_stairsnormal_part_has_seven_6x11_layers() {
        let part = Part::from_json(
            &parse_json(STAIRSNORMAL_PART_JSON).expect("jar stairsnormal part parses"),
        )
        .expect("jar stairsnormal part decodes");
        assert_eq!(part.xsize, 6, "jar xsize");
        assert_eq!(part.zsize, 11, "jar zsize");
        assert_eq!(part.slices.len(), 7, "the stair part has seven slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 11, "slice {y} has 11 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 6, "slice {y} row {z} is 6 chars");
            }
        }
    }

    /// The `/` char resolves to the exact stone-stairs id of
    /// `palettes/default.json`, a block no other decoded part writes, so an
    /// in-game stone-stairs count at the eleventh Y can only come from this
    /// part. Every count is the artefact's per-part census (138 non-space
    /// cells), not the whole filled window.
    #[test]
    fn stairsnormal_chars_resolve_to_the_jar_stone_stairs() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded jar stairsnormal part and merged palette decode");

        let cell = placements
            .iter()
            .find(|p| p.dx == 5 && p.dy == 0 && p.dz == 6)
            .expect("a / cell at (5,0,6)");
        assert_eq!(
            cell.block, "minecraft:stone_stairs",
            "the / char is a stone stair"
        );
        assert_eq!(
            cell.properties,
            vec![
                ("facing".to_string(), "west".to_string()),
                ("half".to_string(), "bottom".to_string()),
                ("shape".to_string(), "straight".to_string()),
            ],
            "the / char is palettes/default.json's west-facing stone stairs"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:stone_stairs"), 24, "twenty-four / cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 12, "twelve _ cells");
        assert_eq!(placements.len(), 138, "102 x + 24 / + 12 _ cells");

        // Differential: none of the first ten decoded parts writes a stone
        // stair, so the in-game fill at the eleventh Y cannot be confused by
        // them.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:stone_stairs"),
                "the {name} must not write a stone stair"
            );
        }
    }
}

/// Slice 13: the twelfth part, the seven-layer large stone stair. These tests
/// are written before the part data exists so the gap is proved red first:
/// `STAIRSBIG_PART_JSON` is unresolved until the part bytes are carried from
/// the jar. Its three chars (`x`, `/`, `_`) are already declared verbatim in
/// `STAIRSNORMAL_PALETTE_JSON`, so no new palette entry or decoder form is
/// needed — only the part bytes are new.
#[cfg(test)]
mod stairsbig_tests {
    use super::*;

    /// The jar's `parts/stairsbig.json` is 6x12 with seven slices, every row six
    /// chars and every slice twelve rows — a non-16 footprint the generic bound
    /// check must still accept. Its private `meta` key is ignored.
    #[test]
    fn embedded_stairsbig_part_has_seven_6x12_layers() {
        let part =
            Part::from_json(&parse_json(STAIRSBIG_PART_JSON).expect("jar stairsbig part parses"))
                .expect("jar stairsbig part decodes");
        assert_eq!(part.xsize, 6, "jar xsize");
        assert_eq!(part.zsize, 12, "jar zsize");
        assert_eq!(
            part.slices.len(),
            7,
            "the large stair part has seven slices"
        );
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 12, "slice {y} has 12 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 6, "slice {y} row {z} is 6 chars");
            }
        }
    }

    /// The `/` char resolves to the exact stone-stairs id of
    /// `palettes/default.json`, which this part shares with `stairsnormal`. The
    /// in-game differential is therefore a disjoint height band (y=164..170),
    /// not a new block id. Every count below is the artefact's per-part census
    /// (180 non-space cells), not the whole filled window.
    #[test]
    fn stairsbig_chars_resolve_to_the_jar_stone_stairs() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(STAIRSBIG_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded jar stairsbig part and verbatim stair palette decode");

        let cell = placements
            .iter()
            .find(|p| p.dx == 5 && p.dy == 0 && p.dz == 5)
            .expect("a / cell at (5,0,5)");
        assert_eq!(
            cell.block, "minecraft:stone_stairs",
            "the / char is a stone stair"
        );
        assert_eq!(
            cell.properties,
            vec![
                ("facing".to_string(), "west".to_string()),
                ("half".to_string(), "bottom".to_string()),
                ("shape".to_string(), "straight".to_string()),
            ],
            "the / char is palettes/default.json's west-facing stone stairs"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:stone_stairs"), 36, "thirty-six / cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 12, "twelve _ cells");
        assert_eq!(placements.len(), 180, "132 x + 36 / + 12 _ cells");

        // Differential: none of the first ten decoded parts writes a stone
        // stair. The eleventh (stairsnormal) writes only 24, so a count above
        // that in the disjoint y=164..170 band can only come from this part.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        let stairsnormal =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsnormal part decodes");
        assert_eq!(
            stairsnormal
                .iter()
                .filter(|p| p.block == "minecraft:stone_stairs")
                .count(),
            24,
            "the earlier stair part writes only 24 stone stairs"
        );
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:stone_stairs"),
                "the {name} must not write a stone stair"
            );
        }
    }
}

/// Slice 14: the thirteenth part, the six-layer building1_3. These tests are
/// written before the part data exists so the gap is proved red first:
/// `BUILDING_1_3_PART_JSON` and `BUILDING_1_3_PALETTE_JSON` are unresolved until
/// the jar bytes are carried. Its `W` char resolves to `minecraft:water`, a
/// block no other decoded part writes.
#[cfg(test)]
mod building1_3_tests {
    use super::*;

    /// The jar's `parts/building1_3.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars — the same footprint as the first building.
    #[test]
    fn embedded_building1_3_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_3_PART_JSON).expect("jar building1_3 part parses"),
        )
        .expect("jar building1_3 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The `W` char resolves to the verbatim `palettes/common.json` entry
    /// `minecraft:water` — a block no other decoded part writes, so a water
    /// count at y=176..181 can only come from this part. Counts below are the
    /// artefact's per-part census (1,206 non-space cells), measured from bytes.
    #[test]
    fn building1_3_chars_resolve_to_the_jar_water_id() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_3_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_3 part and merged palette decode");

        let cell = placements
            .iter()
            .find(|p| p.dx == 1 && p.dy == 1 && p.dz == 1)
            .expect("a W cell at (1,1,1)");
        assert_eq!(cell.block, "minecraft:water", "the W char is water");
        assert!(cell.properties.is_empty(), "water has no state properties");

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:water"), 168, "168 W cells");
        assert_eq!(count("minecraft:iron_bars"), 30, "30 : cells");
        assert_eq!(count("minecraft:glass"), 186, "186 a cells");
        assert_eq!(
            placements.len(),
            1206,
            "784 # + 186 a + 168 W + 30 : + 24 @ + 6 l + 3 L + 2 F + 2 1 + 1 T"
        );

        // Differential: none of the twelve earlier parts writes water.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        let stairsnormal =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsnormal part decodes");
        let stairsbig =
            decode_city_with_variants(STAIRSBIG_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsbig part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
            ("stone stair", &stairsnormal),
            ("large stone stair", &stairsbig),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:water"),
                "the {name} must not write water"
            );
        }
    }
}

/// Slice 15: the fourteenth part, the six-layer city-centre variant. These
/// tests are written before the part data exists so the gap is proved red
/// first: `CENTER00_2_PART_JSON` and `CENTER00_2_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its `C` char resolves to
/// `minecraft:chest[facing=north]` from `palettes/common.json`, a block no
/// other decoded part writes.
#[cfg(test)]
mod center00_2_tests {
    use super::*;

    /// The jar's `parts/center00_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars — the same footprint as center00_1.
    #[test]
    fn embedded_center002_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER00_2_PART_JSON).expect("jar center00_2 part parses"))
                .expect("jar center00_2 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The `C` char resolves to the verbatim `palettes/common.json` entry
    /// `minecraft:chest[facing=north]` (its `loot` field ignored like `mob`),
    /// a block no other decoded part writes. Counts below are the artefact's
    /// per-part census (771 non-space cells), measured from the jar bytes.
    #[test]
    fn center002_chars_resolve_to_the_jar_chest_id() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER00_2_PART_JSON, CENTER00_2_PALETTE_JSON, &variants)
                .expect("the embedded jar center00_2 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center00_2 cell at the expected coordinate")
        };
        let chest = cell(3, 1, 11);
        assert_eq!(chest.block, "minecraft:chest", "the C char is a chest");
        assert_eq!(
            chest.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the C char is palettes/common.json's north-facing chest"
        );
        let chest2 = cell(4, 1, 11);
        assert_eq!(
            chest2.block, "minecraft:chest",
            "the second C cell is a chest"
        );
        let hard_spawner = cell(7, 3, 11);
        assert_eq!(
            hard_spawner.block, "minecraft:spawner",
            "the 4 char is palettes/common.json's hardmobs spawner"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:chest"), 2, "two C cells");
        assert_eq!(count("minecraft:spawner"), 6, "five 1 cells + one 4 cell");
        assert_eq!(count("minecraft:quartz_block"), 107, "107 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 97, "97 S cells");
        assert_eq!(count("minecraft:quartz_stairs"), 12, "twelve ) cells");
        assert_eq!(
            placements.len(),
            771,
            "420 # + 126 a + 107 Q + 97 S + 12 ) + 5 1 + 2 C + 1 4 + 1 T"
        );

        // Differential: none of the thirteen earlier parts writes a chest, so
        // the in-game chest count at y=188..193 can only come from this part.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        let stairsnormal =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsnormal part decodes");
        let stairsbig =
            decode_city_with_variants(STAIRSBIG_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsbig part decodes");
        let building13 =
            decode_city_with_variants(BUILDING_1_3_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded third building part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
            ("stone stair", &stairsnormal),
            ("large stone stair", &stairsbig),
            ("third building", &building13),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:chest"),
                "the {name} must not write a chest"
            );
        }
    }
}

/// Slice 16: the fifteenth part, the six-layer library. These tests are written
/// before the part data exists so the gap is proved red first:
/// `LIBRARY_10_2_PART_JSON` and `LIBRARY_10_2_PALETTE_JSON` are unresolved until
/// the jar bytes are carried. Its `.` and `-` chars resolve to two genuinely new
/// ids from `palettes/common.json` — an oak fence and an oak pressure plate —
/// neither of which is written by any of the fourteen earlier decoded parts.
#[cfg(test)]
mod library10_2_tests {
    use super::*;

    /// The jar's `parts/library10_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars — the same footprint as the earlier centres.
    #[test]
    fn embedded_library1002_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_10_2_PART_JSON).expect("jar library10_2 part parses"),
        )
        .expect("jar library10_2 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
            }
        }
    }

    /// The `.` and `-` chars resolve to the verbatim `palettes/common.json`
    /// entries `minecraft:oak_fence` and `minecraft:oak_pressure_plate` — blocks
    /// no other decoded part writes. Counts below are the artefact's per-part
    /// census (680 non-space cells), measured from the jar bytes.
    #[test]
    fn library1002_chars_resolve_to_the_jar_fence_and_pressure_plate() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_10_2_PART_JSON, LIBRARY_10_2_PALETTE_JSON, &variants)
                .expect("the embedded jar library10_2 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library10_2 cell at the expected coordinate")
        };
        let fence = cell(5, 1, 7);
        assert_eq!(
            fence.block, "minecraft:oak_fence",
            "the . char is palettes/common.json's oak fence"
        );
        assert!(
            fence.properties.is_empty(),
            "the verbatim fence entry declares no state properties"
        );
        let plate = cell(5, 2, 7);
        assert_eq!(
            plate.block, "minecraft:oak_pressure_plate",
            "the - char is palettes/common.json's oak pressure plate"
        );
        assert!(
            plate.properties.is_empty(),
            "the verbatim pressure-plate entry declares no state properties"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:oak_fence"), 6, "six . cells");
        assert_eq!(count("minecraft:oak_pressure_plate"), 6, "six - cells");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:bookshelf"), 30, "30 L cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(
            placements.len(),
            680,
            "361 # + 144 Q + 75 a + 56 S + 30 L + 6 - + 6 . + 2 T"
        );

        // Differential: none of the fourteen earlier parts writes an oak fence
        // or an oak pressure plate, so the in-game counts at y=200..205 can only
        // come from this part.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        let stairsnormal =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsnormal part decodes");
        let stairsbig =
            decode_city_with_variants(STAIRSBIG_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsbig part decodes");
        let building13 =
            decode_city_with_variants(BUILDING_1_3_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded third building part decodes");
        let center002 =
            decode_city_with_variants(CENTER00_2_PART_JSON, CENTER00_2_PALETTE_JSON, &variants)
                .expect("the embedded second city-centre part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
            ("stone stair", &stairsnormal),
            ("large stone stair", &stairsbig),
            ("third building", &building13),
            ("second city centre", &center002),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:oak_fence"),
                "the {name} must not write an oak fence"
            );
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:oak_pressure_plate"),
                "the {name} must not write an oak pressure plate"
            );
        }
    }
}

#[cfg(test)]
mod rail_dungeon1_tests {
    use super::*;

    /// The jar's `parts/rail_dungeon1.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Its 1,536 non-space cells are
    /// `y` 1127 / `~` 382 / `!` 17 / `C` 4 / `1` 3 / `4` 3 — a byte census
    /// measured from the cached jar, not from the brief.
    #[test]
    fn embedded_rail_dungeon1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAIL_DUNGEON1_PART_JSON).expect("jar rail_dungeon1 part parses"),
        )
        .expect("jar rail_dungeon1 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 1536, "the part has 1,536 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('y'), 1127, "1,127 stonebrick-variant cells");
        assert_eq!(census('~'), 382, "382 structure-void cells");
        assert_eq!(census('!'), 17, "seventeen weighted-treasure cells");
        assert_eq!(census('C'), 4, "four chest cells");
        assert_eq!(census('1'), 3, "three easy-mob spawner cells");
        assert_eq!(census('4'), 3, "three hard-mob spawner cells");
    }

    /// The part's `!` char is palettes/common.json's weighted treasure list
    /// (diamond 15 / gold 20 / emerald 15 / iron 1000). The decoder's
    /// deterministic `pick_weighted` resolves every one of the seventeen
    /// cells to `minecraft:iron_block`, an id no other decoded part writes.
    #[test]
    fn rail_dungeon1_bang_resolves_to_the_jar_iron_block() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            RAIL_DUNGEON1_PART_JSON,
            RAIL_DUNGEON1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar rail_dungeon1 part and merged palette decode");

        let iron: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:iron_block")
            .collect();
        assert_eq!(iron.len(), 17, "every ! cell resolves to iron_block");
        for (dx, dy, dz) in [
            (10, 2, 6),
            (11, 2, 6),
            (12, 2, 6),
            (10, 2, 7),
            (11, 2, 7),
            (10, 2, 8),
            (11, 2, 8),
            (12, 2, 8),
            (10, 3, 6),
            (11, 3, 6),
            (12, 3, 6),
            (10, 3, 7),
            (11, 3, 7),
            (12, 3, 7),
            (10, 3, 8),
            (11, 3, 8),
            (12, 3, 8),
        ] {
            let cell = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a rail_dungeon1 cell at the expected coordinate");
            assert_eq!(
                cell.block, "minecraft:iron_block",
                "the ! char at ({dx},{dy},{dz}) is the weighted iron block"
            );
            assert!(
                cell.properties.is_empty(),
                "the verbatim iron-block entry declares no state properties"
            );
        }
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:structure_void"), 382, "382 ~ cells");
        assert_eq!(count("minecraft:chest"), 4, "four C cells");
        assert_eq!(count("minecraft:spawner"), 6, "three 1 + three 4 cells");
        assert_eq!(
            placements.len(),
            1536,
            "every non-space cell is a placement"
        );

        // Differential: none of the fifteen earlier parts writes an iron block.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        let split =
            decode_city_with_variants(RAILS_3SPLIT_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded rail split part decodes");
        let down2 = decode_city_with_variants(RAILS_DOWN2_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail descent part decodes");
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first descent part decodes");
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded second building part decodes");
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded city-centre part decodes");
        let shopping1 = decode_city_with_variants(
            SHOPPING_OPEN01_1_PART_JSON,
            SHOPPING_OPEN01_1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded shopping part decodes");
        let stairsnormal =
            decode_city_with_variants(STAIRSNORMAL_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsnormal part decodes");
        let stairsbig =
            decode_city_with_variants(STAIRSBIG_PART_JSON, STAIRSNORMAL_PALETTE_JSON, &variants)
                .expect("the embedded stairsbig part decodes");
        let building13 =
            decode_city_with_variants(BUILDING_1_3_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded third building part decodes");
        let center002 =
            decode_city_with_variants(CENTER00_2_PART_JSON, CENTER00_2_PALETTE_JSON, &variants)
                .expect("the embedded second city-centre part decodes");
        let library1002 =
            decode_city_with_variants(LIBRARY_10_2_PART_JSON, LIBRARY_10_2_PALETTE_JSON, &variants)
                .expect("the embedded library part decodes");
        for (name, ps) in [
            ("street", &street),
            ("first building", &building),
            ("horizontal line", &horizontal),
            ("bend", &bend),
            ("split", &split),
            ("eighteen-layer descent", &down2),
            ("first descent", &down1),
            ("second building", &building12),
            ("city centre", &center001),
            ("shopping part", &shopping1),
            ("stone stair", &stairsnormal),
            ("large stone stair", &stairsbig),
            ("third building", &building13),
            ("second city centre", &center002),
            ("library", &library1002),
        ] {
            assert!(
                !ps.iter().any(|p| p.block == "minecraft:iron_block"),
                "the {name} must not write an iron block"
            );
        }
    }
}

/// Slice 18: the second rail-dungeon part. Its `!` cells resolve to the same
/// weighted `minecraft:iron_block` treasure as rail_dungeon1, so the in-game
/// differential is a disjoint height band (y=224..229 vs the first dungeon's
/// y=212..217). Both constants are unresolved until the jar bytes are carried.
#[cfg(test)]
mod rail_dungeon2_tests {
    use super::*;

    /// `parts/rail_dungeon2.json` is 16x16 with six slices, every slice sixteen
    /// rows of sixteen chars. Its 1,536 non-space cells are `y` 1148 / `~` 380 /
    /// `1` 3 / `!` 3 / `F` 2 — a byte census measured from the cached jar.
    #[test]
    fn embedded_rail_dungeon2_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAIL_DUNGEON2_PART_JSON).expect("jar rail_dungeon2 part parses"),
        )
        .expect("jar rail_dungeon2 part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 1536, "the part has 1,536 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('y'), 1148, "1,148 stonebrick-variant cells");
        assert_eq!(census('~'), 380, "380 structure-void cells");
        assert_eq!(census('1'), 3, "three easy-mob spawner cells");
        assert_eq!(census('!'), 3, "three weighted-treasure cells");
        assert_eq!(census('F'), 2, "two weighted-furniture cells");
    }

    /// The part's `!` char is `palettes/common.json`'s weighted treasure list
    /// (diamond 15 / gold 20 / emerald 15 / iron 1000). The decoder's
    /// deterministic `pick_weighted` resolves each of the three cells to
    /// `minecraft:iron_block` (picks 570/404/238), exactly as in rail_dungeon1;
    /// its `F` char resolves the jar's weighted furniture list to `minecraft:cobweb`.
    #[test]
    fn rail_dungeon2_bang_resolves_to_three_iron_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            RAIL_DUNGEON2_PART_JSON,
            RAIL_DUNGEON2_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar rail_dungeon2 part and merged palette decode");

        let iron: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:iron_block")
            .collect();
        assert_eq!(
            iron.len(),
            3,
            "only the three ! cells resolve to iron_block"
        );
        for (dx, dy, dz) in [(9, 2, 8), (9, 2, 9), (9, 2, 10)] {
            let cell = placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a rail_dungeon2 cell at the expected coordinate");
            assert_eq!(
                cell.block, "minecraft:iron_block",
                "the ! char at ({dx},{dy},{dz}) is the weighted iron block"
            );
            assert!(
                cell.properties.is_empty(),
                "the verbatim iron-block entry declares no state properties"
            );
        }
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:structure_void"), 380, "380 ~ cells");
        assert_eq!(
            count("minecraft:cobweb"),
            2,
            "two F cells resolve to cobweb"
        );
        assert_eq!(count("minecraft:spawner"), 3, "three 1 cells");
        assert_eq!(
            placements.len(),
            1536,
            "every non-space cell is a placement"
        );

        // Differential: the shared id is written by exactly three cells here,
        // while the lower rail dungeon writes seventeen in its own band.
        let rd1 = decode_city_with_variants(
            RAIL_DUNGEON1_PART_JSON,
            RAIL_DUNGEON1_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded rail_dungeon1 part decodes");
        assert_eq!(
            rd1.iter()
                .filter(|p| p.block == "minecraft:iron_block")
                .count(),
            17,
            "the lower rail dungeon writes seventeen iron blocks"
        );
    }
}

/// Slice 19: the end-cap sibling of the horizontal rail line. These tests are
/// written before the part data exists so the gap is proved red first:
/// `RAILS_HORIZONTAL_END_PART_JSON` is unresolved until the part is carried
/// verbatim from the cached jar. The byte census below was measured from the
/// jar (`parts/rails_horizontal_end.json`, 2,643 B, sha256 `6e302fa0…`), not
/// from the brief's illustrative list. All six of its chars are already
/// carried verbatim by `RAILS_PALETTE_JSON`, so no palette entry is new.
#[cfg(test)]
mod rails_horizontal_end_tests {
    use super::*;

    #[test]
    fn embedded_rails_horizontal_end_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAILS_HORIZONTAL_END_PART_JSON)
                .expect("jar rails_horizontal_end part parses"),
        )
        .expect("jar rails_horizontal_end part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 942, "the part has 942 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('y'), 589, "589 stonebrick-variant cells");
        assert_eq!(census('~'), 314, "314 structure-void cells");
        assert_eq!(census('e'), 33, "33 east-west rail cells");
        assert_eq!(census('f'), 3, "three powered east-west rail cells");
        assert_eq!(census('g'), 2, "two redstone-torch cells");
        assert_eq!(census('T'), 1, "one wall-torch cell");
    }

    /// The part's `e` char is `palettes/rails.json`'s verbatim
    /// `minecraft:rail[shape=east_west]` entry — the same id the lower
    /// horizontal line writes, so the differential is the cell count (33
    /// here versus 45 there) and the disjoint height band in game.
    #[test]
    fn rails_horizontal_end_e_resolves_to_thirty_three_east_west_rails() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            RAILS_HORIZONTAL_END_PART_JSON,
            RAILS_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar rail end part and verbatim rail palette decode");

        let east_west: Vec<&Placement> = placements
            .iter()
            .filter(|p| {
                p.block == "minecraft:rail"
                    && p.properties == vec![("shape".to_string(), "east_west".to_string())]
            })
            .collect();
        assert_eq!(
            east_west.len(),
            33,
            "only the 33 e cells resolve to east-west rails"
        );
        for (dx, dy, dz) in [(0, 1, 5), (8, 1, 7), (15, 1, 9)] {
            assert!(
                east_west
                    .iter()
                    .any(|p| p.dx == dx && p.dy == dy && p.dz == dz),
                "the e char at ({dx},{dy},{dz}) is an east-west rail"
            );
        }
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:powered_rail"),
            3,
            "three f cells resolve to powered rails"
        );
        assert_eq!(
            count("minecraft:redstone_torch"),
            2,
            "two g cells resolve to redstone torches"
        );
        assert_eq!(
            count("minecraft:wall_torch"),
            1,
            "the one T cell resolves to a wall torch"
        );
        assert_eq!(
            count("minecraft:structure_void"),
            314,
            "314 ~ cells resolve to structure void"
        );
        assert_eq!(placements.len(), 942, "every non-space cell is a placement");

        // The in-chunk differential: the lower horizontal line writes 45
        // east-west rails with the very same verbatim palette entry.
        let lower = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded lower rail part decodes");
        assert_eq!(
            lower.iter().filter(|p| p.block == "minecraft:rail").count(),
            45,
            "the lower horizontal line writes forty-five east-west rails"
        );
    }
}

/// Slice 20: the vertical sibling of the two decoded horizontal rail parts.
/// Written before the part data exists so the gap is proved red first:
/// `RAILS_VERTICAL_PART_JSON` is unresolved until the part is carried verbatim
/// from the cached jar. The byte census below was measured from the jar
/// (`parts/rails_vertical.json`, 2,643 B, sha256 `2390fcb9…`), not from the
/// brief's illustrative list. All six of its chars are already carried verbatim
/// by `RAILS_PALETTE_JSON`, so no palette entry is new.
#[cfg(test)]
mod rails_vertical_tests {
    use super::*;

    #[test]
    fn embedded_rails_vertical_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAILS_VERTICAL_PART_JSON).expect("jar rails_vertical part parses"),
        )
        .expect("jar rails_vertical part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 480, "the part has 480 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('y'), 318, "318 stonebrick-variant cells");
        assert_eq!(census('~'), 143, "143 structure-void cells");
        assert_eq!(census('k'), 15, "15 north-south rail cells");
        assert_eq!(census('g'), 2, "two redstone-torch cells");
        assert_eq!(census('m'), 1, "one powered north-south rail cell");
        assert_eq!(census('T'), 1, "one wall-torch cell");
    }

    /// The part's `k` char is `palettes/rails.json`'s verbatim
    /// `minecraft:rail[shape=north_south]` entry — the same id the rail bend
    /// writes, so the differential is the cell count (15 here versus 9 there)
    /// and the disjoint height band in game.
    #[test]
    fn rails_vertical_k_resolves_to_fifteen_north_south_rails() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(RAILS_VERTICAL_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .expect("the embedded jar vertical rail part and verbatim rail palette decode");

        let is_north_south = |p: &&Placement| {
            p.block == "minecraft:rail"
                && p.properties == vec![("shape".to_string(), "north_south".to_string())]
        };
        let north_south: Vec<&Placement> =
            placements.iter().filter(|p| is_north_south(p)).collect();
        assert_eq!(
            north_south.len(),
            15,
            "only the 15 k cells resolve to north-south rails"
        );
        for (dx, dy, dz) in [(8, 1, 0), (8, 1, 7), (8, 1, 15)] {
            assert!(
                north_south
                    .iter()
                    .any(|p| p.dx == dx && p.dy == dy && p.dz == dz),
                "the k char at ({dx},{dy},{dz}) is a north-south rail"
            );
        }
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:powered_rail"),
            1,
            "the one m cell resolves to a powered north-south rail"
        );
        assert_eq!(
            count("minecraft:redstone_torch"),
            2,
            "two g cells resolve to redstone torches"
        );
        assert_eq!(
            count("minecraft:wall_torch"),
            1,
            "the one T cell resolves to a wall torch"
        );
        assert_eq!(
            count("minecraft:structure_void"),
            143,
            "143 ~ cells resolve to structure void"
        );
        assert_eq!(placements.len(), 480, "every non-space cell is a placement");

        // The in-chunk differential: the lower rail bend writes nine
        // north-south rails with the very same verbatim palette entry.
        let bend = decode_city_with_variants(RAILS_BEND_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded rail bend part decodes");
        assert_eq!(
            bend.iter().filter(|p| is_north_south(p)).count(),
            9,
            "the rail bend writes nine north-south rails"
        );
    }
}

#[cfg(test)]
mod rails_vertical_water_tests {
    use super::*;

    /// The water-filled sibling of the vertical rail: `parts/rails_vertical_water.json`
    /// (2,643 B, sha256 `7e2f949d…`), `xsize: 16`, `zsize: 16`, `refpalette: "rails"`,
    /// six slices, 480 non-space cells. The census is read from the jar bytes, not guessed.
    #[test]
    fn embedded_rails_vertical_water_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAILS_VERTICAL_WATER_PART_JSON)
                .expect("jar rails_vertical_water part parses"),
        )
        .expect("jar rails_vertical_water part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 480, "the part has 480 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('+'), 80, "80 glass cells");
        assert_eq!(census('y'), 238, "238 stonebrick-variant cells");
        assert_eq!(census('~'), 143, "143 structure-void cells");
        assert_eq!(census('k'), 15, "15 north-south rail cells");
        assert_eq!(census('g'), 2, "two redstone-torch cells");
        assert_eq!(census('m'), 1, "one powered north-south rail cell");
        assert_eq!(census('T'), 1, "one wall-torch cell");
    }

    /// The `+` char is absent from `RAILS_PALETTE_JSON`; the jar's
    /// `palettes/glass_full.json` declares it verbatim as `minecraft:glass`, so the
    /// merged palette's one new entry makes glass the in-game differential. Every
    /// other char is the same verbatim rail-palette entry the vertical rail uses.
    #[test]
    fn rails_vertical_water_plus_resolves_to_eighty_glass_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            RAILS_VERTICAL_WATER_PART_JSON,
            RAILS_VERTICAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar vertical-water part and merged palette decode");

        let glass: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:glass")
            .collect();
        assert_eq!(glass.len(), 80, "the 80 + cells resolve to glass");

        // The census in the jar puts every `+` at local x=6/8/10 and dy=3..5,
        // z=0..15 — the exact coordinates the in-game fill asserts.
        for (dx, dy) in [(6, 3), (6, 4), (8, 5), (10, 3), (10, 4)] {
            let n = glass.iter().filter(|p| p.dx == dx && p.dy == dy).count();
            assert_eq!(n, 16, "the + cells at ({dx},{dy}) span all 16 z values");
        }
        for p in &glass {
            assert!(
                matches!(p.dx, 6 | 8 | 10) && (3..=5).contains(&p.dy),
                "no + cell sits outside the measured band: ({},{},{})",
                p.dx,
                p.dy,
                p.dz
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:rail"),
            15,
            "the 15 k cells resolve to north-south rails"
        );
        assert_eq!(
            count("minecraft:structure_void"),
            143,
            "143 ~ cells resolve to structure void"
        );
        assert_eq!(
            count("minecraft:redstone_torch"),
            2,
            "two g cells resolve to redstone torches"
        );
        assert_eq!(
            count("minecraft:powered_rail"),
            1,
            "the one m cell resolves to a powered north-south rail"
        );
        assert_eq!(
            count("minecraft:wall_torch"),
            1,
            "the one T cell resolves to a wall torch"
        );
        assert_eq!(placements.len(), 480, "every non-space cell is a placement");
    }

    /// The rail palette must be untouched: the one new entry is appended, and the
    /// `+` char must not be resolvable through it (which is why the merged palette
    /// exists at all). This is the redundancy guard against folding the entry into
    /// the shared constant and silently changing the eighteen earlier parts.
    #[test]
    fn rails_vertical_water_palette_adds_only_the_plus_entry() {
        let entries = |json: &str| -> Vec<(char, Json)> {
            let v = parse_json(json).expect("the palette parses");
            v.get("palette")
                .and_then(Json::as_arr)
                .expect("a palette array")
                .iter()
                .map(|e| {
                    let ch = e
                        .get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        .expect("a char field");
                    (ch, e.clone())
                })
                .collect()
        };
        let base = entries(RAILS_PALETTE_JSON);
        let all = entries(RAILS_VERTICAL_WATER_PALETTE_JSON);
        assert!(
            !base.iter().any(|(c, _)| *c == '+'),
            "the shared rail palette has no + entry (that is why the merged one exists)"
        );
        assert_eq!(
            all.len(),
            base.len() + 1,
            "the merged palette is the rail palette plus exactly one entry"
        );
        for (ch, entry) in &base {
            assert!(
                all.iter().any(|(c, e)| c == ch && e == entry),
                "the rail entry for {ch:?} is carried byte-identically"
            );
        }
        let plus = all
            .iter()
            .find(|(c, _)| *c == '+')
            .expect("the merged palette carries the + entry");
        assert_eq!(
            plus.1.get("block").and_then(Json::as_str),
            Some("minecraft:glass"),
            "the + entry is the jar's verbatim minecraft:glass"
        );
    }
}

#[cfg(test)]
mod rails_horizontal_water_tests {
    use super::*;

    /// The water-filled sibling of the horizontal rail line:
    /// `parts/rails_horizontal_water.json` (2,643 B, sha256 `f7f9d9c2…`),
    /// `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, six slices, 864
    /// non-space cells. The census is read from the jar bytes, not guessed:
    /// the brief's 480-cell figure is the vertical-water part's count.
    #[test]
    fn embedded_rails_horizontal_water_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(RAILS_HORIZONTAL_WATER_PART_JSON)
                .expect("jar rails_horizontal_water part parses"),
        )
        .expect("jar rails_horizontal_water part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 6, "the part has six slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 864, "the part has 864 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('+'), 144, "144 glass cells");
        assert_eq!(census('y'), 334, "334 stonebrick-variant cells");
        assert_eq!(census('~'), 336, "336 structure-void cells");
        assert_eq!(census('e'), 45, "45 east-west rail cells");
        assert_eq!(census('f'), 3, "3 powered east-west rail cells");
        assert_eq!(census('g'), 2, "two redstone-torch cells");

        // Rim arithmetic behind the in-game 153: nine `+` cells at local
        // x=0 (picked up at world x=16 from chunk (1,0)) and none at
        // local z=0 (so no z=16 rim).
        let glass: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == '+')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(glass.len(), 144, "144 + cells collected");
        assert_eq!(
            glass.iter().filter(|(dx, _, _)| *dx == 0).count(),
            9,
            "9 + cells at local x=0 give the x=16 rim"
        );
        assert_eq!(
            glass.iter().filter(|(_, _, dz)| *dz == 0).count(),
            0,
            "no + cell at local z=0, so no z=16 rim"
        );
        assert_eq!(glass[0], (0, 3, 3), "the first + cell is at (0,3,3)");
    }

    /// Every `+` cell resolves through the merged glass palette to
    /// `minecraft:glass`; the rail chars keep their verbatim rail ids.
    #[test]
    fn rails_horizontal_water_plus_resolves_to_144_glass_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements = decode_city_with_variants(
            RAILS_HORIZONTAL_WATER_PART_JSON,
            RAILS_HORIZONTAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar horizontal-water part and merged palette decode");

        let glass: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:glass")
            .collect();
        assert_eq!(glass.len(), 144, "the 144 + cells resolve to glass");
        for (dy, dz) in [
            (3, 3),
            (3, 11),
            (4, 3),
            (4, 11),
            (5, 5),
            (5, 6),
            (5, 7),
            (5, 8),
            (5, 9),
        ] {
            let n = glass.iter().filter(|p| p.dy == dy && p.dz == dz).count();
            assert_eq!(
                n, 16,
                "the + cells at (dy={dy},dz={dz}) span all 16 x values"
            );
        }
        for p in &glass {
            assert!(p.properties.is_empty(), "glass carries no state properties");
            assert!(
                matches!(p.dy, 3..=5),
                "no + cell sits outside dy=3..5: ({},{},{})",
                p.dx,
                p.dy,
                p.dz
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:rail"),
            45,
            "the 45 e cells resolve to east-west rails"
        );
        assert_eq!(
            count("minecraft:powered_rail"),
            3,
            "the 3 f cells resolve to powered east-west rails"
        );
        assert_eq!(
            count("minecraft:structure_void"),
            336,
            "336 ~ cells resolve to structure void"
        );
        assert_eq!(
            count("minecraft:redstone_torch"),
            2,
            "two g cells resolve to redstone torches"
        );
        assert_eq!(placements.len(), 864, "every non-space cell is a placement");

        // Differential: the vertical-water part writes 80 glass cells with
        // the same merged `+` entry, at its own band; this part writes 144.
        let vertical = decode_city_with_variants(
            RAILS_VERTICAL_WATER_PART_JSON,
            RAILS_VERTICAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded jar vertical-water part decodes");
        assert_eq!(
            vertical
                .iter()
                .filter(|p| p.block == "minecraft:glass")
                .count(),
            80,
            "the vertical-water part writes eighty glass blocks"
        );
    }

    /// The horizontal-water palette is the slice-21 merged palette reused
    /// verbatim: the shared rail palette itself has no `+` entry and must
    /// stay untouched, so this part cannot decode against it.
    #[test]
    fn rails_horizontal_water_palette_reuses_the_merged_glass_entry() {
        assert_eq!(
            RAILS_HORIZONTAL_WATER_PALETTE_JSON, RAILS_VERTICAL_WATER_PALETTE_JSON,
            "the horizontal-water palette reuses the merged vertical-water palette verbatim"
        );
        let entries = |json: &str| -> Vec<(char, Json)> {
            let v = parse_json(json).expect("the palette parses");
            v.get("palette")
                .and_then(Json::as_arr)
                .expect("a palette array")
                .iter()
                .map(|e| {
                    let ch = e
                        .get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        .expect("a char field");
                    (ch, e.clone())
                })
                .collect()
        };
        let base = entries(RAILS_PALETTE_JSON);
        let all = entries(RAILS_HORIZONTAL_WATER_PALETTE_JSON);
        assert!(
            !base.iter().any(|(c, _)| *c == '+'),
            "the shared rail palette has no + entry (that is why the merged one exists)"
        );
        assert_eq!(
            all.len(),
            base.len() + 1,
            "the merged palette is the rail palette plus exactly one entry"
        );
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        assert!(
            decode_city_with_variants(
                RAILS_HORIZONTAL_WATER_PART_JSON,
                RAILS_PALETTE_JSON,
                &variants,
            )
            .is_err(),
            "the part refuses to decode against the shared rail palette without +"
        );
    }
}

#[cfg(test)]
mod station_open_tests {
    use super::*;

    /// The station sibling of the horizontal rail line:
    /// `parts/station_open.json` (931 B, sha256 `43a16559…`),
    /// `xsize: 16`, `zsize: 16`, `refpalette: "rails"`, two slices,
    /// 512 non-space cells. Census re-derived from the jar bytes.
    #[test]
    fn embedded_station_open_part_has_two_16x16_layers() {
        let part = Part::from_json(
            &parse_json(STATION_OPEN_PART_JSON).expect("jar station_open part parses"),
        )
        .expect("jar station_open part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 2, "the part has two slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 512, "the part has 512 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('Q'), 112, "112 quartz cells");
        assert_eq!(census('y'), 350, "350 stonebrick-variant cells");
        assert_eq!(census('e'), 45, "45 east-west rail cells");
        assert_eq!(census('f'), 3, "3 powered east-west rail cells");
        assert_eq!(census('g'), 2, "two redstone-torch cells");

        // Rim arithmetic behind the in-game 119: seven `Q` cells at local
        // x=0 (world x=16 from chunk (1,0)) and none at local z=0.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'Q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 112, "112 Q cells collected");
        assert_eq!(
            quartz.iter().filter(|(dx, _, _)| *dx == 0).count(),
            7,
            "7 Q cells at local x=0 give the x=16 rim"
        );
        assert_eq!(
            quartz.iter().filter(|(_, _, dz)| *dz == 0).count(),
            0,
            "no Q cell at local z=0, so no z=16 rim"
        );
        assert_eq!(quartz[0], (0, 1, 1), "the first Q cell is at (0,1,1)");
    }

    /// Every `Q` cell resolves through the merged station palette to
    /// `minecraft:quartz_block`; the rail chars keep their verbatim ids.
    #[test]
    fn station_open_q_resolves_to_112_quartz_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(STATION_OPEN_PART_JSON, STATION_OPEN_PALETTE_JSON, &variants)
                .expect("the embedded jar station part and merged palette decode");

        let quartz: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:quartz_block")
            .collect();
        assert_eq!(
            quartz.len(),
            112,
            "the 112 Q cells resolve to quartz blocks"
        );
        for dz in [1usize, 2, 3, 11, 12, 13, 14] {
            let n = quartz.iter().filter(|p| p.dy == 1 && p.dz == dz).count();
            assert_eq!(n, 16, "the Q cells at (dy=1,dz={dz}) span all 16 x values");
        }
        for p in &quartz {
            assert!(
                p.properties.is_empty(),
                "quartz carries no state properties"
            );
            assert_eq!(p.dy, 1, "every Q cell sits in slice 1");
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:rail"),
            45,
            "the 45 e cells resolve to east-west rails"
        );
        assert_eq!(
            count("minecraft:powered_rail"),
            3,
            "the 3 f cells resolve to powered east-west rails"
        );
        assert_eq!(
            count("minecraft:redstone_torch"),
            2,
            "two g cells resolve to redstone torches"
        );
        assert_eq!(placements.len(), 512, "every non-space cell is a placement");

        // Differential: the second building writes only 3 quartz blocks, at
        // its own band; this part writes 112.
        let building12 =
            decode_city_with_variants(BUILDING_1_2_PART_JSON, BUILDING_1_2_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_2 part decodes");
        assert_eq!(
            building12
                .iter()
                .filter(|p| p.block == "minecraft:quartz_block")
                .count(),
            3,
            "the second building writes three quartz blocks"
        );
    }

    /// The station palette is the rail palette plus exactly the one verbatim
    /// `Q` entry: the shared rail palette itself has no `Q` entry and must
    /// stay untouched, so this part cannot decode against it.
    #[test]
    fn station_open_palette_adds_only_the_q_entry() {
        let entries = |json: &str| -> Vec<(char, Json)> {
            let v = parse_json(json).expect("the palette parses");
            v.get("palette")
                .and_then(Json::as_arr)
                .expect("a palette array")
                .iter()
                .map(|e| {
                    let ch = e
                        .get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        .expect("a char field");
                    (ch, e.clone())
                })
                .collect()
        };
        let base = entries(RAILS_PALETTE_JSON);
        let all = entries(STATION_OPEN_PALETTE_JSON);
        assert!(
            !base.iter().any(|(c, _)| *c == 'Q'),
            "the shared rail palette has no Q entry (that is why the merged one exists)"
        );
        assert_eq!(
            all.len(),
            base.len() + 1,
            "the merged palette is the rail palette plus exactly one entry"
        );
        let q = all
            .iter()
            .find(|(c, _)| *c == 'Q')
            .expect("the merged palette carries Q");
        assert_eq!(
            q.1.get("block").and_then(Json::as_str),
            Some("minecraft:quartz_block"),
            "Q is the jar default.json quartz block"
        );
        assert_eq!(
            q.1.get("damaged").and_then(Json::as_str),
            Some("minecraft:iron_bars"),
            "Q keeps the jar damaged field verbatim"
        );
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        assert!(
            decode_city_with_variants(STATION_OPEN_PART_JSON, RAILS_PALETTE_JSON, &variants)
                .is_err(),
            "the part refuses to decode against the shared rail palette without Q"
        );
    }
}

#[cfg(test)]
mod street_bend_tests {
    use super::*;

    /// The street-bend sibling of `street_straight`:
    /// `parts/street_bend.json` (478 B, sha256 `a0dd1fb2…`),
    /// `xsize: 16`, `zsize: 16`, no `refpalette`, one slice,
    /// 256 non-space cells. Census and rim arithmetic re-derived
    /// from the jar bytes in `street-bend-gate.log`.
    #[test]
    fn embedded_street_bend_part_has_one_16x16_layer() {
        let part = Part::from_json(
            &parse_json(STREET_BEND_PART_JSON).expect("jar street_bend part parses"),
        )
        .expect("jar street_bend part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 256, "the part has 256 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('S'), 128, "128 street cells");
        assert_eq!(census('b'), 128, "128 border cells");

        // Rim arithmetic behind the in-game 144: eight `S` cells at local
        // x=0 (world x=16 from chunk (1,0)), eight at local z=0 (world
        // z=16 from chunk (0,1)), and the corner (0,0) is `b`, so the
        // corner adds nothing: 128 + 8 + 8 = 144.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'S')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 128, "128 S cells collected");
        assert_eq!(
            slab.iter().filter(|(dx, _, _)| *dx == 0).count(),
            8,
            "8 S cells at local x=0 give the x=16 rim"
        );
        assert_eq!(
            slab.iter().filter(|(_, _, dz)| *dz == 0).count(),
            8,
            "8 S cells at local z=0 give the z=16 rim"
        );
        assert_eq!(slab[0], (4, 0, 0), "the first S cell is at (4,0,0)");
        let corner = part.slices[0][0].chars().next().expect("corner char");
        assert_eq!(corner, 'b', "the (0,0) corner is b, so it adds no slab");
    }

    /// Every `S` cell resolves through the already-carried street palette
    /// to the double smooth-stone slab; every `b` to structure_void.
    #[test]
    fn street_bend_s_resolves_to_128_double_slabs() {
        let placements = decode_city(STREET_BEND_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_bend part decodes");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 128, "the 128 S cells resolve to double slabs");
        for p in &slabs {
            assert_eq!(p.dy, 0, "every S cell sits in slice 0");
            assert_eq!(
                p.properties,
                vec![("type".to_string(), "double".to_string())],
                "the S entry keeps the jar type=double property"
            );
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            128,
            "the 128 b cells resolve to structure_void"
        );
        // Differential: the straight street writes the same 128 slabs at
        // its own band (y=90); this part writes 128 at y=32.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street part decodes");
        assert_eq!(
            street
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            128,
            "the straight street writes 128 double slabs"
        );
    }
}

#[cfg(test)]
mod street_end_tests {
    use super::*;

    /// The street-end sibling of `street_straight`:
    /// `parts/street_end.json` (478 B, sha256 `9c494169…31bfa`),
    /// `xsize: 16`, `zsize: 16`, no `refpalette`, one slice,
    /// 256 non-space cells. Census and rim arithmetic re-derived
    /// from the jar bytes in `street-end-gate.log`.
    #[test]
    fn embedded_street_end_part_has_one_16x16_layer() {
        let part =
            Part::from_json(&parse_json(STREET_END_PART_JSON).expect("jar street_end part parses"))
                .expect("jar street_end part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 256, "the part has 256 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('S'), 96, "96 street cells");
        assert_eq!(census('b'), 160, "160 border cells");

        // Rim arithmetic behind the in-game 104: eight `S` cells at local
        // x=0 (world x=16 from chunk (1,0)), none at local z=0 (world
        // z=16), and the corner (0,0) is `b`, so it adds nothing:
        // 96 + 8 + 0 = 104.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'S')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 96, "96 S cells collected");
        assert_eq!(
            slab.iter().filter(|(dx, _, _)| *dx == 0).count(),
            8,
            "8 S cells at local x=0 give the x=16 rim"
        );
        assert_eq!(
            slab.iter().filter(|(_, _, dz)| *dz == 0).count(),
            0,
            "no S cells at local z=0, so no z=16 rim"
        );
        assert_eq!(slab[0], (0, 0, 4), "the first S cell is at (0,0,4)");
        let corner = part.slices[0][0].chars().next().expect("corner char");
        assert_eq!(corner, 'b', "the (0,0) corner is b, so it adds no slab");
    }

    /// Every `S` cell resolves through the already-carried street palette
    /// to the double smooth-stone slab; every `b` to structure_void.
    #[test]
    fn street_end_s_resolves_to_96_double_slabs() {
        let placements = decode_city(STREET_END_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_end part decodes");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 96, "the 96 S cells resolve to double slabs");
        for p in &slabs {
            assert_eq!(p.dy, 0, "every S cell sits in slice 0");
            assert_eq!(
                p.properties,
                vec![("type".to_string(), "double".to_string())],
                "the S entry keeps the jar type=double property"
            );
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            160,
            "the 160 b cells resolve to structure_void"
        );
        // Differential: the straight street writes 128 slabs at its own
        // band (y=90); this part writes 96 at y=33.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street part decodes");
        assert_eq!(
            street
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            128,
            "the straight street writes 128 double slabs"
        );
    }
}

#[cfg(test)]
mod street_t_tests {
    use super::*;

    /// The street-T sibling of `street_straight`: `parts/street_t.json`
    /// (478 B, sha256 `4e9e85c2…9030e`), `xsize: 16`, `zsize: 16`, no
    /// `refpalette`, one slice, 256 non-space cells. Census and rim
    /// arithmetic re-derived from the jar bytes in `street-t-gate.log`.
    #[test]
    fn embedded_street_t_part_has_one_16x16_layer() {
        let part =
            Part::from_json(&parse_json(STREET_T_PART_JSON).expect("jar street_t part parses"))
                .expect("jar street_t part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 256, "the part has 256 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('S'), 160, "160 street cells");
        assert_eq!(census('b'), 96, "96 border cells");

        // Rim arithmetic behind the in-game 176: eight `S` cells at local
        // x=0 (world x=16 from chunk (1,0)), eight at local z=0 (world
        // z=16 from chunk (0,1)), and the corner (0,0) is `b`, so it adds
        // nothing: 160 + 8 + 8 = 176.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'S')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 160, "160 S cells collected");
        assert_eq!(
            slab.iter().filter(|(dx, _, _)| *dx == 0).count(),
            8,
            "8 S cells at local x=0 give the x=16 rim"
        );
        assert_eq!(
            slab.iter().filter(|(_, _, dz)| *dz == 0).count(),
            8,
            "8 S cells at local z=0 give the z=16 rim"
        );
        assert_eq!(slab[0], (4, 0, 0), "the first S cell is at (4,0,0)");
        let corner = part.slices[0][0].chars().next().expect("corner char");
        assert_eq!(corner, 'b', "the (0,0) corner is b, so it adds no slab");
    }

    /// Every `S` cell resolves through the already-carried street palette
    /// to the double smooth-stone slab; every `b` to structure_void.
    #[test]
    fn street_t_s_resolves_to_160_double_slabs() {
        let placements = decode_city(STREET_T_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_t part decodes");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 160, "the 160 S cells resolve to double slabs");
        for p in &slabs {
            assert_eq!(p.dy, 0, "every S cell sits in slice 0");
            assert_eq!(
                p.properties,
                vec![("type".to_string(), "double".to_string())],
                "the S entry keeps the jar type=double property"
            );
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            96,
            "the 96 b cells resolve to structure_void"
        );
        // Differential: the straight street writes 128 slabs at its own
        // band (y=90); this part writes 160 at y=34.
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street part decodes");
        assert_eq!(
            street
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            128,
            "the straight street writes 128 double slabs"
        );
    }
}
