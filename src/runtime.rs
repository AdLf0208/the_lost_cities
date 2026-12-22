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

/// `parts/street_all.json` from the cached jar, verbatim: a 16x16 single
/// layer whose `S` cells form the street cross and whose remaining
/// cells are `b`. Both chars are defined by `STREET_PALETTE_JSON`
/// above, so only the part bytes are new.
pub const STREET_ALL_PART_JSON: &str = r#"{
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
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb"
    ]
  ]
}"#;

/// `parts/street_none.json` from the cached jar, verbatim: a 16x16 single
/// layer whose 8x8 centre is the street char `S` and whose remaining
/// cells are `b`. Both chars are defined by `STREET_PALETTE_JSON`
/// above, so only the part bytes are new.
pub const STREET_NONE_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbSSSSSSSSbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// `parts/street_full.json` from the cached jar, verbatim (478 B, sha256
/// `9d0731111fece8061921f13c5db83b1532295ea60186dbf1af193d02cc2333f1`): a
/// 16x16 single layer whose perimeter is the street char `S` and whose 14x14
/// interior is `B`. `B` is the jar `default.json` bricks entry, which the
/// carried `STREET_PALETTE_JSON` does not declare, so
/// `STREET_FULL_PALETTE_JSON` below adds it; no shared palette changes.
pub const STREET_FULL_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "slices": [
    [
      "SSSSSSSSSSSSSSSS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SBBBBBBBBBBBBBBS",
      "SSSSSSSSSSSSSSSS"
    ]
  ]
}"#;

/// The `S` and `b` entries of `STREET_PALETTE_JSON` verbatim plus the `B`
/// entry of `palettes/default.json` verbatim (`street_full` is the only street
/// part that authors `B`): the merged palette the second remaining street part
/// decodes with. The two shared entries are byte-identical to the carried
/// street palette, so no existing street part changes.
pub const STREET_FULL_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "S",
      "block": "minecraft:smooth_stone_slab[type=double]",
      "damaged": "minecraft:iron_bars"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    },
    {
      "char": "B",
      "block": "minecraft:bricks",
      "damaged": "minecraft:iron_bars"
    }
  ]
}"#;

/// `parts/street_stair.json` from the cached jar, verbatim (3,166 B, sha256
/// `4b07dd252a19685fd5867a2cf7dda16bdb6fae2c82c3ec872a53989b950ea8ba`): a
/// 16x16 seven-layer staircase whose `S` run shrinks by two cells per layer,
/// with one `_` at the end of each run from slice 1 on. The private `meta`
/// array (`z1` 4 / `z2` 11) is carried byte-identically and ignored by the
/// decoder. `_` is the jar `default.json` bottom smooth-stone slab, which the
/// carried `STREET_PALETTE_JSON` does not declare, so
/// `STREET_STAIR_PALETTE_JSON` below adds it; no shared palette changes.
pub const STREET_STAIR_PART_JSON: &str = r#"{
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
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "SSSSSSSSSSSSS_bb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "SSSSSSSSSSS_bbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "SSSSSSSSS_bbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "SSSSSSS_bbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "SSSSS_bbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "SSS_bbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}
"#;

/// The `S` and `b` entries of `STREET_PALETTE_JSON` verbatim plus the `_`
/// entry of `palettes/default.json` verbatim (`street_stair` is the only street
/// part that authors `_`): the merged palette the third remaining street part
/// decodes with. The two shared entries are byte-identical to the carried
/// street palette, so no existing street part changes.
pub const STREET_STAIR_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "S",
      "block": "minecraft:smooth_stone_slab[type=double]",
      "damaged": "minecraft:iron_bars"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    },
    {
      "char": "_",
      "block": "minecraft:smooth_stone_slab[type=bottom]"
    }
  ]
}"#;

/// `parts/street_large_none.json` from the cached jar, verbatim (511 B, sha256
/// `195d9b03821a15cf42de844da9909ddb705a690257530c8dcc6c27a54bee64c5`): a
/// 16x16 single layer whose border is the street char `b`, whose interior is
/// the large-street char `l` and whose 2x2 centre core is `q`. It names
/// `refpalette: "street_large"` (the large street is a different width from
/// `street_none`, so nothing here is assumed from it). `l`/`q` are the jar
/// `street_large.json` entries and `b` the carried street border, so
/// `STREET_LARGE_NONE_PALETTE_JSON` below merges them; no shared palette
/// changes.
pub const STREET_LARGE_NONE_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllqqllllllb",
      "bllllllqqllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bllllllllllllllb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the first large-street part decodes with. The `b` entry
/// is byte-identical to `STREET_PALETTE_JSON`'s, so no existing street part
/// changes.
pub const STREET_LARGE_NONE_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_large_stair.json` from the cached jar, verbatim (3,198 B,
/// sha256 `0b6c627a70b126994f5c5d89f4776bffddceea4ab6ed08a9b0099bcb6379af66`): a
/// 16x16 seven-layer stair whose `l` run shrinks by two cells per layer with one
/// `_` bottom slab at its end, around a two-column `q` quartz wall. It names
/// `refpalette: "street_large"` like `street_large_none`, but authors `_` too,
/// so `STREET_LARGE_STAIR_PALETTE_JSON` below merges that document's `l`/`q`,
/// the carried street border `b` and the jar `default.json` `_`; no shared
/// palette changes. The private `meta` (`z1` 1 / `z2` 14) is carried
/// byte-identically and ignored by the decoder.
pub const STREET_LARGE_STAIR_PART_JSON: &str = r#"{
  "meta": [
    {
      "integer": 1,
      "key": "z1"
    },
    {
      "integer": 14,
      "key": "z2"
    }
  ],
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "qqqqqqqqqqqqqqqq",
      "qqqqqqqqqqqqqqqq",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "qqqqqqqqqqqqq_bb",
      "qqqqqqqqqqqqq_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "lllllllllllll_bb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "qqqqqqqqqqq_bbbb",
      "qqqqqqqqqqq_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "lllllllllll_bbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "qqqqqqqqq_bbbbbb",
      "qqqqqqqqq_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "lllllllll_bbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "qqqqqqq_bbbbbbbb",
      "qqqqqqq_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "lllllll_bbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "qqqqq_bbbbbbbbbb",
      "qqqqq_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "lllll_bbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ],
    [
      "bbbbbbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "qqq_bbbbbbbbbbbb",
      "qqq_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "lll_bbbbbbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim (the
/// part's own `refpalette`), the carried street `b` entry verbatim, and the `_`
/// entry of the jar `palettes/default.json` verbatim (the only large-street part
/// that authors `_`): the merged palette the second large-street part decodes
/// with. Every shared entry is byte-identical to its existing palette, so no
/// existing part changes.
pub const STREET_LARGE_STAIR_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    },
    {
      "char": "_",
      "block": "minecraft:smooth_stone_slab[type=bottom]"
    }
  ]
}"#;

/// `parts/street_large_straight.json` from the cached jar, verbatim (511 B,
/// sha256 `913ba927c25edfd23f13474732ccbd2600d2709b8510df89e06bfc8e6f791eb6`): a
/// 16x16 single layer whose border is the street char `b`, whose interior is
/// the large-street char `l` and whose two middle rows are the `q` quartz
/// cross-street. It names `refpalette: "street_large"` like the other two
/// decoded parts of the family and carries no `meta`. It is not a twin of any
/// other part file. `l`/`q` are the jar `street_large.json` entries and `b`
/// the carried street border, so `STREET_LARGE_STRAIGHT_PALETTE_JSON` below
/// merges them; no shared palette changes.
pub const STREET_LARGE_STRAIGHT_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "qqqqqqqqqqqqqqqq",
      "qqqqqqqqqqqqqqqq",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "llllllllllllllll",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the third large-street part decodes with. Every entry is
/// byte-identical to the one `STREET_LARGE_NONE_PALETTE_JSON` declares, so no
/// existing part changes.
pub const STREET_LARGE_STRAIGHT_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_large_full.json` from the cached jar, verbatim (511 B,
/// sha256 `bdef92db995ec6825144b515bd72f0bb689b43b89e819850fe9d1b9cc63cfaf3`): a
/// 16x16 single layer of the large-street `l` interior around a two-row `q`
/// quartz cross-street, with the street border `b` at the four corners. It
/// names `refpalette: "street_large"` like the other decoded parts of the
/// family, carries no `meta` and is byte-identical to `street_large_all.json`
/// (its only twin among the 207 part files). `l`/`q` are the jar
/// `street_large.json` entries and `b` the carried street border, so
/// `STREET_LARGE_FULL_PALETTE_JSON` below merges them; no shared palette
/// changes.
pub const STREET_LARGE_FULL_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bllllllqqllllllb",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "qqqqqqqqqqqqqqqq",
      "qqqqqqqqqqqqqqqq",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "bllllllqqllllllb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the fourth large-street part decodes with. Every entry
/// is byte-identical to the one `STREET_LARGE_STRAIGHT_PALETTE_JSON` declares,
/// so no existing part changes.
pub const STREET_LARGE_FULL_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_large_all.json` from the cached jar, verbatim (511 B,
/// sha256 `bdef92db995ec6825144b515bd72f0bb689b43b89e819850fe9d1b9cc63cfaf3`):
/// the byte-identical twin of `STREET_LARGE_FULL_PART_JSON` - a 16x16 single
/// layer of the large-street `l` interior around a two-row `q` quartz
/// cross-street, with the street border `b` at the four corners. It names
/// `refpalette: "street_large"` and carries no `meta`; its chars need no
/// palette entry beyond the `l`/`q` the refpalette declares and the carried
/// `b`, so it decodes with `STREET_LARGE_ALL_PALETTE_JSON` below and no shared
/// palette changes.
pub const STREET_LARGE_ALL_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bllllllqqllllllb",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "qqqqqqqqqqqqqqqq",
      "qqqqqqqqqqqqqqqq",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "lllllllqqlllllll",
      "bllllllqqllllllb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the fifth large-street part decodes with. Its twin
/// `street_large_full` declares the same three entries and no other char is
/// authored, so no entry is introduced and no shared palette changes.
pub const STREET_LARGE_ALL_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_large_bend.json` from the cached jar, verbatim (511 B, sha256
/// `cf88bec4199cece4c51ebf009df23fcfd09e51e1ea6d2747eb6f5db7151c70b9`): the
/// family's first corner shape - a 16x16 single layer whose `b` border turns
/// the L around the large-street `l` interior, with a two-wide `q` quartz bend.
/// It names `refpalette: "street_large"` like the other decoded parts of the
/// family and carries no `meta`. It is not a twin of any other part file.
/// `l`/`q` are the jar `street_large.json` entries and `b` the carried street
/// border, so `STREET_LARGE_BEND_PALETTE_JSON` below merges them; no shared
/// palette changes.
pub const STREET_LARGE_BEND_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bllllllqqllllllb",
      "lllllllqqllllllb",
      "lllllllqqllllllb",
      "lllllllqqllllllb",
      "lllllllqqllllllb",
      "lllllllqqllllllb",
      "lllllllqqllllllb",
      "qqqqqqqqqllllllb",
      "qqqqqqqqqllllllb",
      "lllllllllbbbbbbb",
      "lllllllllbbbbbbb",
      "lllllllllbbbbbbb",
      "lllllllllbbbbbbb",
      "lllllllllbbbbbbb",
      "lllllllllbbbbbbb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the sixth large-street part decodes with. Every entry is
/// byte-identical to the one `STREET_LARGE_ALL_PALETTE_JSON` declares, so no
/// existing part changes.
pub const STREET_LARGE_BEND_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
  ]
}"#;

/// `parts/street_large_end.json` from the cached jar, verbatim (511 B, sha256
/// `4406a4d2cbc993ae5452e2d8f99bcb563481570a6861dae3a0c8eb13d85a4c03`): the
/// family's end shape - a 16x16 single layer whose `b` border closes the north
/// and south edges, two z seven/eight rows of `q` quartz cutting west from the
/// east border, and `l` slabs elsewhere. It names `refpalette:
/// "street_large"` like the other decoded parts of the family and carries no
/// `meta`. `l`/`q` are the jar `street_large.json` entries and `b` the carried
/// street border, so `STREET_LARGE_END_PALETTE_JSON` below merges them; no
/// shared palette changes.
pub const STREET_LARGE_END_PART_JSON: &str = r#"{
  "xsize": 16,
  "zsize": 16,
  "refpalette": "street_large",
  "slices": [
    [
      "bbbbbbbbbbbbbbbb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "qqqqqqqqqqqqqqlb",
      "qqqqqqqqqqqqqqlb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "lllllllllllllllb",
      "bbbbbbbbbbbbbbbb"
    ]
  ]
}
"#;

/// The `l` and `q` entries of the jar `palettes/street_large.json` verbatim
/// (the part's own `refpalette`) plus the carried street `b` entry verbatim:
/// the merged palette the seventh large-street part decodes with. Every entry
/// is byte-identical to the one `STREET_LARGE_BEND_PALETTE_JSON` declares, so
/// no existing part changes.
pub const STREET_LARGE_END_PALETTE_JSON: &str = r#"{
  "palette": [
    {
      "char": "l",
      "block": "minecraft:smooth_stone_slab[type=double]"
    },
    {
      "char": "q",
      "block": "minecraft:smooth_quartz"
    },
    {
      "char": "b",
      "block": "minecraft:structure_void"
    }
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

/// `parts/building1_4.json` from the cached jar, verbatim (2,618 B, sha256
/// `1378ec07…90025`): 16x16, six slices. Every char is already carried
/// verbatim by `BUILDING_1_3_PALETTE_JSON` above, so only the part bytes
/// are new.
pub const BUILDING_1_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a# ############a\",\n      \"a     FFF      a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #  T#     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a# ########aaa#a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a##############a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"###1############\",\n      \"################\",\n      \"############1###\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `parts/building1_5.json` from the cached jar, verbatim (2,618 B, sha256
/// `f552e53e3f316426601426d1c322cabfdcd62564972d2ded038ca6383ddf1de6`):
/// 16x16, six slices, 1,016 non-space cells. Exact census: `#` 815, `a` 144,
/// `@` 24, `Q` 12, `X` 6, `l` 6, `L` 4, `F` 1, `T` 1, `1` 2, `C` 1 (plus 520
/// spaces) — measured from the bytes. The one `C` cell is at (7, 1, 11); the
/// six `X` cells at (4/6/8/10, 0, 9) and (5/9, 1, 9).
pub const BUILDING_1_5_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"####X1XlX1X#####\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a   LL         a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    X l X     a\",\n      \"a  QQ#####QQ   a\",\n      \"a      CF      a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a   LL         a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #  T#     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a  QQ#####QQ   a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a  QQ#####QQ   a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the fifth building: the exact `BUILDING_1_3_PALETTE_JSON`
/// entries (14) plus the two chars it does not declare, copied verbatim from
/// their jar sources: `X` from `palettes/bricks_standard.json`
/// (`minecraft:infested_stone_bricks`; the standard style randomly picks one of
/// the four bricks palettes, this port carries the standard one
/// deterministically) and `C` from `palettes/common.json`
/// (`minecraft:chest[facing=north]`, the same entry the second city centre
/// carries). The shared building palette itself is untouched.
pub const BUILDING_1_5_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"W\", \"block\": \"minecraft:water\"}, {\"char\": \"X\", \"block\": \"minecraft:infested_stone_bricks\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}";

/// `parts/building1_6.json` from the cached jar, verbatim (2,618 B, sha256
/// `543942fad22fb64b7740b54462128f0142781bec818b8dde06c538d8aa7ccbf9`):
/// 16x16, six slices, 1,021 non-space cells. Exact census: `#` 843, `a` 144,
/// `@` 24, `l` 6, `T` 2, `F` 1, `:` 1 (plus 515 spaces) - measured from the
/// bytes. The six `l` cells climb the z=9 wall at (7, dy 0..5, 9); the one
/// `:` cell is at (12, 2, 7). Every char is already carried verbatim by
/// `BUILDING_1_3_PALETTE_JSON`, so only the part bytes are new. Written as an
/// escaped literal because each brick row begins `"#`, which would close a
/// `r#"..."#` raw string immediately.
pub const BUILDING_1_6_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #   ######a\",\n      \"a              a\",\n      \"a    # l #     a\",\n      \"a    #####     a\",\n      \"a      F#      a\",\n      \"@       #      @\",\n      \"a              a\",\n      \"a       #      a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    ## ##     a\",\n      \"a    #   ###:##a\",\n      \"a          T T a\",\n      \"a    # l #     a\",\n      \"a    #####     a\",\n      \"a       #      a\",\n      \"@       #      @\",\n      \"a              a\",\n      \"a       #      a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    #####     a\",\n      \"a    #   ######a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a    #####     a\",\n      \"a       #      a\",\n      \"@       #      @\",\n      \"a       #      a\",\n      \"a       #      a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `parts/building1_7.json` from the cached jar, verbatim (2,618 B, sha256
/// `4b783c33f069a51b3af27b4c4381813f4b7ed64ed437e53438e2a20ffe30703b`): 16x16,
/// six slices, 1,028 non-space cells. Exact census: `#` 848, `a` 144, `@` 24,
/// `L` 4, `l` 6, `F` 1, `T` 1 (plus 508 spaces). Every char is already carried
/// verbatim by `BUILDING_1_3_PALETTE_JSON`, so only these bytes are new.
/// Written as an escaped literal because each brick row begins `"#`, which
/// would close a `r#"..."#` raw string immediately.
pub const BUILDING_1_7_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"@              @\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #L    a\",\n      \"a      l #L    a\",\n      \"a#########     a\",\n      \"a    F         a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"@              @\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"a    #####     a\",\n      \"a    # T #     a\",\n      \"a    #   #L    a\",\n      \"a      l #L    a\",\n      \"a#########     a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"@      #       @\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a#########     a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `parts/building1_8.json` from the cached jar, verbatim (2,618 B, sha256
/// `e60fb19da25aba7c990a46161ebb16fbb39bd20ba8eaf536b99906f75cac0b1d`): 16x16,
/// six slices, 1,010 non-space cells. Exact census: `#` 777, `a` 144, `Q` 44,
/// `@` 24, `:` 15, `l` 6 (plus 526 spaces). Every char is already carried
/// verbatim by `BUILDING_1_3_PALETTE_JSON`, so only these bytes are new.
/// Written as an escaped literal because each brick row begins `"#`, which
/// would close a `r#"..."#` raw string immediately.
pub const BUILDING_1_8_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    QQQQQ:::::a\",\n      \"a    Q   Q     a\",\n      \"a    Q   Q     a\",\n      \"a      l       a\",\n      \"a    QQQQQ     a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    QQQQQ:::::a\",\n      \"a    Q   Q     a\",\n      \"a    Q   Q     a\",\n      \"a      l       a\",\n      \"a    QQQQQ     a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"a    QQQQQ:::::a\",\n      \"a    Q   Q     a\",\n      \"a    Q   Q     a\",\n      \"a    Q l Q     a\",\n      \"a    QQQQQ     a\",\n      \"a              a\",\n      \"@              @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `parts/building1_9.json` from the cached jar, verbatim (2,618 B, sha256
/// `403753e52e302f8252e11cc219e1b2eb80f04a334f07c8b742401fec0fa400e5`): 16x16,
/// six slices, 1,036 non-space cells. Exact census: `#` 839, `a` 144, `@` 24,
/// `X` 7, `l` 6, `:` 6, `L` 3, `F` 2, `1` 2, `T` 2, `C` 1 (plus 500 spaces).
/// The two chars `BUILDING_1_3_PALETTE_JSON` does not declare (`X`, `C`) are
/// already carried verbatim by `BUILDING_1_5_PALETTE_JSON`, so this part is
/// decoded against that merged palette by alias and every shared palette stays
/// untouched. Written as an escaped literal because each brick row begins
/// `"#`, which would close a `r#"..."#` raw string immediately.
pub const BUILDING_1_9_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"####X1X#X1X#####\",\n      \"#####X###X######\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #F      a\",\n      \"@              @\",\n      \"a      #       a\",\n      \"a     L#       a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #F    a\",\n      \"a      l #     a\",\n      \"a########X     a\",\n      \"a       :      a\",\n      \"@       :      @\",\n      \"a   C          a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"@              @\",\n      \"a      #       a\",\n      \"a     L#       a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #T    a\",\n      \"a      l #     a\",\n      \"a#########     a\",\n      \"a    T  :      a\",\n      \"@       :      @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"#aa@aaaaaaaa@aa#\",\n      \"a      #       a\",\n      \"a      #       a\",\n      \"@      #       @\",\n      \"a      #       a\",\n      \"a     L#       a\",\n      \"a    #####     a\",\n      \"a    #   #     a\",\n      \"a    #   #     a\",\n      \"a    # l #     a\",\n      \"a#########     a\",\n      \"a       :      a\",\n      \"@       :      @\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa@aaaaaaaa@aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `parts/building2_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `6756bbfcea51a544045261814c103eb01ef4cfd87a9e2afc650408bffebc0393`): 16x16,
/// six slices, 960 non-space cells. Exact census: `#` 834, `a` 80, `$` 40,
/// `l` 6 (plus 576 spaces) - measured from the bytes. The forty `$` cells are
/// the border ring of slice 0: ten at local x=0, ten at local z=0, no corner.
/// Written as an escaped literal because each brick row begins `"#`, which
/// would close a `r#"..."#` raw string immediately.
pub const BUILDING_2_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#$$#$$#$$#$$#$$#\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#######l########\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#$$#$$#$$#$$#$$#\"\n    ],\n    [\n      \"################\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"#     ###      #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"################\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#      l       #\",\n      \"a     ###      a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#      l       #\",\n      \"a     ###      a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the first part of the second building family: the four
/// entries its chars use, each copied verbatim from its jar source - `#` and
/// `$` from `palettes/bricks_standard.json` (the standard style picks one of
/// the bricks palettes at random; this port carries the standard one
/// deterministically), `a` from `palettes/glass_full.json` and `l` from
/// `palettes/common.json`. `$` is the only char no carried palette declares;
/// it is `minecraft:smooth_stone_slab[type=double]` (its `damaged` field is
/// ignored by the decoder, as for every part). No id or char was invented and
/// every shared palette is untouched.
pub const BUILDING_2_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"$\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}]}";

/// `parts/building2_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `2a9651eb393c17e38a60c6d11652657e92b52da4bc4cdc6fe3c32be99da0ebb3`): 16x16,
/// six slices, 1,014 non-space cells. Exact census: `#` 880, `a` 80, `$` 40,
/// `l` 6, `F` 4, `1` 2, `C` 1, `T` 1 (plus 522 spaces) - measured from the
/// bytes. The forty `$` cells are the border ring of slice 0: ten at local
/// x=0, ten at local z=0, no corner. Written as an escaped literal because
/// each brick row begins `"#`, which would close a `r#"..."#` raw string
/// immediately.
pub const BUILDING_2_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#$$#$$#$$#$$#$$#\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#######l########\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#$$#$$#$$#$$#$$#\"\n    ],\n    [\n      \"################\",\n      \"#        #     #\",\n      \"#       F#     #\",\n      \"#       F#     #\",\n      \"#        #     #\",\n      \"#              #\",\n      \"#        #     #\",\n      \"#        #     #\",\n      \"#        #     #\",\n      \"####   l #     #\",\n      \"# C#######     #\",\n      \"#              #\",\n      \"#              #\",\n      \"#       1   1  #\",\n      \"#  FF          #\",\n      \"################\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"#        #     #\",\n      \"a        #     a\",\n      \"a              a\",\n      \"#       T#     #\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"####   l #     #\",\n      \"a  #######     a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"#        #     #\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"#        #     #\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"####   l #     #\",\n      \"a  #######     a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the second part of the second building family, by
/// alias: the eight entries its chars use, each copied verbatim from the
/// carried palette that declares it - `#`/`a`/`$`/`l` from
/// `BUILDING_2_1_PALETTE_JSON`, `1`/`T`/`F`/`C` from
/// `BUILDING_1_5_PALETTE_JSON` (the shared `#`/`a`/`l` declarations are
/// byte-identical in both). No id or char was invented and every shared
/// palette is untouched.
pub const BUILDING_2_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"$\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}";

/// `parts/building2_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `399c89fcd8b82a65351873acc640bad50a90e8899c4eb74a5a46986dc7a49ca5`): 16x16,
/// six slices, 1,025 non-space cells. Exact census: `#` 886, `a` 83, `$` 40,
/// `l` 6, `1` 2, `C` 1, `F` 2, `L` 3, `T` 2 (plus 511 spaces) - measured from
/// the bytes. The forty `$` cells are the border ring of slice 0: ten at
/// local x=0, ten at local z=0, no corner. Written as an escaped literal
/// because each brick row begins `"#`, which would close a `r#"..."#` raw
/// string immediately.
pub const BUILDING_2_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#$$#$$#$$#$$#$$#\",\n      \"$##############$\",\n      \"$###1##########$\",\n      \"################\",\n      \"$#####1########$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#######l########\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#$$#$$#$$#$$#$$#\"\n    ],\n    [\n      \"################\",\n      \"#              #\",\n      \"#   ###        #\",\n      \"#   ###        #\",\n      \"#   ###        #\",\n      \"#              #\",\n      \"##########     #\",\n      \"#        #     #\",\n      \"#        #     #\",\n      \"#      l #     #\",\n      \"#  #######    F#\",\n      \"#             F#\",\n      \"#             L#\",\n      \"#              #\",\n      \"#              #\",\n      \"################\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#    C         #\",\n      \"a              a\",\n      \"a       T      a\",\n      \"####aaa###     #\",\n      \"a       T#     a\",\n      \"a        #     a\",\n      \"#      l #     #\",\n      \"a  #######     a\",\n      \"a              a\",\n      \"#             L#\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"##########     #\",\n      \"a        #     a\",\n      \"a        #     a\",\n      \"#      l #     #\",\n      \"a  #######     a\",\n      \"a              a\",\n      \"#             L#\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the third part of the second building family, by
/// alias: the nine entries its chars use, each copied verbatim from the
/// carried palette that declares it - `#`/`a`/`$`/`l` from
/// `BUILDING_2_1_PALETTE_JSON`, `1`/`T`/`F`/`L`/`C` from
/// `BUILDING_1_5_PALETTE_JSON` (the shared `#`/`a`/`l` declarations are
/// byte-identical in both). No id or char was invented and every shared
/// palette is untouched.
pub const BUILDING_2_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"$\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}";

/// `parts/building2_4.json` from the cached jar, verbatim (2,618 B, sha256
/// `8f7a5f246a68e2dc993408abccdaf2410f6c11a92088993a4dd72e64af558789`): 16x16,
/// six slices, 1,009 non-space cells. Exact census: `#` 850, `a` 80, `$` 40,
/// `l` 6, `*` 2, `1` 2, `:` 26, `F` 2, `T` 1 (plus 527 spaces) - measured from
/// the bytes. The forty `$` cells are the border ring of slice 0: ten at
/// local x=0, ten at local z=0, no corner. Written as an escaped literal
/// because each brick row begins `"#`, which would close a `r#"..."#` raw
/// string immediately.
pub const BUILDING_2_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#$$#$$#$$#$$#$$#\",\n      \"$##############$\",\n      \"$###1##########$\",\n      \"################\",\n      \"$#####1########$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#######l########\",\n      \"$##############$\",\n      \"$##############$\",\n      \"################\",\n      \"$##############$\",\n      \"$##############$\",\n      \"#$$#$$#$$#$$#$$#\"\n    ],\n    [\n      \"################\",\n      \"#        #     #\",\n      \"#        #   # #\",\n      \"#        #   # #\",\n      \"#        #     #\",\n      \"#        #     #\",\n      \"##########     #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"#     ###      #\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#FF            #\",\n      \"################\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a        :     a\",\n      \"a        :   * a\",\n      \"#        :   * #\",\n      \"a        :     a\",\n      \"a        :     a\",\n      \"#::::::::#     #\",\n      \"a              a\",\n      \"a              a\",\n      \"#      l       #\",\n      \"a     ###      a\",\n      \"a      T       a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a        :     a\",\n      \"a        :     a\",\n      \"#        :     #\",\n      \"a        :     a\",\n      \"a        :     a\",\n      \"#::::::::#     #\",\n      \"a              a\",\n      \"a              a\",\n      \"#      l       #\",\n      \"a     ###      a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the fourth part of the second building family, by
/// alias: the nine entries its chars use, each copied verbatim from the
/// carried palette that declares it - `#`/`a`/`$`/`l` from
/// `BUILDING_2_1_PALETTE_JSON`, `*`/`:`/`1`/`F`/`T` from
/// `BUILDING_1_5_PALETTE_JSON` (the shared `#`/`a`/`l` declarations are
/// byte-identical in both). No id or char was invented and every shared
/// palette is untouched.
pub const BUILDING_2_4_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"$\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}";

/// `parts/building3_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `9237b1e0642e016f9d8e004229af41e2508ee56759c1f0e4dba5fa6db4c09b26`): 16x16,
/// six slices, 925 non-space cells. Exact census: `#` 846, `a` 72, `l` 6,
/// `T` 1 (plus 611 spaces) - measured from the bytes. The six `l` cells are
/// the column (7, dy 0..5, 9), no rim. It is the first part of the third
/// building family; every char is already carried by
/// `BUILDING_2_1_PALETTE_JSON` (`#`/`a`/`l`) or `BUILDING_1_5_PALETTE_JSON`
/// (`T`), so only these bytes are new. Written as an escaped literal because
/// each brick row begins `"#`, which would close a `r#"..."#` raw string
/// immediately.
pub const BUILDING_3_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a     T      a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ]\n  ]\n}";

/// Merged palette for the first part of the third building family, by alias:
/// the four entries its chars use, each copied verbatim from the carried
/// palette that declares it - `#`/`a`/`l` from `BUILDING_2_1_PALETTE_JSON`,
/// `T` from `BUILDING_1_5_PALETTE_JSON` (the shared `#`/`a`/`l` declarations
/// are byte-identical in both). No id or char was invented and every shared
/// palette is untouched.
pub const BUILDING_3_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}]}";

/// `parts/building3_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `ca2d07e3b71ad6bfb605ed1e37b94c79ade0d1207de6a2af0a2d3f308579b40d`): 16x16,
/// six slices, 977 non-space cells. Exact census: `#` 877, `a` 72, `:` 18,
/// `l` 6, `1` 2, `F` 1, `T` 1 (plus 559 spaces) - measured from the bytes.
/// The six `l` cells are the column (7, dy 0..5, 9), so the inclusive 17x17
/// fill window counts exactly 6. Written as an escaped literal because every
/// brick row begins `"#`, which would close a `r#"..."#` raw string immediately.
pub const BUILDING_3_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"#######1########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"#####1##########\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#F   #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##  #######   ##\",\n      \"#   :     :    #\",\n      \"#   :          #\",\n      \"#   :          #\",\n      \"#   :  l  :    #\",\n      \"##  #######   ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##  #######   ##\",\n      \"#   :  T  :    #\",\n      \"#   :          #\",\n      \"#   :          #\",\n      \"#   :  l  :    #\",\n      \"##  #######   ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##  #######   ##\",\n      \"#   :     :    #\",\n      \"#   :          #\",\n      \"#   :          #\",\n      \"#   :  l  :    #\",\n      \"##  #######   ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ]\n  ]\n}";

/// Merged palette for the second part of the third building family: the
/// entries its chars use, each copied verbatim from its jar source - `#`/`a`/`l`
/// from `BUILDING_2_1_PALETTE_JSON` and `:`/`1`/`F`/`T` from
/// `BUILDING_1_5_PALETTE_JSON`. The shared `#`/`a`/`l` declarations are
/// byte-identical in both palettes, so the merge declares each char once and
/// every shared palette stays untouched. No id or char was invented.
pub const BUILDING_3_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}]}";

/// `parts/building3_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `4e6332c4f86d1dd5c71b84c737e58183f223b97f40b28d85932ea85ba51d3812`):
/// 16x16, six slices, 971 non-space cells. Exact census: `#` 882, `a` 76,
/// `F` 4, `L` 1, `T` 2, `l` 6 (565 spaces) - measured from the artefact, not
/// from the brief. The six `l` cells are the column (7, dy 0..5, 9). Written
/// as an escaped literal because each brick row begins `"#`, which would close
/// a `r#"..."#` raw string immediately.
pub const BUILDING_3_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a  F#        a \",\n      \" a  F#        a \",\n      \" a   #F       a \",\n      \"##   #F       ##\",\n      \"#    #        L#\",\n      \"#    #         #\",\n      \"#    #         #\",\n      \"#    # l       #\",\n      \"##   ##### #####\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a   #        a \",\n      \" a   #        a \",\n      \" a   a        a \",\n      \"##   a        ##\",\n      \"#    a         #\",\n      \"#    a         #\",\n      \"#   T#         #\",\n      \"#    # l       #\",\n      \"##   ##### #####\",\n      \" a     T      a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a   #        a \",\n      \" a   #        a \",\n      \" a   #        a \",\n      \"##   #        ##\",\n      \"#    #         #\",\n      \"#    #         #\",\n      \"#    #         #\",\n      \"#    # l       #\",\n      \"##   ###########\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ]\n  ]\n}";

/// Merged palette for the third part of the third building family: the entries
/// its chars use, each copied verbatim from its jar source - `#`/`a`/`l` from
/// `BUILDING_2_1_PALETTE_JSON` and `F`/`L`/`T` from `BUILDING_1_5_PALETTE_JSON`,
/// in the order the part first uses them. The shared `#`/`a`/`l` declarations
/// are byte-identical in both palettes, so the merge declares each char once
/// and every shared palette stays untouched. No id or char was invented.
pub const BUILDING_3_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}]}";

/// `parts/building3_4.json` from the cached jar, verbatim (2,618 B, sha256
/// `de687789137623dbcfbec396e07a742d202e23199a0b22d2ad8f285ba1edb818`): 16x16,
/// six slices, 992 non-space cells. Exact census: `#` 903, `a` 72, `1` 2, `l` 6,
/// `F` 2, `C` 1, `T` 2, `%` 4 (544 spaces) - measured from the bytes, not from
/// the brief. The six `l` cells are the column (7, dy 0..5, 9), no rim. It is
/// the fourth and last part of the third building family. Written as an
/// escaped literal because each brick row begins `"#`, which would close a
/// `r#"..."#` raw string immediately.
pub const BUILDING_3_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"############1###\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"####1###########\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"#### ###########\",\n      \"#       FF     #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l      C#\",\n      \"########### ####\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a     T      a \",\n      \"#### ###########\",\n      \"#      T       #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"########### ####\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"################\",\n      \"#            %%#\",\n      \"#              #\",\n      \"#              #\",\n      \"#%     l      %#\",\n      \"################\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \" ############## \",\n      \" ############## \",\n      \" ############## \",\n      \"################\",\n      \"##   ######   ##\"\n    ]\n  ]\n}";

/// Merged palette for the fourth part of the third building family: the
/// entries its chars use, each copied verbatim from its source - `#`/`a`/`l`
/// from `BUILDING_2_1_PALETTE_JSON`, `1`/`C`/`F`/`T` from
/// `BUILDING_1_5_PALETTE_JSON`, and the new `%` (a weighted cobweb/air entry)
/// from the jar's `palettes/common.json` - in the order the part first uses
/// them. The shared `#`/`a`/`l` declarations are byte-identical in both
/// carried palettes, so the merge declares each char once and every shared
/// palette stays untouched. No id or char was invented.
pub const BUILDING_3_4_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}]}";

/// `parts/building4_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `71ae1ecc48f5ac29993896b513627d705789a69fbdb17de023985b3ce097ed40`): 16x16,
/// six slices, 1,012 non-space cells. Exact census: `#` 741, `a` 120, `S` 115,
/// `c` 12, `:` 11, `d` 6, `*` 2, `F` 2, `1` 1, `C` 1, `T` 1 (plus 524
/// spaces) - the first part of the fourth building family.
pub const BUILDING_4_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#####1########S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#C             #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#######        #\",\n      \"a    S#        a\",\n      \"a    S#   cc   a\",\n      \"#    S#  :dd:  #\",\n      \"a     #  :  :  a\",\n      \"a        :  :  a\",\n      \"#    F#  :  :  #\",\n      \"a    F#        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#              #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"##:::##T       #\",\n      \"a     #        a\",\n      \"a    *#        a\",\n      \"#    *#   cc   #\",\n      \"a     #   dd   a\",\n      \"a              a\",\n      \"#     #        #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#     #        #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#######        #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#     #        #\",\n      \"a     #   cc   a\",\n      \"a     #   dd   a\",\n      \"#     #        #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########cc####\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";
/// `parts/building4_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `4ad3449e3a9e06c8fab3ecde422ef9c6c2e1b482ed31d9c226d8bc8112577b8c`): 16x16,
/// six slices, 993 non-space cells. Exact census: `#` 719, `a` 128, `S` 112,
/// `c` 12, `:` 8, `d` 6, `F` 4, `T` 2, `1` 1, `C` 1 (plus 543
/// spaces) - the second part of the fourth building family.
pub const BUILDING_4_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S###1##########S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#             F#\",\n      \"a              a\",\n      \"a  CFF         a\",\n      \"##########  ####\",\n      \"a              a\",\n      \"a         cc   a\",\n      \"#        :dd:  #\",\n      \"a        :  :  a\",\n      \"a        :  :  a\",\n      \"#        :  :  #\",\n      \"a              a\",\n      \"a  F           a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a    T         a\",\n      \"#######aa#  #aa#\",\n      \"a    T         a\",\n      \"a              a\",\n      \"#         cc   #\",\n      \"a         dd   a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#######aa#  #aa#\",\n      \"a              a\",\n      \"a              a\",\n      \"#              #\",\n      \"a         cc   a\",\n      \"a         dd   a\",\n      \"#              #\",\n      \"a              a\",\n      \"a              a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########cc####\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// The merged palette for `building4_1`, one entry per non-space char in
/// first-appearance order, each copied verbatim from the palette that declares
/// it: `#`/`a` from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `1`/`C`/`F`/`T`/`:`/`*` from
/// `BUILDING_1_5_PALETTE_JSON`, and `c`/`d` (stone-brick stairs, south/bottom
/// and north/top) from the jar's `palettes/default.json` - the two chars no
/// carried palette declares. No shared palette changes.
pub const BUILDING_4_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}]}";
/// The merged palette for `building4_2`, one entry per non-space char in
/// first-appearance order, each copied verbatim from the palette that declares
/// it: `#`/`a` from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `1`/`C`/`F`/`T`/`:` from `BUILDING_1_5_PALETTE_JSON`,
/// and `c`/`d` (stone-brick stairs, south/bottom and north/top) from the jar's
/// `palettes/default.json` - the two chars no carried palette declares. No
/// shared palette changes.
pub const BUILDING_4_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}]}";

/// The jar's `parts/building4_3.json` (2,618 B, sha256
/// `155bf77982ab6d1f8cfc0c50dfad8898558c8c19bd197cdd44f5c1c628d63b78`), embedded
/// byte-identically: 16x16, six slices, 992 non-space cells. Census in
/// `building43/gate.log`.
pub const BUILDING_4_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #  F     a\",\n      \"a     Q        a\",\n      \"#F    Q        #\",\n      \"a     Q        a\",\n      \"a     Q        a\",\n      \"#F    #        #\",\n      \"a              a\",\n      \"a         cc   a\",\n      \"#F    #  :dd:  #\",\n      \"a     Q  :  :  a\",\n      \"a     Q  :  :  a\",\n      \"#     Q  :  :  #\",\n      \"a     Q        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #        a\",\n      \"a     Q        a\",\n      \"#     Q        #\",\n      \"a     Q        a\",\n      \"a     Q        a\",\n      \"#     #        #\",\n      \"a              a\",\n      \"a              a\",\n      \"#     #   cc   #\",\n      \"a     Q   dd   a\",\n      \"a     Q        a\",\n      \"#     Q        #\",\n      \"a     Q        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     #        a\",\n      \"a     Q        a\",\n      \"#     Q        #\",\n      \"a     Q        a\",\n      \"a     Q        a\",\n      \"#     #        #\",\n      \"a     #        a\",\n      \"a     #        a\",\n      \"#     #        #\",\n      \"a     Q   cc   a\",\n      \"a     Q   dd   a\",\n      \"#     Q        #\",\n      \"a     Q        a\",\n      \"a     #        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########cc####\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// The merged palette for `building4_3`, one entry per non-space char in
/// first-appearance order, each copied verbatim from the palette that declares
/// it: `#`/`a` from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `F`/`:` from `BUILDING_1_5_PALETTE_JSON`, and
/// `Q`/`c`/`d` (quartz block; stone-brick stairs, south/bottom and north/top)
/// from the jar's `palettes/default.json` - the three chars no carried palette
/// declares. No shared palette changes.
pub const BUILDING_4_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}]}";

/// The jar's `parts/building4_4.json` (2,618 B, sha256
/// `e9ea73e1f73973fe2e8160b42e5759d320b4fc55dd00bb44a27cb4872767f25a`), embedded
/// byte-identically: 16x16, six slices, 998 non-space cells. Census in
/// `building44/gate.log`.
pub const BUILDING_4_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a  F  :        a\",\n      \"a     :        a\",\n      \"#F T  #        #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#::#  #        #\",\n      \"a              a\",\n      \"a         cc   a\",\n      \"#     #  :dd:  #\",\n      \"a     :  :  :  a\",\n      \"a     :  :  :  a\",\n      \"#     #  :  :  #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#     #        #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#::#  #        #\",\n      \"a              a\",\n      \"a              a\",\n      \"#     #   cc   #\",\n      \"a     :   dd   a\",\n      \"a     :        a\",\n      \"#     #        #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#aa#aa#aa#aa#aa#\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#     #        #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#::#  #        #\",\n      \"a              a\",\n      \"a              a\",\n      \"#     #        #\",\n      \"a     :   cc   a\",\n      \"a     :   dd   a\",\n      \"#     #        #\",\n      \"a     :        a\",\n      \"a     :        a\",\n      \"#aa#aa#aa#aa#aa#\"\n    ],\n    [\n      \"#SSSSSSSSSSSSSS#\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########  ###S\",\n      \"S#########cc###S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"S##############S\",\n      \"#SSSSSSSSSSSSSS#\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########  ####\",\n      \"##########cc####\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// The merged palette for `building4_4`, one entry per non-space char in
/// first-appearance order, each copied verbatim from the palette that declares
/// it: `#`/`a` from `BUILDING_2_1_PALETTE_JSON`, `S` from
/// `STREET_PALETTE_JSON`, `F`/`:`/`T` from `BUILDING_1_5_PALETTE_JSON`, and
/// `c`/`d` (stone-brick stairs, south/bottom and north/top) from the jar's
/// `palettes/default.json` - the two chars no carried palette declares. No
/// shared palette changes.
pub const BUILDING_4_4_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}]}";

/// The jar's `parts/building5_1.json` (2,618 B, sha256
/// `3d6162b34b2643c44967e9cd6938fad8b99248087ddb50e4f7d58fab00512198`), verbatim:
/// 16x16, six slices, 876 non-space cells - the first part of the fifth
/// building family. Exact census and cell list in `building51/gate.log`.
pub const BUILDING_5_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"##___######___##\",\n      \"######    ######\",\n      \"_#D#        #D#_\",\n      \"_#D#        #D#_\",\n      \"_#D#        #D#_\",\n      \"####        ####\",\n      \"#              #\",\n      \"#F            L#\",\n      \"#F            L#\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \"_#            #_\",\n      \"_#    . .     #_\",\n      \"_#            #_\",\n      \"######    ######\",\n      \"##___######___##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" aK          Ka \",\n      \" aK          Ka \",\n      \" aK          Ka \",\n      \"##            ##\",\n      \"#              #\",\n      \"#             L#\",\n      \"#             L#\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a    - -     a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##T          T##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##T   ###    T##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##===######===##\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"##===######===##\"\n    ]\n  ]\n}";

/// The merged palette for `building5_1`, one entry per non-space char in
/// first-appearance order, each copied verbatim from the palette that declares
/// it: `#`/`a`/`l` from `BUILDING_2_1_PALETTE_JSON`, `D`/`F`/`L`/`T` from
/// `BUILDING_1_5_PALETTE_JSON`, `=`/`_` from the jar's `palettes/default.json`
/// (bottom smooth-stone slabs) and `K`/`-`/`.` from the jar's
/// `palettes/common.json` - the three chars no carried palette declares. No
/// shared palette changes.
pub const BUILDING_5_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"_\", \"block\": \"minecraft:smooth_stone_slab[type=bottom]\"}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \".\", \"block\": \"minecraft:oak_fence\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"K\", \"blocks\": [{\"random\": 64, \"block\": \"minecraft:poppy\"}, {\"random\": 1000, \"block\": \"minecraft:dandelion\"}]}, {\"char\": \"-\", \"block\": \"minecraft:oak_pressure_plate\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"=\", \"block\": \"minecraft:smooth_stone_slab[type=bottom]\"}]}";

/// The jar's `parts/building5_2.json` (2,618 B, sha256
/// `17b1e0050b5d1cbad21704bb1cd2a20d5182100c88663f8a592847e8afcbd2bc`), verbatim:
/// 16x16, six slices, 881 non-space cells - the second part of the fifth
/// building family. Exact census and cell list in `building52/gate.log`.
pub const BUILDING_5_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"##___######___##\",\n      \"######    ######\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"########### ####\",\n      \"_#   FFFF     #_\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"######    ######\",\n      \"##___######___##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"########### ####\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##T          T##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"################\",\n      \" a     T      a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"################\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##===######===##\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"##===######===##\"\n    ]\n  ]\n}";

/// The jar's `parts/building5_3.json` (2,618 B, sha256
/// `8978ef22ec4e745c5c032752a15fa129983c0dfe555c847a87133f3b893bb4c2`), verbatim:
/// 16x16, six slices, 900 non-space cells - the third part of the fifth
/// building family. Exact census and cell list in `building53/gate.log`.
pub const BUILDING_5_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"##___######___##\",\n      \"######    ######\",\n      \"_#F          F#_\",\n      \"_#            #_\",\n      \"_#F          F#_\",\n      \"#######  #######\",\n      \"#              #\",\n      \"# .          . #\",\n      \"# .          . #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"######    ######\",\n      \"##___######___##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaaa#  #aaaa##\",\n      \"#              #\",\n      \"# -          - #\",\n      \"# -          - #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a    T  T    a \",\n      \"##aaaa####aaaa##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##T   ###    T##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"################\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##===######===##\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"##===######===##\"\n    ]\n  ]\n}";
pub const BUILDING_5_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ],\n    [\n      \"##___######___##\",\n      \"######    ######\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"_#            #_\",\n      \"######    ######\",\n      \"##___######___##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##T          T##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##T   ###    T##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##   ######   ##\",\n      \"##aaa#    #aaa##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##            ##\",\n      \"#              #\",\n      \"#              #\",\n      \"#              #\",\n      \"#      l       #\",\n      \"##    ###     ##\",\n      \" a            a \",\n      \" a            a \",\n      \" a            a \",\n      \"##aaa#    #aaa##\",\n      \"##   ######   ##\"\n    ],\n    [\n      \"##===######===##\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#######l########\",\n      \"################\",\n      \"=##############=\",\n      \"=##############=\",\n      \"=##############=\",\n      \"################\",\n      \"##===######===##\"\n    ]\n  ]\n}";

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

/// `parts/center00_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `37672a78081c8137e87cd8e84ad111eee1cc360a5cb843f4ac7e299e23923d08`): 16x16, six slices, 771 non-space cells.
/// Exact census: `#` 426, `a` 126, `Q` 107, `S` 97, `)` 12, `F` 2, `T` 1 -
/// measured from the bytes. The twelve `)` cells are at (x,y,z) (13,0,14),
/// (14,0,14), (13,1,9), (14,1,9), (13,2,10), (14,2,10), (13,3,11), (14,3,11),
/// (13,4,12), (14,4,12), (13,5,13), (14,5,13); no `)` cell sits at local x=0
/// or z=0. Written as an escaped literal because every brick row begins `"#`,
/// which would close a `r#"..."#` raw string immediately.
pub const CENTER00_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"##SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \" #SQSQSQSQSQS  Q\",\n      \" #QSQSQSQSQSQ  S\",\n      \"##SQSQSQSQSQS))Q\",\n      \"##QSQSQSQSQSQSQS\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a            )) \",\n      \"#########   Q  Q\",\n      \" a FF ###   Q  Q\",\n      \" a    ###   Q  Q\",\n      \" a    ###   Q  Q\",\n      \"### #####   Q  Q\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a    T          \",\n      \"#########   a))a\",\n      \" a    ###   a  a\",\n      \" a    ###   a  a\",\n      \" a    ###   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#########   a  a\",\n      \" a    ###   a))a\",\n      \" a    ###   a  a\",\n      \" a    ###   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#########   a  a\",\n      \" a    ###   a  a\",\n      \" a    ###   a))a\",\n      \" a    ###   a  a\",\n      \"### #####   a  a\",\n      \"##              \"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"#############  #\",\n      \" ############  #\",\n      \" ############  #\",\n      \" ############))#\",\n      \"#############  #\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the third city-centre part: the exact
/// `CENTER00_2_PALETTE_JSON` document - every char of the part (`#` `a` `Q`
/// `S` `)` `F` `T`) is already declared there - so no palette entry is
/// introduced and no shared palette changes.
pub const CENTER00_3_PALETTE_JSON: &str = CENTER00_2_PALETTE_JSON;

/// `parts/center01_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `38de46acd90895e08d913eece6466967f35fd3e8fec3fc28d05002b1125c97fb`): 16x16, six slices,
/// 649 non-space cells. Exact census: `#` 348, `a` 96, `Q` 102, `S` 102, `T` 1 -
/// measured from the bytes. Every char is declared by the carried first-centre
/// palette; the 96 `a` glass cells span all six layers (the in-game assertion).
pub const CENTER01_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"##SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \"######SQSQ######\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a       T       \",\n      \"a               \",\n      \"a               \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##              \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"##              \",\n      \" a              \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"##   #aaaa#   ##\"\n    ]\n  ]\n}";

/// `CENTER01_1_PALETTE_JSON` introduces no entry: every char of the part is
/// declared verbatim by `CENTER00_1_PALETTE_JSON`, reused as an alias.
pub const CENTER01_1_PALETTE_JSON: &str = CENTER00_1_PALETTE_JSON;

/// `parts/center01_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `c1e303dd8dddcab217a8379cd47544c266b4afc44540a8dc01a06030970991e7`): 16x16,
/// six slices, 975 non-space cells. Exact census: `#` 504, `+` 96, `:` 72,
/// `Q` 102, `S` 102, `T` 3, `a` 96 - measured from the bytes. The `a` glass
/// spans all six layers; the `+` (glass) and `:` (iron bars) cells sit in
/// slices 1..4. Written as an escaped literal because every brick row begins
/// `"#`, which would close a `r#"..."#` raw string immediately.
pub const CENTER01_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \"##QSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"aQSQSQSQSQSQSQSQ\",\n      \"aSQSQSQSQSQSQSQS\",\n      \"##SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \" #SQSQSQSQSQSQSQ\",\n      \" #QSQSQSQSQSQSQS\",\n      \"######SQSQ######\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##    #+:+:+:+# \",\n      \" a    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \"##    #+:+:+:+# \",\n      \"a     ######### \",\n      \"a     #+:+:+:+# \",\n      \"a               \",\n      \"a     #+:+:+:+# \",\n      \"##    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##    #+:+:+:+# \",\n      \" a   T######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \"##    #+:+:+:+# \",\n      \"a    T######### \",\n      \"a     #+:+:+:+# \",\n      \"a               \",\n      \"a     #+:+:+:+# \",\n      \"##   T######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##    #+:+:+:+# \",\n      \" a    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \"##    #+:+:+:+# \",\n      \"a     ######### \",\n      \"a     #+:+:+:+# \",\n      \"a               \",\n      \"a     #+:+:+:+# \",\n      \"##    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"##              \",\n      \"##    #+:+:+:+# \",\n      \" a    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \"##    #+:+:+:+# \",\n      \"a     ######### \",\n      \"a     #+:+:+:+# \",\n      \"a               \",\n      \"a     #+:+:+:+# \",\n      \"##    ######### \",\n      \" a    #+:+:+:+# \",\n      \" a              \",\n      \" a              \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"a###############\",\n      \"################\",\n      \" ###############\",\n      \" ###############\",\n      \" ###############\",\n      \"################\",\n      \"##   #aaaa#   ##\"\n    ]\n  ]\n}";

/// Merged palette for the second centre family's second part: the exact
/// `CENTER01_1_PALETTE_JSON` entries plus the two chars it does not declare -
/// `+` -> `minecraft:glass` (verbatim from `palettes/glass_full.json`, as the
/// rail-water palette carries it) and `:` -> `minecraft:iron_bars` (verbatim
/// from `palettes/default.json`, as the second building's palette carries it).
/// Field names, order and values verbatim; only insignificant whitespace
/// normalised to the compact style of every other carried entry. Every shared
/// palette is untouched.
pub const CENTER01_2_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"+\",\"block\": \"minecraft:glass\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}";

/// `parts/center10_1.json` from the cached jar, verbatim (2,618 B, sha256
/// `02b37ee8ebdfdcd6290f971163cc09938c48db389ac9f5905ce60f07b3b7c7be`): 16x16,
/// six slices, 648 non-space cells. Exact census: `#` 348, `Q` 102, `S` 102,
/// `a` 96 - measured from the bytes. The `a` glass spans all six layers
/// (8/20/20/20/20/8); every `Q` and `S` cell sits in slice 0. Written as an
/// escaped literal because every brick row begins `"#`, which would close a
/// `r#"..."#` raw string immediately.
pub const CENTER10_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS##\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `CENTER10_1_PALETTE_JSON` introduces no entry: every char of the part
/// (`#` `a` `Q` `S`) is declared verbatim by `CENTER00_1_PALETTE_JSON`, reused
/// as an alias, so no shared palette changes.
pub const CENTER10_1_PALETTE_JSON: &str = CENTER00_1_PALETTE_JSON;

/// `parts/center10_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `9a5a80e023a89126ff7698bed69d68ae342e913131b937df5d18d7dbc581d107`): 16x16, six slices.
/// The `+` glass forms an inner box in slices 1..4 around the `Q` quartz, the
/// two `1` spawners sit inside it in slice 1, and the `a` glass spans all six
/// layers.
pub const CENTER10_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS##\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   +++++++    ##\",\n      \"   +QQQQQ+     a\",\n      \"   +Q1QQQ+     a\",\n      \"   +QQQ1Q+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +++++++    ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   +++++++    ##\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +++++++    ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   +++++++    ##\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +++++++    ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   +++++++    ##\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +QQQQQ+     a\",\n      \"   +++++++    ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `CENTER10_2_PALETTE_JSON` introduces no entry: every char of the part
/// (`#` `a` `+` `1` `Q` `S`) is declared verbatim by
/// `CENTER01_2_PALETTE_JSON` (the second centre family's merged palette: the
/// first-centre entries plus `+` glass and `:` iron bars), reused as an alias,
/// so no shared palette changes.
pub const CENTER10_2_PALETTE_JSON: &str = CENTER01_2_PALETTE_JSON;

/// `parts/center10_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `a4cd67ef6f6d9f6e3c6a5312c19848f74891ecddc6d96cbbf637fa73013d7e48`): 16x16, six slices.
/// The `:` iron bars and `+` glass form the inner box in slices 1..4 around the
/// `Q` quartz, the two `T` wall torches sit on its rim in slice 2, and the `a`
/// glass spans all six layers.
pub const CENTER10_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS##\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"  ###   ###   ##\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+   ##\",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   a \",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   ##\",\n      \"  ###   ###   ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"   T     T    a \",\n      \"  ###   ###   ##\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+   ##\",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   a \",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   ##\",\n      \"  ###   ###   ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"  ###   ###   ##\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+   ##\",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   a \",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   ##\",\n      \"  ###   ###   ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"  ###   ###   ##\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+    a\",\n      \"  :#:   :#:    a\",\n      \"  +#+   +#+   ##\",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   a \",\n      \"  :#:   :#:   a \",\n      \"  +#+   +#+   ##\",\n      \"  ###   ###   ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `CENTER10_3_PALETTE_JSON` introduces no entry: every char of the part
/// (`#` `a` `+` `:` `Q` `S` `T`) is declared verbatim by
/// `CENTER01_2_PALETTE_JSON` (the second centre family's merged palette: the
/// first-centre entries plus `+` glass, `:` iron bars and `T` wall torches),
/// reused as an alias, so no shared palette changes.
pub const CENTER10_3_PALETTE_JSON: &str = CENTER01_2_PALETTE_JSON;

/// The third centre family's fourth part, `center10_4.json`, carried verbatim
/// from the cached jar (2,618 B, sha256
/// `aba2a829422e5f73613ac1ad64f5a83d20fef4a3722c4d382eec58fae2b7bd80`): 16x16, six slices.
/// The `+` glass forms the inner box in slices 1..4 around the `Q` quartz, with
/// the two `4` spawners and four `C` chests in its wall, the two `T` wall
/// torches on the rim in slice 2, and the `a` glass spanning all six layers.
pub const CENTER10_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"##   #aaaa#   ##\",\n      \"######QSQS######\",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS##\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQSa\",\n      \"QSQSQSQSQSQSQSQa\",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ##\",\n      \"QSQSQSQSQSQSQS##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   ########   ##\",\n      \"   ++++4CC#    a\",\n      \"          #    a\",\n      \"          #    a\",\n      \"   ++++4CC#    a\",\n      \"   ########   ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"       T      a \",\n      \"   ########   ##\",\n      \"   +++++++#    a\",\n      \"          #    a\",\n      \"          #    a\",\n      \"   +++++++#    a\",\n      \"   ########   ##\",\n      \"       T      a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   ########   ##\",\n      \"   +++++++#    a\",\n      \"          #    a\",\n      \"          #    a\",\n      \"   +++++++#    a\",\n      \"   ########   ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"##aaa#    #aaa##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"   ########   ##\",\n      \"   +++++++#    a\",\n      \"          #    a\",\n      \"          #    a\",\n      \"   +++++++#    a\",\n      \"   ########   ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"              ##\"\n    ],\n    [\n      \"##   #aaaa#   ##\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"###############a\",\n      \"################\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the fourth part of the third centre family: the exact
/// `CENTER01_2_PALETTE_JSON` document (every shared declaration byte-identical)
/// plus the two entries `4` spawner and `C` chest copied verbatim from
/// `CENTER00_2_PALETTE_JSON`, the only carried palette that declares them. No
/// shared palette is changed; a unit test pins the merge.
pub const CENTER10_4_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"+\",\"block\": \"minecraft:glass\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}";

/// The fourth centre family's first part, `center11_1.json`, carried verbatim
/// from the cached jar (2,618 B, sha256
/// `bf82d42471c20310639286fec912be01863254ba9122efa9b7775950deaeae7f`): 16x16, six
/// slices, 492 non-space cells. Exact census: `#` 248, `:` 44, `Q` 52, `S` 52,
/// `a` 96. The `Q` quartz and `S` double slabs alternate on the floor (slice 0),
/// the `:` iron bars form one square ring in slice 1, the `#` stonebrick walls
/// stand on slices 0 and 5 with 20 cells in each middle slice, and the `a` glass
/// spans all six layers (8/20/20/20/20/8).
pub const CENTER11_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"SQSQSQSQSQSQSQ##\",\n      \"Q          SQS##\",\n      \"S          QSQ# \",\n      \"Q          SQS# \",\n      \"S          QSQ# \",\n      \"Q          SQS##\",\n      \"S          QSQSa\",\n      \"Q          SQSQa\",\n      \"S          QSQSa\",\n      \"Q          SQSQa\",\n      \"S          QSQ##\",\n      \"QSQSQSQSQSQSQS# \",\n      \"SQSQSQSQSQSQSQ# \",\n      \"QSQSQSQSQSQSQS# \",\n      \"######SQSQ######\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"::::::::::::  ##\",\n      \":          :  ##\",\n      \":          :  a \",\n      \":          :  a \",\n      \":          :  a \",\n      \":          :  ##\",\n      \":          :   a\",\n      \":          :   a\",\n      \":          :   a\",\n      \":          :   a\",\n      \":          :  ##\",\n      \"::::::::::::  a \",\n      \"              a \",\n      \"              a \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"              ##\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"              ##\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"              ##\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"              ##\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"              ##\",\n      \"              a \",\n      \"              a \",\n      \"              a \",\n      \"##aaa#    #aaa##\",\n      \"##   #aaaa#   ##\"\n    ],\n    [\n      \"################\",\n      \"#          #####\",\n      \"#          #### \",\n      \"#          #### \",\n      \"#          #### \",\n      \"#          #####\",\n      \"#          ####a\",\n      \"#          ####a\",\n      \"#          ####a\",\n      \"#          ####a\",\n      \"#          #####\",\n      \"############### \",\n      \"############### \",\n      \"############### \",\n      \"################\",\n      \"##   #aaaa#   ##\"\n    ]\n  ]\n}";

/// `CENTER11_1_PALETTE_JSON` introduces no entry: every char of the part
/// (`#` `:` `Q` `S` `a`) is declared verbatim by `CENTER01_2_PALETTE_JSON`
/// (the second centre family's merged palette), reused as an alias, so no
/// shared palette changes.
pub const CENTER11_1_PALETTE_JSON: &str = CENTER01_2_PALETTE_JSON;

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

/// The second library part, `library10_3.json`, carried verbatim from the
/// cached jar (2,618 B, sha256
/// `ed29c078d35a118709250d92605361753f18f0adda1a8c949ed567b309a2df7f`): 16x16, six
/// slices, 727 non-space cells. Exact census: `#` 361, `Q` 144, `L` 84, `a` 75,
/// `S` 56, `%` 4, `T` 2, `C` 1 - measured from the bytes. The four `%` cells
/// are at (x,y,z) (11,1,6), (4,1,10), (5,4,4) and (8,4,6); every one resolves
/// to `minecraft:air` under the deterministic pick of the 40/1000 weighted
/// cobweb/air list. Written as an escaped literal because every brick row
/// begins `"#`, which would close a raw string.
pub const LIBRARY_10_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"#############SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL%   a\",\n      \"               #\",\n      \"     LLLLLLC   a\",\n      \"               a\",\n      \"    %LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"    TLLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               #\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"    TLLLLLL    #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               #\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"################\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"     %         #\",\n      \"               #\",\n      \"        %      #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// The third library part, `library10_4.json`, carried verbatim from the
/// jar: measured byte-identical to `library10_3` (2,618 B, sha256
/// `ed29c078…`) in both cached jars at the gate.
pub const LIBRARY_10_4_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"#############SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL%   a\",\n      \"               #\",\n      \"     LLLLLLC   a\",\n      \"               a\",\n      \"    %LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"    TLLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               #\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"    TLLLLLL    #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               #\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"     LLLLLL    a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"################\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"     %         #\",\n      \"               #\",\n      \"        %      #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the second library part: the exact
/// `CENTER00_2_PALETTE_JSON` document (every shared declaration
/// byte-identical) plus the one `%` weighted entry (`minecraft:cobweb` 40 /
/// `minecraft:air` 1000) copied verbatim from the jar's `palettes/common.json`,
/// which `BUILDING_3_4_PALETTE_JSON` already carries. No shared palette is
/// changed; a unit test pins the merge.
pub const LIBRARY_10_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}]}";

/// Every char of `library10_4` is declared by the identical part's carried
/// palette, so it is that document verbatim and no shared palette changes.
pub const LIBRARY_10_4_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// The fourth library part, `library10_5.json`, carried verbatim from the
/// cached jar (2,618 B, sha256
/// `19ab8c80cbe19f76451ac06868a7e46af23bc20a70ac7a0371536a13e29ca11a`): 16x16,
/// six slices, 1,038 non-space cells. Exact census: `#` 711, `Q` 144, `a` 75,
/// `S` 56, `L` 33, `F` 6, `1` 3, `C` 4, `%` 4, `4` 1, `T` 1 - measured from the
/// bytes, and not a twin of the earlier library parts. The four `%` cells are at
/// (x,y,z) (5,4,7), (8,4,7), (5,4,11) and (8,4,11); every one resolves to
/// `minecraft:air` under the deterministic pick of the 40/1000 weighted
/// cobweb/air list. Written as an escaped literal because every brick row
/// begins `"#`, which would close a raw string.
pub const LIBRARY_10_5_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"#############SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"    FLLLLF     a\",\n      \"  ##########   a\",\n      \"  #1######1#   a\",\n      \"  ##########   a\",\n      \"  ###C C ###F  #\",\n      \"  ###    ###L  a\",\n      \"  ###  C ###L  a\",\n      \"         ###L  a\",\n      \"  ###   C###F  a\",\n      \"  ##########   #\",\n      \"  #4######1#   a\",\n      \"  ##########   a\",\n      \"    FLLLLF     a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"   T LLLL      a\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"  ###    ###   #\",\n      \"  ###    ###L  a\",\n      \"  ###    ###L  a\",\n      \"         ###L  a\",\n      \"  ###    ###   a\",\n      \"  ##########   #\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"     LLLL      a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"     LLLL      a\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"  ###    ###   #\",\n      \"  ###    ###L  a\",\n      \"  ###    ###L  a\",\n      \"  ###    ###L  a\",\n      \"  ###    ###   a\",\n      \"  ##########   #\",\n      \"  ##########   a\",\n      \"  ##########   a\",\n      \"     LLLL      a\"\n    ],\n    [\n      \"################\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"  ##########   #\",\n      \"  ##########   #\",\n      \"  ##########   #\",\n      \"  ###%  %###   #\",\n      \"  ###    ###   #\",\n      \"  ###    ###   #\",\n      \"  ###    ###   #\",\n      \"  ###%  %###   #\",\n      \"  ##########   #\",\n      \"  ##########   #\",\n      \"  ##########   #\",\n      \"               #\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Every char of `library10_5` (`#` `a` `S` `Q` `L` `F` `1` `4` `C` `T` `%`) is
/// declared by the merged library palette (`CENTER00_2_PALETTE_JSON` plus the
/// one `%` entry), so it is that document verbatim and no shared palette changes.
pub const LIBRARY_10_5_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// The fifth library part, `library10_1.json`, carried verbatim from the jar
/// (2,618 B, sha256 `c26cdd14…`): 16x16, six slices, 676 non-space cells -
/// `#` 361 stonebrick variants, `Q` 144 quartz blocks, `a` 75 glass, `S` 56
/// double slabs, `L` 36 bookshelves, `T` 2 wall torches and `%` 2 weighted
/// cobweb/air cells that both resolve to air.
pub const LIBRARY_10_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"#############SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLL      a\",\n      \"               a\",\n      \"     LLLL      a\",\n      \"               #\",\n      \"     LLLL      a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"    TLLLL      a\",\n      \"               a\",\n      \"     LLLL      a\",\n      \"               #\",\n      \"    TLLLL      a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"aaa#aaaa#aaaa#aa\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"     LLLL      a\",\n      \"               a\",\n      \"     LLLL      a\",\n      \"               #\",\n      \"     LLLL      a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"               a\",\n      \"               a\"\n    ],\n    [\n      \"################\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"       %%      #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Every char of `library10_1` (`#` `Q` `a` `S` `L` `T` `%`) is declared by
/// the merged library palette (`CENTER00_2_PALETTE_JSON` plus the one
/// weighted `%` entry), so no entry is introduced and no shared palette
/// changes.
pub const LIBRARY_10_1_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// The sixth library part, `parts/library11_1.json` from the cached jar,
/// embedded byte-identically (2,618 B, sha256 `8aa5857d…`): 16x16, six slices,
/// 688 non-space cells - `#` 361 stonebrick variants, `Q` 144 quartz blocks,
/// `a` 75 glass, `S` 56 double slabs, `L` 48 bookshelves, `T` 2 wall torches and
/// `%` 2 weighted cobweb/air cells that both resolve to air. Not a twin of the
/// earlier library parts.
pub const LIBRARY_11_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"#############SS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"################\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     #\",\n      \"               a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"     TLLLL     a\",\n      \"               a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     #\",\n      \"               a\",\n      \"     TLLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     #\",\n      \"               a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"      %        #\",\n      \"               #\",\n      \"       %       #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Every char of `library11_1` (`#` `%` `L` `Q` `S` `T` `a`) is declared by
/// the merged library palette (`CENTER00_2_PALETTE_JSON` plus the one
/// weighted `%` entry), so no entry is introduced and no shared palette
/// changes.
pub const LIBRARY_11_1_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// The seventh library part, `parts/library11_2.json` from the cached jar,
/// embedded byte-identically (2,618 B, sha256 `48735d17…`): 16x16, six slices,
/// 708 non-space cells - `#` 361 stonebrick variants, `Q` 176 quartz blocks,
/// `a` 75 glass, `S` 56 double slabs, `L` 32 bookshelves, `T` 2 north-facing
/// wall torches and `%` 6 weighted cobweb/air cells: the decoder's
/// deterministic pick makes (7,4,6) a cobweb and the other five air. Not a
/// twin of the earlier library parts.
pub const LIBRARY_11_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"QQQQQQQQQQQQ#SS#\",\n      \"#############SS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"SSSSSSSSSSSSSSS#\",\n      \"################\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"      LLLL     a\",\n      \"      QQQQ     a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     #\",\n      \"      QQQQ     a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"     TLLLL     a\",\n      \"      QQQQ     a\",\n      \"      LLLL     a\",\n      \"               a\",\n      \"      LLLL     #\",\n      \"      QQQQ     a\",\n      \"     TLLLL     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"      QQQQ     a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"      QQQQ     a\",\n      \"               a\",\n      \"               a\",\n      \"               a\",\n      \"               #\",\n      \"               a\",\n      \"aaa#aaaa#aaaa#aa\"\n    ],\n    [\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"         %     #\",\n      \"      QQQQ     #\",\n      \"       %%      #\",\n      \"               #\",\n      \"               #\",\n      \"      QQQQ%    #\",\n      \"      %        #\",\n      \"               #\",\n      \"               #\",\n      \"               #\",\n      \"   %           #\",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Every char of `library11_2` (`#` `%` `L` `Q` `S` `T` `a`) is declared by
/// the merged library palette (`CENTER00_2_PALETTE_JSON` plus the one `%`
/// entry), so no entry is introduced and no shared palette changes.
pub const LIBRARY_11_2_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// The eighth library part, `parts/library00_1.json` from the cached jar
/// (2,618 B, sha256
/// `68c356bbe0bacc1b9ab80ce3e5cdb529ef7f8f12dd19f5b3e64acaffa4633e07`): 16x16,
/// six slices, 697 non-space cells. Exact census: `#` 351, `Q` 134, `a` 75,
/// `S` 56, `:` 30, `L` 24, `)` 12, `w` 10, `%` 3, `T` 2 - measured from the
/// bytes. It is not a twin of any earlier library part (a sha diff against
/// every `library*.json` in the jar finds only itself).
pub const LIBRARY_00_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"################\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"#SS#############\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQ  Q\",\n      \"#SS#QQQQQQQQQ  Q\",\n      \"#SS#QQQQQQQQQ  Q\",\n      \"#SS#QQQQQQQQQ  Q\",\n      \"#SS#QQQQQQQQQ))Q\",\n      \"#SS#QQQQQQQQQQQQ\"\n    ],\n    [\n      \"aa#aaaa#aaaa#aaa\",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"#               \",\n      \"a               \",\n      \"a            )) \",\n      \"a           w  w\",\n      \"a           w  w\",\n      \"#           w  w\",\n      \"a           w  w\",\n      \"a           w  w\",\n      \"a               \"\n    ],\n    [\n      \"aa#aaaa#aaaa#aaa\",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a      LLLLT    \",\n      \"a               \",\n      \"a      LLLLT    \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a           :)):\",\n      \"a           :  :\",\n      \"#           :  :\",\n      \"a           :  :\",\n      \"a           :  :\",\n      \"a               \"\n    ],\n    [\n      \"aa#aaaa#aaaa#aaa\",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a           :  :\",\n      \"a           :)):\",\n      \"#           :  :\",\n      \"a           :  :\",\n      \"a           :  :\",\n      \"a               \"\n    ],\n    [\n      \"################\",\n      \"#        %      \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#          %:  :\",\n      \"#           :  :\",\n      \"#           :)):\",\n      \"#          %:  :\",\n      \"#           :  :\",\n      \"#               \"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"#############  #\",\n      \"#############  #\",\n      \"#############  #\",\n      \"#############))#\",\n      \"#############  #\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the eighth library part: the exact
/// `LIBRARY_10_3_PALETTE_JSON` document (every shared declaration
/// byte-identical) plus the two entries it does not declare - `w`
/// (`minecraft:cobblestone_wall`) and `:` (`minecraft:iron_bars`) - copied
/// verbatim from the jar's `palettes/default.json`. No shared palette changes;
/// a unit test pins the merge.
pub const LIBRARY_00_1_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}, {\"char\": \"w\", \"block\": \"minecraft:cobblestone_wall\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}";

/// The ninth library part, `parts/library01_1.json` from the cached jar
/// (2,618 B, sha256 `383e176e0bcc072e0a35347f4aaa6a29cc7c8edcb32b76c67efc9dae4abd2ced`):
/// 16x16, six slices, 691 non-space cells. Every one of its chars (`#` `%` `L`
/// `Q` `S` `T` `a`) is declared by the carried merged library palette, so no
/// shared palette changes. Kept as an escaped literal: every brick row begins
/// `"#`, which would close an `r#"..."#` raw string.
pub const LIBRARY_01_1_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#############\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"################\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#       %       \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a        %%     \",\n      \"#      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a      %%       \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a      LLLLT    \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"#      LLLL     \",\n      \"a               \",\n      \"a      LLLLT    \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"#      LLLL     \",\n      \"a               \",\n      \"a      LLLL     \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `library01_1`'s palette: the carried merged library palette verbatim (all
/// seven chars of the part are already declared there).
pub const LIBRARY_01_1_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// `parts/library01_2.json` from the cached jar, verbatim (2,618 B, sha256
/// `333922725b9ae38c69592d8c6020f9a0d0b5b44700fb0ccabcc484ea18944053`):
/// 16x16, no `refpalette`, six slices, every row 16 chars. Its exact non-space
/// census is `#` 361, `Q` 164, `a` 75, `S` 56, `L` 16 and `*` 4 (676 cells; 860
/// spaces). Kept as an escaped literal: every brick row begins `"#`, which would
/// close an `r#"..."#` raw string.
pub const LIBRARY_01_2_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#############\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"################\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a      LLLL     \",\n      \"a     QQQQQQ    \",\n      \"a     QLLLLQ    \",\n      \"a     Q    Q    \",\n      \"#               \",\n      \"a     Q    Q    \",\n      \"a     QLLLLQ    \",\n      \"a     QQQQQQ    \",\n      \"a      LLLL     \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a      **       \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a        * *    \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// `library01_2`'s palette: the carried merged library palette verbatim (all
/// six chars of the part are already declared there).
pub const LIBRARY_01_2_PALETTE_JSON: &str = LIBRARY_10_3_PALETTE_JSON;

/// `parts/library01_3.json` from the cached jar, verbatim (2,618 B, sha256
/// `202b32eddf309481129b52fa5a397e7f972337ae0d54d8eda24fc3b5791034f3`):
/// 16x16, no `refpalette`, six slices, every row 16 chars. Its exact non-space
/// census is `#` 395, `Q` 144, `a` 75, `S` 56, `:` 36, `L` 18, `F` 1 and `T` 1
/// (726 cells; 810 spaces). Not a twin of any of the 207 part files. Kept as an
/// escaped literal: every brick row begins `"#`, which would close an
/// `r#"..."#` raw string.
pub const LIBRARY_01_3_PART_JSON: &str = "{\n  \"xsize\": 16,\n  \"zsize\": 16,\n  \"slices\": [\n    [\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#QQQQQQQQQQQQ\",\n      \"#SS#############\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"#SSSSSSSSSSSSSSS\",\n      \"################\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"###:::::::###   \",\n      \"a               \",\n      \"a   LLL     #   \",\n      \"a           :   \",\n      \"a   LLL     :   \",\n      \"#           #   \",\n      \"a F         #   \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"###:::::::###   \",\n      \"a               \",\n      \"a   LLL     #   \",\n      \"a           :   \",\n      \"a   LLLT    :   \",\n      \"#           #   \",\n      \"a           #   \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"#               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"a               \",\n      \"###:::::::###   \",\n      \"a           #   \",\n      \"a   LLL     #   \",\n      \"a           :   \",\n      \"a   LLL     :   \",\n      \"#           #   \",\n      \"a           #   \",\n      \"aa#aaaa#aaaa#aaa\"\n    ],\n    [\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"#               \",\n      \"###:::::::###   \",\n      \"#           #   \",\n      \"#           #   \",\n      \"#           :   \",\n      \"#           :   \",\n      \"#           #   \",\n      \"#           #   \",\n      \"################\"\n    ],\n    [\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\",\n      \"################\"\n    ]\n  ]\n}";

/// Merged palette for the eleventh library part: the exact
/// `LIBRARY_10_3_PALETTE_JSON` document (every shared declaration
/// byte-identical) plus the one entry it does not declare - `:`
/// (`minecraft:iron_bars`) - copied verbatim from the jar's
/// `palettes/default.json`. No shared palette changes; a unit test pins the
/// merge.
pub const LIBRARY_01_3_PALETTE_JSON: &str = "{\"palette\": [{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"a\", \"block\": \"minecraft:glass\"}, {\"char\": \"@\", \"frompalette\": \"#\"}, {\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}, {\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}, {\"char\": \"F\", \"blocks\": [{\"random\": 25, \"block\": \"minecraft:furnace[facing=north]\"}, {\"random\": 20, \"block\": \"minecraft:crafting_table\"}, {\"random\": 7, \"block\": \"minecraft:brewing_stand\"}, {\"random\": 6, \"block\": \"minecraft:anvil[facing=north]\"}, {\"random\": 5, \"block\": \"minecraft:cauldron\"}, {\"random\": 2, \"block\": \"minecraft:enchanting_table\"}, {\"random\": 1000, \"block\": \"minecraft:cobweb\"}]}, {\"char\": \"D\", \"block\": \"minecraft:dirt\"}, {\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}, {\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}, {\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}, {\"char\": \" \", \"block\": \"minecraft:air\"}, {\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \"S\", \"block\": \"minecraft:smooth_stone_slab[type=double]\", \"damaged\": \"minecraft:iron_bars\"}, {\"char\": \")\", \"block\": \"minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]\"}, {\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}, {\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}";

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

#[cfg(test)]
mod street_all_tests {
    use super::*;

    /// The street-all sibling of `street_straight`/`street_t`:
    /// `parts/street_all.json` (478 B, sha256 `7844aaac…c239`),
    /// `xsize: 16`, `zsize: 16`, no `refpalette`, one slice, 256
    /// non-space cells. Census and rim arithmetic re-derived from the
    /// jar bytes in `streetall/gate.log`.
    #[test]
    fn embedded_street_all_part_has_one_16x16_layer() {
        let part =
            Part::from_json(&parse_json(STREET_ALL_PART_JSON).expect("jar street_all part parses"))
                .expect("jar street_all part decodes");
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
        assert_eq!(census('S'), 192, "192 street cells");
        assert_eq!(census('b'), 64, "64 border cells");

        // Rim arithmetic behind the in-game 208: eight `S` cells at local
        // x=0 (world x=16 from chunk (1,0)), eight at local z=0 (world
        // z=16 from chunk (0,1)), and the corner (0,0) is `b`, so it adds
        // nothing: 192 + 8 + 8 = 208.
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
        assert_eq!(slab.len(), 192, "192 S cells collected");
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
    fn street_all_s_resolves_to_192_double_slabs() {
        let placements = decode_city(STREET_ALL_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_all part decodes");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 192, "the 192 S cells resolve to double slabs");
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
            64,
            "the 64 b cells resolve to structure_void"
        );
        // Differential: street_t writes 160 slabs at its own band (y=34);
        // this part writes 192 at y=35.
        let street_t = decode_city(STREET_T_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_t part decodes");
        assert_eq!(
            street_t
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            160,
            "the street-T part writes 160 double slabs"
        );
    }
}

#[cfg(test)]
mod street_none_tests {
    use super::*;

    /// The first of the remaining street family:
    /// `parts/street_none.json` (478 B, sha256
    /// `2f8dd6b1a571a97eac962399190bb155af3ac7835fecc2d050af75c2c885ac45`),
    /// `xsize: 16`, `zsize: 16`, no `refpalette`, one slice, 256
    /// non-space cells. Census and rim arithmetic re-derived from the
    /// jar bytes in `streetnone/gate-facts.log`.
    #[test]
    fn embedded_street_none_part_has_one_16x16_layer() {
        let part = Part::from_json(
            &parse_json(STREET_NONE_PART_JSON).expect("jar street_none part parses"),
        )
        .expect("jar street_none part decodes");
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
        assert_eq!(census('S'), 64, "64 street cells");
        assert_eq!(census('b'), 192, "192 border cells");

        // Rim arithmetic behind the in-game 64: the S cells occupy local
        // x=4..11 and z=4..11, so no S cell sits at local x=0 or z=0 and the
        // inclusive 17x17 fill window adds no rim copy: 64 in-chunk + 0.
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
        assert_eq!(slab.len(), 64, "64 S cells collected");
        assert_eq!(
            slab.iter().filter(|(dx, _, _)| *dx == 0).count(),
            0,
            "no S cell at local x=0, so the x=16 rim adds no slab"
        );
        assert_eq!(
            slab.iter().filter(|(_, _, dz)| *dz == 0).count(),
            0,
            "no S cell at local z=0, so the z=16 rim adds no slab"
        );
        assert_eq!(slab[0], (4, 0, 4), "the first S cell is at (4,0,4)");
        let corner = part.slices[0][0].chars().next().expect("corner char");
        assert_eq!(corner, 'b', "the (0,0) corner is b");
    }

    /// Every `S` cell resolves through the already-carried street palette
    /// to the double smooth-stone slab; every `b` to structure_void.
    #[test]
    fn street_none_s_resolves_to_64_double_slabs() {
        let placements = decode_city(STREET_NONE_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_none part decodes");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 64, "the 64 S cells resolve to double slabs");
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
            192,
            "the 192 b cells resolve to structure_void"
        );
        // Differential: street_all writes 192 slabs; this part writes 64.
        let street_all = decode_city(STREET_ALL_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_all part decodes");
        assert_eq!(
            street_all
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the street-all part writes 192 double slabs"
        );
    }
}

/// The second of the remaining street family: `parts/street_full.json`
/// (478 B, sha256 `9d073111…`) is a 16x16 single layer whose perimeter is
/// the street slab `S` and whose 14x14 interior is `B`. `B` is the jar
/// `default.json` bricks entry, which `STREET_PALETTE_JSON` does not
/// declare, so `STREET_FULL_PALETTE_JSON` is that document plus the one
/// entry; no shared palette changes.
#[cfg(test)]
mod street_full_tests {
    use super::*;

    /// Measured from the jar bytes at the gate (`streetfull/gate-facts.log`):
    /// 16x16, one slice, 256 non-space cells, census `S` 60 and `B` 196.
    #[test]
    fn embedded_street_full_part_has_one_16x16_layer() {
        let part = Part::from_json(
            &parse_json(STREET_FULL_PART_JSON).expect("jar street_full part parses"),
        )
        .expect("jar street_full part decodes");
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
        assert_eq!(census('S'), 60, "60 street cells");
        assert_eq!(census('B'), 196, "196 bricks cells");

        // Rim arithmetic behind the in-game 93: the S ring touches every
        // rim (16 S cells at local x=0, 16 at local z=0, 1 corner), so the
        // inclusive 17x17 fill window counts 60 + 16 + 16 + 1.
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
        assert_eq!(slab.len(), 60, "60 S cells collected");
        let x0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let z0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let corner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(x0, 16, "16 S cells at local x=0, so the x=16 rim adds 16");
        assert_eq!(z0, 16, "16 S cells at local z=0, so the z=16 rim adds 16");
        assert_eq!(
            corner, 1,
            "the (0,0) corner is counted by both rims once more"
        );
        assert_eq!(
            slab.len() + x0 + z0 + corner,
            93,
            "the 17x17 window slab count"
        );
        assert_eq!(
            part.slices[0][0].chars().next(),
            Some('S'),
            "the (0,0) corner is S"
        );
        assert_eq!(
            part.slices[0][1].chars().next(),
            Some('S'),
            "the (0,1) edge is S"
        );
        assert_eq!(
            part.slices[0][1].chars().nth(1),
            Some('B'),
            "the (1,1) cell is B"
        );
    }

    /// Every `S` cell resolves through the merged palette to the double
    /// smooth-stone slab; every `B` to bricks.
    #[test]
    fn street_full_chars_resolve_to_60_slabs_and_196_bricks() {
        let placements = decode_city(STREET_FULL_PART_JSON, STREET_FULL_PALETTE_JSON)
            .expect("the embedded jar street_full part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 60, "the 60 S cells resolve to double slabs");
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
                .filter(|p| p.block == "minecraft:bricks")
                .count(),
            196,
            "the 196 B cells resolve to bricks"
        );
        // Differential: street_all writes 192 slabs and no bricks; this part
        // writes the perimeter ring 60 slabs and a solid brick interior.
        let street_all = decode_city(STREET_ALL_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_all part decodes");
        assert_eq!(
            street_all
                .iter()
                .filter(|p| p.block == "minecraft:bricks")
                .count(),
            0,
            "the street-all part writes no bricks"
        );
    }

    /// The merged palette keeps both carried street entries verbatim and adds
    /// exactly the jar `default.json` `B` entry.
    #[test]
    fn street_full_palette_is_the_street_palette_plus_the_jar_bricks() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        for ch in ['S', 'b'] {
            assert_eq!(
                declared(STREET_FULL_PALETTE_JSON, ch),
                declared(STREET_PALETTE_JSON, ch),
                "the merged palette keeps the carried street entry {ch:?} verbatim"
            );
        }
        assert_eq!(
            declared(STREET_PALETTE_JSON, 'B'),
            None,
            "the carried street palette does not declare B"
        );
        assert_eq!(
            declared(STREET_FULL_PALETTE_JSON, 'B'),
            Some((
                Some("minecraft:bricks".to_string()),
                Some("minecraft:iron_bars".to_string())
            )),
            "the merged palette adds the jar default.json B entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_FULL_PALETTE_JSON),
            count(STREET_PALETTE_JSON) + 1,
            "exactly one entry is added"
        );
    }
}

/// The third of the remaining street family: `parts/street_stair.json`
/// (3,166 B, sha256 `4b07dd25…`) is a 16x16 seven-layer staircase whose `S`
/// run shrinks by two cells per layer, with one `_` at the end of each run
/// from slice 1 on. `_` is the jar `default.json` bottom smooth-stone slab,
/// which `STREET_PALETTE_JSON` does not declare, so
/// `STREET_STAIR_PALETTE_JSON` is that document plus the one entry; no
/// shared palette changes.
#[cfg(test)]
mod street_stair_tests {
    use super::*;

    /// Measured from the jar bytes at the gate (`streetstair/gate-facts.log`):
    /// 16x16, seven slices, 1,792 non-space cells (no spaces), census `S` 512,
    /// `_` 48 and `b` 1232; the private `meta` (`z1` 4 / `z2` 11) is carried
    /// byte-identically and ignored by the decoder.
    #[test]
    fn embedded_street_stair_part_has_seven_16x16_layers() {
        let part = Part::from_json(
            &parse_json(STREET_STAIR_PART_JSON).expect("jar street_stair part parses"),
        )
        .expect("jar street_stair part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 7, "the part has seven slices");
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 1792, "the part has 1792 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('S'), 512, "512 street cells");
        assert_eq!(census('_'), 48, "48 bottom-slab cells");
        assert_eq!(census('b'), 1232, "1232 border cells");
        assert_eq!(census(' '), 0, "no space cells");

        // The private meta array is carried in the part JSON but is not part
        // of the decoded Part.
        let raw = parse_json(STREET_STAIR_PART_JSON).expect("parses");
        let meta = raw
            .get("meta")
            .and_then(Json::as_arr)
            .expect("the part has a meta array");
        assert_eq!(meta.len(), 2, "two meta entries");
        assert_eq!(
            meta[0].get("key").and_then(Json::as_str),
            Some("z1"),
            "first meta key"
        );
        assert_eq!(meta[0].get("integer").and_then(Json::as_usize), Some(4));
        assert_eq!(
            meta[1].get("key").and_then(Json::as_str),
            Some("z2"),
            "second meta key"
        );
        assert_eq!(meta[1].get("integer").and_then(Json::as_usize), Some(11));

        // Rim arithmetic behind the in-game 616: every S run starts at local
        // x=0 (8 rows in each of the 7 slices = 56 cells), no S cell sits at
        // local z=0 and none at the corner, so the inclusive 17x17 fill window
        // adds 56 x-rim copies to the 512 S + 48 `_` cells: 616.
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
        assert_eq!(slab.len(), 512, "512 S cells collected");
        let x0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let z0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let corner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(x0, 56, "8 rows x 7 slices of S cells at local x=0");
        assert_eq!(z0, 0, "no S cell at local z=0");
        assert_eq!(corner, 0, "no S cell at the corner");
        assert_eq!(
            slab.len() + 48 + x0 + z0 + corner,
            616,
            "the 17x17 window slab count"
        );
    }

    /// Every `S` cell resolves to the double smooth-stone slab through the
    /// carried street palette, every `_` to the jar bottom slab and every `b`
    /// to structure_void.
    #[test]
    fn street_stair_chars_resolve_to_512_double_and_48_bottom_slabs() {
        let placements = decode_city(STREET_STAIR_PART_JSON, STREET_STAIR_PALETTE_JSON)
            .expect("the embedded jar street_stair part and merged palette decode");
        assert_eq!(
            placements.len(),
            1792,
            "every non-space cell is a placement"
        );
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 560, "the 512 S + 48 _ cells resolve to slabs");
        let props = |p: &Placement| p.properties.clone();
        let doubles = slabs
            .iter()
            .filter(|p| props(p) == vec![("type".to_string(), "double".to_string())])
            .count();
        assert_eq!(doubles, 512, "the 512 S cells are double slabs");
        let bottoms = slabs
            .iter()
            .filter(|p| props(p) == vec![("type".to_string(), "bottom".to_string())])
            .count();
        assert_eq!(bottoms, 48, "the 48 _ cells are bottom slabs");
        for p in &slabs {
            assert!((0..7).contains(&p.dy), "every slab sits in slices 0..6");
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            1232,
            "the 1232 b cells resolve to structure_void"
        );
        // Differential: street_none writes 64 double slabs and no bottom
        // slab; this part writes 560 slabs of two property variants.
        let street_none = decode_city(STREET_NONE_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_none part decodes");
        assert_eq!(
            street_none
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            64,
            "the first remaining street part writes 64 slabs"
        );
        assert_eq!(
            street_none
                .iter()
                .filter(|p| p
                    .properties
                    .iter()
                    .any(|(k, v)| k == "type" && v == "bottom"))
                .count(),
            0,
            "and no bottom slab"
        );
    }

    /// The merged palette keeps both carried street entries verbatim and adds
    /// exactly the jar `default.json` `_` entry.
    #[test]
    fn street_stair_palette_is_the_street_palette_plus_the_jar_bottom_slab() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        for ch in ['S', 'b'] {
            assert_eq!(
                declared(STREET_STAIR_PALETTE_JSON, ch),
                declared(STREET_PALETTE_JSON, ch),
                "the merged palette keeps the carried street entry {ch:?} verbatim"
            );
        }
        assert_eq!(
            declared(STREET_PALETTE_JSON, '_'),
            None,
            "the carried street palette does not declare _"
        );
        assert_eq!(
            declared(STREET_STAIR_PALETTE_JSON, '_'),
            Some((
                Some("minecraft:smooth_stone_slab[type=bottom]".to_string()),
                None
            )),
            "the merged palette adds the jar default.json _ entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_STAIR_PALETTE_JSON),
            count(STREET_PALETTE_JSON) + 1,
            "exactly one entry is added"
        );
    }
}

#[cfg(test)]
mod building1_4_tests {
    use super::*;

    /// The jar's `parts/building1_4.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars — the same footprint as the
    /// earlier buildings. Census re-derived in `building14/gate.log`.
    #[test]
    fn embedded_building1_4_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_4_PART_JSON).expect("jar building1_4 part parses"),
        )
        .expect("jar building1_4 part decodes");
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
        assert_eq!(cells, 1026, "the part has 1026 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 843, "843 stonebrick-variant cells");
        assert_eq!(census('a'), 147, "147 glass cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('F'), 3, "3 furniture cells");
        assert_eq!(census('T'), 1, "1 wall-torch cell");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census(' '), 510, "510 space cells");
    }

    /// The `l` cells resolve through the carried building palette to
    /// `minecraft:ladder[facing=north]` at (7, 0..5, 9) — so a ladder
    /// count at y=42..47 can only come from this part (its own disjoint
    /// band), and no ladder cell sits at local x=0/z=0, so the inclusive
    /// 17x17 fill window adds no rim: exactly 6.
    #[test]
    fn building1_4_chars_resolve_to_the_jar_ladder_id() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_4_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_4 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1026,
            "every non-space cell is a placement"
        );

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the 6 l cells resolve to ladders");
        for (i, p) in ladders.iter().enumerate() {
            assert_eq!((p.dx, p.dy, p.dz), (7, i, 9), "ladder cell {i} position");
            assert_eq!(
                p.properties,
                vec![("facing".to_string(), "north".to_string())],
                "the l entry keeps the jar facing=north property"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:spawner"), 2, "2 spawner cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 wall-torch cell");
        assert_eq!(count("minecraft:glass"), 147, "147 a cells");
        assert_eq!(count("minecraft:water"), 0, "this part writes no water");

        // Differential: building1_3 writes 168 water at its own band
        // (y=176); this part writes 6 ladders at y=42..47 and no water.
        let building13 =
            decode_city_with_variants(BUILDING_1_3_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_3 part decodes");
        assert_eq!(
            building13
                .iter()
                .filter(|p| p.block == "minecraft:water")
                .count(),
            168,
            "the third building writes 168 water blocks"
        );
    }
}

/// The building1_5 slice: the fifth six-layer building part, the sibling of
/// `building1_1`..`building1_4`. Its two genuinely new chars are `X`
/// (`bricks_standard`'s infested stone bricks) and `C` (the chest
/// `palettes/common.json` already declares for the second city centre).
#[cfg(test)]
mod building1_5_tests {
    use super::*;

    /// The jar's `parts/building1_5.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived in
    /// `building15/gate.log` from the cached jar (sha `f552e53e…`).
    #[test]
    fn embedded_building1_5_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_5_PART_JSON).expect("jar building1_5 part parses"),
        )
        .expect("jar building1_5 part decodes");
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
        assert_eq!(cells, 1016, "the part has 1016 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 815, "815 stonebrick-variant cells");
        assert_eq!(census('a'), 144, "144 glass cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census('X'), 6, "6 infested stone-brick cells");
        assert_eq!(census('Q'), 12, "12 quartz block cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('L'), 4, "4 bookshelf cells");
        assert_eq!(census('F'), 1, "1 furniture cell");
        assert_eq!(census('T'), 1, "1 wall-torch cell");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census(' '), 520, "520 space cells");
    }

    /// The `C` cell at (7, 1, 11) is a north-facing chest and the six `X`
    /// cells are infested stone bricks at (4/6/8/10, 0, 9) and (5/9, 1, 9):
    /// neither id is written by any other decoded part, so a chest or
    /// infested-brick count at y=48..53 can only come from this part. No
    /// chest/X cell sits at local x=0 or z=0, so the inclusive 17x17 fill
    /// window adds no rim: chest exactly 1, infested exactly 6.
    #[test]
    fn building1_5_chars_resolve_to_the_jar_chest_and_infested_ids() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_5_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_5 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1016,
            "every non-space cell is a placement"
        );

        let chests: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:chest")
            .collect();
        assert_eq!(chests.len(), 1, "the one C cell resolves to a chest");
        assert_eq!(
            (chests[0].dx, chests[0].dy, chests[0].dz),
            (7, 1, 11),
            "chest cell position"
        );
        assert_eq!(
            chests[0].properties,
            vec![("facing".to_string(), "north".to_string())],
            "the C entry keeps the jar facing=north property"
        );

        let infested: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:infested_stone_bricks")
            .collect();
        assert_eq!(
            infested.len(),
            6,
            "the six X cells resolve to infested stone bricks"
        );
        let mut cells: Vec<(usize, usize, usize)> =
            infested.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (4, 0, 9),
                (5, 1, 9),
                (6, 0, 9),
                (8, 0, 9),
                (9, 1, 9),
                (10, 0, 9)
            ],
            "the six X cells sit in the z=9 wall"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:quartz_block"), 12, "12 Q quartz cells");
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");
        assert_eq!(count("minecraft:bookshelf"), 4, "4 L bookshelf cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 spawner cells");

        // Differential: building1_4 writes neither id.
        let building14 =
            decode_city_with_variants(BUILDING_1_4_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_4 part decodes");
        assert_eq!(
            building14
                .iter()
                .filter(|p| p.block == "minecraft:chest")
                .count(),
            0,
            "the fourth building writes no chest"
        );
        assert_eq!(
            building14
                .iter()
                .filter(|p| p.block == "minecraft:infested_stone_bricks")
                .count(),
            0,
            "the fourth building writes no infested stone bricks"
        );
    }
}

/// The building1_6 slice: the sixth six-layer building part, the sibling of
/// `building1_1`..`building1_5`. Every char is already declared verbatim in
/// the carried `BUILDING_1_3_PALETTE_JSON`, so this slice adds only the part
/// bytes and leaves the shared palette untouched.
#[cfg(test)]
mod building1_6_tests {
    use super::*;

    /// The jar's `parts/building1_6.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived in
    /// `building16/gate.log` from the cached jar (sha `543942fa…`).
    #[test]
    fn embedded_building1_6_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_6_PART_JSON).expect("jar building1_6 part parses"),
        )
        .expect("jar building1_6 part decodes");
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
        assert_eq!(cells, 1021, "the part has 1021 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 843, "843 stonebrick-variant cells");
        assert_eq!(census('a'), 144, "144 glass cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('T'), 2, "2 wall-torch cells");
        assert_eq!(census('F'), 1, "1 furniture cell");
        assert_eq!(census(':'), 1, "1 iron-bars cell");
        assert_eq!(census(' '), 515, "515 space cells");
    }

    /// The six `l` cells at (7, dy 0..5, 9) are north-facing ladders and the
    /// one `:` cell at (12, 2, 7) is iron bars. No ladder cell sits at local
    /// x=0 or z=0, so the inclusive 17x17 fill window adds no rim: ladder
    /// exactly 6 in its y=60..65 band.
    #[test]
    fn building1_6_chars_resolve_to_the_jar_ladder_and_iron_bars() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_6_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_6 part and carried palette decode");
        assert_eq!(
            placements.len(),
            1021,
            "every non-space cell is a placement"
        );

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six l cells climb the z=9 wall"
        );
        assert_eq!(
            ladders[0].properties,
            vec![("facing".to_string(), "north".to_string())],
            "the l entry keeps the jar facing=north property"
        );

        let bars: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:iron_bars")
            .collect();
        assert_eq!(bars.len(), 1, "the one : cell resolves to iron bars");
        assert_eq!(
            (bars[0].dx, bars[0].dy, bars[0].dz),
            (12, 2, 7),
            "iron-bars cell position"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 144, "144 a glass cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T wall-torch cells");

        // Differential: building1_5 writes no iron bars, so the one `:` cell
        // is this part's alone.
        let building15 =
            decode_city_with_variants(BUILDING_1_5_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_5 part decodes");
        assert_eq!(
            building15
                .iter()
                .filter(|p| p.block == "minecraft:iron_bars")
                .count(),
            0,
            "the fifth building writes no iron bars"
        );
    }
}

/// The building1_7 slice: the seventh six-layer building part, the sibling of
/// `building1_1`..`building1_6`. Every char is already declared verbatim in
/// the carried `BUILDING_1_3_PALETTE_JSON`, so this slice adds only the part
/// bytes and leaves the shared palette untouched.
#[cfg(test)]
mod building1_7_tests {
    use super::*;

    /// The jar's `parts/building1_7.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived in
    /// `building17/gate.log` from the cached jar (sha `4b783c33…`).
    #[test]
    fn embedded_building1_7_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_7_PART_JSON).expect("jar building1_7 part parses"),
        )
        .expect("jar building1_7 part decodes");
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
        assert_eq!(cells, 1028, "the part has 1028 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 848, "848 stonebrick-variant cells");
        assert_eq!(census('a'), 144, "144 glass cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census('L'), 4, "4 bookshelf cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('F'), 1, "1 furniture cell");
        assert_eq!(census('T'), 1, "1 wall-torch cell");
        assert_eq!(census(' '), 508, "508 space cells");
    }

    /// The six `l` cells at (7, dy 0..5, 9) are north-facing ladders. No
    /// ladder cell sits at local x=0 or z=0, so the inclusive 17x17 fill
    /// window adds no rim: ladder exactly 6 in the y=66..71 band.
    #[test]
    fn building1_7_chars_resolve_to_the_jar_ladder() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_7_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_7 part and carried palette decode");
        assert_eq!(
            placements.len(),
            1028,
            "every non-space cell is a placement"
        );

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six l cells climb the z=9 wall"
        );
        assert_eq!(
            ladders[0].properties,
            vec![("facing".to_string(), "north".to_string())],
            "the l entry keeps the jar facing=north property"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 144, "144 a glass cells");
        assert_eq!(count("minecraft:bookshelf"), 4, "4 L bookshelf cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T wall-torch cell");

        // Differential: building1_6 writes no bookshelf with the same carried
        // palette, so the four L cells are this part's alone.
        let building16 =
            decode_city_with_variants(BUILDING_1_6_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_6 part decodes");
        assert_eq!(
            building16
                .iter()
                .filter(|p| p.block == "minecraft:bookshelf")
                .count(),
            0,
            "the sixth building writes no bookshelves"
        );
    }
}

/// The building1_8 slice: the eighth six-layer building part, the sibling of
/// `building1_1`..`building1_7`. Every char is already declared verbatim in
/// the carried `BUILDING_1_3_PALETTE_JSON`, so this slice adds only the part
/// bytes and leaves the shared palette untouched.
#[cfg(test)]
mod building1_8_tests {
    use super::*;

    /// The jar's `parts/building1_8.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived in
    /// `building18/gate.log` from the cached jar (sha `e60fb19d…`).
    #[test]
    fn embedded_building1_8_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_8_PART_JSON).expect("jar building1_8 part parses"),
        )
        .expect("jar building1_8 part decodes");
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
        assert_eq!(cells, 1010, "the part has 1010 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 777, "777 stonebrick-variant cells");
        assert_eq!(census('a'), 144, "144 glass cells");
        assert_eq!(census('Q'), 44, "44 quartz cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census(':'), 15, "15 iron-bars cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census(' '), 526, "526 space cells");
    }

    /// The fifteen `:` cells at (10..14, dy 1..3, 6) are plain iron bars and
    /// the forty-four `Q` cells quartz blocks. No `:` cell sits at local x=0
    /// or z=0, so the inclusive 17x17 fill window adds no rim: iron bars
    /// exactly 15 in the y=78..83 band.
    #[test]
    fn building1_8_chars_resolve_to_the_jar_iron_bars_and_quartz() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_8_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_8 part and carried palette decode");
        assert_eq!(
            placements.len(),
            1010,
            "every non-space cell is a placement"
        );

        let bars: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:iron_bars")
            .collect();
        assert_eq!(bars.len(), 15, "the fifteen : cells resolve to iron bars");
        let mut cells: Vec<(usize, usize, usize)> =
            bars.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (10, 1, 6),
                (10, 2, 6),
                (10, 3, 6),
                (11, 1, 6),
                (11, 2, 6),
                (11, 3, 6),
                (12, 1, 6),
                (12, 2, 6),
                (12, 3, 6),
                (13, 1, 6),
                (13, 2, 6),
                (13, 3, 6),
                (14, 1, 6),
                (14, 2, 6),
                (14, 3, 6),
            ],
            "the fifteen : cells sit at x=10..14, dy=1..3, z=6"
        );
        assert!(
            bars[0].properties.is_empty(),
            "the : entry is plain minecraft:iron_bars"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:quartz_block"), 44, "44 Q quartz cells");
        assert_eq!(count("minecraft:glass"), 144, "144 a glass cells");
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");

        // Differential: building1_7 writes no iron bars with the same carried
        // palette, so the fifteen : cells are this part's alone.
        let building17 =
            decode_city_with_variants(BUILDING_1_7_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_7 part decodes");
        assert_eq!(
            building17
                .iter()
                .filter(|p| p.block == "minecraft:iron_bars")
                .count(),
            0,
            "the seventh building writes no iron bars"
        );
    }
}

/// The building1_9 slice: the ninth six-layer building part, the sibling of
/// `building1_1`..`building1_8`. It reuses the merged `BUILDING_1_5_PALETTE_JSON`
/// by alias (`X` infested stone bricks, `C` chest), so every shared palette
/// stays untouched and only the part bytes are new.
#[cfg(test)]
mod building1_9_tests {
    use super::*;

    /// The jar's `parts/building1_9.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived in
    /// `building19/gate.log` from the cached jar (sha `666cd25d…`).
    #[test]
    fn embedded_building1_9_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_1_9_PART_JSON).expect("jar building1_9 part parses"),
        )
        .expect("jar building1_9 part decodes");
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
        assert_eq!(cells, 1036, "the part has 1036 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 839, "839 stonebrick-variant cells");
        assert_eq!(census('a'), 144, "144 glass cells");
        assert_eq!(census('@'), 24, "24 frompalette cells");
        assert_eq!(census('X'), 7, "7 infested-stone-bricks cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census(':'), 6, "6 iron-bars cells");
        assert_eq!(census(' '), 500, "500 space cells");
    }

    /// The seven `X` cells resolve through the aliased building1_5 palette to
    /// infested stone bricks, and the one `C` cell to a chest. No `X` cell
    /// sits at local x=0 or z=0, so the inclusive 17x17 fill window adds no
    /// rim: exactly 7 in the y=84..89 band.
    #[test]
    fn building1_9_chars_resolve_to_the_jar_infested_stone_bricks_and_chest() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_1_9_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_9 part and aliased palette decode");
        assert_eq!(
            placements.len(),
            1036,
            "every non-space cell is a placement"
        );

        let infested: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:infested_stone_bricks")
            .collect();
        assert_eq!(
            infested.len(),
            7,
            "the seven X cells resolve to infested stone bricks"
        );
        let mut cells: Vec<(usize, usize, usize)> =
            infested.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (4, 0, 10),
                (5, 0, 11),
                (6, 0, 10),
                (8, 0, 10),
                (9, 0, 11),
                (9, 1, 10),
                (10, 0, 10),
            ],
            "the seven X cells sit at dy 0..1, away from local x=0 and z=0"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:chest"), 1, "the one C cell is a chest");
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");

        // Differential: building1_8 writes no infested stone bricks with the
        // same variant table, so the seven X cells are this part's alone.
        let building18 =
            decode_city_with_variants(BUILDING_1_8_PART_JSON, BUILDING_1_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building1_8 part decodes");
        assert_eq!(
            building18
                .iter()
                .filter(|p| p.block == "minecraft:infested_stone_bricks")
                .count(),
            0,
            "the eighth building writes no infested stone bricks"
        );
    }
}

/// The building2_1 slice: the first part of the second building family. Its
/// `$` char is the only one no carried palette declares; the jar's
/// `palettes/bricks_standard.json` declares it
/// `minecraft:smooth_stone_slab[type=double]`, so this slice carries one new
/// merged palette and leaves every shared palette untouched.
#[cfg(test)]
mod building2_1_tests {
    use super::*;

    /// The jar's `parts/building2_1.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `666cd25d…`) in `building21/gate.log`.
    #[test]
    fn embedded_building2_1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_2_1_PART_JSON).expect("jar building2_1 part parses"),
        )
        .expect("jar building2_1 part decodes");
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
        assert_eq!(cells, 960, "the part has 960 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 834, "834 stonebrick-variant cells");
        assert_eq!(census('a'), 80, "80 glass cells");
        assert_eq!(census('$'), 40, "40 double-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census(' '), 576, "576 space cells");
    }

    /// The forty `$` cells are the border ring of slice 0: ten at local x=0,
    /// ten at local z=0, no corner. The inclusive 17x17 fill window therefore
    /// counts 40 + 10 + 10 = 60, and (1,122,0) reads back as the double slab.
    #[test]
    fn building2_1_chars_resolve_to_the_jar_smooth_stone_slab() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_2_1_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building2_1 part and merged palette decode");
        assert_eq!(placements.len(), 960, "every non-space cell is a placement");

        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 40, "the forty $ cells resolve to double slabs");
        let mut cells: Vec<(usize, usize, usize)> =
            slabs.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (0, 0, 1),
                (0, 0, 2),
                (0, 0, 4),
                (0, 0, 5),
                (0, 0, 7),
                (0, 0, 8),
                (0, 0, 10),
                (0, 0, 11),
                (0, 0, 13),
                (0, 0, 14),
                (1, 0, 0),
                (1, 0, 15),
                (2, 0, 0),
                (2, 0, 15),
                (4, 0, 0),
                (4, 0, 15),
                (5, 0, 0),
                (5, 0, 15),
                (7, 0, 0),
                (7, 0, 15),
                (8, 0, 0),
                (8, 0, 15),
                (10, 0, 0),
                (10, 0, 15),
                (11, 0, 0),
                (11, 0, 15),
                (13, 0, 0),
                (13, 0, 15),
                (14, 0, 0),
                (14, 0, 15),
                (15, 0, 1),
                (15, 0, 2),
                (15, 0, 4),
                (15, 0, 5),
                (15, 0, 7),
                (15, 0, 8),
                (15, 0, 10),
                (15, 0, 11),
                (15, 0, 13),
                (15, 0, 14),
            ],
            "the forty $ cells are slice 0's border ring, no corner"
        );
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every $ entry keeps the jar type=double property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (10, 10), "ten rim cells on each axis");
        assert_eq!(
            cells.iter().filter(|c| c.0 == 0 && c.2 == 0).count(),
            0,
            "no corner is a $ cell, so no rim cell is counted twice"
        );
        assert_eq!(
            40 + rim_x + rim_z,
            60,
            "the inclusive 17x17 fill window counts exactly 60"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");
    }
}

/// The building2_2 slice: the second part of the second building family. Its
/// chars come from two palettes - `#`/`a`/`$`/`l` from `BUILDING_2_1_PALETTE_JSON`
/// and `F`/`1`/`C`/`T` from `BUILDING_1_5_PALETTE_JSON` - so this slice carries
/// one merged palette that declares each char once, every entry verbatim, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building2_2_tests {
    use super::*;

    /// The jar's `parts/building2_2.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `666cd25d…`) in `building22/gate.log`.
    #[test]
    fn embedded_building2_2_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_2_2_PART_JSON).expect("jar building2_2 part parses"),
        )
        .expect("jar building2_2 part decodes");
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
        assert_eq!(cells, 1014, "the part has 1,014 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 880, "880 stonebrick-variant cells");
        assert_eq!(census('a'), 80, "80 glass cells");
        assert_eq!(census('$'), 40, "40 double-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census('T'), 1, "1 torch cell");
        assert_eq!(census(' '), 522, "522 space cells");
    }

    /// The forty `$` cells are the border ring of slice 0: ten at local x=0,
    /// ten at local z=0, no corner. The inclusive 17x17 fill window therefore
    /// counts 40 + 10 + 10 = 60, and (1,134,0) reads back as the double slab.
    #[test]
    fn building2_2_chars_resolve_to_the_jar_smooth_stone_slab() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_2_2_PART_JSON, BUILDING_2_2_PALETTE_JSON, &variants)
                .expect("the embedded jar building2_2 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1014,
            "every non-space cell is a placement"
        );

        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 40, "the forty $ cells resolve to double slabs");
        let mut cells: Vec<(usize, usize, usize)> =
            slabs.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (0, 0, 1),
                (0, 0, 2),
                (0, 0, 4),
                (0, 0, 5),
                (0, 0, 7),
                (0, 0, 8),
                (0, 0, 10),
                (0, 0, 11),
                (0, 0, 13),
                (0, 0, 14),
                (1, 0, 0),
                (1, 0, 15),
                (2, 0, 0),
                (2, 0, 15),
                (4, 0, 0),
                (4, 0, 15),
                (5, 0, 0),
                (5, 0, 15),
                (7, 0, 0),
                (7, 0, 15),
                (8, 0, 0),
                (8, 0, 15),
                (10, 0, 0),
                (10, 0, 15),
                (11, 0, 0),
                (11, 0, 15),
                (13, 0, 0),
                (13, 0, 15),
                (14, 0, 0),
                (14, 0, 15),
                (15, 0, 1),
                (15, 0, 2),
                (15, 0, 4),
                (15, 0, 5),
                (15, 0, 7),
                (15, 0, 8),
                (15, 0, 10),
                (15, 0, 11),
                (15, 0, 13),
                (15, 0, 14),
            ],
            "the forty $ cells are slice 0's border ring, no corner"
        );
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every $ entry keeps the jar type=double property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (10, 10), "ten rim cells on each axis");
        assert_eq!(
            cells.iter().filter(|c| c.0 == 0 && c.2 == 0).count(),
            0,
            "no corner is a $ cell, so no rim cell is counted twice"
        );
        assert_eq!(
            40 + rim_x + rim_z,
            60,
            "the inclusive 17x17 fill window counts exactly 60"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 spawner cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T torch cell");
        assert_eq!(count("minecraft:chest"), 1, "1 C chest cell");
        let furniture = [
            "minecraft:furnace",
            "minecraft:crafting_table",
            "minecraft:brewing_stand",
            "minecraft:anvil",
            "minecraft:cauldron",
            "minecraft:enchanting_table",
            "minecraft:cobweb",
        ];
        assert_eq!(
            placements
                .iter()
                .filter(|p| furniture.contains(&p.block.as_str()))
                .count(),
            4,
            "every F cell resolves to one of the jar's weighted furniture blocks"
        );
    }

    /// Each source palette alone cannot decode the part: `F`/`1`/`C`/`T` are
    /// declared only by `BUILDING_1_5_PALETTE_JSON`, `$` only by
    /// `BUILDING_2_1_PALETTE_JSON`. The merged literal is their alias union,
    /// so neither half is redundant.
    #[test]
    fn building2_2_needs_both_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_2_2_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the F/1/C/T chars");
        assert!(
            err.contains("'F'") && err.contains("(8,1,2)"),
            "the first missing char is F at (8,1,2): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_2_2_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the $ char");
        assert!(
            err.contains("'$'") && err.contains("(1,0,0)"),
            "the first missing char is $ at (1,0,0): {err}"
        );
        assert!(
            decode_city_with_variants(BUILDING_2_2_PART_JSON, BUILDING_2_2_PALETTE_JSON, &variants)
                .is_ok(),
            "the merged palette decodes the part"
        );
    }
}

/// The building2_3 slice: the third part of the second building family. Its
/// chars come from two palettes - `#`/`a`/`$`/`l` from `BUILDING_2_1_PALETTE_JSON`
/// and `F`/`1`/`C`/`T`/`L` from `BUILDING_1_5_PALETTE_JSON` - so this slice carries
/// one merged palette that declares each char once, every entry verbatim, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building2_3_tests {
    use super::*;

    /// The jar's `parts/building2_3.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `666cd25d…`) in `building23/gate.log`.
    #[test]
    fn embedded_building2_3_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_2_3_PART_JSON).expect("jar building2_3 part parses"),
        )
        .expect("jar building2_3 part decodes");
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
        assert_eq!(cells, 1025, "the part has 1,025 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 886, "886 stonebrick-variant cells");
        assert_eq!(census('a'), 83, "83 glass cells");
        assert_eq!(census('$'), 40, "40 double-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('L'), 3, "3 bookshelf cells");
        assert_eq!(census('T'), 2, "2 torch cells");
        assert_eq!(census(' '), 511, "511 space cells");
    }

    /// The forty `$` cells are the border ring of slice 0: ten at local x=0,
    /// ten at local z=0, no corner. The inclusive 17x17 fill window therefore
    /// counts 40 + 10 + 10 = 60, and (1,146,0) reads back as the double slab.
    #[test]
    fn building2_3_chars_resolve_to_the_jar_smooth_stone_slab() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_2_3_PART_JSON, BUILDING_2_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building2_3 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1025,
            "every non-space cell is a placement"
        );

        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 40, "the forty $ cells resolve to double slabs");
        let mut cells: Vec<(usize, usize, usize)> =
            slabs.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert!(
            cells
                .iter()
                .all(|&(x, y, z)| y == 0 && (x == 0 || z == 0 || x == 15 || z == 15)),
            "every $ cell is on slice 0's border ring: {cells:?}"
        );
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every $ entry keeps the jar type=double property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (10, 10), "ten rim cells on each axis");
        assert_eq!(
            cells.iter().filter(|c| c.0 == 0 && c.2 == 0).count(),
            0,
            "no corner is a $ cell, so no rim cell is counted twice"
        );
        assert_eq!(
            40 + rim_x + rim_z,
            60,
            "the inclusive 17x17 fill window counts exactly 60"
        );
        assert!(
            cells.contains(&(1, 0, 0)),
            "(1,0,0) is a $ cell, so the in-game read-back at (1,146,0) hits the double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 spawner cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T torch cells");
        assert_eq!(count("minecraft:chest"), 1, "1 C chest cell");
        assert_eq!(count("minecraft:bookshelf"), 3, "3 L bookshelf cells");
        let furniture = [
            "minecraft:furnace",
            "minecraft:crafting_table",
            "minecraft:brewing_stand",
            "minecraft:anvil",
            "minecraft:cauldron",
            "minecraft:enchanting_table",
            "minecraft:cobweb",
        ];
        assert_eq!(
            placements
                .iter()
                .filter(|p| furniture.contains(&p.block.as_str()))
                .count(),
            2,
            "every F cell resolves to one of the jar's weighted furniture blocks"
        );
    }

    /// Each source palette alone cannot decode the part: `F`/`1`/`C`/`T`/`L`
    /// are declared only by `BUILDING_1_5_PALETTE_JSON`, `$` only by
    /// `BUILDING_2_1_PALETTE_JSON`. The merged literal is their alias union,
    /// so neither half is redundant.
    #[test]
    fn building2_3_needs_both_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_2_3_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the F/1/C/T/L chars");
        assert!(
            err.contains("'1'") && err.contains("(4,0,2)"),
            "the first missing char is 1 at (4,0,2): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_2_3_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the $ char");
        assert!(
            err.contains("'$'") && err.contains("(1,0,0)"),
            "the first missing char is $ at (1,0,0): {err}"
        );
        assert!(
            decode_city_with_variants(BUILDING_2_3_PART_JSON, BUILDING_2_3_PALETTE_JSON, &variants)
                .is_ok(),
            "the merged palette decodes the part"
        );
    }
}

/// The building2_4 slice: the fourth part of the second building family. Its
/// chars come from two palettes - `#`/`a`/`$`/`l` from `BUILDING_2_1_PALETTE_JSON`
/// and `*`/`:`/`1`/`F`/`T` from `BUILDING_1_5_PALETTE_JSON` - so this slice carries
/// one merged palette that declares each char once, every entry verbatim, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building2_4_tests {
    use super::*;

    /// The jar's `parts/building2_4.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `666cd25d…`) in `building24/gate.log`.
    #[test]
    fn embedded_building2_4_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_2_4_PART_JSON).expect("jar building2_4 part parses"),
        )
        .expect("jar building2_4 part decodes");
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
        assert_eq!(cells, 1009, "the part has 1,009 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 850, "850 stonebrick-variant cells");
        assert_eq!(census('a'), 80, "80 glass cells");
        assert_eq!(census('$'), 40, "40 double-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('*'), 2, "2 potted-cactus cells");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census(':'), 26, "26 iron-bar cells");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('T'), 1, "1 torch cell");
        assert_eq!(census(' '), 527, "527 space cells");
    }

    /// The forty `$` cells are the border ring of slice 0: ten at local x=0,
    /// ten at local z=0, no corner. The inclusive 17x17 fill window therefore
    /// counts 40 + 10 + 10 = 60, and (1,206,0) reads back as the double slab.
    #[test]
    fn building2_4_chars_resolve_to_the_jar_smooth_stone_slab() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_2_4_PART_JSON, BUILDING_2_4_PALETTE_JSON, &variants)
                .expect("the embedded jar building2_4 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1009,
            "every non-space cell is a placement"
        );

        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 40, "the forty $ cells resolve to double slabs");
        let mut cells: Vec<(usize, usize, usize)> =
            slabs.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert!(
            cells
                .iter()
                .all(|&(x, y, z)| y == 0 && (x == 0 || z == 0 || x == 15 || z == 15)),
            "every $ cell is on slice 0's border ring: {cells:?}"
        );
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every $ entry keeps the jar type=double property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (10, 10), "ten rim cells on each axis");
        assert_eq!(
            cells.iter().filter(|c| c.0 == 0 && c.2 == 0).count(),
            0,
            "no corner is a $ cell, so no rim cell is counted twice"
        );
        assert_eq!(
            40 + rim_x + rim_z,
            60,
            "the inclusive 17x17 fill window counts exactly 60"
        );
        assert!(
            cells.contains(&(1, 0, 0)),
            "(1,0,0) is a $ cell, so the in-game read-back at (1,206,0) hits the double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:ladder"), 6, "6 l ladder cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 spawner cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T torch cell");
        assert_eq!(count("minecraft:iron_bars"), 26, "26 : iron-bar cells");
        assert_eq!(
            count("minecraft:potted_cactus"),
            2,
            "2 * potted-cactus cells"
        );
        let furniture = [
            "minecraft:furnace",
            "minecraft:crafting_table",
            "minecraft:brewing_stand",
            "minecraft:anvil",
            "minecraft:cauldron",
            "minecraft:enchanting_table",
            "minecraft:cobweb",
        ];
        assert_eq!(
            placements
                .iter()
                .filter(|p| furniture.contains(&p.block.as_str()))
                .count(),
            2,
            "every F cell resolves to one of the jar's weighted furniture blocks"
        );
    }

    /// Each source palette alone cannot decode the part: `F`/`1`/`*`/`:`/`T`
    /// are declared only by `BUILDING_1_5_PALETTE_JSON`, `$` only by
    /// `BUILDING_2_1_PALETTE_JSON`. The merged literal is their alias union,
    /// so neither half is redundant.
    #[test]
    fn building2_4_needs_both_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_2_4_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the * / : / 1 / F / T chars");
        assert!(
            err.contains("'1'") && err.contains("(4,0,2)"),
            "the first missing char is 1 at (4,0,2): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_2_4_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the $ char");
        assert!(
            err.contains("'$'") && err.contains("(1,0,0)"),
            "the first missing char is $ at (1,0,0): {err}"
        );
        assert!(
            decode_city_with_variants(BUILDING_2_4_PART_JSON, BUILDING_2_4_PALETTE_JSON, &variants)
                .is_ok(),
            "the merged palette decodes the part"
        );
    }
}

/// The building3_1 slice: the first part of the third building family. Every
/// char is already carried - `#`/`a`/`l` by `BUILDING_2_1_PALETTE_JSON`, `T`
/// by `BUILDING_1_5_PALETTE_JSON` - so only the part bytes are new. The merged
/// palette declares each char once, every entry verbatim from the palette that
/// declares it, and leaves every shared palette untouched.
#[cfg(test)]
mod building3_1_tests {
    use super::*;

    /// The jar's `parts/building3_1.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `666cd25d…`) in `building31/gate.log`.
    #[test]
    fn embedded_building3_1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_3_1_PART_JSON).expect("jar building3_1 part parses"),
        )
        .expect("jar building3_1 part decodes");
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
        assert_eq!(cells, 925, "the part has 925 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 846, "846 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('T'), 1, "1 torch cell");
        assert_eq!(census(' '), 611, "611 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,218,9) reads back as the north-facing ladder.
    #[test]
    fn building3_1_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_3_1_PART_JSON, BUILDING_3_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building3_1 part and merged palette decode");
        assert_eq!(placements.len(), 925, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the in-game read-back at (7,218,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T torch cell");
    }

    /// `T` is declared only by `BUILDING_1_5_PALETTE_JSON`; the shared
    /// `#`/`a`/`l` entries are byte-identical in both source palettes.
    /// `BUILDING_2_1_PALETTE_JSON` alone therefore cannot decode the part.
    /// `BUILDING_1_5_PALETTE_JSON` alone happens to declare all four chars, so
    /// the merged literal is asserted to resolve exactly as it does - an
    /// honest one-sided differential, not a second fake Err.
    #[test]
    fn building3_1_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_3_1_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the T char");
        assert!(
            err.contains("'T'") && err.contains("(7,2,11)"),
            "the first missing char is T at (7,2,11): {err}"
        );

        let alone =
            decode_city_with_variants(BUILDING_3_1_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("building1_5's palette alone happens to declare all four chars");
        let merged =
            decode_city_with_variants(BUILDING_3_1_PART_JSON, BUILDING_3_1_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(alone.len(), merged.len(), "same placement count");
        assert!(
            alone.iter().zip(merged.iter()).all(|(a, m)| {
                (a.dx, a.dy, a.dz) == (m.dx, m.dy, m.dz)
                    && a.block == m.block
                    && a.properties == m.properties
            }),
            "every merged entry resolves exactly as its source palette entry"
        );

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}")
                && BUILDING_2_1_PALETTE_JSON
                    .contains("{\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}"),
            "the # / a / l entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ),
            "the T entry is copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
    }
}

/// The building3_2 slice: the second part of the third building family. Its
/// `#`/`a`/`l` chars are already carried by `BUILDING_2_1_PALETTE_JSON` and its
/// `:`/`1`/`F`/`T` by `BUILDING_1_5_PALETTE_JSON`, so only the part bytes are
/// new. The merged palette declares each char once, every entry verbatim from
/// the palette that declares it, and leaves every shared palette untouched.
#[cfg(test)]
mod building3_2_tests {
    use super::*;

    /// The jar's `parts/building3_2.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `f7dd1820…`) in `building32/gate.log`.
    #[test]
    fn embedded_building3_2_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_3_2_PART_JSON).expect("jar building3_2 part parses"),
        )
        .expect("jar building3_2 part decodes");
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
        assert_eq!(cells, 977, "the part has 977 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 877, "877 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census(':'), 18, "18 iron-bar cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census('F'), 1, "1 weighted-furniture cell");
        assert_eq!(census('T'), 1, "1 torch cell");
        assert_eq!(census(' '), 559, "559 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,230,9) reads back as the north-facing ladder.
    #[test]
    fn building3_2_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_3_2_PART_JSON, BUILDING_3_2_PALETTE_JSON, &variants)
                .expect("the embedded jar building3_2 part and merged palette decode");
        assert_eq!(placements.len(), 977, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the in-game read-back at (7,230,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T torch cell");
        assert_eq!(count("minecraft:iron_bars"), 18, "18 : iron-bar cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 spawner cells");
        assert_eq!(count("minecraft:glass"), 72, "72 a glass cells");
    }

    /// `:`/`1`/`F`/`T` are declared only by `BUILDING_1_5_PALETTE_JSON`; the
    /// shared `#`/`a`/`l` entries are byte-identical in both source palettes.
    /// `BUILDING_2_1_PALETTE_JSON` alone therefore cannot decode the part (the
    /// first missing char in scan order is `1` at (7,0,5)).
    /// `BUILDING_1_5_PALETTE_JSON` alone happens to declare all seven chars, so
    /// the merged literal is asserted to resolve exactly as it does - an
    /// honest one-sided differential, not a second fake Err.
    #[test]
    fn building3_2_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_3_2_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the :/1/F/T chars");
        assert!(
            err.contains("'1'") && err.contains("(7,0,5)"),
            "the first missing char is 1 at (7,0,5): {err}"
        );

        let alone =
            decode_city_with_variants(BUILDING_3_2_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("building1_5's palette alone happens to declare all seven chars");
        let merged =
            decode_city_with_variants(BUILDING_3_2_PART_JSON, BUILDING_3_2_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(alone.len(), merged.len(), "same placement count");
        assert!(
            alone.iter().zip(merged.iter()).all(|(a, m)| {
                (a.dx, a.dy, a.dz) == (m.dx, m.dy, m.dz)
                    && a.block == m.block
                    && a.properties == m.properties
            }),
            "every merged entry resolves exactly as its source palette entry"
        );

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}")
                && BUILDING_2_1_PALETTE_JSON
                    .contains("{\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}"),
            "the # / a / l entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ) && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}"),
            "the : / 1 / T entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
    }
}

/// The building3_3 slice: the third part of the third building family. Its
/// `#`/`a`/`l` chars are already carried by `BUILDING_2_1_PALETTE_JSON` and its
/// `F`/`L`/`T` by `BUILDING_1_5_PALETTE_JSON`, so only the part bytes are new.
/// The merged palette declares each char once, every entry verbatim from the
/// palette that declares it, and leaves every shared palette untouched.
#[cfg(test)]
mod building3_3_tests {
    use super::*;

    /// The jar's `parts/building3_3.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `f7dd1820…`) in `building33/gate.log`.
    #[test]
    fn embedded_building3_3_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_3_3_PART_JSON).expect("jar building3_3 part parses"),
        )
        .expect("jar building3_3 part decodes");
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
        assert_eq!(cells, 971, "the part has 971 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 882, "882 stonebrick-variant cells");
        assert_eq!(census('a'), 76, "76 glass cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census('L'), 1, "1 bookshelf cell");
        assert_eq!(census('T'), 2, "2 torch cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census(' '), 565, "565 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,182,9) reads back as the north-facing ladder.
    #[test]
    fn building3_3_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_3_3_PART_JSON, BUILDING_3_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building3_3 part and merged palette decode");
        assert_eq!(placements.len(), 971, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the in-game read-back at (7,182,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T torch cells");
        assert_eq!(count("minecraft:bookshelf"), 1, "1 L bookshelf cell");
        assert_eq!(count("minecraft:glass"), 76, "76 a glass cells");
    }

    /// `F`/`L`/`T` are declared only by `BUILDING_1_5_PALETTE_JSON`; the
    /// shared `#`/`a`/`l` entries are byte-identical in both source palettes.
    /// `BUILDING_2_1_PALETTE_JSON` alone therefore cannot decode the part (the
    /// first missing char in scan order is `F` at (4,1,2)).
    /// `BUILDING_1_5_PALETTE_JSON` alone happens to declare all six chars, so
    /// the merged literal is asserted to resolve exactly as it does - an
    /// honest one-sided differential, not a second fake Err.
    #[test]
    fn building3_3_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_3_3_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the F/L/T chars");
        assert!(
            err.contains("'F'") && err.contains("(4,1,2)"),
            "the first missing char is F at (4,1,2): {err}"
        );

        let alone =
            decode_city_with_variants(BUILDING_3_3_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect("building1_5's palette alone happens to declare all six chars");
        let merged =
            decode_city_with_variants(BUILDING_3_3_PART_JSON, BUILDING_3_3_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(alone.len(), merged.len(), "same placement count");
        assert!(
            alone.iter().zip(merged.iter()).all(|(a, m)| {
                (a.dx, a.dy, a.dz) == (m.dx, m.dy, m.dz)
                    && a.block == m.block
                    && a.properties == m.properties
            }),
            "every merged entry resolves exactly as its source palette entry"
        );

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}")
                && BUILDING_2_1_PALETTE_JSON
                    .contains("{\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}"),
            "the # / a / l entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ) && BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}")
                && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"F\", \"blocks\": ["),
            "the F / L / T entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
    }
}

/// The building3_4 slice: the fourth and last part of the third building
/// family. Its `#`/`a`/`l` chars are already carried by
/// `BUILDING_2_1_PALETTE_JSON`, its `1`/`C`/`F`/`T` by
/// `BUILDING_1_5_PALETTE_JSON`, and its `%` is copied verbatim from the jar's
/// `palettes/common.json` (a weighted cobweb/air entry no carried palette
/// declares). The merged palette declares each char once, every entry
/// verbatim from the palette that declares it, and leaves every shared
/// palette untouched.
#[cfg(test)]
mod building3_4_tests {
    use super::*;

    /// The jar's `parts/building3_4.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `de687789…`) in `building34/gate.log`.
    #[test]
    fn embedded_building3_4_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_3_4_PART_JSON).expect("jar building3_4 part parses"),
        )
        .expect("jar building3_4 part decodes");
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
        assert_eq!(cells, 992, "the part has 992 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 903, "903 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census('1'), 2, "2 spawner cells");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census('T'), 2, "2 torch cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('%'), 4, "4 weighted cobweb cells");
        assert_eq!(census(' '), 544, "544 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,194,9) reads back as the north-facing ladder.
    #[test]
    fn building3_4_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_3_4_PART_JSON, BUILDING_3_4_PALETTE_JSON, &variants)
                .expect("the embedded jar building3_4 part and merged palette decode");
        assert_eq!(placements.len(), 992, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the in-game read-back at (7,194,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T torch cells");
        assert_eq!(count("minecraft:glass"), 72, "72 a glass cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 spawner cells");
        assert_eq!(count("minecraft:chest"), 1, "1 C chest cell");
    }

    /// `1`/`C`/`F`/`T` are declared only by `BUILDING_1_5_PALETTE_JSON`, and
    /// `%` by neither carried palette (only the jar's `common.json` declares
    /// it); the shared `#`/`a`/`l` entries are byte-identical in both source
    /// palettes. This part therefore has a **two-sided** differential:
    /// `BUILDING_2_1_PALETTE_JSON` alone fails on `1` at (12,0,5), and
    /// `BUILDING_1_5_PALETTE_JSON` alone fails on `%` at (13,3,6) - neither
    /// single palette can decode it. The merged literal is asserted to
    /// resolve every entry as its source palette does.
    #[test]
    fn building3_4_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_3_4_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the 1/C/F/T chars");
        assert!(
            err.contains("'1'") && err.contains("(12,0,5)"),
            "the first missing char is 1 at (12,0,5): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_3_4_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the % char");
        assert!(
            err.contains("'%'") && err.contains("(13,3,6)"),
            "the first missing char is % at (13,3,6): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_3_4_PART_JSON, BUILDING_3_4_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 992, "the merged palette resolves every cell");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}")
                && BUILDING_2_1_PALETTE_JSON
                    .contains("{\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}"),
            "the # / a / l entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ) && BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}"),
            "the 1 / C / T entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        assert!(
            BUILDING_3_4_PALETTE_JSON.contains(
                "{\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}"
            ),
            "the % entry is copied verbatim from the jar's common.json"
        );
    }
}

/// The building4_1 slice: the first part of the fourth building family. Its
/// `#`/`a` chars are carried by `BUILDING_2_1_PALETTE_JSON`, its
/// `1`/`C`/`F`/`T`/`:`/`*` by `BUILDING_1_5_PALETTE_JSON`, its `S` by
/// `STREET_PALETTE_JSON`, and its `c`/`d` are the jar's
/// `palettes/default.json` entries (stone-brick stairs, south/bottom and
/// north/top) no carried palette declares. The merged palette declares each
/// char once, every entry verbatim from the palette that declares it, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building4_1_tests {
    use super::*;

    /// The jar's `parts/building4_1.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `71ae1ecc…`) in `building41/gate.log`.
    #[test]
    fn embedded_building4_1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_4_1_PART_JSON).expect("jar building4_1 part parses"),
        )
        .expect("jar building4_1 part decodes");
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
        assert_eq!(cells, 1012, "the part has 1012 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 741, "741 stonebrick-variant cells");
        assert_eq!(census('a'), 120, "120 glass cells");
        assert_eq!(census('S'), 115, "115 double-slab cells");
        assert_eq!(census('c'), 12, "12 bottom/south stone-brick stair cells");
        assert_eq!(census('d'), 6, "6 top/north stone-brick stair cells");
        assert_eq!(census(':'), 11, "11 iron-bar cells");
        assert_eq!(census('*'), 2, "2 potted-cactus cells");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('1'), 1, "1 spawner cell");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census('T'), 1, "1 torch cell");
        assert_eq!(census(' '), 524, "524 space cells");
    }

    /// The twelve `c` cells are south/bottom/straight stone-brick stairs and
    /// the six `d` cells north/top/straight ones; no stair cell sits at local
    /// x=0 or z=0, so the inclusive 17x17 fill window counts exactly 18.
    /// (10,91,13) and (10,92,9) are the in-game read-back cells.
    #[test]
    fn building4_1_chars_resolve_to_the_jar_stair_properties() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_4_1_PART_JSON, BUILDING_4_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building4_1 part and merged palette decode");
        assert_eq!(
            placements.len(),
            1012,
            "every non-space cell is a placement"
        );

        let stairs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:stone_brick_stairs")
            .collect();
        assert_eq!(stairs.len(), 18, "the 12 c + 6 d cells resolve to stairs");

        let bottom: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "south".to_string()),
                        ("half".to_string(), "bottom".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            bottom,
            vec![
                (10, 0, 13),
                (11, 0, 13),
                (10, 1, 8),
                (11, 1, 8),
                (10, 2, 9),
                (11, 2, 9),
                (10, 3, 10),
                (11, 3, 10),
                (10, 4, 11),
                (11, 4, 11),
                (10, 5, 12),
                (11, 5, 12)
            ],
            "the twelve c cells are the south/bottom/straight stairs"
        );
        let top: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "north".to_string()),
                        ("half".to_string(), "top".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            top,
            vec![
                (10, 1, 9),
                (11, 1, 9),
                (10, 2, 10),
                (11, 2, 10),
                (10, 3, 11),
                (11, 3, 11)
            ],
            "the six d cells are the north/top/straight stairs"
        );

        let rim_x = stairs.iter().filter(|p| p.dx == 0).count();
        let rim_z = stairs.iter().filter(|p| p.dz == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no stair cell sits on the rim");
        assert_eq!(
            18 + rim_x + rim_z,
            18,
            "the inclusive 17x17 fill window counts exactly 18"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 0, 13)),
            "(10,0,13) is a c stair, so the read-back at (10,91,13) hits it"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 1, 9)),
            "(10,1,9) is a d stair, so the read-back at (10,92,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 120, "120 a glass cells");
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            115,
            "115 S double-slab cells"
        );
        assert_eq!(count("minecraft:iron_bars"), 11, "11 : iron-bar cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T torch cell");
        assert_eq!(count("minecraft:spawner"), 1, "1 1 spawner cell");
        assert_eq!(count("minecraft:chest"), 1, "1 C chest cell");
        assert_eq!(
            count("minecraft:potted_cactus"),
            2,
            "2 * potted-cactus cells"
        );
    }

    /// `#`/`a` are declared only by `BUILDING_2_1_PALETTE_JSON`, `S` only by
    /// `STREET_PALETTE_JSON`, and `c`/`d` by neither carried palette (only the
    /// jar's `default.json` declares them). This part therefore has a
    /// **two-sided** differential: the first palette alone fails on `S` at
    /// (1,0,0), the street palette alone fails on `#` at (0,0,0) - neither
    /// single palette can decode it. The merged literal is asserted to
    /// resolve every entry as its source palette does.
    #[test]
    fn building4_1_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_4_1_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the S/c/d chars");
        assert!(
            err.contains("'S'") && err.contains("(1,0,0)"),
            "the first missing char is S at (1,0,0): {err}"
        );
        let err = decode_city_with_variants(BUILDING_4_1_PART_JSON, STREET_PALETTE_JSON, &variants)
            .expect_err("the street palette alone lacks the # char");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_4_1_PART_JSON, BUILDING_4_1_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 1012, "the merged palette resolves every cell");

        let palette = parse_json(BUILDING_4_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 11, "one entry per non-space char");
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}"),
            "the # / a entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ) && BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"*\", \"block\": \"minecraft:potted_cactus\"}"),
            "the 1 / C / T / : / * entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        let street = parse_json(STREET_PALETTE_JSON).expect("the carried street palette parses");
        let street_entries = street
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the street palette has a palette array");
        let street_s = street_entries
            .iter()
            .find(|e| e.get("char").and_then(Json::as_str) == Some("S"))
            .expect("STREET_PALETTE_JSON declares S");
        assert_eq!(
            street_s.get("block").and_then(Json::as_str),
            Some("minecraft:smooth_stone_slab[type=double]"),
            "the S entry is the carried street palette's"
        );
        assert!(
            BUILDING_4_1_PALETTE_JSON.contains(
                "{\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}"
            ) && BUILDING_4_1_PALETTE_JSON.contains(
                "{\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}"
            ),
            "the c / d entries are the jar default.json entries verbatim"
        );
    }
}

/// The building4_2 slice: the second part of the fourth building family. Its
/// `#`/`a` chars are carried by `BUILDING_2_1_PALETTE_JSON`, its
/// `1`/`C`/`F`/`T`/`:` by `BUILDING_1_5_PALETTE_JSON`, its `S` by
/// `STREET_PALETTE_JSON`, and its `c`/`d` are the jar's
/// `palettes/default.json` entries (stone-brick stairs, south/bottom and
/// north/top) no carried palette declares. The merged palette declares each
/// char once, every entry verbatim from the palette that declares it, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building4_2_tests {
    use super::*;

    /// The jar's `parts/building4_2.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `4ad3449e…`) in `building42/gate.log`.
    #[test]
    fn embedded_building4_2_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_4_2_PART_JSON).expect("jar building4_2 part parses"),
        )
        .expect("jar building4_2 part decodes");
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
        assert_eq!(cells, 993, "the part has 993 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 719, "719 stonebrick-variant cells");
        assert_eq!(census('a'), 128, "128 glass cells");
        assert_eq!(census('S'), 112, "112 double-slab cells");
        assert_eq!(census('c'), 12, "12 bottom/south stone-brick stair cells");
        assert_eq!(census('d'), 6, "6 top/north stone-brick stair cells");
        assert_eq!(census(':'), 8, "8 iron-bar cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census('T'), 2, "2 torch cells");
        assert_eq!(census('1'), 1, "1 spawner cell");
        assert_eq!(census('C'), 1, "1 chest cell");
        assert_eq!(census(' '), 543, "543 space cells");
    }

    /// The twelve `c` cells are south/bottom/straight stone-brick stairs and
    /// the six `d` cells north/top/straight ones; no stair cell sits at local
    /// x=0 or z=0, so the inclusive 17x17 fill window counts exactly 18.
    /// (10,158,13) and (10,159,9) are the in-game read-back cells.
    #[test]
    fn building4_2_chars_resolve_to_the_jar_stair_properties() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_4_2_PART_JSON, BUILDING_4_2_PALETTE_JSON, &variants)
                .expect("the embedded jar building4_2 part and merged palette decode");
        assert_eq!(placements.len(), 993, "every non-space cell is a placement");

        let stairs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:stone_brick_stairs")
            .collect();
        assert_eq!(stairs.len(), 18, "the 12 c + 6 d cells resolve to stairs");

        let bottom: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "south".to_string()),
                        ("half".to_string(), "bottom".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            bottom,
            vec![
                (10, 0, 13),
                (11, 0, 13),
                (10, 1, 8),
                (11, 1, 8),
                (10, 2, 9),
                (11, 2, 9),
                (10, 3, 10),
                (11, 3, 10),
                (10, 4, 11),
                (11, 4, 11),
                (10, 5, 12),
                (11, 5, 12)
            ],
            "the twelve c cells are the south/bottom/straight stairs"
        );
        let top: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "north".to_string()),
                        ("half".to_string(), "top".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            top,
            vec![
                (10, 1, 9),
                (11, 1, 9),
                (10, 2, 10),
                (11, 2, 10),
                (10, 3, 11),
                (11, 3, 11)
            ],
            "the six d cells are the north/top/straight stairs"
        );

        let rim_x = stairs.iter().filter(|p| p.dx == 0).count();
        let rim_z = stairs.iter().filter(|p| p.dz == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no stair cell sits on the rim");
        assert_eq!(
            18 + rim_x + rim_z,
            18,
            "the inclusive 17x17 fill window counts exactly 18"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 0, 13)),
            "(10,0,13) is a c stair, so the read-back at (10,158,13) hits it"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 1, 9)),
            "(10,1,9) is a d stair, so the read-back at (10,159,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 128, "128 a glass cells");
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            112,
            "112 S double-slab cells"
        );
        assert_eq!(count("minecraft:iron_bars"), 8, "8 : iron-bar cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T torch cells");
        assert_eq!(count("minecraft:spawner"), 1, "1 1 spawner cell");
        assert_eq!(count("minecraft:chest"), 1, "1 C chest cell");
    }

    /// `#`/`a` are declared only by `BUILDING_2_1_PALETTE_JSON`, `S` only by
    /// `STREET_PALETTE_JSON`, and `c`/`d` by neither carried palette (only the
    /// jar's `default.json` declares them). This part therefore has a
    /// **two-sided** differential: the first palette alone fails on `S` at
    /// (1,0,0), the street palette alone fails on `#` at (0,0,0) - neither
    /// single palette can decode it. The merged literal is asserted to
    /// resolve every entry as its source palette does.
    #[test]
    fn building4_2_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_4_2_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the S/c/d chars");
        assert!(
            err.contains("'S'") && err.contains("(1,0,0)"),
            "the first missing char is S at (1,0,0): {err}"
        );
        let err = decode_city_with_variants(BUILDING_4_2_PART_JSON, STREET_PALETTE_JSON, &variants)
            .expect_err("the street palette alone lacks the # char");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_4_2_PART_JSON, BUILDING_4_2_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 993, "the merged palette resolves every cell");

        let palette = parse_json(BUILDING_4_2_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 10, "one entry per non-space char");
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}"),
            "the # / a entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains(
                "{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}"
            ) && BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \"1\", \"block\": \"minecraft:spawner\", \"mob\": \"easymobs\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}"),
            "the 1 / C / T / : entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        let street = parse_json(STREET_PALETTE_JSON).expect("the carried street palette parses");
        let street_entries = street
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the street palette has a palette array");
        let street_s = street_entries
            .iter()
            .find(|e| e.get("char").and_then(Json::as_str) == Some("S"))
            .expect("STREET_PALETTE_JSON declares S");
        assert_eq!(
            street_s.get("block").and_then(Json::as_str),
            Some("minecraft:smooth_stone_slab[type=double]"),
            "the S entry is the carried street palette's"
        );
        assert!(
            BUILDING_4_2_PALETTE_JSON.contains(
                "{\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}"
            ) && BUILDING_4_2_PALETTE_JSON.contains(
                "{\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}"
            ),
            "the c / d entries are the jar default.json entries verbatim"
        );
    }
}

/// The forty-third decoded part, `parts/building4_3.json` from the cached jar
/// (2,618 B, sha256 `155bf779…`), embedded byte-identically in
/// `BUILDING_4_3_PART_JSON`. Its `#`/`a` chars are carried by
/// `BUILDING_2_1_PALETTE_JSON`, its `F`/`:` by `BUILDING_1_5_PALETTE_JSON`, its
/// `S` by `STREET_PALETTE_JSON`, and its `Q`/`c`/`d` are the jar's
/// `palettes/default.json` entries (quartz block; stone-brick stairs,
/// south/bottom and north/top) no carried palette declares. The merged palette
/// declares each char once, every entry verbatim from the palette that declares
/// it, and leaves every shared palette untouched.
#[cfg(test)]
mod building4_3_tests {
    use super::*;

    /// The jar's `parts/building4_3.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `155bf779…`) in `building43/gate.log`.
    #[test]
    fn embedded_building4_3_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_4_3_PART_JSON).expect("jar building4_3 part parses"),
        )
        .expect("jar building4_3 part decodes");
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
        assert_eq!(cells, 992, "the part has 992 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 706, "706 stonebrick-variant cells");
        assert_eq!(census('a'), 120, "120 glass cells");
        assert_eq!(census('S'), 112, "112 double-slab cells");
        assert_eq!(census('Q'), 24, "24 quartz-block cells");
        assert_eq!(census('c'), 12, "12 bottom/south stone-brick stair cells");
        assert_eq!(census('d'), 6, "6 top/north stone-brick stair cells");
        assert_eq!(census(':'), 8, "8 iron-bar cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census(' '), 544, "544 space cells");
    }

    /// The twelve `c` cells are south/bottom/straight stone-brick stairs and
    /// the six `d` cells north/top/straight ones; no stair cell sits at local
    /// x=0 or z=0, so the inclusive 17x17 fill window counts exactly 18.
    /// (10,171,13) and (10,172,9) are the in-game read-back cells.
    #[test]
    fn building4_3_chars_resolve_to_the_jar_stair_properties() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_4_3_PART_JSON, BUILDING_4_3_PALETTE_JSON, &variants)
                .expect("the embedded jar building4_3 part and merged palette decode");
        assert_eq!(placements.len(), 992, "every non-space cell is a placement");

        let stairs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:stone_brick_stairs")
            .collect();
        assert_eq!(stairs.len(), 18, "the 12 c + 6 d cells resolve to stairs");

        let bottom: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "south".to_string()),
                        ("half".to_string(), "bottom".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            bottom,
            vec![
                (10, 0, 13),
                (11, 0, 13),
                (10, 1, 8),
                (11, 1, 8),
                (10, 2, 9),
                (11, 2, 9),
                (10, 3, 10),
                (11, 3, 10),
                (10, 4, 11),
                (11, 4, 11),
                (10, 5, 12),
                (11, 5, 12)
            ],
            "the twelve c cells are the south/bottom/straight stairs"
        );
        let top: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "north".to_string()),
                        ("half".to_string(), "top".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            top,
            vec![
                (10, 1, 9),
                (11, 1, 9),
                (10, 2, 10),
                (11, 2, 10),
                (10, 3, 11),
                (11, 3, 11)
            ],
            "the six d cells are the north/top/straight stairs"
        );

        let rim_x = stairs.iter().filter(|p| p.dx == 0).count();
        let rim_z = stairs.iter().filter(|p| p.dz == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no stair cell sits on the rim");
        assert_eq!(
            18 + rim_x + rim_z,
            18,
            "the inclusive 17x17 fill window counts exactly 18"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 0, 13)),
            "(10,0,13) is a c stair, so the read-back at (10,171,13) hits it"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 1, 9)),
            "(10,1,9) is a d stair, so the read-back at (10,172,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 120, "120 a glass cells");
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            112,
            "112 S double-slab cells"
        );
        assert_eq!(count("minecraft:quartz_block"), 24, "24 Q quartz cells");
        assert_eq!(count("minecraft:iron_bars"), 8, "8 : iron-bar cells");
    }

    /// `#`/`a` are declared only by `BUILDING_2_1_PALETTE_JSON` and `S` only by
    /// `STREET_PALETTE_JSON` (neither carried palette declares `Q`/`c`/`d`; only
    /// the jar's `default.json` does). This part therefore has a **two-sided**
    /// differential: the first palette alone fails on `S` at (1,0,0), the
    /// street palette alone fails on `#` at (0,0,0) - neither single palette
    /// can decode it. The merged literal is asserted to resolve every entry as
    /// its source palette does.
    #[test]
    fn building4_3_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_4_3_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the S/Q/c/d chars");
        assert!(
            err.contains("'S'") && err.contains("(1,0,0)"),
            "the first missing char is S at (1,0,0): {err}"
        );
        let err = decode_city_with_variants(BUILDING_4_3_PART_JSON, STREET_PALETTE_JSON, &variants)
            .expect_err("the street palette alone lacks the # char");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_4_3_PART_JSON, BUILDING_4_3_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 992, "the merged palette resolves every cell");

        let palette = parse_json(BUILDING_4_3_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 8, "one entry per non-space char");
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}"),
            "the # / a entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}")
                && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"F\", \"blocks\": ["),
            "the F / : entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        let street = parse_json(STREET_PALETTE_JSON).expect("the carried street palette parses");
        let street_entries = street
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the street palette has a palette array");
        let street_s = street_entries
            .iter()
            .find(|e| e.get("char").and_then(Json::as_str) == Some("S"))
            .expect("STREET_PALETTE_JSON declares S");
        assert_eq!(
            street_s.get("block").and_then(Json::as_str),
            Some("minecraft:smooth_stone_slab[type=double]"),
            "the S entry is the carried street palette's"
        );
        assert!(
            BUILDING_4_3_PALETTE_JSON.contains(
                "{\"char\": \"Q\", \"block\": \"minecraft:quartz_block\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_4_3_PALETTE_JSON.contains(
                "{\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}"
            ) && BUILDING_4_3_PALETTE_JSON.contains(
                "{\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}"
            ),
            "the Q / c / d entries are the jar default.json entries verbatim"
        );
    }
}

/// The forty-fourth decoded part, `parts/building4_4.json` from the cached jar
/// (2,618 B, sha256 `e9ea73e1…`), embedded byte-identically in
/// `BUILDING_4_4_PART_JSON`. Its `#`/`a` chars are carried by
/// `BUILDING_2_1_PALETTE_JSON`, its `F`/`:`/`T` by `BUILDING_1_5_PALETTE_JSON`,
/// its `S` by `STREET_PALETTE_JSON`, and its `c`/`d` are the jar's
/// `palettes/default.json` entries (stone-brick stairs, south/bottom and
/// north/top) no carried palette declares. The merged palette declares each
/// char once, every entry verbatim from the palette that declares it, and
/// leaves every shared palette untouched.
#[cfg(test)]
mod building4_4_tests {
    use super::*;

    /// The jar's `parts/building4_4.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `e9ea73e1…`) in `building44/gate.log`.
    #[test]
    fn embedded_building4_4_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_4_4_PART_JSON).expect("jar building4_4 part parses"),
        )
        .expect("jar building4_4 part decodes");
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
        assert_eq!(cells, 998, "the part has 998 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 707, "707 stonebrick-variant cells");
        assert_eq!(census('a'), 120, "120 glass cells");
        assert_eq!(census('S'), 112, "112 double-slab cells");
        assert_eq!(census(':'), 38, "38 iron-bar cells");
        assert_eq!(census('c'), 12, "12 bottom/south stone-brick stair cells");
        assert_eq!(census('d'), 6, "6 top/north stone-brick stair cells");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('T'), 1, "1 wall-torch cell");
        assert_eq!(census(' '), 538, "538 space cells");
    }

    /// The twelve `c` cells are south/bottom/straight stone-brick stairs and
    /// the six `d` cells north/top/straight ones; no stair cell sits at local
    /// x=0 or z=0, so the inclusive 17x17 fill window counts exactly 18.
    /// (10,0,13) and (10,1,9) are the in-game read-back cells.
    #[test]
    fn building4_4_chars_resolve_to_the_jar_stair_properties() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_4_4_PART_JSON, BUILDING_4_4_PALETTE_JSON, &variants)
                .expect("the embedded jar building4_4 part and merged palette decode");
        assert_eq!(placements.len(), 998, "every non-space cell is a placement");

        let stairs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:stone_brick_stairs")
            .collect();
        assert_eq!(stairs.len(), 18, "the 12 c + 6 d cells resolve to stairs");

        let bottom: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "south".to_string()),
                        ("half".to_string(), "bottom".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            bottom,
            vec![
                (10, 0, 13),
                (11, 0, 13),
                (10, 1, 8),
                (11, 1, 8),
                (10, 2, 9),
                (11, 2, 9),
                (10, 3, 10),
                (11, 3, 10),
                (10, 4, 11),
                (11, 4, 11),
                (10, 5, 12),
                (11, 5, 12)
            ],
            "the twelve c cells are the south/bottom/straight stairs"
        );
        let top: Vec<(usize, usize, usize)> = stairs
            .iter()
            .filter(|p| {
                p.properties
                    == vec![
                        ("facing".to_string(), "north".to_string()),
                        ("half".to_string(), "top".to_string()),
                        ("shape".to_string(), "straight".to_string()),
                    ]
            })
            .map(|p| (p.dx, p.dy, p.dz))
            .collect();
        assert_eq!(
            top,
            vec![
                (10, 1, 9),
                (11, 1, 9),
                (10, 2, 10),
                (11, 2, 10),
                (10, 3, 11),
                (11, 3, 11)
            ],
            "the six d cells are the north/top/straight stairs"
        );

        let rim_x = stairs.iter().filter(|p| p.dx == 0).count();
        let rim_z = stairs.iter().filter(|p| p.dz == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no stair cell sits on the rim");
        assert_eq!(
            18 + rim_x + rim_z,
            18,
            "the inclusive 17x17 fill window counts exactly 18"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 0, 13)),
            "(10,0,13) is a c stair, so the read-back at (10,0,13) hits it"
        );
        assert!(
            stairs.iter().any(|p| (p.dx, p.dy, p.dz) == (10, 1, 9)),
            "(10,1,9) is a d stair, so the read-back at (10,1,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 120, "120 a glass cells");
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            112,
            "112 S double-slab cells"
        );
        assert_eq!(count("minecraft:iron_bars"), 38, "38 : iron-bar cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "1 T wall-torch cell");
    }

    /// `#`/`a` are declared only by `BUILDING_2_1_PALETTE_JSON` and `S` only by
    /// `STREET_PALETTE_JSON` (neither carried palette declares `c`/`d`; only
    /// the jar's `default.json` does). This part therefore has a **two-sided**
    /// differential: the first palette alone fails on `S` at (1,0,0), the
    /// street palette alone fails on `#` at (0,0,0) - neither single palette
    /// can decode it. The merged literal is asserted to resolve every entry as
    /// its source palette does.
    #[test]
    fn building4_4_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_4_4_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the S/c/d chars");
        assert!(
            err.contains("'S'") && err.contains("(1,0,0)"),
            "the first missing char is S at (1,0,0): {err}"
        );
        let err = decode_city_with_variants(BUILDING_4_4_PART_JSON, STREET_PALETTE_JSON, &variants)
            .expect_err("the street palette alone lacks the # char");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_4_4_PART_JSON, BUILDING_4_4_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 998, "the merged palette resolves every cell");

        let palette = parse_json(BUILDING_4_4_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 8, "one entry per non-space char");
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}"),
            "the # / a entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON
                .contains("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}")
                && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"F\", \"blocks\": ["),
            "the F / : entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        let street = parse_json(STREET_PALETTE_JSON).expect("the carried street palette parses");
        let street_entries = street
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the street palette has a palette array");
        let street_s = street_entries
            .iter()
            .find(|e| e.get("char").and_then(Json::as_str) == Some("S"))
            .expect("STREET_PALETTE_JSON declares S");
        assert_eq!(
            street_s.get("block").and_then(Json::as_str),
            Some("minecraft:smooth_stone_slab[type=double]"),
            "the S entry is the carried street palette's"
        );
        assert!(
            BUILDING_4_4_PALETTE_JSON.contains(
                "{\"char\": \"c\", \"block\": \"minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]\"}"
            ) && BUILDING_4_4_PALETTE_JSON.contains(
                "{\"char\": \"d\", \"block\": \"minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]\"}"
            ),
            "the c / d entries are the jar default.json entries verbatim"
        );
    }
}

/// The forty-fifth decoded part, `parts/building5_1.json` from the cached jar
/// (2,618 B, sha256 `3d6162b3…`), embedded byte-identically in
/// `BUILDING_5_1_PART_JSON`. Its `#`/`a`/`l` chars are carried by
/// `BUILDING_2_1_PALETTE_JSON`, its `D`/`F`/`L`/`T` by
/// `BUILDING_1_5_PALETTE_JSON`, its `=`/`_` are the jar's
/// `palettes/default.json` entries (bottom smooth-stone slabs), and its
/// `K`/`-`/`.` are the jar's `palettes/common.json` entries (weighted
/// poppy/dandelion, oak pressure plate, oak fence) no carried palette
/// declares. The merged palette declares each char once, every entry
/// verbatim from the palette that declares it, and leaves every shared
/// palette untouched.
#[cfg(test)]
mod building5_1_tests {
    use super::*;

    /// The jar's `parts/building5_1.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `3d6162b3…`) in `building51/gate.log`.
    #[test]
    fn embedded_building5_1_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_5_1_PART_JSON).expect("jar building5_1 part parses"),
        )
        .expect("jar building5_1 part decodes");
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
        assert_eq!(cells, 876, "the part has 876 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 724, "724 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census('='), 24, "24 bottom-slab cells");
        assert_eq!(census('_'), 24, "24 bottom-slab cells");
        assert_eq!(census('D'), 6, "6 dirt cells");
        assert_eq!(census('K'), 6, "6 weighted-flower cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('L'), 4, "4 bookshelf cells");
        assert_eq!(census('T'), 4, "4 wall-torch cells");
        assert_eq!(census('F'), 2, "2 weighted-furniture cells");
        assert_eq!(census('-'), 2, "2 pressure-plate cells");
        assert_eq!(census('.'), 2, "2 fence cells");
        assert_eq!(census(' '), 660, "660 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,110,9)/(7,115,9) read back as the north-facing ladder.
    #[test]
    fn building5_1_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_5_1_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building5_1 part and merged palette decode");
        assert_eq!(placements.len(), 876, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the in-game read-back at (7,110,9) hits it"
        );
        assert!(
            cells.contains(&(7, 5, 9)),
            "(7,5,9) is a ladder cell, so the in-game read-back at (7,115,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            48,
            "the 24 = + 24 _ cells are bottom smooth-stone slabs"
        );
        assert_eq!(count("minecraft:glass"), 72, "72 a glass cells");
        assert_eq!(count("minecraft:dirt"), 6, "6 D dirt cells");
        assert_eq!(count("minecraft:bookshelf"), 4, "4 L bookshelf cells");
        assert_eq!(count("minecraft:wall_torch"), 4, "4 T torch cells");
        assert_eq!(
            count("minecraft:oak_pressure_plate"),
            2,
            "2 - pressure-plate cells"
        );
        assert_eq!(count("minecraft:oak_fence"), 2, "2 . fence cells");

        let at = |dx: usize, dy: usize, dz: usize| {
            placements
                .iter()
                .find(|p| (p.dx, p.dy, p.dz) == (dx, dy, dz))
                .expect("cell present")
                .block
                .as_str()
        };
        let furniture = [
            "minecraft:furnace",
            "minecraft:crafting_table",
            "minecraft:brewing_stand",
            "minecraft:anvil",
            "minecraft:cauldron",
            "minecraft:enchanting_table",
            "minecraft:cobweb",
        ];
        for (x, z) in [(1, 7), (1, 8)] {
            assert!(
                furniture.contains(&at(x, 1, z)),
                "the F at ({x},1,{z}) resolves to one of the weighted furniture blocks"
            );
        }
        let flowers = ["minecraft:poppy", "minecraft:dandelion"];
        for (x, z) in [(2, 2), (13, 2), (2, 3), (13, 3), (2, 4), (13, 4)] {
            assert!(
                flowers.contains(&at(x, 2, z)),
                "the K at ({x},2,{z}) resolves to one of the weighted flowers"
            );
        }
    }

    /// `_`/`=` are declared only by the jar's `default.json` (and `_` by
    /// `RAILS_DOWN1_PALETTE_JSON`), `K`/`-`/`.` by neither carried palette
    /// (only the jar's `common.json` declares them), and `#` by
    /// `BUILDING_2_1_PALETTE_JSON`. This part therefore has a **multi-sided**
    /// differential: `BUILDING_2_1_PALETTE_JSON` alone and
    /// `BUILDING_1_5_PALETTE_JSON` alone both fail on `_` at (2,1,0), and
    /// `RAILS_DOWN1_PALETTE_JSON` alone (which does declare `_`) fails on `#`
    /// at (0,0,0) - no single carried palette can decode it. The merged
    /// literal is asserted to resolve every entry as its source palette does.
    #[test]
    fn building5_1_merges_the_palettes_by_alias() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_5_1_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the _/D/F/L/./K/-/T/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_1_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the _/./K/-/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect_err("the rails_down1 palette alone lacks the #/a/D/F/L/./K/-/T/= chars");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_5_1_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 876, "the merged palette resolves every cell");

        let palette = parse_json(BUILDING_5_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 12, "one entry per non-space char");
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        assert_eq!(
            chars,
            vec!["#", "l", "_", "D", "F", "L", ".", "a", "K", "-", "T", "="],
            "the entries keep first-appearance order"
        );
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        assert!(
            BUILDING_2_1_PALETTE_JSON.contains(
                "{\"char\": \"#\", \"variant\": \"stonebrick\", \"damaged\": \"minecraft:iron_bars\"}"
            ) && BUILDING_2_1_PALETTE_JSON
                .contains("{\"char\": \"a\", \"block\": \"minecraft:glass\"}")
                && BUILDING_2_1_PALETTE_JSON
                    .contains("{\"char\": \"l\", \"block\": \"minecraft:ladder[facing=north]\"}"),
            "the # / a / l entries are copied verbatim from BUILDING_2_1_PALETTE_JSON"
        );
        assert!(
            BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"D\", \"block\": \"minecraft:dirt\"}")
                && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"L\", \"block\": \"minecraft:bookshelf\"}")
                && BUILDING_1_5_PALETTE_JSON
                    .contains("{\"char\": \"T\", \"block\": \"minecraft:wall_torch[facing=north]\", \"torch\": true}")
                && BUILDING_1_5_PALETTE_JSON.contains("{\"char\": \"F\", \"blocks\": ["),
            "the D / F / L / T entries are copied verbatim from BUILDING_1_5_PALETTE_JSON"
        );
        assert!(
            BUILDING_5_1_PALETTE_JSON.contains(
                "{\"char\": \"_\", \"block\": \"minecraft:smooth_stone_slab[type=bottom]\"}"
            ) && BUILDING_5_1_PALETTE_JSON.contains(
                "{\"char\": \"=\", \"block\": \"minecraft:smooth_stone_slab[type=bottom]\"}"
            ),
            "the _ / = entries are the jar default.json entries verbatim"
        );
        assert!(
            BUILDING_5_1_PALETTE_JSON.contains(
                "{\"char\": \"K\", \"blocks\": [{\"random\": 64, \"block\": \"minecraft:poppy\"}, {\"random\": 1000, \"block\": \"minecraft:dandelion\"}]}"
            ) && BUILDING_5_1_PALETTE_JSON
                .contains("{\"char\": \"-\", \"block\": \"minecraft:oak_pressure_plate\"}")
                && BUILDING_5_1_PALETTE_JSON
                    .contains("{\"char\": \".\", \"block\": \"minecraft:oak_fence\"}"),
            "the K / - / . entries are the jar common.json entries verbatim"
        );
    }
}

/// The forty-sixth decoded part, `parts/building5_2.json` from the cached jar
/// (2,618 B, sha256 `17b1e005…`), embedded byte-identically in
/// `BUILDING_5_2_PART_JSON`. All seven of its chars (`#` `a` `=` `_` `l` `F`
/// `T`) are already declared verbatim by `BUILDING_5_1_PALETTE_JSON`, so this
/// slice introduces no palette entry: the part decodes against that carried
/// merged palette and every shared palette is untouched.
#[cfg(test)]
mod building5_2_tests {
    use super::*;

    /// The jar's `parts/building5_2.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `17b1e005…`) in `building52/gate.log`.
    #[test]
    fn embedded_building5_2_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_5_2_PART_JSON).expect("jar building5_2 part parses"),
        )
        .expect("jar building5_2 part decodes");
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
        assert_eq!(cells, 881, "the part has 881 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 748, "748 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census('='), 24, "24 bottom-slab cells");
        assert_eq!(census('_'), 24, "24 bottom-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census('T'), 3, "3 wall-torch cells");
        assert_eq!(census(' '), 655, "655 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,97,9)/(7,102,9) read back as the north-facing ladder.
    #[test]
    fn building5_2_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_5_2_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building5_2 part and carried palette decode");
        assert_eq!(placements.len(), 881, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the read-back at (7,97,9) hits it"
        );
        assert!(
            cells.contains(&(7, 5, 9)),
            "(7,5,9) is a ladder cell, so the read-back at (7,102,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            48,
            "the 24 = + 24 _ cells are bottom smooth-stone slabs"
        );
        assert_eq!(count("minecraft:glass"), 72, "72 a glass cells");
        assert_eq!(count("minecraft:wall_torch"), 3, "3 T torch cells");
    }

    /// `BUILDING_5_1_PALETTE_JSON` declares all seven chars, so no palette
    /// entry is introduced; a palette that lacks one refuses the part at the
    /// decoder's scan-order first cell. This part is multi-sided too: the
    /// second family's palette alone and building1_5's alone both fail on `_`
    /// at (2,1,0), and the rails_down1 palette alone (which declares `_`)
    /// fails on `#` at (0,0,0).
    #[test]
    fn building5_2_reuses_the_carried_fifth_family_palette() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_5_2_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the _/F/T/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_2_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the _/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_2_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect_err("the rails_down1 palette alone lacks the #/a/F/T chars");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_5_2_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the carried palette decodes the part");
        assert_eq!(merged.len(), 881, "the carried palette resolves every cell");

        let palette = parse_json(BUILDING_5_1_PALETTE_JSON).expect("the carried palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the carried palette has a palette array");
        assert_eq!(
            entries.len(),
            12,
            "the carried palette keeps its twelve entries"
        );
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        for ch in ['#', 'a', '=', '_', 'l', 'F', 'T'] {
            let named = ch.to_string();
            assert!(
                chars.contains(&named.as_str()),
                "{ch} is declared by the carried palette"
            );
        }
    }
}

/// The forty-seventh decoded part, `parts/building5_3.json` from the cached jar
/// (2,618 B, sha256 `8978ef22…`), embedded byte-identically in
/// `BUILDING_5_3_PART_JSON`. All nine of its chars (`#` `a` `=` `_` `l` `F`
/// `T` `-` `.`) are already declared verbatim by `BUILDING_5_1_PALETTE_JSON`,
/// so this slice introduces no palette entry: the part decodes against that
/// carried merged palette and every shared palette is untouched.
#[cfg(test)]
mod building5_3_tests {
    use super::*;

    /// The jar's `parts/building5_3.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `8978ef22…`) in `building53/gate.log`.
    #[test]
    fn embedded_building5_3_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_5_3_PART_JSON).expect("jar building5_3 part parses"),
        )
        .expect("jar building5_3 part decodes");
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
        assert_eq!(cells, 900, "the part has 900 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 742, "742 stonebrick-variant cells");
        assert_eq!(census('a'), 88, "88 glass cells");
        assert_eq!(census('='), 24, "24 bottom-slab cells");
        assert_eq!(census('_'), 24, "24 bottom-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('F'), 4, "4 weighted-furniture cells");
        assert_eq!(census('T'), 4, "4 wall-torch cells");
        assert_eq!(census('-'), 4, "4 pressure-plate cells");
        assert_eq!(census('.'), 4, "4 fence cells");
        assert_eq!(census(' '), 636, "636 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,250,9)/(7,255,9) read back as the north-facing ladder.
    #[test]
    fn building5_3_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_5_3_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building5_3 part and carried palette decode");
        assert_eq!(placements.len(), 900, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the read-back at (7,250,9) hits it"
        );
        assert!(
            cells.contains(&(7, 5, 9)),
            "(7,5,9) is a ladder cell, so the read-back at (7,255,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            48,
            "the 24 = + 24 _ cells are bottom smooth-stone slabs"
        );
        assert_eq!(count("minecraft:glass"), 88, "88 a glass cells");
        assert_eq!(count("minecraft:wall_torch"), 4, "4 T torch cells");
        assert_eq!(count("minecraft:oak_fence"), 4, "4 . fence cells");
        assert_eq!(
            count("minecraft:oak_pressure_plate"),
            4,
            "4 - pressure-plate cells"
        );
    }

    /// `BUILDING_5_1_PALETTE_JSON` declares all nine chars, so no palette
    /// entry is introduced; a palette that lacks one refuses the part at the
    /// decoder's scan-order first cell. This part is multi-sided too: the
    /// second family's palette alone and building1_5's alone both fail on `_`
    /// at (2,1,0), and the rails_down1 palette alone fails on `#` at (0,0,0).
    #[test]
    fn building5_3_reuses_the_carried_fifth_family_palette() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_5_3_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the _/F/T/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_3_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the _/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_3_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect_err("the rails_down1 palette alone lacks the #/a/F/T chars");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_5_3_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the carried palette decodes the part");
        assert_eq!(merged.len(), 900, "the carried palette resolves every cell");

        let palette = parse_json(BUILDING_5_1_PALETTE_JSON).expect("the carried palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the carried palette has a palette array");
        assert_eq!(
            entries.len(),
            12,
            "the carried palette keeps its twelve entries"
        );
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        for ch in ['#', 'a', '=', '_', 'l', 'F', 'T', '-', '.'] {
            let named = ch.to_string();
            assert!(
                chars.contains(&named.as_str()),
                "{ch} is declared by the carried palette"
            );
        }
    }
}

/// The forty-eighth decoded part, `parts/building5_4.json` from the cached jar
/// (2,618 B, sha256 `c740e5cf…`), embedded byte-identically in
/// `BUILDING_5_4_PART_JSON`. All six of its chars (`#` `a` `=` `_` `l` `T`) are
/// already declared verbatim by `BUILDING_5_1_PALETTE_JSON`, so this slice
/// introduces no palette entry: the part decodes against that carried merged
/// palette and every shared palette is untouched.
#[cfg(test)]
mod building5_4_tests {
    use super::*;

    /// The jar's `parts/building5_4.json` is 16x16 with six slices, every
    /// slice sixteen rows of sixteen chars. Census re-derived from the cached
    /// jar (sha `c740e5cf…`) in `building54/gate.log`.
    #[test]
    fn embedded_building5_4_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(BUILDING_5_4_PART_JSON).expect("jar building5_4 part parses"),
        )
        .expect("jar building5_4 part decodes");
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
        assert_eq!(cells, 844, "the part has 844 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('#'), 714, "714 stonebrick-variant cells");
        assert_eq!(census('a'), 72, "72 glass cells");
        assert_eq!(census('='), 24, "24 bottom-slab cells");
        assert_eq!(census('_'), 24, "24 bottom-slab cells");
        assert_eq!(census('l'), 6, "6 ladder cells");
        assert_eq!(census('T'), 4, "4 wall-torch cells");
        assert_eq!(census(' '), 692, "692 space cells");
    }

    /// The six `l` cells are the column (7, dy 0..5, 9) with no local x=0 or
    /// z=0 cell. The inclusive 17x17 fill window therefore counts exactly 6,
    /// and (7,6,9)/(7,11,9) read back as the north-facing ladder.
    #[test]
    fn building5_4_chars_resolve_to_the_jar_ladders() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(BUILDING_5_4_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the embedded jar building5_4 part and carried palette decode");
        assert_eq!(placements.len(), 844, "every non-space cell is a placement");

        let ladders: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:ladder")
            .collect();
        assert_eq!(ladders.len(), 6, "the six l cells resolve to ladders");
        let mut cells: Vec<(usize, usize, usize)> =
            ladders.iter().map(|p| (p.dx, p.dy, p.dz)).collect();
        cells.sort();
        assert_eq!(
            cells,
            vec![
                (7, 0, 9),
                (7, 1, 9),
                (7, 2, 9),
                (7, 3, 9),
                (7, 4, 9),
                (7, 5, 9)
            ],
            "the six ladders are the column (7, dy 0..5, 9)"
        );
        assert!(
            ladders
                .iter()
                .all(|p| p.properties == vec![("facing".to_string(), "north".to_string())]),
            "every l entry keeps the jar facing=north property"
        );

        let rim_x = cells.iter().filter(|c| c.0 == 0).count();
        let rim_z = cells.iter().filter(|c| c.2 == 0).count();
        assert_eq!((rim_x, rim_z), (0, 0), "no ladder cell sits on the rim");
        assert_eq!(
            6 + rim_x + rim_z,
            6,
            "the inclusive 17x17 fill window counts exactly 6"
        );
        assert!(
            cells.contains(&(7, 0, 9)),
            "(7,0,9) is a ladder cell, so the read-back at (7,6,9) hits it"
        );
        assert!(
            cells.contains(&(7, 5, 9)),
            "(7,5,9) is a ladder cell, so the read-back at (7,11,9) hits it"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(
            count("minecraft:smooth_stone_slab"),
            48,
            "the 24 = + 24 _ cells are bottom smooth-stone slabs"
        );
        assert_eq!(count("minecraft:glass"), 72, "72 a glass cells");
        assert_eq!(count("minecraft:wall_torch"), 4, "4 T torch cells");
    }

    /// `BUILDING_5_1_PALETTE_JSON` declares all six chars, so no palette
    /// entry is introduced; a palette that lacks one refuses the part at the
    /// decoder's scan-order first cell. This part is multi-sided too: the
    /// second family's palette alone and building1_5's alone both fail on `_`
    /// at (2,1,0), and the rails_down1 palette alone (which declares `_`)
    /// fails on `#` at (0,0,0).
    #[test]
    fn building5_4_reuses_the_carried_fifth_family_palette() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(BUILDING_5_4_PART_JSON, BUILDING_2_1_PALETTE_JSON, &variants)
                .expect_err("building2_1's palette alone lacks the _/T/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_4_PART_JSON, BUILDING_1_5_PALETTE_JSON, &variants)
                .expect_err("building1_5's palette alone lacks the _/= chars");
        assert!(
            err.contains("'_'") && err.contains("(2,1,0)"),
            "the first missing char is _ at (2,1,0): {err}"
        );
        let err =
            decode_city_with_variants(BUILDING_5_4_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect_err("the rails_down1 palette alone lacks the #/a/T chars");
        assert!(
            err.contains("'#'") && err.contains("(0,0,0)"),
            "the first missing char is # at (0,0,0): {err}"
        );

        let merged =
            decode_city_with_variants(BUILDING_5_4_PART_JSON, BUILDING_5_1_PALETTE_JSON, &variants)
                .expect("the carried palette decodes the part");
        assert_eq!(merged.len(), 844, "the carried palette resolves every cell");

        let palette = parse_json(BUILDING_5_1_PALETTE_JSON).expect("the carried palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the carried palette has a palette array");
        assert_eq!(
            entries.len(),
            12,
            "the carried palette keeps its twelve entries"
        );
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        for ch in ['#', 'a', '=', '_', 'l', 'T'] {
            let named = ch.to_string();
            assert!(
                chars.contains(&named.as_str()),
                "{ch} is declared by the carried palette"
            );
        }
    }
}

/// Slice 52: the forty-ninth part, the third and last city-centre variant.
/// These tests are written before the part data exists so the gap is proved red
/// first: `CENTER00_3_PART_JSON` and `CENTER00_3_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its `)` char resolves to the verbatim
/// `palettes/default.json` entry
/// `minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]`; the two
/// earlier centre siblings also write twelve quartz stairs each (at the same
/// cell coordinates), so the in-game differential is the disjoint height band
/// (12..17 here, 128..133 and 188..193 there). No other decoded part writes a
/// quartz stair.
#[cfg(test)]
mod center00_3_tests {
    use super::*;

    /// The jar's `parts/center00_3.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars - the same footprint as its two siblings.
    #[test]
    fn embedded_center003_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER00_3_PART_JSON).expect("jar center00_3 part parses"))
                .expect("jar center00_3 part decodes");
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

    /// The `)` char resolves to the verbatim `palettes/default.json` entry
    /// `minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]`; the
    /// counts are the artefact's per-part census (771 non-space cells),
    /// measured from the jar bytes.
    #[test]
    fn center003_chars_resolve_to_the_jar_quartz_stairs() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER00_3_PART_JSON, CENTER00_3_PALETTE_JSON, &variants)
                .expect("the embedded jar center00_3 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center00_3 cell at the expected coordinate")
        };
        for (dx, dy, dz) in [(13, 0, 14), (14, 5, 13)] {
            let stairs = cell(dx, dy, dz);
            assert_eq!(
                stairs.block, "minecraft:quartz_stairs",
                "the ) char at ({dx},{dy},{dz}) is quartz stairs"
            );
            assert_eq!(
                stairs.properties,
                vec![
                    ("facing".to_string(), "south".to_string()),
                    ("half".to_string(), "bottom".to_string()),
                    ("shape".to_string(), "straight".to_string()),
                ],
                "the ) char carries palettes/default.json's exact south/bottom/straight state"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:quartz_stairs"), 12, "twelve ) cells");
        assert_eq!(count("minecraft:quartz_block"), 107, "107 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 97, "97 S cells");
        assert_eq!(count("minecraft:glass"), 126, "126 a cells");
        assert_eq!(
            placements.len(),
            771,
            "426 # + 126 a + 107 Q + 97 S + 12 ) + 2 F + 1 T"
        );

        // Differential: the two earlier centre siblings also write twelve
        // quartz stairs each (their ) cells share this part's coordinates), so
        // the in-game assertion is the disjoint height band, not a new id.
        // Every non-centre part decoded here writes none.
        let center001 =
            decode_city_with_variants(CENTER00_1_PART_JSON, CENTER00_1_PALETTE_JSON, &variants)
                .expect("the embedded first city-centre part decodes");
        let center002 =
            decode_city_with_variants(CENTER00_2_PART_JSON, CENTER00_2_PALETTE_JSON, &variants)
                .expect("the embedded second city-centre part decodes");
        let street = decode_city(STREET_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded street part decodes");
        let horizontal = decode_city_with_variants(RAILS_PART_JSON, RAILS_PALETTE_JSON, &variants)
            .expect("the embedded horizontal rail part decodes");
        let building =
            decode_city_with_variants(BUILDING_PART_JSON, BUILDING_PALETTE_JSON, &variants)
                .expect("the embedded first building part decodes");
        for (name, ps, expected) in [
            ("first city centre", &center001, 12),
            ("second city centre", &center002, 12),
            ("street", &street, 0),
            ("horizontal line", &horizontal, 0),
            ("first building", &building, 0),
        ] {
            let stairs = ps
                .iter()
                .filter(|p| p.block == "minecraft:quartz_stairs")
                .count();
            assert_eq!(
                stairs, expected,
                "the {name} writes {expected} quartz stairs"
            );
        }
    }

    /// `CENTER00_3_PALETTE_JSON` introduces no entry: every char of the part is
    /// already declared by `CENTER00_2_PALETTE_JSON`, so it is that document
    /// verbatim and no shared palette changes.
    #[test]
    fn center003_palette_is_the_carried_second_centre_palette() {
        assert_eq!(
            CENTER00_3_PALETTE_JSON, CENTER00_2_PALETTE_JSON,
            "the third centre reuses the second centre's palette verbatim"
        );
    }
}

/// Slice 53: the fiftieth part, the first of the second centre family.
/// These tests are written before the part data exists so the gap is proved red
/// first: `CENTER01_1_PART_JSON` and `CENTER01_1_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Every char is declared verbatim by the
/// carried first-centre palette; its `a` glass spans all six layers, so the
/// in-game assertion is the exact glass count in its disjoint height band.
#[cfg(test)]
mod center01_1_tests {
    use super::*;

    /// The jar's `parts/center01_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center011_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER01_1_PART_JSON).expect("jar center01_1 part parses"))
                .expect("jar center01_1 part decodes");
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

    /// The part's census measured from the jar bytes (649 non-space cells):
    /// `#` 348, `a` 96, `Q` 102, `S` 102, `T` 1. The `a` glass spans all six
    /// layers; the `S` double slab and the `T` north wall torch pin their exact
    /// states.
    #[test]
    fn center011_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER01_1_PART_JSON, CENTER01_1_PALETTE_JSON, &variants)
                .expect("the embedded jar center01_1 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center01_1 cell at the expected coordinate")
        };
        for (dx, dy, dz) in [(6, 0, 15), (8, 5, 15)] {
            assert_eq!(
                cell(dx, dy, dz).block,
                "minecraft:glass",
                "the a char at ({dx},{dy},{dz}) is glass"
            );
        }
        let torch = cell(8, 1, 7);
        assert_eq!(torch.block, "minecraft:wall_torch", "the T char is a torch");
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the T char carries the carried palette's exact north-facing state"
        );
        let slab = cell(2, 0, 0);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 96, "96 a cells");
        assert_eq!(count("minecraft:quartz_block"), 102, "102 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "one T cell");
        assert_eq!(placements.len(), 649, "348 # + 96 a + 102 Q + 102 S + 1 T");

        // Differential: the two water-filled rail parts also write glass, so
        // the in-game assertion is the disjoint height band, not a new id.
        let horizontal_water = decode_city_with_variants(
            RAILS_HORIZONTAL_WATER_PART_JSON,
            RAILS_HORIZONTAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded water-filled horizontal rail part decodes");
        let vertical_water = decode_city_with_variants(
            RAILS_VERTICAL_WATER_PART_JSON,
            RAILS_VERTICAL_WATER_PALETTE_JSON,
            &variants,
        )
        .expect("the embedded water-filled vertical rail part decodes");
        for (name, ps, expected) in [
            ("water-filled horizontal rail", &horizontal_water, 144),
            ("water-filled vertical rail", &vertical_water, 80),
        ] {
            let glass = ps.iter().filter(|p| p.block == "minecraft:glass").count();
            assert_eq!(glass, expected, "the {name} also writes {expected} glass");
        }
    }

    /// `CENTER01_1_PALETTE_JSON` introduces no entry: every char of the part is
    /// already declared by `CENTER00_1_PALETTE_JSON`, so it is that document
    /// verbatim and no shared palette changes.
    #[test]
    fn center011_palette_is_the_carried_first_centre_palette() {
        assert_eq!(
            CENTER01_1_PALETTE_JSON, CENTER00_1_PALETTE_JSON,
            "the second centre family's first part reuses the first centre's palette verbatim"
        );
    }
}

/// Slice 54: the fifty-first part, the second of the second centre family.
/// These tests are written before the part data exists so the gap is proved red
/// first: `CENTER01_2_PART_JSON` and `CENTER01_2_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its `+` (glass) and `:` (iron bars) chars
/// are not declared by any centre palette, so the merged palette appends those
/// two entries verbatim from `palettes/glass_full.json` and
/// `palettes/default.json` while every shared palette stays untouched.
#[cfg(test)]
mod center01_2_tests {
    use super::*;

    /// The jar's `parts/center01_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center012_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER01_2_PART_JSON).expect("jar center01_2 part parses"))
                .expect("jar center01_2 part decodes");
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

    /// The part's census measured from the jar bytes (975 non-space cells):
    /// `#` 504 (stonebrick variants), `+` 96 and `a` 96 glass, `:` 72 iron bars,
    /// `Q` 102 quartz blocks, `S` 102 double slabs, `T` 3 north wall torches.
    /// The `a` glass spans all six layers; the `+`/`:` cells sit in slices 1..4.
    #[test]
    fn center012_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER01_2_PART_JSON, CENTER01_2_PALETTE_JSON, &variants)
                .expect("the embedded jar center01_2 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center01_2 cell at the expected coordinate")
        };
        for (dx, dy, dz) in [(8, 1, 1), (12, 4, 11)] {
            assert_eq!(
                cell(dx, dy, dz).block,
                "minecraft:iron_bars",
                "the : char at ({dx},{dy},{dz}) is iron bars"
            );
        }
        assert_eq!(
            cell(7, 1, 1).block,
            "minecraft:glass",
            "the + char is glass"
        );
        assert_eq!(
            cell(0, 0, 6).block,
            "minecraft:glass",
            "the a char is glass"
        );
        let slab = cell(2, 0, 0);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );
        let torch = cell(5, 2, 2);
        assert_eq!(torch.block, "minecraft:wall_torch", "the T char is a torch");
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the T char carries the carried palette's exact north-facing state"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 192, "96 a + 96 + glass cells");
        assert_eq!(count("minecraft:iron_bars"), 72, "72 : cells");
        assert_eq!(count("minecraft:quartz_block"), 102, "102 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(count("minecraft:wall_torch"), 3, "3 T cells");
        assert_eq!(
            placements.len(),
            975,
            "504 # + 192 glass + 72 iron bars + 102 Q + 102 S + 3 T"
        );

        // Differential: iron bars are also written by the first rail descent
        // (30) and the eighth building (15) in other height bands, so the
        // in-game assertion is the disjoint band's exact count; the sibling
        // first centre part writes none.
        let center011 =
            decode_city_with_variants(CENTER01_1_PART_JSON, CENTER01_1_PALETTE_JSON, &variants)
                .expect("the embedded second centre family's first part decodes");
        let iron = |ps: &[Placement]| {
            ps.iter()
                .filter(|p| p.block == "minecraft:iron_bars")
                .count()
        };
        assert_eq!(
            iron(&center011),
            0,
            "the second centre family's first part writes no iron bars"
        );
        let down1 =
            decode_city_with_variants(RAILS_DOWN1_PART_JSON, RAILS_DOWN1_PALETTE_JSON, &variants)
                .expect("the embedded first rail descent decodes");
        assert_eq!(
            iron(&down1),
            30,
            "the first rail descent also writes 30 iron bars, in its own band"
        );
    }

    /// The merged palette is the carried first-centre palette plus exactly the
    /// two entries it lacks: `+` glass (verbatim from `glass_full.json` as the
    /// rail-water palette carries it) and `:` iron bars (verbatim from
    /// `default.json` as the second building's palette carries it). The shared
    /// centre palette is untouched, so it refuses the part at the first
    /// missing char.
    #[test]
    fn center012_palette_adds_only_the_plus_and_colon_entries() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(CENTER01_2_PART_JSON, CENTER01_1_PALETTE_JSON, &variants)
                .expect_err("the shared first-centre palette lacks the + and : chars");
        assert!(
            err.contains("'+'") && err.contains("(7,1,1)"),
            "the first missing char is + at (7,1,1): {err}"
        );

        let merged =
            decode_city_with_variants(CENTER01_2_PART_JSON, CENTER01_2_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 975, "the merged palette resolves every cell");

        let chars = |text: &str| -> Vec<String> {
            let palette = parse_json(text).expect("the palette parses");
            palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array")
                .iter()
                .filter_map(|e| e.get("char").and_then(Json::as_str).map(str::to_string))
                .collect()
        };
        let base = chars(CENTER01_1_PALETTE_JSON);
        let with_new = chars(CENTER01_2_PALETTE_JSON);
        assert_eq!(
            base.len(),
            14,
            "the first-centre palette keeps its fourteen entries"
        );
        assert_eq!(
            with_new.len(),
            base.len() + 2,
            "the merged palette is the carried palette plus the two new entries"
        );
        assert!(
            !base.contains(&"+".to_string()) && !base.contains(&":".to_string()),
            "the shared palette declares neither + nor :"
        );
        assert!(
            with_new.contains(&"+".to_string()) && with_new.contains(&":".to_string()),
            "the merged palette declares both new chars"
        );
        for ch in &base {
            assert!(
                with_new.contains(ch),
                "the merged palette keeps {ch} verbatim"
            );
        }
    }
}

/// Slice 55: the fifty-second part, the first of the third centre family.
/// These tests are written before the part data exists so the gap is proved red
/// first: `CENTER10_1_PART_JSON` and `CENTER10_1_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its four chars (`#` `a` `Q` `S`) are all
/// declared by the carried first-centre palette, so the palette is reused as an
/// alias and no shared palette changes.
#[cfg(test)]
mod center10_1_tests {
    use super::*;

    /// The jar's `parts/center10_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center101_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER10_1_PART_JSON).expect("jar center10_1 part parses"))
                .expect("jar center10_1 part decodes");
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

    /// The part's census measured from the jar bytes (648 non-space cells):
    /// `#` 348 (stonebrick variants), `a` 96 glass, `Q` 102 quartz blocks,
    /// `S` 102 double slabs. The `a` glass spans all six layers
    /// (8/20/20/20/20/8); every `S` cell sits in slice 0 and is `type=double`.
    #[test]
    fn center101_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER10_1_PART_JSON, CENTER10_1_PALETTE_JSON, &variants)
                .expect("the embedded jar center10_1 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center10_1 cell at the expected coordinate")
        };
        assert_eq!(
            cell(6, 0, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(6, 5, 0).block,
            "minecraft:glass",
            "the a char spans the top slice too"
        );
        assert_eq!(
            cell(6, 0, 1).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        let slab = cell(7, 0, 1);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 96, "96 a glass cells");
        assert_eq!(count("minecraft:quartz_block"), 102, "102 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(placements.len(), 648, "348 # + 96 glass + 102 Q + 102 S");
        assert!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every S cell is a double slab"
        );
    }

    /// Every char of the part is declared verbatim by
    /// `CENTER00_1_PALETTE_JSON`, so it is that document verbatim and no shared
    /// palette changes.
    #[test]
    fn center101_palette_is_the_carried_first_centre_palette() {
        assert_eq!(
            CENTER10_1_PALETTE_JSON, CENTER00_1_PALETTE_JSON,
            "the third centre family's first part reuses the first centre's palette verbatim"
        );
    }
}

/// The third centre family's second part (`parts/center10_2.json`) is added
/// first: `CENTER10_2_PART_JSON` and `CENTER10_2_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its six chars (`#` `a` `+` `1` `Q` `S`) are
/// all declared by the carried second-centre palette, so the palette is reused
/// as an alias and no shared palette changes.
#[cfg(test)]
mod center10_2_tests {
    use super::*;

    /// The jar's `parts/center10_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center102_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER10_2_PART_JSON).expect("jar center10_2 part parses"))
                .expect("jar center10_2 part decodes");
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

    /// The part's census measured from the jar bytes (816 non-space cells):
    /// `#` 348 (stonebrick variants), `a` 96 glass, `+` 88 glass, `1` 2
    /// spawners, `Q` 180 quartz blocks, `S` 102 double slabs. The `+` glass
    /// forms an inner box in slices 1..4 around the `Q` quartz, the two `1`
    /// spawners sit inside it in slice 1, and every `S` cell is `type=double`.
    #[test]
    fn center102_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER10_2_PART_JSON, CENTER10_2_PALETTE_JSON, &variants)
                .expect("the embedded jar center10_2 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center10_2 cell at the expected coordinate")
        };
        assert_eq!(
            cell(6, 0, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(3, 1, 5).block,
            "minecraft:glass",
            "the + char is glass too"
        );
        assert_eq!(
            cell(5, 1, 7).block,
            "minecraft:spawner",
            "the 1 char is a spawner"
        );
        assert_eq!(
            cell(6, 0, 1).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        let slab = cell(7, 0, 1);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 184, "96 a + 88 + glass cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 1 cells");
        assert_eq!(count("minecraft:quartz_block"), 180, "180 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(
            placements.len(),
            816,
            "348 # + 96 a + 88 + + 2 1 + 180 Q + 102 S"
        );
        assert!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every S cell is a double slab"
        );
    }

    /// Every char of the part is declared verbatim by
    /// `CENTER01_2_PALETTE_JSON`, so it is that document verbatim and no shared
    /// palette changes.
    #[test]
    fn center102_palette_is_the_carried_second_centre_palette() {
        assert_eq!(
            CENTER10_2_PALETTE_JSON, CENTER01_2_PALETTE_JSON,
            "the third centre family's second part reuses the second centre's merged palette verbatim"
        );
    }
}

/// The third centre family's third part (`parts/center10_3.json`) is added
/// next: `CENTER10_3_PART_JSON` and `CENTER10_3_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its seven chars (`#` `a` `+` `:` `Q` `S`
/// `T`) are all declared by the carried second-centre palette, so the palette
/// is reused as an alias and no shared palette changes.
#[cfg(test)]
mod center10_3_tests {
    use super::*;

    /// The jar's `parts/center10_3.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center103_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER10_3_PART_JSON).expect("jar center10_3 part parses"))
                .expect("jar center10_3 part decodes");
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

    /// The part's census measured from the jar bytes (914 non-space cells):
    /// `#` 468 (stonebrick variants), `a` 96 glass, `+` 80 glass, `:` 64 iron
    /// bars, `Q` 102 quartz blocks, `S` 102 double slabs, `T` 2 wall torches.
    /// Every `S` cell is `type=double`; the `T` cells are north-facing wall
    /// torches with an exact `facing=north` property.
    #[test]
    fn center103_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER10_3_PART_JSON, CENTER10_3_PALETTE_JSON, &variants)
                .expect("the embedded jar center10_3 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center10_3 cell at the expected coordinate")
        };
        assert_eq!(
            cell(6, 0, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(2, 1, 6).block,
            "minecraft:glass",
            "the + char is glass too"
        );
        assert_eq!(
            cell(2, 1, 7).block,
            "minecraft:iron_bars",
            "the : char is iron bars"
        );
        let torch = cell(3, 2, 4);
        assert_eq!(torch.block, "minecraft:wall_torch");
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the T char is a north-facing wall torch"
        );
        assert_eq!(
            cell(6, 0, 1).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        let slab = cell(7, 0, 1);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 176, "96 a + 80 + glass cells");
        assert_eq!(count("minecraft:iron_bars"), 64, "64 : cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T cells");
        assert_eq!(count("minecraft:quartz_block"), 102, "102 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(
            placements.len(),
            914,
            "468 # + 96 a + 80 + + 64 : + 102 Q + 102 S + 2 T"
        );
        assert!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every S cell is a double slab"
        );
    }

    /// Every char of the part is declared verbatim by
    /// `CENTER01_2_PALETTE_JSON`, so it is that document verbatim and no shared
    /// palette changes.
    #[test]
    fn center103_palette_is_the_carried_second_centre_palette() {
        assert_eq!(
            CENTER10_3_PALETTE_JSON, CENTER01_2_PALETTE_JSON,
            "the third centre family's third part reuses the second centre's merged palette verbatim"
        );
    }
}

/// The third centre family's fourth part (`parts/center10_4.json`) is added
/// next: `CENTER10_4_PART_JSON` and `CENTER10_4_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its eight chars (`#` `a` `+` `4` `C` `Q`
/// `S` `T`) are declared by the carried second-centre palette except `4`
/// (spawner) and `C` (chest), which are copied verbatim from the second city
/// centre's palette.
#[cfg(test)]
mod center10_4_tests {
    use super::*;

    /// The jar's `parts/center10_4.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center104_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER10_4_PART_JSON).expect("jar center10_4 part parses"))
                .expect("jar center10_4 part decodes");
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

    /// The part's census measured from the jar bytes (786 non-space cells):
    /// `#` 428 (stonebrick variants), `a` 96 glass, `+` 50 glass, `4` 2
    /// spawners, `C` 4 north-facing chests, `Q` 102 quartz blocks, `S` 102
    /// double slabs, `T` 2 wall torches. every `S` cell is `type=double` and
    /// both `T` cells are north-facing wall torches.
    #[test]
    fn center104_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER10_4_PART_JSON, CENTER10_4_PALETTE_JSON, &variants)
                .expect("the embedded jar center10_4 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center10_4 cell at the expected coordinate")
        };
        assert_eq!(
            cell(6, 0, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(3, 1, 6).block,
            "minecraft:glass",
            "the + char is glass too"
        );
        assert_eq!(
            cell(7, 1, 6).block,
            "minecraft:spawner",
            "the 4 char is a spawner"
        );
        let chest = cell(8, 1, 6);
        assert_eq!(chest.block, "minecraft:chest");
        assert_eq!(
            chest.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the C char is a north-facing chest"
        );
        let torch = cell(7, 2, 4);
        assert_eq!(torch.block, "minecraft:wall_torch");
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the T char is a north-facing wall torch"
        );
        assert_eq!(
            cell(6, 0, 1).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        let slab = cell(7, 0, 1);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 146, "96 a + 50 + glass cells");
        assert_eq!(count("minecraft:spawner"), 2, "2 4 cells");
        assert_eq!(count("minecraft:chest"), 4, "4 C cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "2 T cells");
        assert_eq!(count("minecraft:quartz_block"), 102, "102 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 102, "102 S cells");
        assert_eq!(
            placements.len(),
            786,
            "428 # + 96 a + 50 + + 2 4 + 4 C + 102 Q + 102 S + 2 T"
        );
    }

    /// `CENTER01_2_PALETTE_JSON` declares every char but `4`/`C`, and
    /// `CENTER00_2_PALETTE_JSON` declares every char but `+`, so the part has a
    /// **two-sided** differential: the second-centre palette alone fails on `4`
    /// at (7,1,6), the second city centre's palette alone fails on `+` at
    /// (3,1,6) - neither single palette can decode it. The merged literal keeps
    /// every second-centre declaration byte-identical and appends the two
    /// entries verbatim from the second city centre's palette.
    #[test]
    fn center104_palette_merges_the_two_carried_centre_palettes() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let err =
            decode_city_with_variants(CENTER10_4_PART_JSON, CENTER01_2_PALETTE_JSON, &variants)
                .expect_err("the second-centre palette alone lacks the 4/C chars");
        assert!(
            err.contains("'4'") && err.contains("(7,1,6)"),
            "the first missing char is 4 at (7,1,6): {err}"
        );
        let err =
            decode_city_with_variants(CENTER10_4_PART_JSON, CENTER00_2_PALETTE_JSON, &variants)
                .expect_err("the second city centre's palette alone lacks the + char");
        assert!(
            err.contains("'+'") && err.contains("(3,1,6)"),
            "the first missing char is + at (3,1,6): {err}"
        );

        let merged =
            decode_city_with_variants(CENTER10_4_PART_JSON, CENTER10_4_PALETTE_JSON, &variants)
                .expect("the merged palette decodes the part");
        assert_eq!(merged.len(), 786, "the merged palette resolves every cell");

        let palette = parse_json(CENTER10_4_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(
            entries.len(),
            18,
            "one entry per second-centre entry plus 4 and C"
        );
        let chars: Vec<&str> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .collect();
        let mut unique = chars.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), chars.len(), "no char is declared twice");

        let base = CENTER01_2_PALETTE_JSON
            .strip_suffix("]}")
            .expect("the second-centre literal ends its palette array");
        assert!(
            CENTER10_4_PALETTE_JSON.starts_with(base),
            "every second-centre declaration is kept byte-identically"
        );
        assert!(
            CENTER10_4_PALETTE_JSON.ends_with(
                "{\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}, {\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}]}"
            ),
            "the 4 / C entries are appended verbatim from CENTER00_2_PALETTE_JSON"
        );
        assert!(
            CENTER00_2_PALETTE_JSON.contains(
                "{\"char\": \"4\", \"block\": \"minecraft:spawner\", \"mob\": \"hardmobs\"}"
            ) && CENTER00_2_PALETTE_JSON.contains(
                "{\"char\": \"C\", \"block\": \"minecraft:chest[facing=north]\", \"loot\": \"chestloot\"}"
            ),
            "the appended entries are CENTER00_2_PALETTE_JSON's own text"
        );
    }
}

/// The fourth centre family's first part (`parts/center11_1.json`) is added
/// next: `CENTER11_1_PART_JSON` and `CENTER11_1_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Its five chars (`#` `:` `Q` `S` `a`) are all
/// declared verbatim by the carried second-centre palette, so that document is
/// reused as an alias and no shared palette changes.
#[cfg(test)]
mod center11_1_tests {
    use super::*;

    /// The jar's `parts/center11_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_center111_part_has_six_16x16_layers() {
        let part =
            Part::from_json(&parse_json(CENTER11_1_PART_JSON).expect("jar center11_1 part parses"))
                .expect("jar center11_1 part decodes");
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

    /// The part's census measured from the jar bytes (492 non-space cells):
    /// `#` 248 (stonebrick variants), `:` 44 iron bars, `Q` 52 quartz blocks,
    /// `S` 52 double slabs, `a` 96 glass. Every `S` cell is `type=double`.
    #[test]
    fn center111_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(CENTER11_1_PART_JSON, CENTER11_1_PALETTE_JSON, &variants)
                .expect("the embedded jar center11_1 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a center11_1 cell at the expected coordinate")
        };
        assert_eq!(
            cell(1, 0, 0).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(0, 1, 0).block,
            "minecraft:iron_bars",
            "the : char is iron bars"
        );
        let slab = cell(0, 0, 0);
        assert_eq!(slab.block, "minecraft:smooth_stone_slab");
        assert_eq!(
            slab.properties,
            vec![("type".to_string(), "double".to_string())],
            "the S char is a double slab"
        );
        assert_eq!(
            cell(15, 0, 6).block,
            "minecraft:glass",
            "the a char is glass"
        );

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:glass"), 96, "96 a glass cells");
        assert_eq!(count("minecraft:iron_bars"), 44, "44 : iron-bars cells");
        assert_eq!(count("minecraft:quartz_block"), 52, "52 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 52, "52 S cells");
        assert_eq!(placements.len(), 492, "248 # + 44 : + 52 Q + 52 S + 96 a");
        assert!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every S cell is a double slab"
        );
    }

    /// Every char of the part is declared verbatim by
    /// `CENTER01_2_PALETTE_JSON`, so it is that document verbatim and no shared
    /// palette changes.
    #[test]
    fn center111_palette_is_the_carried_second_centre_palette() {
        assert_eq!(
            CENTER11_1_PALETTE_JSON, CENTER01_2_PALETTE_JSON,
            "the fourth centre family's first part reuses the second centre's merged palette verbatim"
        );
    }
}

/// The second library part (`parts/library10_3.json`) is added next:
/// `LIBRARY_10_3_PART_JSON` and `LIBRARY_10_3_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. The `%` char is the jar's weighted
/// cobweb/air entry; the decoder's deterministic pick resolves all four cells
/// to air. Every other char is declared verbatim by `CENTER00_2_PALETTE_JSON`,
/// so the merged palette is that document plus the one `%` entry and no
/// shared palette changes.
#[cfg(test)]
mod library10_3_tests {
    use super::*;

    /// The jar's `parts/library10_3.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1003_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_10_3_PART_JSON).expect("jar library10_3 part parses"),
        )
        .expect("jar library10_3 part decodes");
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

    /// The census measured from the jar bytes (727 non-space cells): `#` 361
    /// stonebrick variants, `%` 4 weighted cobweb/air, `C` 1 chest, `L` 84
    /// bookshelves, `Q` 144 quartz blocks, `S` 56 double slabs, `T` 2 wall
    /// torches, `a` 75 glass. All four `%` cells resolve to air under the
    /// decoder's deterministic pick (each salt lands in the 1000-weight air
    /// bucket of the 40/1000 list).
    #[test]
    fn library1003_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_10_3_PART_JSON, LIBRARY_10_3_PALETTE_JSON, &variants)
                .expect("the embedded jar library10_3 part and merged palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library10_3 cell at the expected coordinate")
        };
        assert_eq!(
            cell(5, 1, 4).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let chest = cell(11, 1, 8);
        assert_eq!(chest.block, "minecraft:chest", "the C char is a chest");
        assert_eq!(
            chest.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the chest is the verbatim north-facing entry"
        );
        assert_eq!(
            cell(0, 0, 1).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 4).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(0, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(4, 2, 4).block,
            "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        for (x, y, z) in [(11, 1, 6), (4, 1, 10), (5, 4, 4), (8, 4, 6)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 84, "84 L cells");
        assert_eq!(count("minecraft:chest"), 1, "one C cell");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(count("minecraft:air"), 4, "the four % cells all pick air");
        assert_eq!(
            placements.len(),
            727,
            "361 # + 4 % + 1 C + 84 L + 144 Q + 56 S + 2 T + 75 a"
        );
    }

    /// `LIBRARY_10_3_PALETTE_JSON` is `CENTER00_2_PALETTE_JSON` verbatim plus the
    /// one `%` weighted entry from the jar's `palettes/common.json` (carried
    /// verbatim by `BUILDING_3_4_PALETTE_JSON`); no shared palette changes.
    #[test]
    fn library1003_palette_is_the_second_centre_palette_plus_the_weighted_percent() {
        let palette = parse_json(LIBRARY_10_3_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(
            entries.len(),
            17,
            "one entry per second-centre entry (16) plus %"
        );
        let base = CENTER00_2_PALETTE_JSON
            .strip_suffix("]}")
            .expect("the second-centre literal ends its palette array");
        assert!(
            LIBRARY_10_3_PALETTE_JSON.starts_with(base),
            "every second-centre declaration is kept byte-identically"
        );
        assert!(
            LIBRARY_10_3_PALETTE_JSON.ends_with(
                "{\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}]}"
            ),
            "the % entry is appended verbatim from the jar's common.json"
        );
        assert!(
            BUILDING_3_4_PALETTE_JSON.contains(
                "{\"char\": \"%\", \"blocks\": [{\"random\": 40, \"block\": \"minecraft:cobweb\"}, {\"random\": 1000, \"block\": \"minecraft:air\"}]}"
            ),
            "the appended entry is the carried palette's own text"
        );
    }
}

/// The third library part (`parts/library10_4.json`) is added next:
/// `LIBRARY_10_4_PART_JSON` and `LIBRARY_10_4_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. The measured bytes are byte-identical to
/// `library10_3` (2,618 B, sha256 `ed29c078…`), so the carried
/// second-centre palette plus the one `%` entry declares every char and no
/// shared palette changes.
#[cfg(test)]
mod library10_4_tests {
    use super::*;

    /// The jar's `parts/library10_4.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1004_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_10_4_PART_JSON).expect("jar library10_4 part parses"),
        )
        .expect("jar library10_4 part decodes");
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

    /// The census measured from the jar bytes (727 non-space cells): `#` 361
    /// stonebrick variants, `%` 4 weighted cobweb/air, `C` 1 chest, `L` 84
    /// bookshelves, `Q` 144 quartz blocks, `S` 56 double slabs, `T` 2 wall
    /// torches, `a` 75 glass. All four `%` cells resolve to air under the
    /// decoder's deterministic pick (each salt lands in the 1000-weight air
    /// bucket of the 40/1000 list).
    #[test]
    fn library1004_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_10_4_PART_JSON, LIBRARY_10_4_PALETTE_JSON, &variants)
                .expect("the embedded jar library10_4 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library10_4 cell at the expected coordinate")
        };
        assert_eq!(
            cell(5, 1, 4).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let chest = cell(11, 1, 8);
        assert_eq!(chest.block, "minecraft:chest", "the C char is a chest");
        assert_eq!(
            chest.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the chest is the verbatim north-facing entry"
        );
        assert_eq!(
            cell(0, 0, 1).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 4).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(0, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(4, 2, 4).block,
            "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        for (x, y, z) in [(11, 1, 6), (4, 1, 10), (5, 4, 4), (8, 4, 6)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 84, "84 L cells");
        assert_eq!(count("minecraft:chest"), 1, "one C cell");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(count("minecraft:air"), 4, "the four % cells all pick air");
        assert_eq!(
            placements.len(),
            727,
            "361 # + 4 % + 1 C + 84 L + 144 Q + 56 S + 2 T + 75 a"
        );
    }

    /// The gate measured both cached jars: `library10_4.json` is byte-identical
    /// to `library10_3.json` (2,618 B, sha256 `ed29c078…`), so the identical
    /// part reuses the carried palette verbatim and introduces no entry; no
    /// shared palette changes.
    #[test]
    fn library1004_is_byte_identical_to_library1003() {
        assert_eq!(
            LIBRARY_10_4_PART_JSON, LIBRARY_10_3_PART_JSON,
            "the jar's library10_4 part is byte-identical to library10_3"
        );
        assert_eq!(
            LIBRARY_10_4_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON,
            "the identical part reuses the carried second-centre palette plus %"
        );
    }
}

/// The fourth library part (`parts/library10_5.json`) is added next:
/// `LIBRARY_10_5_PART_JSON` and `LIBRARY_10_5_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. It is not a twin of the earlier library
/// parts (its census differs: 1,038 non-space cells with a room inside), so
/// every expected value below was re-measured from the jar at the gate.
#[cfg(test)]
mod library10_5_tests {
    use super::*;

    /// The jar's `parts/library10_5.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1005_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_10_5_PART_JSON).expect("jar library10_5 part parses"),
        )
        .expect("jar library10_5 part decodes");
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

    /// The census measured from the jar bytes (1,038 non-space cells): `#` 711
    /// stonebrick variants, `a` 75 glass, `S` 56 double slabs, `Q` 144 quartz
    /// blocks, `L` 33 bookshelves, `F` 6 weighted furniture cells, `1` 3 easy
    /// spawners, `4` 1 hard spawner, `C` 4 north-facing chests, `T` 1 wall
    /// torch and `%` 4 weighted cobweb/air cells. All four `%` cells resolve to
    /// air under the decoder's deterministic pick (each salt lands in the
    /// 1000-weight air bucket of the 40/1000 list), and the weighted `F` picks
    /// are five cobwebs and one crafting table.
    #[test]
    fn library1005_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_10_5_PART_JSON, LIBRARY_10_5_PALETTE_JSON, &variants)
                .expect("the embedded jar library10_5 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library10_5 cell at the expected coordinate")
        };
        assert_eq!(
            cell(5, 1, 3).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let chest = cell(5, 1, 7);
        assert_eq!(chest.block, "minecraft:chest", "the C char is a chest");
        assert_eq!(
            chest.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the chest is the verbatim north-facing entry"
        );
        let torch = cell(3, 2, 3);
        assert_eq!(
            torch.block, "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the wall torch keeps the jar's north facing"
        );
        assert_eq!(
            cell(0, 0, 1).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 4).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(0, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(4, 1, 15).block,
            "minecraft:crafting_table",
            "the weighted F pick at (4,1,15) is a crafting table"
        );
        for (x, y, z) in [(5, 4, 7), (8, 4, 7), (5, 4, 11), (8, 4, 11)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 33, "33 L cells");
        assert_eq!(count("minecraft:chest"), 4, "four C cells");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 1, "one T cell");
        assert_eq!(count("minecraft:spawner"), 4, "three 1 and one 4 spawners");
        assert_eq!(count("minecraft:air"), 4, "the four % cells all pick air");
        assert_eq!(
            placements.len(),
            1038,
            "711 # + 75 a + 56 S + 144 Q + 33 L + 6 F + 4 spawners + 4 C + 1 T + 4 %"
        );
    }

    /// Every char of `library10_5` is declared by the merged library palette
    /// (`CENTER00_2_PALETTE_JSON` plus the one `%` entry), the same document
    /// the earlier library slices carry, so it reuses it verbatim and no
    /// shared palette changes.
    #[test]
    fn library1005_palette_is_the_carried_library_palette() {
        assert_eq!(
            LIBRARY_10_5_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON,
            "the part's chars are all declared by the carried merged library palette"
        );
        let palette = parse_json(LIBRARY_10_5_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_10_5_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The fifth library part (`parts/library10_1.json`) is added next:
/// `LIBRARY_10_1_PART_JSON` and `LIBRARY_10_1_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. It is not a twin of the earlier library
/// parts (676 non-space cells, 36 bookshelves, two wall torches, two weighted
/// `%` cells), so every expected value below was re-measured from the jar at
/// the gate.
#[cfg(test)]
mod library10_1_tests {
    use super::*;

    /// The jar's `parts/library10_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1001_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_10_1_PART_JSON).expect("jar library10_1 part parses"),
        )
        .expect("jar library10_1 part decodes");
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

    /// The census measured from the jar bytes (676 non-space cells): `#` 361
    /// stonebrick variants, `Q` 144 quartz blocks, `a` 75 glass, `S` 56 double
    /// slabs, `L` 36 bookshelves, `%` 2 weighted cobweb/air cells and `T` 2 wall
    /// torches. Both `%` cells resolve to air under the decoder's deterministic
    /// pick (each salt lands in the 1000-weight air bucket of the 40/1000 list).
    #[test]
    fn library1001_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_10_1_PART_JSON, LIBRARY_10_1_PALETTE_JSON, &variants)
                .expect("the embedded jar library10_1 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library10_1 cell at the expected coordinate")
        };
        assert_eq!(
            cell(0, 0, 1).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 4).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(0, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(5, 1, 4).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let torch = cell(4, 2, 4);
        assert_eq!(
            torch.block, "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the wall torch keeps the jar's north facing"
        );
        for (x, y, z) in [(7, 4, 8), (8, 4, 8)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 36, "36 L cells");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(count("minecraft:air"), 2, "the two % cells both pick air");
        assert_eq!(count("minecraft:cobweb"), 0, "no % cell picks cobweb");
        assert_eq!(count("minecraft:stone_bricks"), 355, "355 # cells");
        assert_eq!(
            count("minecraft:cracked_stone_bricks"),
            3,
            "three # cells pick cracked stone bricks"
        );
        assert_eq!(
            count("minecraft:mossy_stone_bricks"),
            3,
            "three # cells pick mossy stone bricks"
        );
        assert_eq!(
            placements.len(),
            676,
            "361 # + 144 Q + 75 a + 56 S + 36 L + 2 T + 2 %"
        );
    }

    /// Every char of `library10_1` is declared by the merged library palette
    /// (`CENTER00_2_PALETTE_JSON` plus the one `%` entry), the same document
    /// the earlier library slices carry, so it reuses it verbatim and no
    /// shared palette changes.
    #[test]
    fn library1001_palette_is_the_carried_library_palette() {
        assert_eq!(
            LIBRARY_10_1_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON,
            "the part's chars are all declared by the carried merged library palette"
        );
        let palette = parse_json(LIBRARY_10_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_10_1_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// `LIBRARY_11_1_PART_JSON` and `LIBRARY_11_1_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. It is not a twin of the earlier library
/// parts (688 non-space cells, 48 bookshelves, two wall torches, two weighted
/// `%` cells), so every expected value below was re-measured from the jar at
/// the gate.
#[cfg(test)]
mod library11_1_tests {
    use super::*;

    /// The jar's `parts/library11_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1101_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_11_1_PART_JSON).expect("jar library11_1 part parses"),
        )
        .expect("jar library11_1 part decodes");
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

    /// The census measured from the jar bytes (688 non-space cells): `#` 361
    /// stonebrick variants, `Q` 144 quartz blocks, `a` 75 glass, `S` 56 double
    /// slabs, `L` 48 bookshelves, `%` 2 weighted cobweb/air cells and `T` 2 wall
    /// torches. Both `%` cells resolve to air under the decoder's deterministic
    /// pick (each salt lands in the 1000-weight air bucket of the 40/1000 list).
    #[test]
    fn library1101_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_11_1_PART_JSON, LIBRARY_11_1_PALETTE_JSON, &variants)
                .expect("the embedded jar library11_1 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library11_1 cell at the expected coordinate")
        };
        assert_eq!(
            cell(13, 0, 1).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 1).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(15, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(6, 1, 4).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let torch = cell(5, 2, 4);
        assert_eq!(
            torch.block, "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the wall torch keeps the jar's north facing"
        );
        for (x, y, z) in [(6, 4, 5), (7, 4, 7)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 48, "48 L cells");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(count("minecraft:air"), 2, "the two % cells both pick air");
        assert_eq!(count("minecraft:cobweb"), 0, "no % cell picks cobweb");
        assert_eq!(count("minecraft:stone_bricks"), 356, "356 # cells");
        assert_eq!(
            count("minecraft:cracked_stone_bricks"),
            3,
            "three # cells pick cracked stone bricks"
        );
        assert_eq!(
            count("minecraft:mossy_stone_bricks"),
            2,
            "two # cells pick mossy stone bricks"
        );
        assert_eq!(
            placements.len(),
            688,
            "361 # + 144 Q + 75 a + 56 S + 48 L + 2 T + 2 %"
        );
    }

    /// Every char of `library11_1` is declared by the merged library palette
    /// (`CENTER00_2_PALETTE_JSON` plus the one `%` entry), the same document
    /// the earlier library slices carry, so it reuses it verbatim and no
    /// shared palette changes.
    #[test]
    fn library1101_palette_is_the_carried_library_palette() {
        assert_eq!(
            LIBRARY_11_1_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON,
            "the part's chars are all declared by the carried merged library palette"
        );
        let palette = parse_json(LIBRARY_11_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_11_1_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The seventh library part is not a twin of the earlier library parts (708
/// non-space cells, 32 bookshelves, two wall torches, six weighted `%` cells
/// of which one picks cobweb), so every expected value below was re-measured
/// from the jar at the gate.
#[cfg(test)]
mod library11_2_tests {
    use super::*;

    /// The jar's `parts/library11_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library1102_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_11_2_PART_JSON).expect("jar library11_2 part parses"),
        )
        .expect("jar library11_2 part decodes");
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

    /// The census measured from the jar bytes (708 non-space cells): `#` 361
    /// stonebrick variants, `Q` 176 quartz blocks, `a` 75 glass, `S` 56 double
    /// slabs, `L` 32 bookshelves, `%` 6 weighted cobweb/air cells and `T` 2 wall
    /// torches. The six `%` cells resolve under the decoder's deterministic
    /// pick: (7,4,6) lands in the 40-weight cobweb bucket, the other five in
    /// the 1000-weight air bucket.
    #[test]
    fn library1102_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_11_2_PART_JSON, LIBRARY_11_2_PALETTE_JSON, &variants)
                .expect("the embedded jar library11_2 part and carried palette decode");

        let cell = |dx, dy, dz| {
            placements
                .iter()
                .find(|p| p.dx == dx && p.dy == dy && p.dz == dz)
                .expect("a library11_2 cell at the expected coordinate")
        };
        assert_eq!(
            cell(13, 0, 0).block,
            "minecraft:smooth_stone_slab",
            "the S char is a double slab"
        );
        assert_eq!(
            cell(0, 0, 0).block,
            "minecraft:quartz_block",
            "the Q char is a quartz block"
        );
        assert_eq!(
            cell(15, 1, 0).block,
            "minecraft:glass",
            "the a char is glass"
        );
        assert_eq!(
            cell(6, 1, 4).block,
            "minecraft:bookshelf",
            "the L char is a bookshelf"
        );
        let torch = cell(5, 2, 4);
        assert_eq!(
            torch.block, "minecraft:wall_torch",
            "the T char is a wall torch"
        );
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the wall torch keeps the jar's north facing"
        );
        assert_eq!(
            cell(7, 4, 6).block,
            "minecraft:cobweb",
            "the weighted % pick at (7,4,6) is cobweb"
        );
        for (x, y, z) in [(9, 4, 4), (8, 4, 6), (10, 4, 9), (6, 4, 10), (3, 4, 14)] {
            assert_eq!(
                cell(x, y, z).block,
                "minecraft:air",
                "the weighted % pick at ({x},{y},{z}) is air"
            );
        }

        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:bookshelf"), 32, "32 L cells");
        assert_eq!(count("minecraft:quartz_block"), 176, "176 Q cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(count("minecraft:air"), 5, "five % cells pick air");
        assert_eq!(count("minecraft:cobweb"), 1, "one % cell picks cobweb");
        assert_eq!(count("minecraft:stone_bricks"), 356, "356 # cells");
        assert_eq!(
            count("minecraft:cracked_stone_bricks"),
            3,
            "three # cells pick cracked stone bricks"
        );
        assert_eq!(
            count("minecraft:mossy_stone_bricks"),
            2,
            "two # cells pick mossy stone bricks"
        );
        assert_eq!(
            placements.len(),
            708,
            "361 # + 176 Q + 75 a + 56 S + 32 L + 2 T + 6 %"
        );
    }

    /// Every char of `library11_2` (`#` `%` `L` `Q` `S` `T` `a`) is declared by
    /// the merged library palette (`CENTER00_2_PALETTE_JSON` plus the one `%`
    /// entry), the same document the earlier library slices carry, so it reuses
    /// it verbatim and no shared palette changes.
    #[test]
    fn library1102_palette_is_the_carried_library_palette() {
        assert_eq!(
            LIBRARY_11_2_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON,
            "the part's chars are all declared by the carried merged library palette"
        );
        let palette = parse_json(LIBRARY_11_2_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_11_2_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The eighth library part (`parts/library00_1.json`) is added next:
/// `LIBRARY_00_1_PART_JSON` and `LIBRARY_00_1_PALETTE_JSON` are unresolved until
/// the jar bytes are carried. Measured at the gate: 2,618 B, sha256
/// `68c356bb…`, 16x16, six slices, 697 non-space cells; it is not a twin of any
/// earlier library part. Its `w` and `:` chars are not declared by the carried
/// merged library palette, so the part's palette is that document plus those
/// two entries from the jar's `palettes/default.json`; no shared palette
/// changes.
#[cfg(test)]
mod library00_1_tests {
    use super::*;

    /// The jar's `parts/library00_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library0001_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_00_1_PART_JSON).expect("jar library00_1 part parses"),
        )
        .expect("jar library00_1 part decodes");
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

    /// The census measured from the jar bytes (697 non-space cells): `#` 351
    /// stonebrick variants (342 stone bricks, 5 cracked, 4 mossy), `Q` 134
    /// quartz blocks, `a` 75 glass, `S` 56 double slabs, `:` 30 iron bars,
    /// `L` 24 bookshelves, `)` 12 quartz stairs, `w` 10 cobblestone walls,
    /// `%` 3 weighted cells (all air) and `T` 2 wall torches.
    #[test]
    fn library0001_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_00_1_PART_JSON, LIBRARY_00_1_PALETTE_JSON, &variants)
                .expect("the embedded jar library00_1 part and merged palette decode");
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:stone_bricks"), 342, "342 # cells");
        assert_eq!(
            count("minecraft:cracked_stone_bricks"),
            5,
            "five # cells pick cracked stone bricks"
        );
        assert_eq!(
            count("minecraft:mossy_stone_bricks"),
            4,
            "four # cells pick mossy stone bricks"
        );
        assert_eq!(count("minecraft:quartz_block"), 134, "134 Q cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:iron_bars"), 30, "30 : cells");
        assert_eq!(count("minecraft:bookshelf"), 24, "24 L cells");
        assert_eq!(count("minecraft:quartz_stairs"), 12, "12 ) cells");
        assert_eq!(count("minecraft:cobblestone_wall"), 10, "10 w cells");
        assert_eq!(count("minecraft:air"), 3, "the three % cells all pick air");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        assert_eq!(
            placements.len(),
            697,
            "351 # + 134 Q + 75 a + 56 S + 30 : + 24 L + 12 ) + 10 w + 3 % + 2 T"
        );
    }

    /// Every char of `library00_1` (`#` `%` `)` `:` `L` `Q` `S` `T` `a` `w`) is
    /// declared by the merged palette: `LIBRARY_10_3_PALETTE_JSON` verbatim plus
    /// the `w` and `:` entries from the jar's `default.json`; no shared palette
    /// changes.
    #[test]
    fn library0001_palette_is_the_carried_library_palette_plus_w_and_colon() {
        let base = LIBRARY_10_3_PALETTE_JSON
            .strip_suffix("]}")
            .expect("the merged library literal ends its palette array");
        assert!(
            LIBRARY_00_1_PALETTE_JSON.starts_with(base),
            "every merged library declaration is kept byte-identically"
        );
        assert!(
            LIBRARY_00_1_PALETTE_JSON.ends_with(
                "{\"char\": \"w\", \"block\": \"minecraft:cobblestone_wall\"}, {\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}"
            ),
            "the w and : entries are appended verbatim from the jar's default.json"
        );
        let palette = parse_json(LIBRARY_00_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 19, "17 merged library entries plus w and :");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_00_1_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The ninth library part (`parts/library01_1.json`) is added next:
/// `LIBRARY_01_1_PART_JSON` and `LIBRARY_01_1_PALETTE_JSON` are unresolved until
/// the jar bytes are carried. Measured at the gate: 2,618 B, sha256
/// `383e176e…`, 16x16, six slices, 691 non-space cells; it is not a twin of any
/// earlier library part. Every one of its chars (`#` `%` `L` `Q` `S` `T` `a`) is
/// declared by the carried merged library palette, so its palette is that
/// document verbatim; no shared palette changes.
#[cfg(test)]
mod library01_1_tests {
    use super::*;

    /// The jar's `parts/library01_1.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library0101_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_01_1_PART_JSON).expect("jar library01_1 part parses"),
        )
        .expect("jar library01_1 part decodes");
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

    /// The census measured from the jar bytes (691 non-space cells): `#` 361
    /// stonebrick variants (356 stone bricks, 3 cracked, 2 mossy), `Q` 144
    /// quartz blocks, `a` 75 glass, `S` 56 double slabs, `L` 48 bookshelves,
    /// `%` 5 weighted cells (all air) and `T` 2 wall torches.
    #[test]
    fn library0101_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_01_1_PART_JSON, LIBRARY_01_1_PALETTE_JSON, &variants)
                .expect("the embedded jar library01_1 part and merged palette decode");
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        let bricks = count("minecraft:stone_bricks");
        let cracked = count("minecraft:cracked_stone_bricks");
        let mossy = count("minecraft:mossy_stone_bricks");
        assert_eq!(bricks, 356, "356 # cells");
        assert_eq!(cracked, 3, "three # cells pick cracked stone bricks");
        assert_eq!(mossy, 2, "two # cells pick mossy stone bricks");
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:bookshelf"), 48, "48 L cells");
        assert_eq!(count("minecraft:air"), 5, "the five % cells all pick air");
        assert_eq!(count("minecraft:wall_torch"), 2, "two T cells");
        let total = placements.len();
        assert_eq!(total, 691, "361 # + 144 Q + 75 a + 56 S + 48 L + 5 % + 2 T");
    }

    /// Every char of `library01_1` (`#` `%` `L` `Q` `S` `T` `a`) is declared by
    /// the carried merged library palette, so `LIBRARY_01_1_PALETTE_JSON` is
    /// `LIBRARY_10_3_PALETTE_JSON` verbatim; no shared palette changes.
    #[test]
    fn library0101_palette_is_the_carried_library_palette_verbatim() {
        assert_eq!(LIBRARY_01_1_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON);
        let palette = parse_json(LIBRARY_01_1_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 17, "the merged library palette's entries");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_01_1_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The tenth library part (`parts/library01_2.json`) is added next:
/// `LIBRARY_01_2_PART_JSON` and `LIBRARY_01_2_PALETTE_JSON` are unresolved until
/// the jar bytes are carried. Measured at the gate: 2,618 B, sha256
/// `33392272…`, 16x16, six slices, 676 non-space cells; it is not a twin of any
/// earlier library part. Every one of its chars (`#` `*` `L` `Q` `S` `a`) is
/// declared by the carried merged library palette, so its palette is that
/// document verbatim; no shared palette changes.
#[cfg(test)]
mod library01_2_tests {
    use super::*;

    /// The jar's `parts/library01_2.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library0102_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_01_2_PART_JSON).expect("jar library01_2 part parses"),
        )
        .expect("jar library01_2 part decodes");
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

    /// The census measured from the jar bytes (676 non-space cells): `#` 361
    /// stonebrick variants (356 stone bricks, 3 cracked, 2 mossy), `Q` 164
    /// quartz blocks, `a` 75 glass, `S` 56 double slabs, `L` 16 bookshelves and
    /// `*` 4 potted cacti.
    #[test]
    fn library0102_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_01_2_PART_JSON, LIBRARY_01_2_PALETTE_JSON, &variants)
                .expect("the embedded jar library01_2 part and merged palette decode");
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        let bricks = count("minecraft:stone_bricks");
        let cracked = count("minecraft:cracked_stone_bricks");
        let mossy = count("minecraft:mossy_stone_bricks");
        assert_eq!(bricks, 356, "356 # cells");
        assert_eq!(cracked, 3, "three # cells pick cracked stone bricks");
        assert_eq!(mossy, 2, "two # cells pick mossy stone bricks");
        assert_eq!(count("minecraft:quartz_block"), 164, "164 Q cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:bookshelf"), 16, "16 L cells");
        assert_eq!(count("minecraft:potted_cactus"), 4, "four * cells");
        let total = placements.len();
        assert_eq!(total, 676, "361 # + 164 Q + 75 a + 56 S + 16 L + 4 *");
    }

    /// Every char of `library01_2` (`#` `*` `L` `Q` `S` `a`) is declared by
    /// the carried merged library palette, so `LIBRARY_01_2_PALETTE_JSON` is
    /// `LIBRARY_10_3_PALETTE_JSON` verbatim; no shared palette changes.
    #[test]
    fn library0102_palette_is_the_carried_library_palette_verbatim() {
        assert_eq!(LIBRARY_01_2_PALETTE_JSON, LIBRARY_10_3_PALETTE_JSON);
        let palette = parse_json(LIBRARY_01_2_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(entries.len(), 17, "the merged library palette's entries");
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_01_2_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// `LIBRARY_01_3_PART_JSON` and `LIBRARY_01_3_PALETTE_JSON` are unresolved
/// until the jar bytes are carried. Measured at the gate: 2,618 B, sha256
/// `202b32ed…`, 16x16, six slices, 726 non-space cells; it is not a twin of any
/// earlier library part (a sha diff against all 207 part files finds only
/// itself). Its `:` char is the one char the carried merged library palette
/// does not declare, so its palette is that document plus the jar
/// `default.json` entry; no shared palette changes.
#[cfg(test)]
mod library01_3_tests {
    use super::*;

    /// The jar's `parts/library01_3.json` is 16x16 with six slices, every slice
    /// sixteen rows of sixteen chars.
    #[test]
    fn embedded_library0103_part_has_six_16x16_layers() {
        let part = Part::from_json(
            &parse_json(LIBRARY_01_3_PART_JSON).expect("jar library01_3 part parses"),
        )
        .expect("jar library01_3 part decodes");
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

    /// The census measured from the jar bytes (726 non-space cells): `#` 395
    /// stonebrick variants (388 stone bricks, 4 cracked, 3 mossy), `Q` 144
    /// quartz blocks, `a` 75 glass, `S` 56 double slabs, `:` 36 iron bars,
    /// `L` 18 bookshelves, `F` 1 weighted furniture cell (cobweb at (2,1,14))
    /// and `T` 1 north-facing wall torch at (7,2,12).
    #[test]
    fn library0103_chars_resolve_to_the_jar_blocks() {
        let variants = VariantTable::from_files(&[("stonebrick", STONEBRICK_VARIANT_JSON)])
            .expect("the jar's stonebrick variant decodes");
        let placements =
            decode_city_with_variants(LIBRARY_01_3_PART_JSON, LIBRARY_01_3_PALETTE_JSON, &variants)
                .expect("the embedded jar library01_3 part and merged palette decode");
        let count = |id: &str| placements.iter().filter(|p| p.block == id).count();
        assert_eq!(count("minecraft:stone_bricks"), 388, "388 # cells");
        assert_eq!(
            count("minecraft:cracked_stone_bricks"),
            4,
            "four # cells pick cracked"
        );
        assert_eq!(
            count("minecraft:mossy_stone_bricks"),
            3,
            "three # cells pick mossy"
        );
        assert_eq!(count("minecraft:quartz_block"), 144, "144 Q cells");
        assert_eq!(count("minecraft:glass"), 75, "75 a cells");
        assert_eq!(count("minecraft:smooth_stone_slab"), 56, "56 S cells");
        assert_eq!(count("minecraft:iron_bars"), 36, "36 : cells");
        assert_eq!(count("minecraft:bookshelf"), 18, "18 L cells");
        assert_eq!(count("minecraft:cobweb"), 1, "the one F cell picks cobweb");
        assert_eq!(count("minecraft:wall_torch"), 1, "the one T cell");
        let torch = placements
            .iter()
            .find(|p| p.block == "minecraft:wall_torch")
            .expect("the T cell resolves to a wall torch");
        assert_eq!(
            (torch.dx, torch.dy, torch.dz),
            (7, 2, 12),
            "the T cell is at (7,2,12)"
        );
        assert_eq!(
            torch.properties,
            vec![("facing".to_string(), "north".to_string())],
            "the wall torch faces north"
        );
        assert_eq!(
            placements.len(),
            726,
            "388+4+3 # + 144 Q + 75 a + 56 S + 36 : + 18 L + 1 F + 1 T"
        );
    }

    /// The part's `:` char is not declared by the carried merged library
    /// palette, so `LIBRARY_01_3_PALETTE_JSON` is `LIBRARY_10_3_PALETTE_JSON`
    /// verbatim plus the one iron-bars entry from the jar's `default.json`; no
    /// shared palette changes.
    #[test]
    fn library0103_palette_is_the_carried_library_palette_plus_the_jar_iron_bars() {
        let base = LIBRARY_10_3_PALETTE_JSON
            .strip_suffix("]}")
            .expect("the merged library literal ends its palette array");
        assert!(
            LIBRARY_01_3_PALETTE_JSON.starts_with(base),
            "every merged library declaration is kept byte-identically"
        );
        assert!(
            LIBRARY_01_3_PALETTE_JSON
                .ends_with("{\"char\": \":\", \"block\": \"minecraft:iron_bars\"}]}"),
            "the : entry is appended verbatim from the jar's default.json"
        );
        let palette = parse_json(LIBRARY_01_3_PALETTE_JSON).expect("the merged palette parses");
        let entries = palette
            .get("palette")
            .and_then(Json::as_arr)
            .expect("the merged palette has a palette array");
        assert_eq!(
            entries.len(),
            18,
            "the merged library palette's 17 entries plus :"
        );
        let declared: Vec<char> = entries
            .iter()
            .filter_map(|e| e.get("char").and_then(Json::as_str))
            .filter_map(|s| s.chars().next())
            .collect();
        let part = Part::from_json(&parse_json(LIBRARY_01_3_PART_JSON).expect("part parses"))
            .expect("part decodes");
        for layer in &part.slices {
            for row in layer {
                for ch in row.chars().filter(|c| *c != ' ') {
                    assert!(
                        declared.contains(&ch),
                        "the part's char {ch:?} is not declared by the merged palette"
                    );
                }
            }
        }
    }
}

/// The first of the nine large-street family: `parts/street_large_none.json`
/// (511 B, sha256 `195d9b03…`) is a 16x16 single layer whose border is the
/// street char `b` and whose interior is the large street `l`, with a 2x2
/// `q` quartz core. It names `refpalette: "street_large"`, whose two entries
/// (`l`, `q`) `STREET_PALETTE_JSON` does not declare, so
/// `STREET_LARGE_NONE_PALETTE_JSON` is that document plus the carried `b`
/// entry; no shared palette changes.
#[cfg(test)]
mod street_large_none_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargenone/gate-facts.log`): 16x16, one slice, 256 non-space
    /// cells (no spaces), census `b` 60, `l` 192 and `q` 4; the jar
    /// `refpalette` is `street_large` and there is no `meta`.
    #[test]
    fn embedded_street_large_none_part_has_one_16x16_layer() {
        let doc =
            parse_json(STREET_LARGE_NONE_PART_JSON).expect("jar street_large_none part parses");
        let part = Part::from_json(&doc).expect("jar street_large_none part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert_eq!(doc.get("meta"), None, "the part carries no meta");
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
        assert_eq!(census('b'), 60, "60 border cells");
        assert_eq!(census('l'), 192, "192 large-street cells");
        assert_eq!(census('q'), 4, "4 quartz cells");
        assert_eq!(census(' '), 0, "no spaces");

        // The l cells are the interior only: no l at local x=0 or z=0, so
        // the inclusive 17x17 fill window adds no rim copy and the in-game
        // slab count is exactly 192.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'l')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 192, "192 l cells collected");
        let x0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let z0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let corner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(x0, 0, "no l cell at local x=0, so the x=16 rim adds 0");
        assert_eq!(z0, 0, "no l cell at local z=0, so the z=16 rim adds 0");
        assert_eq!(corner, 0, "no corner double count");
        assert_eq!(
            slab.len() + x0 + z0 + corner,
            192,
            "the 17x17 window slab count"
        );
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(
            quartz,
            vec![(7, 0, 7), (8, 0, 7), (7, 0, 8), (8, 0, 8)],
            "the q cells are the 2x2 centre core"
        );
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `q` to smooth quartz and every `b` to
    /// structure_void.
    #[test]
    fn street_large_none_chars_resolve_to_192_slabs_and_4_quartz() {
        let placements = decode_city(STREET_LARGE_NONE_PART_JSON, STREET_LARGE_NONE_PALETTE_JSON)
            .expect("the embedded jar street_large_none part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 192, "the 192 l cells resolve to double slabs");
        for p in &slabs {
            assert_eq!(p.dy, 0, "every l cell sits in slice 0");
            assert_eq!(
                p.properties,
                vec![("type".to_string(), "double".to_string())],
                "the l entry keeps the jar type=double property"
            );
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            4,
            "the 4 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            60,
            "the 60 b cells resolve to structure_void"
        );
        // Differential: the plain street part writes 64 slabs and no
        // quartz; the large street writes 192 slabs around a quartz core.
        let street_none = decode_city(STREET_NONE_PART_JSON, STREET_PALETTE_JSON)
            .expect("the embedded jar street_none part decodes");
        assert_eq!(
            street_none
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            64,
            "the plain street part writes 64 double slabs"
        );
        assert_eq!(
            street_none
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            0,
            "and no quartz"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l` and `q` entries.
    #[test]
    fn street_large_none_palette_is_the_street_palette_plus_the_jar_street_large() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_NONE_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_NONE_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_NONE_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        assert_eq!(
            declared(STREET_LARGE_NONE_PALETTE_JSON, 'S'),
            None,
            "the large street authors no S slab"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_NONE_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}

/// The second of the nine large-street family: `parts/street_large_stair.json`
/// (3,198 B, sha256 `0b6c627a…`) is a 16x16 seven-layer stair whose `l` run
/// shrinks by two cells per layer with one `_` bottom slab at its end, around a
/// two-column `q` quartz wall. It names `refpalette: "street_large"`, whose two
/// entries (`l`, `q`) `STREET_PALETTE_JSON` does not declare and whose `_` is a
/// jar `default.json` entry, so `STREET_LARGE_STAIR_PALETTE_JSON` is that
/// document plus the carried `b` entry; no shared palette changes.
#[cfg(test)]
mod street_large_stair_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargestair/gate-facts.log`): 16x16, seven slices, 1,792
    /// non-space cells (no spaces), census `_` 84, `b` 812, `l` 768 and `q`
    /// 128; the jar `refpalette` is `street_large` and the private `meta`
    /// (`z1` 1 / `z2` 14) is carried byte-identically and ignored by the
    /// decoder.
    #[test]
    fn embedded_street_large_stair_part_has_seven_16x16_layers() {
        let doc =
            parse_json(STREET_LARGE_STAIR_PART_JSON).expect("jar street_large_stair part parses");
        let part = Part::from_json(&doc).expect("jar street_large_stair part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 7, "the part has seven slices");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        let meta = doc
            .get("meta")
            .and_then(Json::as_arr)
            .expect("the part has a meta array");
        assert_eq!(meta.len(), 2, "two meta entries");
        assert_eq!(
            meta[0].get("key").and_then(Json::as_str),
            Some("z1"),
            "first meta key"
        );
        assert_eq!(meta[0].get("integer").and_then(Json::as_usize), Some(1));
        assert_eq!(
            meta[1].get("key").and_then(Json::as_str),
            Some("z2"),
            "second meta key"
        );
        assert_eq!(meta[1].get("integer").and_then(Json::as_usize), Some(14));
        let mut cells = 0usize;
        for (y, layer) in part.slices.iter().enumerate() {
            assert_eq!(layer.len(), 16, "slice {y} has 16 rows");
            for (z, row) in layer.iter().enumerate() {
                assert_eq!(row.chars().count(), 16, "slice {y} row {z} is 16 chars");
                cells += row.chars().filter(|&ch| ch != ' ').count();
            }
        }
        assert_eq!(cells, 1792, "the part has 1792 non-space cells");
        let census = |ch: char| {
            part.slices
                .iter()
                .flat_map(|layer| layer.iter())
                .flat_map(|row| row.chars())
                .filter(|&c| c == ch)
                .count()
        };
        assert_eq!(census('_'), 84, "84 bottom-slab cells");
        assert_eq!(census('b'), 812, "812 border cells");
        assert_eq!(census('l'), 768, "768 large-street cells");
        assert_eq!(census('q'), 128, "128 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's quartz fill: the q wall sits at
        // local x=0 in 2 rows of each of the 7 slices (14 cells), so the
        // inclusive 17x7x2 window adds 14 x-rim copies to the 128 q cells.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 128, "128 q cells collected");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 14, "2 rows x 7 slices of q cells at local x=0");
        assert_eq!(qz0, 0, "no q cell at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            142,
            "the 17x7x2 window quartz count"
        );

        // The slab window the street_stair fill overlaps: 768 l + 84 `_`
        // cells, 84 of them at local x=0, none at z=0 or the corner.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'l' || *ch == '_')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 852, "852 slab cells (768 l + 84 _)");
        let sx0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let sz0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let scorner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(sx0, 84, "the l cells at local x=0");
        assert_eq!(sz0, 0, "no slab cell at local z=0");
        assert_eq!(scorner, 0, "no slab cell at the corner");
        assert_eq!(
            slab.len() + sx0 + sz0 + scorner,
            936,
            "the 17x17x7 window slab count"
        );
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `_` to the bottom slab, every `q` to smooth
    /// quartz and every `b` to structure_void.
    #[test]
    fn street_large_stair_chars_resolve_to_852_slabs_and_128_quartz() {
        let placements = decode_city(
            STREET_LARGE_STAIR_PART_JSON,
            STREET_LARGE_STAIR_PALETTE_JSON,
        )
        .expect("the embedded jar street_large_stair part and merged palette decode");
        assert_eq!(
            placements.len(),
            1792,
            "every non-space cell is a placement"
        );
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 852, "the 768 l + 84 _ cells resolve to slabs");
        let doubles = slabs
            .iter()
            .filter(|p| p.properties == vec![("type".to_string(), "double".to_string())])
            .count();
        assert_eq!(doubles, 768, "the 768 l cells are double slabs");
        let bottoms = slabs
            .iter()
            .filter(|p| p.properties == vec![("type".to_string(), "bottom".to_string())])
            .count();
        assert_eq!(bottoms, 84, "the 84 _ cells are bottom slabs");
        for p in &slabs {
            assert!((0..7).contains(&p.dy), "every slab sits in slices 0..6");
        }
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            128,
            "the 128 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            812,
            "the 812 b cells resolve to structure_void"
        );
        // Differential: street_large_none is one layer of 192 double slabs and
        // 4 quartz; this part is seven layers with a bottom-slab variant.
        let none = decode_city(STREET_LARGE_NONE_PART_JSON, STREET_LARGE_NONE_PALETTE_JSON)
            .expect("the embedded jar street_large_none part decodes");
        assert_eq!(
            none.iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the first large-street part writes 192 slabs"
        );
        assert_eq!(
            none.iter()
                .filter(|p| p
                    .properties
                    .iter()
                    .any(|(k, v)| k == "type" && v == "bottom"))
                .count(),
            0,
            "and no bottom slab"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l`/`q` entries and the jar
    /// `default.json` `_` entry.
    #[test]
    fn street_large_stair_palette_is_street_large_plus_border_and_bottom_slab() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_STAIR_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q', '_'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_STAIR_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_STAIR_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        assert_eq!(
            declared(STREET_LARGE_STAIR_PALETTE_JSON, '_'),
            Some((
                Some("minecraft:smooth_stone_slab[type=bottom]".to_string()),
                None
            )),
            "the merged palette adds the jar default.json _ entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_STAIR_PALETTE_JSON),
            4,
            "the two street_large entries plus the carried b and _ entries"
        );
    }
}

/// The third of the nine large-street family: `parts/street_large_straight.json`
/// (511 B, sha256 `913ba927…`) is a 16x16 single layer whose border is the
/// street char `b`, whose interior is the large-street char `l` and whose two
/// middle rows are the `q` quartz cross-street. It names
/// `refpalette: "street_large"` like the other two decoded parts of the family,
/// so `STREET_LARGE_STRAIGHT_PALETTE_JSON` is that document plus the carried
/// `b` entry; no shared palette changes.
#[cfg(test)]
mod street_large_straight_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargestraight/gate-facts.log`): 16x16, one slice, 256
    /// non-space cells (no spaces), census `b` 32, `l` 192 and `q` 32; the jar
    /// `refpalette` is `street_large` and the part carries no `meta`.
    #[test]
    fn embedded_street_large_straight_part_has_one_16x16_layer() {
        let doc = parse_json(STREET_LARGE_STRAIGHT_PART_JSON)
            .expect("jar street_large_straight part parses");
        let part = Part::from_json(&doc).expect("jar street_large_straight part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert!(doc.get("meta").is_none(), "the part carries no meta");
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
        assert_eq!(census('b'), 32, "32 border cells");
        assert_eq!(census('l'), 192, "192 large-street cells");
        assert_eq!(census('q'), 32, "32 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's slab fill: the l cells sit at
        // local x=0 in 12 cells (none at z=0 or the corner), so the
        // inclusive 17x17 window adds 12 x-rim copies to the 192 l cells.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'l')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 192, "192 l cells");
        let sx0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let sz0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let scorner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(sx0, 12, "12 l cells at local x=0");
        assert_eq!(sz0, 0, "no l cell at local z=0");
        assert_eq!(scorner, 0, "no l cell at the corner");
        assert_eq!(
            slab.len() + sx0 + sz0 + scorner,
            204,
            "the 17x17 window slab count"
        );

        // The q cross-street: 32 cells, 2 of them at local x=0, none at
        // z=0 or the corner, so the 17x17 window quartz count is 34.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 32, "32 q cells");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 2, "2 q cells at local x=0");
        assert_eq!(qz0, 0, "no q cell at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            34,
            "the 17x17 window quartz count"
        );
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `q` to smooth quartz and every `b` to
    /// structure_void. The differential against `street_large_none` shows the
    /// same 192 slabs but 32 quartz cells instead of 4.
    #[test]
    fn street_large_straight_chars_resolve_to_192_slabs_and_32_quartz() {
        let placements = decode_city(
            STREET_LARGE_STRAIGHT_PART_JSON,
            STREET_LARGE_STRAIGHT_PALETTE_JSON,
        )
        .expect("the embedded jar street_large_straight part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 192, "the 192 l cells resolve to slabs");
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every slab is a double slab"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            32,
            "the 32 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            32,
            "the 32 b cells resolve to structure_void"
        );
        let none = decode_city(STREET_LARGE_NONE_PART_JSON, STREET_LARGE_NONE_PALETTE_JSON)
            .expect("the embedded jar street_large_none part decodes");
        assert_eq!(
            none.iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the first large-street part writes the same 192 slabs"
        );
        assert_eq!(
            none.iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            4,
            "but only 4 quartz cells, against this part's 32"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l`/`q` entries.
    #[test]
    fn street_large_straight_palette_is_street_large_plus_border() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_STRAIGHT_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_STRAIGHT_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_STRAIGHT_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_STRAIGHT_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}

/// The fourth of the nine large-street family: `parts/street_large_full.json`
/// (511 B, sha256 `bdef92db…`) is a 16x16 single layer of the large-street `l`
/// interior around a two-row `q` quartz cross-street, with the street border
/// `b` at the four corners. It names `refpalette: "street_large"` like the
/// other decoded parts of the family and is byte-identical to
/// `street_large_all.json` (its only twin among the 207 part files), so
/// `STREET_LARGE_FULL_PALETTE_JSON` is that document plus the carried `b`
/// entry; no shared palette changes.
#[cfg(test)]
mod street_large_full_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargefull/gate-facts.log`): 16x16, one slice, 256 non-space
    /// cells (no spaces), census `b` 4, `l` 192 and `q` 60; the jar
    /// `refpalette` is `street_large` and the part carries no `meta`.
    #[test]
    fn embedded_street_large_full_part_has_one_16x16_layer() {
        let doc = parse_json(STREET_LARGE_FULL_PART_JSON).expect("the part parses");
        let part = Part::from_json(&doc).expect("jar street_large_full part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert!(doc.get("meta").is_none(), "the part carries no meta");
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
        assert_eq!(census('b'), 4, "4 border cells");
        assert_eq!(census('l'), 192, "192 large-street cells");
        assert_eq!(census('q'), 60, "60 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's quartz fill: 12 l cells sit at
        // local x=0, 12 at z=0 and none at the corner, so the inclusive
        // 17x17 window counts 192 + 12 + 12 = 216 slabs.
        let slab: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'l')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(slab.len(), 192, "192 l cells");
        let sx0 = slab.iter().filter(|(dx, _, _)| *dx == 0).count();
        let sz0 = slab.iter().filter(|(_, _, dz)| *dz == 0).count();
        let scorner = slab
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(sx0, 12, "12 l cells at local x=0");
        assert_eq!(sz0, 12, "12 l cells at local z=0");
        assert_eq!(scorner, 0, "no l cell at the corner");
        assert_eq!(
            slab.len() + sx0 + sz0 + scorner,
            216,
            "the 17x17 window slab count"
        );

        // The q cross-street: 60 cells, 2 at local x=0, 2 at z=0 and none at
        // the corner, so the 17x17 window quartz count is 64.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 60, "60 q cells");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 2, "2 q cells at local x=0");
        assert_eq!(qz0, 2, "2 q cells at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            64,
            "the 17x17 window quartz count"
        );
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `q` to smooth quartz and every `b` to
    /// structure_void. The differential against `street_large_straight` shows
    /// the same 192 slabs but 60 quartz cells instead of 32.
    #[test]
    fn street_large_full_chars_resolve_to_192_slabs_and_60_quartz() {
        let part_json = STREET_LARGE_FULL_PART_JSON;
        let palette_json = STREET_LARGE_FULL_PALETTE_JSON;
        let placements = decode_city(part_json, palette_json)
            .expect("the embedded jar street_large_full part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 192, "the 192 l cells resolve to slabs");
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every slab is a double slab"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            60,
            "the 60 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            4,
            "the 4 corner b cells resolve to structure_void"
        );
        let straight_part = STREET_LARGE_STRAIGHT_PART_JSON;
        let straight_palette = STREET_LARGE_STRAIGHT_PALETTE_JSON;
        let straight = decode_city(straight_part, straight_palette)
            .expect("the embedded jar street_large_straight part decodes");
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the third large-street part writes the same 192 slabs"
        );
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            32,
            "but only 32 quartz cells, against this part's 60"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l`/`q` entries.
    #[test]
    fn street_large_full_palette_is_street_large_plus_border() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_FULL_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_FULL_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_FULL_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_FULL_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}

/// The fifth of the nine large-street family: `parts/street_large_all.json`
/// (511 B, sha256 `bdef92db…`) is the byte-identical twin of the previous
/// slice's `street_large_full`, so `STREET_LARGE_ALL_PART_JSON` and
/// `STREET_LARGE_ALL_PALETTE_JSON` carry that part and palette verbatim: a
/// 16x16 single layer of `l` slabs around a two-row `q` quartz cross-street
/// with the `b` border at the corners; no shared palette changes.
#[cfg(test)]
mod street_large_all_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargeall/gate-facts.log`): 16x16, one slice, 256 non-space
    /// cells (no spaces), census `b` 4, `l` 192 and `q` 60; the jar
    /// `refpalette` is `street_large` and the part carries no `meta`.
    #[test]
    fn embedded_street_large_all_part_has_one_16x16_layer() {
        let doc = parse_json(STREET_LARGE_ALL_PART_JSON).expect("the part parses");
        let part = Part::from_json(&doc).expect("jar street_large_all part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert!(doc.get("meta").is_none(), "the part carries no meta");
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
        assert_eq!(census('b'), 4, "4 border cells");
        assert_eq!(census('l'), 192, "192 large-street cells");
        assert_eq!(census('q'), 60, "60 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's quartz fill: 2 q cells sit at
        // local x=0, 2 at z=0 and none at the corner, so the inclusive
        // 17x17 window counts 60 + 2 + 2 = 64 quartz.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 60, "60 q cells");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 2, "2 q cells at local x=0");
        assert_eq!(qz0, 2, "2 q cells at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            64,
            "the 17x17 window quartz count"
        );
    }

    /// Every `l` cell resolves through the palette to the double smooth-stone
    /// slab, every `q` to smooth quartz and every `b` to structure_void; the
    /// twin decodes to exactly the placements `street_large_full` does.
    #[test]
    fn street_large_all_chars_resolve_to_192_slabs_and_60_quartz() {
        let placements = decode_city(STREET_LARGE_ALL_PART_JSON, STREET_LARGE_ALL_PALETTE_JSON)
            .expect("the embedded jar street_large_all part and palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 192, "the 192 l cells resolve to slabs");
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every slab is a double slab"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            60,
            "the 60 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            4,
            "the 4 corner b cells resolve to structure_void"
        );
        let full = decode_city(STREET_LARGE_FULL_PART_JSON, STREET_LARGE_FULL_PALETTE_JSON)
            .expect("the embedded jar street_large_full part decodes");
        assert_eq!(placements, full, "the twin decodes to the same placements");
    }

    /// The gate's sha diff over all 207 part files finds exactly two names
    /// sharing `bdef92db…`: `street_large_all` and `street_large_full`. The
    /// all part therefore carries the full part's palette verbatim, whose
    /// three entries are the jar `street_large.json` `l`/`q` plus the carried
    /// street `b`; no entry beyond them is needed.
    #[test]
    fn street_large_all_is_byte_identical_to_street_large_full() {
        assert_eq!(
            STREET_LARGE_ALL_PART_JSON, STREET_LARGE_FULL_PART_JSON,
            "the jar's street_large_all part is byte-identical to street_large_full"
        );
        assert_eq!(
            STREET_LARGE_ALL_PALETTE_JSON, STREET_LARGE_FULL_PALETTE_JSON,
            "the twin reuses the merged l/q/b palette verbatim"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_ALL_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}

/// The sixth of the nine large-street family: `parts/street_large_bend.json`
/// (511 B, sha256 `cf88bec4199c…`) is the family's first corner shape - a
/// 16x16 single layer whose `b` border turns the L, with `l` slabs and a
/// two-wide `q` quartz bend. It names `refpalette: "street_large"` and carries
/// no `meta`; no shared palette changes.
#[cfg(test)]
mod street_large_bend_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargebend/gate-facts.log`): 16x16, one slice, 256 non-space
    /// cells (no spaces), census `b` 68, `l` 156 and `q` 32; the jar
    /// `refpalette` is `street_large` and the part carries no `meta`.
    #[test]
    fn embedded_street_large_bend_part_has_one_16x16_layer() {
        let doc = parse_json(STREET_LARGE_BEND_PART_JSON).expect("the part parses");
        let part = Part::from_json(&doc).expect("jar street_large_bend part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert!(doc.get("meta").is_none(), "the part carries no meta");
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
        assert_eq!(census('b'), 68, "68 border cells");
        assert_eq!(census('l'), 156, "156 large-street cells");
        assert_eq!(census('q'), 32, "32 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's quartz fill: 2 q cells sit at
        // local x=0, 2 at z=0 and none at the corner, so the inclusive
        // 17x17 window counts 32 + 2 + 2 = 36 quartz. The straight part's
        // q rows reach no z=0 edge, so its window is only 34 - the bend is
        // the first large-street part whose q reaches both edges.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 32, "32 q cells");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 2, "2 q cells at local x=0");
        assert_eq!(qz0, 2, "2 q cells at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            36,
            "the 17x17 window quartz count"
        );
        let straight_doc =
            parse_json(STREET_LARGE_STRAIGHT_PART_JSON).expect("the straight part parses");
        let straight =
            Part::from_json(&straight_doc).expect("jar street_large_straight part decodes");
        let straight_qz0 = straight
            .slices
            .iter()
            .flat_map(|layer| layer.iter())
            .enumerate()
            .flat_map(|(z, row)| {
                row.chars()
                    .enumerate()
                    .filter(move |(_, ch)| *ch == 'q')
                    .map(move |(_, _)| z)
            })
            .filter(|&z| z == 0)
            .count();
        assert_eq!(straight_qz0, 0, "the straight part's q never reaches z=0");
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `q` to smooth quartz and every `b` to
    /// structure_void. The differential against `street_large_straight` shows
    /// the same 32 quartz cells but 156 slabs instead of 192.
    #[test]
    fn street_large_bend_chars_resolve_to_156_slabs_and_32_quartz() {
        let placements = decode_city(STREET_LARGE_BEND_PART_JSON, STREET_LARGE_BEND_PALETTE_JSON)
            .expect("the embedded jar street_large_bend part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 156, "the 156 l cells resolve to slabs");
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every slab is a double slab"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            32,
            "the 32 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            68,
            "the 68 b cells resolve to structure_void"
        );
        let straight = decode_city(
            STREET_LARGE_STRAIGHT_PART_JSON,
            STREET_LARGE_STRAIGHT_PALETTE_JSON,
        )
        .expect("the embedded jar street_large_straight part decodes");
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the straight part writes 192 slabs, against this part's 156"
        );
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            32,
            "the straight part writes the same 32 quartz cells"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l`/`q` entries.
    #[test]
    fn street_large_bend_palette_is_street_large_plus_border() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_BEND_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_BEND_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_BEND_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_BEND_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}

/// The seventh of the nine large-street family: `parts/street_large_end.json`
/// (511 B, sha256 `4406a4d2…`) is the family's end shape - a 16x16 single
/// layer whose `b` border closes the north and south edges, two z
/// seven/eight rows of `q` quartz cutting west from the east border, and `l`
/// slabs elsewhere. It names `refpalette: "street_large"` and carries no
/// `meta`; `l`/`q` come from the jar `street_large.json` and `b` from the
/// carried street palette, so no shared palette changes.
#[cfg(test)]
mod street_large_end_tests {
    use super::*;

    /// Measured from the jar bytes at the gate
    /// (`streetlargeend/gate-facts.log`): 16x16, one slice, 256 non-space
    /// cells (no spaces), census `b` 46, `l` 182 and `q` 28; the jar
    /// `refpalette` is `street_large` and the part carries no `meta`.
    #[test]
    fn embedded_street_large_end_part_has_one_16x16_layer() {
        let doc = parse_json(STREET_LARGE_END_PART_JSON).expect("the part parses");
        let part = Part::from_json(&doc).expect("jar street_large_end part decodes");
        assert_eq!(part.xsize, 16, "jar xsize");
        assert_eq!(part.zsize, 16, "jar zsize");
        assert_eq!(part.slices.len(), 1, "the part has one slice");
        assert_eq!(
            doc.get("refpalette").and_then(Json::as_str),
            Some("street_large"),
            "the jar part names the large-street palette"
        );
        assert!(doc.get("meta").is_none(), "the part carries no meta");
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
        assert_eq!(census('b'), 46, "46 border cells");
        assert_eq!(census('l'), 182, "182 large-street cells");
        assert_eq!(census('q'), 28, "28 quartz cells");
        assert_eq!(census(' '), 0, "no space cells");

        // Rim arithmetic behind the leg's quartz fill: 2 q cells sit at
        // local x=0, none at z=0 and none at the corner, so the inclusive
        // 17x17 window counts 28 + 2 = 30 quartz.
        let quartz: Vec<(usize, usize, usize)> = part
            .slices
            .iter()
            .enumerate()
            .flat_map(|(dy, layer)| {
                layer.iter().enumerate().flat_map(move |(dz, row)| {
                    row.chars()
                        .enumerate()
                        .filter(move |(_, ch)| *ch == 'q')
                        .map(move |(dx, _)| (dx, dy, dz))
                })
            })
            .collect();
        assert_eq!(quartz.len(), 28, "28 q cells");
        let qx0 = quartz.iter().filter(|(dx, _, _)| *dx == 0).count();
        let qz0 = quartz.iter().filter(|(_, _, dz)| *dz == 0).count();
        let qcorner = quartz
            .iter()
            .filter(|(dx, _, dz)| *dx == 0 && *dz == 0)
            .count();
        assert_eq!(qx0, 2, "2 q cells at local x=0");
        assert_eq!(qz0, 0, "no q cell at local z=0");
        assert_eq!(qcorner, 0, "no q cell at the corner");
        assert_eq!(
            quartz.len() + qx0 + qz0 + qcorner,
            30,
            "the 17x17 window quartz count"
        );
    }

    /// Every `l` cell resolves through the merged palette to the double
    /// smooth-stone slab, every `q` to smooth quartz and every `b` to
    /// structure_void. The differential against `street_large_straight` shows
    /// the end part writes 28 quartz and 182 slabs against the straight
    /// part's 32 quartz and 192 slabs.
    #[test]
    fn street_large_end_chars_resolve_to_182_slabs_and_28_quartz() {
        let placements = decode_city(STREET_LARGE_END_PART_JSON, STREET_LARGE_END_PALETTE_JSON)
            .expect("the embedded jar street_large_end part and merged palette decode");
        assert_eq!(placements.len(), 256, "every non-space cell is a placement");
        let slabs: Vec<&Placement> = placements
            .iter()
            .filter(|p| p.block == "minecraft:smooth_stone_slab")
            .collect();
        assert_eq!(slabs.len(), 182, "the 182 l cells resolve to slabs");
        assert!(
            slabs
                .iter()
                .all(|p| p.properties == vec![("type".to_string(), "double".to_string())]),
            "every slab is a double slab"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            28,
            "the 28 q cells resolve to smooth quartz"
        );
        assert_eq!(
            placements
                .iter()
                .filter(|p| p.block == "minecraft:structure_void")
                .count(),
            46,
            "the 46 b cells resolve to structure_void"
        );
        let straight = decode_city(
            STREET_LARGE_STRAIGHT_PART_JSON,
            STREET_LARGE_STRAIGHT_PALETTE_JSON,
        )
        .expect("the embedded jar street_large_straight part decodes");
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_stone_slab")
                .count(),
            192,
            "the straight part writes 192 slabs, against this part's 182"
        );
        assert_eq!(
            straight
                .iter()
                .filter(|p| p.block == "minecraft:smooth_quartz")
                .count(),
            32,
            "the straight part writes 32 quartz, against this part's 28"
        );
    }

    /// The merged palette keeps the carried street `b` entry verbatim and adds
    /// exactly the jar `street_large.json` `l`/`q` entries.
    #[test]
    fn street_large_end_palette_is_street_large_plus_border() {
        let declared = |text: &str, ch: char| -> Option<(Option<String>, Option<String>)> {
            let palette = parse_json(text).expect("the palette parses");
            let entries = palette
                .get("palette")
                .and_then(Json::as_arr)
                .expect("the palette has a palette array");
            entries
                .iter()
                .find(|e| {
                    e.get("char")
                        .and_then(Json::as_str)
                        .and_then(|s| s.chars().next())
                        == Some(ch)
                })
                .map(|e| {
                    (
                        e.get("block").and_then(Json::as_str).map(str::to_string),
                        e.get("damaged").and_then(Json::as_str).map(str::to_string),
                    )
                })
        };
        assert_eq!(
            declared(STREET_LARGE_END_PALETTE_JSON, 'b'),
            declared(STREET_PALETTE_JSON, 'b'),
            "the merged palette keeps the carried street b entry verbatim"
        );
        for ch in ['l', 'q'] {
            assert_eq!(
                declared(STREET_PALETTE_JSON, ch),
                None,
                "the carried street palette does not declare {ch:?}"
            );
        }
        assert_eq!(
            declared(STREET_LARGE_END_PALETTE_JSON, 'l'),
            Some((
                Some("minecraft:smooth_stone_slab[type=double]".to_string()),
                None
            )),
            "the merged palette adds the jar street_large l entry"
        );
        assert_eq!(
            declared(STREET_LARGE_END_PALETTE_JSON, 'q'),
            Some((Some("minecraft:smooth_quartz".to_string()), None)),
            "the merged palette adds the jar street_large q entry"
        );
        let count = |text: &str| {
            parse_json(text)
                .expect("parses")
                .get("palette")
                .and_then(Json::as_arr)
                .expect("array")
                .len()
        };
        assert_eq!(
            count(STREET_LARGE_END_PALETTE_JSON),
            3,
            "the two street_large entries plus the carried b entry"
        );
    }
}
