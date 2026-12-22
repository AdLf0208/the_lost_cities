#!/usr/bin/env bash
# In-game check for The Lost Cities slice 1: the registered lostcity dimension,
# the carried block tag, and the registry differential. Run through the slot:
#
#   eval "$(ports/tools/launcher-game.sh env the_lost_cities)"
#   BUILD_LOCAL=1 ports/tools/build-slot.sh run --job TLC \
#       --port ports/the_lost_cities --step e2e -- bash -lc '<eval> && tools/e2e.sh'
#
# Legs:
#   default       -> PASS EXIT:0  (dimension exists and accepts a block; tag matches bedrock)
#   GAME=$CONTROL -> FAIL EXIT:1  (the unmodded game knows neither the dimension nor the tag)
#   SELFTEST=1    -> FAIL EXIT:1  (inverted dimension assertion)
#   TAG_SELFTEST=1-> FAIL EXIT:1  (inverted tag assertion)
#   CITY_SELFTEST=1 -> FAIL EXIT:1 (inverted generator-authored block count)
#   BUILDING_SELFTEST=1 -> FAIL EXIT:1 (inverted bookshelf count of the six-layer part)
#   RAILS_SELFTEST=1 -> FAIL EXIT:1 (inverted rail count of the horizontal rail line)
#   BEND_SELFTEST=1  -> FAIL EXIT:1 (inverted north_south rail count of the bend)
#   SPLIT_SELFTEST=1 -> FAIL EXIT:1 (inverted north_east rail count of the 3split)
#   DOWN2_SELFTEST=1 -> FAIL EXIT:1 (inverted ascending_east rail count of the descent)
#   DOWN1_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-bar count of the first descent)
#   BUILDING12_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the second building)
#   CENTER001_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz-stairs count of the city centre)
#   SHOPPING1_SELFTEST=1 -> FAIL EXIT:1 (inverted cobblestone-wall count of the shopping part)
#   STAIRS_SELFTEST=1   -> FAIL EXIT:1 (inverted stone-stairs count of the stair part)
#   STAIRSBIG_SELFTEST=1 -> FAIL EXIT:1 (inverted stone-stairs count of the large stair)
#   BUILDING13_SELFTEST=1-> FAIL EXIT:1 (inverted water count of the third building)
#   CENTER002_SELFTEST=1 -> FAIL EXIT:1 (inverted chest count of the second city centre)
#   LIBRARY1002_SELFTEST=1 -> FAIL EXIT:1 (inverted oak-fence count of the library)
#   RAILDUNGEON1_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-block count of the rail dungeon)
#   RAILDUNGEON2_SELFTEST=1 -> FAIL EXIT:1 (inverted 3-cell iron-block count of the second rail dungeon)
#   RAILEND_SELFTEST=1 -> FAIL EXIT:1 (inverted east-west rail count of the rail end cap)
#   RAILVERT_SELFTEST=1 -> FAIL EXIT:1 (inverted north_south rail count of the vertical rail)
#   RAILVERTWATER_SELFTEST=1 -> FAIL EXIT:1 (inverted glass count of the water-filled vertical rail)
#   RAILHORZWATER_SELFTEST=1 -> FAIL EXIT:1 (inverted glass count of the water-filled horizontal rail)
#   STATIONOPEN_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the station part)
#   STREETBEND_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the street bend)
#   STREETEND_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the street end)
#   STREETT_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the street T)
#   STREETALL_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of street all)
#   BUILDING14_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the fourth building)
#   BUILDING15_SELFTEST=1 -> FAIL EXIT:1 (inverted chest count of the fifth building)
#   BUILDING16_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the sixth building)
#   BUILDING17_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the seventh building)
#   BUILDING18_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-bars count of the eighth building)
#   BUILDING19_SELFTEST=1 -> FAIL EXIT:1 (inverted infested-stone-bricks count of the ninth building)
#   BUILDING21_SELFTEST=1 -> FAIL EXIT:1 (inverted double-slab count of the second building family's first part)
#   BUILDING22_SELFTEST=1 -> FAIL EXIT:1 (inverted double-slab count of the second building family's second part)
#   BUILDING23_SELFTEST=1 -> FAIL EXIT:1 (inverted double-slab count of the second building family's third part)
#   BUILDING24_SELFTEST=1 -> FAIL EXIT:1 (inverted double-slab count of the second building family's fourth part)
#   BUILDING31_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the third building family's first part)
#   BUILDING32_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the third building family's second part)
#   BUILDING33_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the third building family's third part)
#   BUILDING34_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the third building family's fourth part)
#   BUILDING41_SELFTEST=1 -> FAIL EXIT:1 (inverted stone-brick-stair count of the fourth building family's first part)
#   BUILDING42_SELFTEST=1 -> FAIL EXIT:1 (inverted stone-brick-stair count of the fourth building family's second part)
#   BUILDING43_SELFTEST=1 -> FAIL EXIT:1 (inverted stone-brick-stair count of the fourth building family's third part)
#   BUILDING44_SELFTEST=1 -> FAIL EXIT:1 (inverted stone-brick-stair count of the fourth building family's fourth part)
#   BUILDING51_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the fifth building family's first part)
#   BUILDING52_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the fifth building family's second part)
#   BUILDING53_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the fifth building family's third part)
#   BUILDING54_SELFTEST=1 -> FAIL EXIT:1 (inverted ladder count of the fifth building family's fourth part)
#   CENTER003_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz-stairs count of the third city centre)
#   CENTER011_SELFTEST=1 -> FAIL EXIT:1 (inverted glass count of the second centre family's first part)
#   CENTER012_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-bars count of the second centre family's second part)
#   CENTER101_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the third centre family's first part)
#   CENTER102_SELFTEST=1 -> FAIL EXIT:1 (inverted spawner count of the third centre family's second part)
#   CENTER103_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-bars count of the third centre family's third part)
#   CENTER104_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the third centre family's fourth part)
#   CENTER111_SELFTEST=1 -> FAIL EXIT:1 (inverted iron-bars count of the fourth centre family's first part)
#   LIBRARY1003_SELFTEST=1 -> FAIL EXIT:1 (inverted bookshelf count of the second library part)
#   LIBRARY1004_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the third library part's band)
#   LIBRARY1005_SELFTEST=1 -> FAIL EXIT:1 (inverted bookshelf count of the fourth library part)
#   LIBRARY1001_SELFTEST=1 -> FAIL EXIT:1 (inverted bookshelf count of the fifth library part)
#   LIBRARY1101_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the sixth library part's band)
#   LIBRARY1102_SELFTEST=1 -> FAIL EXIT:1 (inverted cobweb count of the seventh library part's band)
#   LIBRARY0001_SELFTEST=1 -> FAIL EXIT:1 (inverted cobblestone-wall count of the eighth library part's band)
#   LIBRARY0101_SELFTEST=1 -> FAIL EXIT:1 (inverted wall-torch count of the ninth library part's band)
#   LIBRARY0102_SELFTEST=1 -> FAIL EXIT:1 (inverted potted-cactus count of the tenth library part's band)
#   LIBRARY0103_SELFTEST=1 -> FAIL EXIT:1 (inverted bookshelf count of the eleventh library part's band)
#   STREETNONE_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the first remaining street part)
#   STREETFULL_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the second remaining street part)
#   STREETSTAIR_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the third remaining street part)
#   STREETLARGENONE_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the first large-street part)
#   STREETLARGESTAIR_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the second large-street part)
#   STREETLARGESTRAIGHT_SELFTEST=1 -> FAIL EXIT:1 (inverted slab count of the third large-street part)
#   STREETLARGEFULL_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the fourth large-street part)
#   STREETLARGEALL_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the fifth large-street part)
#   STREETLARGEBEND_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the sixth large-street part)
#   STREETLARGEEND_SELFTEST=1 -> FAIL EXIT:1 (inverted quartz count of the seventh large-street part)
#   EASYBREAKABLE_SELFTEST=1 -> FAIL EXIT:1 (inverted absence assertion of the omitted tag)
set -euo pipefail
export LC_ALL=C

CAMPAIGN=${CAMPAIGN:-$PWD}
PORT=${PORT:-$CAMPAIGN}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/the_lost_cities-e2e.sock}
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SELFTEST=${SELFTEST:-0}
TAG_SELFTEST=${TAG_SELFTEST:-0}
CITY_SELFTEST=${CITY_SELFTEST:-0}
BUILDING_SELFTEST=${BUILDING_SELFTEST:-0}
RAILS_SELFTEST=${RAILS_SELFTEST:-0}
BEND_SELFTEST=${BEND_SELFTEST:-0}
SPLIT_SELFTEST=${SPLIT_SELFTEST:-0}
DOWN2_SELFTEST=${DOWN2_SELFTEST:-0}
DOWN1_SELFTEST=${DOWN1_SELFTEST:-0}
BUILDING12_SELFTEST=${BUILDING12_SELFTEST:-0}
CENTER001_SELFTEST=${CENTER001_SELFTEST:-0}
SHOPPING1_SELFTEST=${SHOPPING1_SELFTEST:-0}
STAIRS_SELFTEST=${STAIRS_SELFTEST:-0}
STAIRSBIG_SELFTEST=${STAIRSBIG_SELFTEST:-0}
BUILDING13_SELFTEST=${BUILDING13_SELFTEST:-0}
CENTER002_SELFTEST=${CENTER002_SELFTEST:-0}
LIBRARY1002_SELFTEST=${LIBRARY1002_SELFTEST:-0}
RAILDUNGEON1_SELFTEST=${RAILDUNGEON1_SELFTEST:-0}
RAILDUNGEON2_SELFTEST=${RAILDUNGEON2_SELFTEST:-0}
RAILEND_SELFTEST=${RAILEND_SELFTEST:-0}
RAILVERT_SELFTEST=${RAILVERT_SELFTEST:-0}
RAILVERTWATER_SELFTEST=${RAILVERTWATER_SELFTEST:-0}
RAILHORZWATER_SELFTEST=${RAILHORZWATER_SELFTEST:-0}
STATIONOPEN_SELFTEST=${STATIONOPEN_SELFTEST:-0}
STREETBEND_SELFTEST=${STREETBEND_SELFTEST:-0}
STREETEND_SELFTEST=${STREETEND_SELFTEST:-0}
STREETT_SELFTEST=${STREETT_SELFTEST:-0}
STREETALL_SELFTEST=${STREETALL_SELFTEST:-0}
BUILDING14_SELFTEST=${BUILDING14_SELFTEST:-0}
BUILDING15_SELFTEST=${BUILDING15_SELFTEST:-0}
BUILDING16_SELFTEST=${BUILDING16_SELFTEST:-0}
BUILDING17_SELFTEST=${BUILDING17_SELFTEST:-0}
BUILDING18_SELFTEST=${BUILDING18_SELFTEST:-0}
BUILDING19_SELFTEST=${BUILDING19_SELFTEST:-0}
BUILDING21_SELFTEST=${BUILDING21_SELFTEST:-0}
BUILDING22_SELFTEST=${BUILDING22_SELFTEST:-0}
BUILDING23_SELFTEST=${BUILDING23_SELFTEST:-0}
BUILDING24_SELFTEST=${BUILDING24_SELFTEST:-0}
BUILDING31_SELFTEST=${BUILDING31_SELFTEST:-0}
BUILDING32_SELFTEST=${BUILDING32_SELFTEST:-0}
BUILDING33_SELFTEST=${BUILDING33_SELFTEST:-0}
BUILDING34_SELFTEST=${BUILDING34_SELFTEST:-0}
BUILDING41_SELFTEST=${BUILDING41_SELFTEST:-0}
BUILDING42_SELFTEST=${BUILDING42_SELFTEST:-0}
BUILDING43_SELFTEST=${BUILDING43_SELFTEST:-0}
BUILDING44_SELFTEST=${BUILDING44_SELFTEST:-0}
BUILDING51_SELFTEST=${BUILDING51_SELFTEST:-0}
BUILDING52_SELFTEST=${BUILDING52_SELFTEST:-0}
BUILDING53_SELFTEST=${BUILDING53_SELFTEST:-0}
BUILDING54_SELFTEST=${BUILDING54_SELFTEST:-0}
CENTER003_SELFTEST=${CENTER003_SELFTEST:-0}
CENTER011_SELFTEST=${CENTER011_SELFTEST:-0}
CENTER012_SELFTEST=${CENTER012_SELFTEST:-0}
CENTER101_SELFTEST=${CENTER101_SELFTEST:-0}
CENTER102_SELFTEST=${CENTER102_SELFTEST:-0}
CENTER103_SELFTEST=${CENTER103_SELFTEST:-0}
CENTER104_SELFTEST=${CENTER104_SELFTEST:-0}
CENTER111_SELFTEST=${CENTER111_SELFTEST:-0}
LIBRARY1003_SELFTEST=${LIBRARY1003_SELFTEST:-0}
LIBRARY1004_SELFTEST=${LIBRARY1004_SELFTEST:-0}
LIBRARY1005_SELFTEST=${LIBRARY1005_SELFTEST:-0}
LIBRARY1001_SELFTEST=${LIBRARY1001_SELFTEST:-0}
LIBRARY1101_SELFTEST=${LIBRARY1101_SELFTEST:-0}
LIBRARY1102_SELFTEST=${LIBRARY1102_SELFTEST:-0}
LIBRARY0001_SELFTEST=${LIBRARY0001_SELFTEST:-0}
LIBRARY0101_SELFTEST=${LIBRARY0101_SELFTEST:-0}
LIBRARY0102_SELFTEST=${LIBRARY0102_SELFTEST:-0}
LIBRARY0103_SELFTEST=${LIBRARY0103_SELFTEST:-0}
STREETNONE_SELFTEST=${STREETNONE_SELFTEST:-0}
STREETFULL_SELFTEST=${STREETFULL_SELFTEST:-0}
STREETSTAIR_SELFTEST=${STREETSTAIR_SELFTEST:-0}
STREETLARGENONE_SELFTEST=${STREETLARGENONE_SELFTEST:-0}
STREETLARGESTAIR_SELFTEST=${STREETLARGESTAIR_SELFTEST:-0}
STREETLARGESTRAIGHT_SELFTEST=${STREETLARGESTRAIGHT_SELFTEST:-0}
STREETLARGEFULL_SELFTEST=${STREETLARGEFULL_SELFTEST:-0}
STREETLARGEALL_SELFTEST=${STREETLARGEALL_SELFTEST:-0}
STREETLARGEBEND_SELFTEST=${STREETLARGEBEND_SELFTEST:-0}
STREETLARGEEND_SELFTEST=${STREETLARGEEND_SELFTEST:-0}
EASYBREAKABLE_SELFTEST=${EASYBREAKABLE_SELFTEST:-0}

# The hosted workflow's inverted leg passes one SELFTEST value
# (gh workflow run -f selftest_name=<name>): a family name selects that
# family's own counterfactual, "1" keeps the generic dimension inversion.
case "$SELFTEST" in
    BUILDING52) BUILDING52_SELFTEST=1 ;;
    BUILDING53) BUILDING53_SELFTEST=1 ;;
    BUILDING54) BUILDING54_SELFTEST=1 ;;
    CENTER003) CENTER003_SELFTEST=1 ;;
    CENTER011) CENTER011_SELFTEST=1 ;;
    CENTER012) CENTER012_SELFTEST=1 ;;
    CENTER101) CENTER101_SELFTEST=1 ;;
    CENTER102) CENTER102_SELFTEST=1 ;;
    CENTER103) CENTER103_SELFTEST=1 ;;
    CENTER104) CENTER104_SELFTEST=1 ;;
    CENTER111) CENTER111_SELFTEST=1 ;;
    LIBRARY1003) LIBRARY1003_SELFTEST=1 ;;
    LIBRARY1004) LIBRARY1004_SELFTEST=1 ;;
    LIBRARY1005) LIBRARY1005_SELFTEST=1 ;;
    LIBRARY1001) LIBRARY1001_SELFTEST=1 ;;
    LIBRARY1101) LIBRARY1101_SELFTEST=1 ;;
    LIBRARY1102) LIBRARY1102_SELFTEST=1 ;;
    LIBRARY0001) LIBRARY0001_SELFTEST=1 ;;
    LIBRARY0101) LIBRARY0101_SELFTEST=1 ;;
    LIBRARY0102) LIBRARY0102_SELFTEST=1 ;;
    LIBRARY0103) LIBRARY0103_SELFTEST=1 ;;
    STREETNONE) STREETNONE_SELFTEST=1 ;;
    STREETFULL) STREETFULL_SELFTEST=1 ;;
    STREETSTAIR) STREETSTAIR_SELFTEST=1 ;;
    STREETLARGENONE) STREETLARGENONE_SELFTEST=1 ;;
    STREETLARGESTAIR) STREETLARGESTAIR_SELFTEST=1 ;;
    STREETLARGESTRAIGHT) STREETLARGESTRAIGHT_SELFTEST=1 ;;
    STREETLARGEFULL) STREETLARGEFULL_SELFTEST=1 ;;
    STREETLARGEALL) STREETLARGEALL_SELFTEST=1 ;;
    STREETLARGEBEND) STREETLARGEBEND_SELFTEST=1 ;;
    STREETLARGEEND) STREETLARGEEND_SELFTEST=1 ;;
esac

[ -n "$CTL" ] && [ -n "$GAME" ] || { echo "missing CTL/GAME: eval \"\$(ports/tools/launcher-game.sh env the_lost_cities)\"" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

say() { echo "== $* =="; }
fail() { echo "FAIL: $*" >&2; exit 1; }

SCRATCH=$(mktemp -d "$E2E_TMP/tlc-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SCRATCH"
# The hosted workflow exports SHOT_DIR (its e2e-shots/ artifact path); a local
# run keeps the frames in the scratch home. The PNGs are read-open by the
# agent, their verdict and sha256 recorded as text, and then deleted - never
# committed upstream.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
end() { ctl command "execute in minecraft:the_end run $1"; }
lc() { ctl command "execute in lostcities:lostcity run $1"; }

cleanup() {
    rc=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    echo "EXIT:$rc"
}
trap cleanup EXIT

say "launch (offscreen, creative, The End, seed 20261105)"
if ! "$CTL" --socket "$SOCK" launch \
    --game "$GAME" --world LostCitiesE2E --seed 20261105 --creative --offscreen --wait \
    --game-dir "$SCRATCH/game" --resources "$RES" \
    > "$SCRATCH/launch.json" 2> "$SCRATCH/launch.err"; then
    echo "launch reply: $(cat "$SCRATCH/launch.json" 2>/dev/null)" >&2
    tail -25 "$SCRATCH/game/logs/latest.log" >&2 || true
    fail "the game did not launch"
fi
jq -c '{dimension, creative, ok: .launch.ok}' "$SCRATCH/launch.json" || true
ctl wait-ready 180 || fail "the game did not become ready"

# A carried tag whose members cannot resolve must not be a silent data refusal.
LOG=$(ctl logs --lines 8000 2>/dev/null || true)
for bad in "Couldn't parse data file" "invalid world generation field" "Unknown recipe type"; do
    if grep -qi "$bad" <<<"$LOG"; then
        grep -i "$bad" <<<"$LOG" >&2
        fail "the level opened with '$bad' in the log"
    fi
done
echo "the level opened without a data-file refusal"

say "The End arena (stone floor at y=79)"
end "forceload add -16 -16 96 80" >/dev/null
end "tp @s 8.5 80 8.5" >/dev/null
ctl wait 40
end "fill -16 79 -16 80 79 80 minecraft:stone" >/dev/null
for y in 80 81 82 83 84 85 86 87 88 89 90; do end "fill -16 $y -16 80 $y 80 minecraft:air" >/dev/null; done
end "gamerule spawn_mobs false" >/dev/null
ctl wait 5

say "registered dimension lostcities:lostcity (only the package supplies it)"
dim_reply=$(lc "say LC_DIM_PRESENT" 2>&1 || true)
dim_chat=$(echo "$dim_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "dimension reply: $(echo "$dim_reply" | jq -c . 2>/dev/null | head -c 180)"
if [ "$SELFTEST" = 1 ]; then
    grep -q 'LC_DIM_PRESENT' <<<"$dim_chat" \
        && fail "SELFTEST (selftest, must fail): the dimension answered; the inverted assertion expected no answer"
    echo "SELFTEST: no dimension reply (unexpected)"
else
    grep -q 'LC_DIM_PRESENT' <<<"$dim_chat" \
        || fail "the registered dimension did not answer: $dim_reply"
fi
# The dimension is a real level, not only a name: a block written in it is read
# back. A brand-new level has no loaded chunks, so force-load one first.
lc "forceload add -1 -1 1 1" >/dev/null || fail "forceload in lostcity failed"
ctl wait 40
lc "setblock 0 70 0 minecraft:stone" >/dev/null || fail "setblock in lostcity failed"
ctl wait 5
block_reply=$(lc "fill 0 70 0 0 70 0 minecraft:air replace minecraft:stone" 2>&1 || true)
block_chat=$(echo "$block_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "dimension block reply: $block_chat"
[ "$SELFTEST" = 1 ] || grep -q 'Successfully filled 1 block' <<<"$block_chat" \
    || fail "the dimension level did not hold the written stone: $block_reply"

# Slice 2: the dimension's own chunk generator lays the decoded jar part. The
# assertion replaces the exact block the part's palette resolves to
# (`minecraft:smooth_stone_slab[type=double]`, see palettes/default.json); the
# brief's illustrative `minecraft:stone` is not in any jar palette, so using it
# would invent content. The same fill on the vanilla-noise Overworld is the
# control: natural terrain has no smooth stone slabs there, so its count is 0.
say "deterministic city generator authors blocks in its own dimension"
city_reply=$(lc "fill 0 60 0 16 90 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
city_chat=$(echo "$city_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "city generator fill: $(echo "$city_reply" | jq -c . 2>/dev/null | head -c 180)"
city_count=$(echo "$city_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
city_count=${city_count:-0}
echo "generator-authored slab count: $city_count"
vanilla_reply=$(ctl command "fill 0 60 0 16 90 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_chat=$(echo "$vanilla_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise control fill: $(echo "$vanilla_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_count=$(echo "$vanilla_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_count=${vanilla_count:-0}
echo "vanilla-noise slab count: $vanilla_count"
if [ "$CITY_SELFTEST" = 1 ]; then
    [ "$city_count" -eq 0 ] \
        || fail "CITY_SELFTEST (selftest: must fail): the generator authored $city_count slab(s); the inverted assertion expected 0"
    echo "CITY_SELFTEST: no generator-authored blocks (unexpected)"
else
    [ "$city_count" -gt 0 ] \
        || fail "the chunk generator authored no city slabs: $city_reply"
    [ "$vanilla_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_count slab(s): $vanilla_reply"
fi

# Slice 3: the second, six-layer building part is laid at BUILDING_BASE_Y=72.
# Its `L` char resolves to `minecraft:bookshelf` in the merged jar palette, which
# the street part never writes; fill-replacing that id in the generator's level
# must report a count > 0. The same fill on the vanilla-noise Overworld is the
# control (no bookshelves in natural terrain), and BUILDING_SELFTEST inverts it.
say "six-layer building part authors bookshelves at the second Y"
bldg_reply=$(lc "fill 0 70 0 16 84 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
bldg_chat=$(echo "$bldg_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "building bookshelf fill: $(echo "$bldg_reply" | jq -c . 2>/dev/null | head -c 180)"
bldg_count=$(echo "$bldg_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
bldg_count=${bldg_count:-0}
echo "building-authored bookshelf count: $bldg_count"
vanilla_bldg_reply=$(ctl command "fill 0 70 0 16 84 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
vanilla_bldg_chat=$(echo "$vanilla_bldg_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise bookshelf control: $(echo "$vanilla_bldg_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_bldg_count=$(echo "$vanilla_bldg_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_bldg_count=${vanilla_bldg_count:-0}
echo "vanilla-noise bookshelf count: $vanilla_bldg_count"
if [ "$BUILDING_SELFTEST" = 1 ]; then
    [ "$bldg_count" -eq 0 ] \
        || fail "BUILDING_SELFTEST (selftest: must fail): the building authored $bldg_count bookshelf(s); the inverted assertion expected 0"
    echo "BUILDING_SELFTEST: no building-authored bookshelves (unexpected)"
else
    [ "$bldg_count" -gt 0 ] \
        || fail "the chunk generator authored no building bookshelves: $bldg_reply"
    [ "$vanilla_bldg_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_bldg_count bookshelf(s): $vanilla_bldg_reply"
fi

# Slice 4: the third, six-layer rail part is laid at RAILS_BASE_Y=54. Its `e`
# char resolves to `minecraft:rail[shape=east_west]` in palettes/rails.json — the
# artefact's id, not the brief's illustrative north_south example — and neither
# the street nor the building writes a rail. The same fill on the vanilla-noise
# Overworld must report `No blocks were filled`; RAILS_SELFTEST inverts it.
say "six-layer horizontal rail line authors rails at the third Y"
rails_reply=$(lc "fill 0 50 0 16 64 16 minecraft:air replace minecraft:rail" 2>&1 || true)
rails_chat=$(echo "$rails_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "rail fill: $(echo "$rails_reply" | jq -c . 2>/dev/null | head -c 180)"
rails_count=$(echo "$rails_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rails_count=${rails_count:-0}
echo "rail-authored count: $rails_count"
vanilla_rails_reply=$(ctl command "fill 0 50 0 16 64 16 minecraft:air replace minecraft:rail" 2>&1 || true)
vanilla_rails_chat=$(echo "$vanilla_rails_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise rail control: $(echo "$vanilla_rails_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rails_count=$(echo "$vanilla_rails_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rails_count=${vanilla_rails_count:-0}
echo "vanilla-noise rail count: $vanilla_rails_count"
if [ "$RAILS_SELFTEST" = 1 ]; then
    [ "$rails_count" -eq 0 ] \
        || fail "RAILS_SELFTEST (selftest: must fail): the rail part authored $rails_count rail(s); the inverted assertion expected 0"
    echo "RAILS_SELFTEST: no rail-authored blocks (unexpected)"
else
    [ "$rails_count" -gt 0 ] \
        || fail "the chunk generator authored no rails: $rails_reply"
    [ "$vanilla_rails_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rails_count rail(s): $vanilla_rails_reply"
fi

# Slice 5: the fourth, six-layer rail bend is laid at BEND_BASE_Y=36. Its `k`
# char resolves to `minecraft:rail[shape=north_south]` in palettes/rails.json —
# the artefact's id, and a shape the horizontal line never writes (that one is
# east_west). So a north_south count at y=30..44 can only come from the bend.
# The same fill on the vanilla-noise Overworld must report `No blocks were
# filled`; BEND_SELFTEST inverts it.
say "six-layer rail bend authors north_south rails at the fourth Y"
bend_reply=$(lc "fill 0 30 0 16 44 16 minecraft:air replace minecraft:rail[shape=north_south]" 2>&1 || true)
bend_chat=$(echo "$bend_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "north_south rail bend fill: $(echo "$bend_reply" | jq -c . 2>/dev/null | head -c 180)"
bend_count=$(echo "$bend_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
bend_count=${bend_count:-0}
echo "bend-authored north_south rail count: $bend_count"
vanilla_bend_reply=$(ctl command "fill 0 30 0 16 44 16 minecraft:air replace minecraft:rail[shape=north_south]" 2>&1 || true)
vanilla_bend_chat=$(echo "$vanilla_bend_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise north_south rail control: $(echo "$vanilla_bend_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_bend_count=$(echo "$vanilla_bend_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_bend_count=${vanilla_bend_count:-0}
echo "vanilla-noise north_south rail count: $vanilla_bend_count"
if [ "$BEND_SELFTEST" = 1 ]; then
    [ "$bend_count" -eq 0 ] \
        || fail "BEND_SELFTEST (selftest: must fail): the bend authored $bend_count north_south rail(s); the inverted assertion expected 0"
    echo "BEND_SELFTEST: no bend-authored north_south rails (unexpected)"
else
    [ "$bend_count" -gt 0 ] \
        || fail "the chunk generator authored no north_south rails: $bend_reply"
    [ "$vanilla_bend_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_bend_count north_south rail(s): $vanilla_bend_reply"
fi

# Slice 6: the fifth, six-layer rail split is laid at SPLIT_BASE_Y=18. Its `n`
# char resolves to `minecraft:rail[shape=north_east]` in palettes/rails.json —
# a shape none of the other four decoded parts writes (the horizontal line is
# east_west; the bend is north_south/north_west/south_west). So a north_east
# count at y=12..26 can only come from this part. The same fill on the
# vanilla-noise Overworld must report `No blocks were filled`; SPLIT_SELFTEST
# inverts it.
say "six-layer rail split authors north_east rails at the fifth Y"
split_reply=$(lc "fill 0 12 0 16 26 16 minecraft:air replace minecraft:rail[shape=north_east]" 2>&1 || true)
split_chat=$(echo "$split_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "north_east rail split fill: $(echo "$split_reply" | jq -c . 2>/dev/null | head -c 180)"
split_count=$(echo "$split_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
split_count=${split_count:-0}
echo "split-authored north_east rail count: $split_count"
vanilla_split_reply=$(ctl command "fill 0 12 0 16 26 16 minecraft:air replace minecraft:rail[shape=north_east]" 2>&1 || true)
vanilla_split_chat=$(echo "$vanilla_split_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise north_east rail control: $(echo "$vanilla_split_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_split_count=$(echo "$vanilla_split_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_split_count=${vanilla_split_count:-0}
echo "vanilla-noise north_east rail count: $vanilla_split_count"
if [ "$SPLIT_SELFTEST" = 1 ]; then
    [ "$split_count" -eq 0 ] \
        || fail "SPLIT_SELFTEST (selftest: must fail): the split authored $split_count north_east rail(s); the inverted assertion expected 0"
    echo "SPLIT_SELFTEST: no split-authored north_east rails (unexpected)"
else
    [ "$split_count" -gt 0 ] \
        || fail "the chunk generator authored no north_east rails: $split_reply"
    [ "$vanilla_split_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_split_count north_east rail(s): $vanilla_split_reply"
fi

# Slice 7: the sixth, eighteen-layer rail descent is laid at DOWN2_BASE_Y=4.
# Its `j` char resolves to `minecraft:rail[shape=ascending_east]` in
# palettes/rails.json — a shape none of the other five decoded parts writes
# (they use east_west, north_south, north_west, south_west, north_east and
# south_east). So an ascending_east count at y=0..24 can only come from this
# part. The same fill on the vanilla-noise Overworld must report `No blocks
# were filled`; DOWN2_SELFTEST inverts it.
say "eighteen-layer rail descent authors ascending_east rails at the sixth Y"
down2_reply=$(lc "fill 0 0 0 16 24 16 minecraft:air replace minecraft:rail[shape=ascending_east]" 2>&1 || true)
down2_chat=$(echo "$down2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ascending_east rail descent fill: $(echo "$down2_reply" | jq -c . 2>/dev/null | head -c 180)"
down2_count=$(echo "$down2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
down2_count=${down2_count:-0}
echo "descent-authored ascending_east rail count: $down2_count"
vanilla_down2_reply=$(ctl command "fill 0 0 0 16 24 16 minecraft:air replace minecraft:rail[shape=ascending_east]" 2>&1 || true)
vanilla_down2_chat=$(echo "$vanilla_down2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ascending_east rail control: $(echo "$vanilla_down2_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_down2_count=$(echo "$vanilla_down2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_down2_count=${vanilla_down2_count:-0}
echo "vanilla-noise ascending_east rail count: $vanilla_down2_count"
if [ "$DOWN2_SELFTEST" = 1 ]; then
    [ "$down2_count" -eq 0 ] \
        || fail "DOWN2_SELFTEST (selftest: must fail): the descent authored $down2_count ascending_east rail(s); the inverted assertion expected 0"
    echo "DOWN2_SELFTEST: no descent-authored ascending_east rails (unexpected)"
else
    [ "$down2_count" -gt 0 ] \
        || fail "the chunk generator authored no ascending_east rails: $down2_reply"
    [ "$vanilla_down2_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_down2_count ascending_east rail(s): $vanilla_down2_reply"
fi

# Slice 8: the seventh, twelve-layer first rail descent is laid at
# DOWN1_BASE_Y=100 (spanning y=100..111, above the street at y=90). Its `:`
# char resolves to `minecraft:iron_bars` in palettes/default.json — a block no
# other decoded part writes (their palettes only name iron bars as a `damaged`
# field, which the decoder never places). So an iron-bar count at y=96..112 can
# only come from this part. The same fill on the vanilla-noise Overworld must
# report `No blocks were filled`; DOWN1_SELFTEST inverts it.
say "twelve-layer first rail descent authors iron bars at the seventh Y"
down1_reply=$(lc "fill 0 96 0 16 112 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
down1_chat=$(echo "$down1_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-bar first descent fill: $(echo "$down1_reply" | jq -c . 2>/dev/null | head -c 180)"
down1_count=$(echo "$down1_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
down1_count=${down1_count:-0}
echo "first-descent-authored iron-bar count: $down1_count"
vanilla_down1_reply=$(ctl command "fill 0 96 0 16 112 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
vanilla_down1_chat=$(echo "$vanilla_down1_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-bar control: $(echo "$vanilla_down1_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_down1_count=$(echo "$vanilla_down1_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_down1_count=${vanilla_down1_count:-0}
echo "vanilla-noise iron-bar count: $vanilla_down1_count"
if [ "$DOWN1_SELFTEST" = 1 ]; then
    [ "$down1_count" -eq 0 ] \
        || fail "DOWN1_SELFTEST (selftest: must fail): the first descent authored $down1_count iron-bar(s); the inverted assertion expected 0"
    echo "DOWN1_SELFTEST: no first-descent-authored iron bars (unexpected)"
else
    [ "$down1_count" -gt 0 ] \
        || fail "the chunk generator authored no iron bars: $down1_reply"
    [ "$vanilla_down1_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_down1_count iron-bar(s): $vanilla_down1_reply"
fi

# Slice 9: the eighth, six-layer second building part is laid at
# BUILDING12_BASE_Y=116 (spanning y=116..121, above the first descent at
# y=100..111). Its `Q` char resolves to `minecraft:quartz_block` in
# palettes/default.json — a block no other decoded part writes (their palettes
# never name quartz) — so a quartz count at y=112..122 can only come from this
# part. The same fill on the vanilla-noise Overworld must report `No blocks
# were filled`; BUILDING12_SELFTEST inverts it.
say "six-layer second building part authors quartz blocks at the eighth Y"
b12_reply=$(lc "fill 0 112 0 16 122 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
b12_chat=$(echo "$b12_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz second-building fill: $(echo "$b12_reply" | jq -c . 2>/dev/null | head -c 180)"
b12_count=$(echo "$b12_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b12_count=${b12_count:-0}
echo "second-building-authored quartz count: $b12_count"
vanilla_b12_reply=$(ctl command "fill 0 112 0 16 122 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
vanilla_b12_chat=$(echo "$vanilla_b12_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control: $(echo "$vanilla_b12_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b12_count=$(echo "$vanilla_b12_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b12_count=${vanilla_b12_count:-0}
echo "vanilla-noise quartz count: $vanilla_b12_count"
if [ "$BUILDING12_SELFTEST" = 1 ]; then
    [ "$b12_count" -eq 0 ] \
        || fail "BUILDING12_SELFTEST (selftest: must fail): the part authored $b12_count quartz block(s); the inverted assertion expected 0"
    echo "BUILDING12_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$b12_count" -gt 0 ] \
        || fail "the chunk generator authored no quartz blocks: $b12_reply"
    [ "$vanilla_b12_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b12_count quartz block(s): $vanilla_b12_reply"
fi

# Slice 10: the ninth, six-layer city centre is laid at CENTER001_BASE_Y=128
# (spanning y=128..133, above the second building at y=116..121). Its `)`
# char resolves to `minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]`
# from palettes/default.json — a block no other decoded part writes — so a
# quartz-stairs count at y=124..134 can only come from this part. The same fill
# on the vanilla-noise Overworld must report `No blocks were filled`;
# CENTER001_SELFTEST inverts it.
say "six-layer city-centre part authors quartz stairs at the ninth Y"
c001_reply=$(lc "fill 0 124 0 16 134 16 minecraft:air replace minecraft:quartz_stairs" 2>&1 || true)
c001_chat=$(echo "$c001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz-stairs city-centre fill: $(echo "$c001_reply" | jq -c . 2>/dev/null | head -c 180)"
c001_count=$(echo "$c001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c001_count=${c001_count:-0}
echo "city-centre-authored quartz-stairs count: $c001_count"
vanilla_c001_reply=$(ctl command "fill 0 124 0 16 134 16 minecraft:air replace minecraft:quartz_stairs" 2>&1 || true)
vanilla_c001_chat=$(echo "$vanilla_c001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz-stairs control: $(echo "$vanilla_c001_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c001_count=$(echo "$vanilla_c001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c001_count=${vanilla_c001_count:-0}
echo "vanilla-noise quartz-stairs count: $vanilla_c001_count"
if [ "$CENTER001_SELFTEST" = 1 ]; then
    [ "$c001_count" -eq 0 ] \
        || fail "CENTER001_SELFTEST (selftest: must fail): the part authored $c001_count quartz staircase(s); the inverted assertion expected 0"
    echo "CENTER001_SELFTEST: no quartz-stairs-authored blocks (unexpected)"
else
    [ "$c001_count" -gt 0 ] \
        || fail "the chunk generator authored no quartz stairs: $c001_reply"
    [ "$vanilla_c001_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c001_count quartz staircase(s): $vanilla_c001_reply"
fi

# Slice 11: the tenth, six-layer shopping-open front is laid at
# SHOPPING1_BASE_Y=140 (spanning y=140..145, above the city centre at y=128..133).
# Its `w` char resolves to `minecraft:cobblestone_wall` in palettes/default.json —
# a block no other decoded part writes — so a cobblestone-wall count at y=136..150
# can only come from this part. The same fill on the vanilla-noise Overworld must
# report `No blocks were filled`; SHOPPING1_SELFTEST inverts it.
say "six-layer shopping-open part authors cobblestone walls at the tenth Y"
shop1_reply=$(lc "fill 0 136 0 16 150 16 minecraft:air replace minecraft:cobblestone_wall" 2>&1 || true)
shop1_chat=$(echo "$shop1_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "cobblestone-wall shopping-part fill: $(echo "$shop1_reply" | jq -c . 2>/dev/null | head -c 180)"
shop1_count=$(echo "$shop1_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
shop1_count=${shop1_count:-0}
echo "shopping-part-authored cobblestone-wall count: $shop1_count"
vanilla_shop1_reply=$(ctl command "fill 0 136 0 16 150 16 minecraft:air replace minecraft:cobblestone_wall" 2>&1 || true)
vanilla_shop1_chat=$(echo "$vanilla_shop1_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise cobblestone-wall control: $(echo "$vanilla_shop1_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_shop1_count=$(echo "$vanilla_shop1_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_shop1_count=${vanilla_shop1_count:-0}
echo "vanilla-noise cobblestone-wall count: $vanilla_shop1_count"
if [ "$SHOPPING1_SELFTEST" = 1 ]; then
    [ "$shop1_count" -eq 0 ] \
        || fail "SHOPPING1_SELFTEST (selftest: must fail): the part authored $shop1_count cobblestone wall(s); the inverted assertion expected 0"
    echo "SHOPPING1_SELFTEST: no cobblestone-wall-authored blocks (unexpected)"
else
    [ "$shop1_count" -gt 0 ] \
        || fail "the chunk generator authored no cobblestone walls: $shop1_reply"
    [ "$vanilla_shop1_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_shop1_count cobblestone wall(s): $vanilla_shop1_reply"
fi

# Slice 12: the eleventh, seven-layer stone stair is laid at STAIRSNORMAL_BASE_Y=152
# (spanning y=152..158, above the shopping front at y=140..145). Its `/` char
# resolves to `minecraft:stone_stairs[facing=west,half=bottom,shape=straight]`
# from palettes/default.json — a block no other decoded part writes — so a
# stone-stairs count at y=152..158 can only come from this part. The same fill
# on the vanilla-noise Overworld must report `No blocks were filled`;
# STAIRS_SELFTEST inverts it.
say "seven-layer stone stair authors stone stairs at the eleventh Y"
stairs_reply=$(lc "fill 0 152 0 16 158 16 minecraft:air replace minecraft:stone_stairs" 2>&1 || true)
stairs_chat=$(echo "$stairs_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-stairs stair-part fill: $(echo "$stairs_reply" | jq -c . 2>/dev/null | head -c 180)"
stairs_count=$(echo "$stairs_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
stairs_count=${stairs_count:-0}
echo "stair-part-authored stone-stairs count: $stairs_count"
vanilla_stairs_reply=$(ctl command "fill 0 152 0 16 158 16 minecraft:air replace minecraft:stone_stairs" 2>&1 || true)
vanilla_stairs_chat=$(echo "$vanilla_stairs_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise stone-stairs control: $(echo "$vanilla_stairs_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_stairs_count=$(echo "$vanilla_stairs_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_stairs_count=${vanilla_stairs_count:-0}
echo "vanilla-noise stone-stairs count: $vanilla_stairs_count"
if [ "$STAIRS_SELFTEST" = 1 ]; then
    [ "$stairs_count" -eq 0 ] \
        || fail "STAIRS_SELFTEST (selftest: must fail): the part authored $stairs_count stone stair(s); the inverted assertion expected 0"
    echo "STAIRS_SELFTEST: no stone-stairs-authored blocks (unexpected)"
else
    [ "$stairs_count" -gt 0 ] \
        || fail "the chunk generator authored no stone stairs: $stairs_reply"
    [ "$vanilla_stairs_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_stairs_count stone stair(s): $vanilla_stairs_reply"
fi

# Slice 13: the twelfth, seven-layer large stone stair is laid at
# STAIRSBIG_BASE_Y=164 (spanning y=164..170, above the first stair at y=152..158).
# It shares the `minecraft:stone_stairs` id with the earlier stair part, so the
# differential is a DISJOINT HEIGHT BAND: the 36 `/` cells of this part are at
# y=164..170 while the earlier part's 24 are at y=152..158 and its fill has
# already replaced them. The same fill on the vanilla-noise Overworld must
# report `No blocks were filled`; STAIRSBIG_SELFTEST inverts the count.
say "seven-layer large stone stair authors stone stairs at the twelfth Y"
stairsbig_reply=$(lc "fill 0 164 0 16 170 16 minecraft:air replace minecraft:stone_stairs" 2>&1 || true)
stairsbig_chat=$(echo "$stairsbig_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-stairs large-stair-part fill: $(echo "$stairsbig_reply" | jq -c . 2>/dev/null | head -c 180)"
stairsbig_count=$(echo "$stairsbig_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
stairsbig_count=${stairsbig_count:-0}
echo "large-stair-part-authored stone-stairs count: $stairsbig_count"
vanilla_stairsbig_reply=$(ctl command "fill 0 164 0 16 170 16 minecraft:air replace minecraft:stone_stairs" 2>&1 || true)
vanilla_stairsbig_chat=$(echo "$vanilla_stairsbig_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise large-stair stone-stairs control: $(echo "$vanilla_stairsbig_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_stairsbig_count=$(echo "$vanilla_stairsbig_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_stairsbig_count=${vanilla_stairsbig_count:-0}
echo "vanilla-noise large-stair stone-stairs count: $vanilla_stairsbig_count"
if [ "$STAIRSBIG_SELFTEST" = 1 ]; then
    [ "$stairsbig_count" -eq 0 ] \
        || fail "STAIRSBIG_SELFTEST (selftest: must fail): the part authored $stairsbig_count stone stair(s); the inverted assertion expected 0"
    echo "STAIRSBIG_SELFTEST: no stone-stairs-authored blocks (unexpected)"
else
    [ "$stairsbig_count" -gt 0 ] \
        || fail "the chunk generator authored no large-part stone stairs: $stairsbig_reply"
    [ "$vanilla_stairsbig_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_stairsbig_count stone stair(s): $vanilla_stairsbig_reply"
fi

# Slice 14: the thirteenth, six-layer third building part is laid at
# BUILDING13_BASE_Y=176 (spanning y=176..181, above the large stair at y=164..170).
# Its `W` char resolves to `minecraft:water` in palettes/common.json — a block no
# other decoded part writes — so a water count at y=176..181 can only come from
# this part. The same fill on the vanilla-noise Overworld must report `No blocks
# were filled`; BUILDING13_SELFTEST inverts the count.
say "six-layer third building part authors water at the thirteenth Y"
b13_reply=$(lc "fill 0 176 0 16 181 16 minecraft:air replace minecraft:water" 2>&1 || true)
b13_chat=$(echo "$b13_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "water third-building fill: $(echo "$b13_reply" | jq -c . 2>/dev/null | head -c 180)"
b13_count=$(echo "$b13_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b13_count=${b13_count:-0}
echo "third-building-authored water count: $b13_count"
vanilla_b13_reply=$(ctl command "fill 0 176 0 16 181 16 minecraft:air replace minecraft:water" 2>&1 || true)
vanilla_b13_chat=$(echo "$vanilla_b13_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise water control: $(echo "$vanilla_b13_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b13_count=$(echo "$vanilla_b13_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b13_count=${vanilla_b13_count:-0}
echo "vanilla-noise water count: $vanilla_b13_count"
if [ "$BUILDING13_SELFTEST" = 1 ]; then
    [ "$b13_count" -eq 0 ] \
        || fail "BUILDING13_SELFTEST (selftest: must fail): the part authored $b13_count water block(s); the inverted assertion expected 0"
    echo "BUILDING13_SELFTEST: no water-authored blocks (unexpected)"
else
    [ "$b13_count" -gt 0 ] \
        || fail "the chunk generator authored no water blocks: $b13_reply"
    [ "$vanilla_b13_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b13_count water block(s): $vanilla_b13_reply"
fi

# Slice 15: the fourteenth, six-layer second city centre is laid at
# CENTER002_BASE_Y=188 (spanning y=188..193, above the third building at
# y=176..181). Its `C` char resolves to `minecraft:chest[facing=north]` in
# palettes/common.json — a block no other decoded part writes — so a chest
# count at y=188..193 can only come from this part. The same fill on the
# vanilla-noise Overworld must report `No blocks were filled`;
# CENTER002_SELFTEST inverts the count.
say "six-layer second city centre authors a chest at the fourteenth Y"
c002_state=$(lc "execute if block 3 189 11 minecraft:chest[facing=north]" 2>&1 || true)
echo "north-facing chest read-back (informational): $(echo "$c002_state" | jq -c . 2>/dev/null | head -c 180)"
c002_reply=$(lc "fill 0 188 0 16 193 16 minecraft:air replace minecraft:chest" 2>&1 || true)
c002_chat=$(echo "$c002_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest second-centre fill: $(echo "$c002_reply" | jq -c . 2>/dev/null | head -c 180)"
c002_count=$(echo "$c002_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c002_count=${c002_count:-0}
echo "second-centre-authored chest count: $c002_count"
vanilla_c002_reply=$(ctl command "fill 0 188 0 16 193 16 minecraft:air replace minecraft:chest" 2>&1 || true)
vanilla_c002_chat=$(echo "$vanilla_c002_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise chest control: $(echo "$vanilla_c002_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c002_count=$(echo "$vanilla_c002_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c002_count=${vanilla_c002_count:-0}
echo "vanilla-noise chest count: $vanilla_c002_count"
if [ "$CENTER002_SELFTEST" = 1 ]; then
    [ "$c002_count" -eq 0 ] \
        || fail "CENTER002_SELFTEST (selftest: must fail): the part authored $c002_count chest block(s); the inverted assertion expected 0"
    echo "CENTER002_SELFTEST: no chest-authored blocks (unexpected)"
else
    [ "$c002_count" -gt 0 ] \
        || fail "the chunk generator authored no chest blocks: $c002_reply"
    [ "$vanilla_c002_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c002_count chest block(s): $vanilla_c002_reply"
fi

# Slice 16: the fifteenth, six-layer library part is laid at
# LIBRARY1002_BASE_Y=200 (spanning y=200..205, above the second city centre at
# y=188..193). Its `.` char resolves to `minecraft:oak_fence` and its `-` char to
# `minecraft:oak_pressure_plate` in palettes/common.json — two block ids no
# other decoded part writes — so counts at y=200..205 can only come from this
# part. The property/shape read-backs at (5,201,7) and (5,202,7) pin the exact
# states. Each `-` plate sits directly on a `.` fence, so the plate fill must run
# FIRST: removing the supporting fences with air drops the plates in game (a
# measured harness fact, not a port defect). The same fills on the vanilla-noise
# control level must report `No blocks were filled`; LIBRARY1002_SELFTEST inverts
# the fence count.
say "six-layer library part authors an oak fence and pressure plate at the fifteenth Y"
lib_state=$(lc "execute if block 5 201 7 minecraft:oak_fence" 2>&1 || true)
lib_state_chat=$(echo "$lib_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "oak fence read-back at (5,201,7): $(echo "$lib_state" | jq -c . 2>/dev/null | head -c 180)"
plate_state=$(lc "execute if block 5 202 7 minecraft:oak_pressure_plate" 2>&1 || true)
plate_state_chat=$(echo "$plate_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "oak pressure plate read-back at (5,202,7): $(echo "$plate_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1002_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$lib_state_chat" \
        || fail "the library part did not author a fence at (5,201,7): $lib_state"
    grep -q 'Test passed' <<<"$plate_state_chat" \
        || fail "the library part did not author a pressure plate at (5,202,7): $plate_state"
fi
plate_reply=$(lc "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_pressure_plate" 2>&1 || true)
plate_chat=$(echo "$plate_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "oak-pressure-plate library fill: $(echo "$plate_reply" | jq -c . 2>/dev/null | head -c 180)"
plate_count=$(echo "$plate_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
plate_count=${plate_count:-0}
echo "library-authored oak-pressure-plate count: $plate_count"
vanilla_plate_reply=$(ctl command "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_pressure_plate" 2>&1 || true)
vanilla_plate_chat=$(echo "$vanilla_plate_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise oak-pressure-plate control: $(echo "$vanilla_plate_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_plate_count=$(echo "$vanilla_plate_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_plate_count=${vanilla_plate_count:-0}
echo "vanilla-noise oak-pressure-plate count: $vanilla_plate_count"
lib_reply=$(lc "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_fence" 2>&1 || true)
lib_chat=$(echo "$lib_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "oak-fence library fill: $(echo "$lib_reply" | jq -c . 2>/dev/null | head -c 180)"
lib_count=$(echo "$lib_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
lib_count=${lib_count:-0}
echo "library-authored oak-fence count: $lib_count"
vanilla_lib_reply=$(ctl command "fill 0 200 0 16 205 16 minecraft:air replace minecraft:oak_fence" 2>&1 || true)
vanilla_lib_chat=$(echo "$vanilla_lib_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise oak-fence control: $(echo "$vanilla_lib_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_lib_count=$(echo "$vanilla_lib_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_lib_count=${vanilla_lib_count:-0}
echo "vanilla-noise oak-fence count: $vanilla_lib_count"
if [ "$LIBRARY1002_SELFTEST" = 1 ]; then
    [ "$lib_count" -eq 0 ] \
        || fail "LIBRARY1002_SELFTEST (selftest: must fail): the part authored $lib_count oak-fence block(s); the inverted assertion expected 0"
    echo "LIBRARY1002_SELFTEST: no fence-authored blocks (unexpected)"
else
    [ "$lib_count" -gt 0 ] \
        || fail "the chunk generator authored no oak fences: $lib_reply"
    [ "$vanilla_lib_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_lib_count oak-fence block(s): $vanilla_lib_reply"
    [ "$plate_count" -gt 0 ] \
        || fail "the chunk generator authored no oak pressure plates: $plate_reply"
    [ "$vanilla_plate_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_plate_count oak-pressure-plate block(s): $vanilla_plate_reply"
fi

# Slice 17: the sixteenth, six-layer rail-dungeon part is laid at
# RAILDUNGEON1_BASE_Y=212 (spanning y=212..217, above the library at
# y=200..205). Its `!` char resolves the jar's weighted treasure list in
# palettes/common.json (diamond 15 / gold 20 / emerald 15 / iron 1000)
# deterministically to `minecraft:iron_block`, a block id no other decoded
# part writes, so a fill-replace count at y=212..217 can only come from this
# part. The exact read-back at (10,214,6) pins the block; iron blocks need no
# supporting neighbour, so the plate-before-fence support order does not apply.
# The same fill on the vanilla-noise control level must report `No blocks were
# filled`; RAILDUNGEON1_SELFTEST inverts the count.
say "six-layer rail dungeon part authors an iron block at the sixteenth Y"
rd_state=$(lc "execute if block 10 214 6 minecraft:iron_block" 2>&1 || true)
rd_state_chat=$(echo "$rd_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-block read-back at (10,214,6): $(echo "$rd_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILDUNGEON1_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rd_state_chat" \
        || fail "the rail dungeon part did not author an iron block at (10,214,6): $rd_state"
fi
rd_reply=$(lc "fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block" 2>&1 || true)
rd_chat=$(echo "$rd_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "rail-dungeon iron-block fill: $(echo "$rd_reply" | jq -c . 2>/dev/null | head -c 180)"
rd_count=$(echo "$rd_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rd_count=${rd_count:-0}
echo "rail-dungeon-authored iron-block count: $rd_count"
vanilla_rd_reply=$(ctl command "fill 0 212 0 16 217 16 minecraft:air replace minecraft:iron_block" 2>&1 || true)
vanilla_rd_chat=$(echo "$vanilla_rd_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-block control: $(echo "$vanilla_rd_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rd_count=$(echo "$vanilla_rd_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rd_count=${vanilla_rd_count:-0}
echo "vanilla-noise iron-block count: $vanilla_rd_count"
if [ "$RAILDUNGEON1_SELFTEST" = 1 ]; then
    [ "$rd_count" -eq 0 ] \
        || fail "RAILDUNGEON1_SELFTEST (selftest: must fail): the part authored $rd_count iron block(s); the inverted assertion expected 0"
    echo "RAILDUNGEON1_SELFTEST: no iron-block-authored blocks (unexpected)"
else
    [ "$rd_count" -gt 0 ] \
        || fail "the chunk generator authored no iron blocks: $rd_reply"
    [ "$vanilla_rd_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rd_count iron block(s): $vanilla_rd_reply"
fi

# Slice 18: the seventeenth, six-layer second rail dungeon is laid at
# RAILDUNGEON2_BASE_Y=224 (spanning y=224..229, above the first dungeon at
# y=212..217). Its `!` char resolves the jar's same weighted treasure list in
# palettes/common.json (diamond 15 / gold 20 / emerald 15 / iron 1000)
# deterministically to `minecraft:iron_block`, but this part has only three `!`
# cells at (9,2,8)/(9,2,9)/(9,2,10). Because the block id is shared with the
# lower dungeon, the differential is a DISJOINT HEIGHT BAND: the earlier leg has
# already replaced the seventeen lower iron blocks, so the y=224..229 fill must
# report exactly three. The exact read-back at (9,226,8) pins the cell; iron
# blocks need no supporting neighbour. The same fill on the vanilla-noise
# control level must report `No blocks were filled`; RAILDUNGEON2_SELFTEST
# inverts the count.
say "six-layer second rail dungeon authors three iron blocks at the seventeenth Y"
rd2_state=$(lc "execute if block 9 226 8 minecraft:iron_block" 2>&1 || true)
rd2_state_chat=$(echo "$rd2_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-block read-back at (9,226,8): $(echo "$rd2_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILDUNGEON2_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rd2_state_chat" \
        || fail "the second rail dungeon did not author an iron block at (9,226,8): $rd2_state"
fi
rd2_reply=$(lc "fill 0 224 0 16 229 16 minecraft:air replace minecraft:iron_block" 2>&1 || true)
rd2_chat=$(echo "$rd2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-rail-dungeon iron-block fill: $(echo "$rd2_reply" | jq -c . 2>/dev/null | head -c 180)"
rd2_count=$(echo "$rd2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rd2_count=${rd2_count:-0}
echo "second-rail-dungeon-authored iron-block count: $rd2_count"
vanilla_rd2_reply=$(ctl command "fill 0 224 0 16 229 16 minecraft:air replace minecraft:iron_block" 2>&1 || true)
vanilla_rd2_chat=$(echo "$vanilla_rd2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-block control (second band): $(echo "$vanilla_rd2_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rd2_count=$(echo "$vanilla_rd2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rd2_count=${vanilla_rd2_count:-0}
echo "vanilla-noise iron-block count (second band): $vanilla_rd2_count"
if [ "$RAILDUNGEON2_SELFTEST" = 1 ]; then
    [ "$rd2_count" -eq 0 ] \
        || fail "RAILDUNGEON2_SELFTEST (selftest: must fail): the part authored $rd2_count iron block(s); the inverted assertion expected 0"
    echo "RAILDUNGEON2_SELFTEST: no iron-block-authored blocks (unexpected)"
else
    [ "$rd2_count" -eq 3 ] \
        || fail "the second rail dungeon authored $rd2_count iron block(s), expected exactly 3: $rd2_reply"
    [ "$vanilla_rd2_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rd2_count iron block(s): $vanilla_rd2_reply"
fi

# Slice 19: the eighteenth, six-layer rail end cap is laid at RAILEND_BASE_Y=236
# (spanning y=236..241, above rail_dungeon2 at y=224..229). Its `e` char resolves
# through the verbatim palettes/rails.json entry to
# minecraft:rail[shape=east_west], the same id the lower horizontal line writes.
# The lower line's 45 in-chunk cells were already cleared at y=54..59, so the
# y=236..241 fill can only count this part's 33 in-chunk `e` cells plus the three
# the inclusive 17x17 window picks up from the x=16 rim of chunk (1,0) — exactly
# 36, the same rim calibration that makes the lower line read 48 (= 45 + 3).
# The property-exact read-back at (0,237,5) pins one in-chunk `e` cell; the
# vanilla-noise control must report `No blocks were filled`; RAILEND_SELFTEST
# inverts the count.
say "six-layer rail end cap authors east-west rails at the eighteenth Y"
rend_state=$(lc "execute if block 0 237 5 minecraft:rail[shape=east_west]" 2>&1 || true)
rend_state_chat=$(echo "$rend_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "east-west rail read-back at (0,237,5): $(echo "$rend_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILEND_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rend_state_chat" \
        || fail "the rail end cap did not author an east-west rail at (0,237,5): $rend_state"
fi
rend_reply=$(lc "fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail" 2>&1 || true)
rend_chat=$(echo "$rend_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "rail-end-cap rail fill: $(echo "$rend_reply" | jq -c . 2>/dev/null | head -c 180)"
rend_count=$(echo "$rend_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rend_count=${rend_count:-0}
echo "rail-end-cap-authored rail count: $rend_count"
vanilla_rend_reply=$(ctl command "fill 0 236 0 16 241 16 minecraft:air replace minecraft:rail" 2>&1 || true)
vanilla_rend_chat=$(echo "$vanilla_rend_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise rail control (eighteenth band): $(echo "$vanilla_rend_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rend_count=$(echo "$vanilla_rend_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rend_count=${vanilla_rend_count:-0}
echo "vanilla-noise rail count (eighteenth band): $vanilla_rend_count"
if [ "$RAILEND_SELFTEST" = 1 ]; then
    [ "$rend_count" -eq 0 ] \
        || fail "RAILEND_SELFTEST (selftest: must fail): the part authored $rend_count rail(s); the inverted assertion expected 0"
    echo "RAILEND_SELFTEST: no rail-authored blocks (unexpected)"
else
    [ "$rend_count" -eq 36 ] \
        || fail "the rail end cap authored $rend_count rail(s), expected exactly 36: $rend_reply"
    [ "$vanilla_rend_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rend_count rail(s): $vanilla_rend_reply"
fi

# Slice 20: the nineteenth, six-layer vertical rail is laid at RAILVERT_BASE_Y=248
# (spanning y=248..253, above the end cap at y=236..241). Its `k` char resolves
# through the verbatim palettes/rails.json entry to
# minecraft:rail[shape=north_south], the same id the lower rail bend writes at
# y=36..41 (already cleared), so the y=248..253 fill counts this part's 15
# in-chunk `k` cells plus the single z=16 rim cell the inclusive 17x17 window
# picks up from chunk (0,1) — exactly 16. Every `k` cell is at local x=8, so
# there is no x=16 rim contribution (unlike the end cap's 33 + 3). The
# property-exact read-back at (8,249,0) pins one in-chunk `k` cell; the
# vanilla-noise control must report `No blocks were filled`; RAILVERT_SELFTEST
# inverts the count.
say "six-layer vertical rail authors north-south rails at the nineteenth Y"
rvert_state=$(lc "execute if block 8 249 0 minecraft:rail[shape=north_south]" 2>&1 || true)
rvert_state_chat=$(echo "$rvert_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "north-south rail read-back at (8,249,0): $(echo "$rvert_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILVERT_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rvert_state_chat" \
        || fail "the vertical rail did not author a north-south rail at (8,249,0): $rvert_state"
fi
rvert_reply=$(lc "fill 0 248 0 16 253 16 minecraft:air replace minecraft:rail[shape=north_south]" 2>&1 || true)
rvert_chat=$(echo "$rvert_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vertical-rail fill: $(echo "$rvert_reply" | jq -c . 2>/dev/null | head -c 180)"
rvert_count=$(echo "$rvert_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rvert_count=${rvert_count:-0}
echo "vertical-rail-authored rail count: $rvert_count"
vanilla_rvert_reply=$(ctl command "fill 0 248 0 16 253 16 minecraft:air replace minecraft:rail[shape=north_south]" 2>&1 || true)
vanilla_rvert_chat=$(echo "$vanilla_rvert_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise rail control (nineteenth band): $(echo "$vanilla_rvert_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rvert_count=$(echo "$vanilla_rvert_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rvert_count=${vanilla_rvert_count:-0}
echo "vanilla-noise rail count (nineteenth band): $vanilla_rvert_count"
if [ "$RAILVERT_SELFTEST" = 1 ]; then
    [ "$rvert_count" -eq 0 ] \
        || fail "RAILVERT_SELFTEST (selftest: must fail): the part authored $rvert_count north-south rail(s); the inverted assertion expected 0"
    echo "RAILVERT_SELFTEST: no north-south rail-authored blocks (unexpected)"
else
    [ "$rvert_count" -eq 16 ] \
        || fail "the vertical rail authored $rvert_count north-south rail(s), expected exactly 16: $rvert_reply"
    [ "$vanilla_rvert_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rvert_count north-south rail(s): $vanilla_rvert_reply"
fi

# Slice 21: the twentieth, six-layer water-filled vertical rail is laid at
# RAILVERTWATER_BASE_Y=242 (spanning y=242..247, between the end cap at
# y=236..241 and the vertical rail at y=248..253). Its `+` char is the one id no
# other decoded part writes: the jar's palettes/glass_full.json declares it
# minecraft:glass, appended to the rail palette as the merged
# RAILS_VERTICAL_WATER_PALETTE_JSON. The measured census puts all 80 `+` cells at
# local x=6/10 dy=3/4 and x=8 dy=5, z=0..15, so the inclusive 17x17 window picks
# up 80 in-chunk cells plus the z=16 rim of chunk (0,1) — exactly 85. No x=16 rim
# contribution exists because no `+` sits at local x=16. The property-exact
# read-back at (6,245,0) pins one in-chunk `+` cell (dy=3 -> y=245); the
# vanilla-noise control must report `No blocks were filled`; RAILVERTWATER_SELFTEST
# inverts the count.
say "six-layer water-filled vertical rail authors glass at the twentieth Y"
rvw_state=$(lc "execute if block 6 245 0 minecraft:glass" 2>&1 || true)
rvw_state_chat=$(echo "$rvw_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "glass read-back at (6,245,0): $(echo "$rvw_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILVERTWATER_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rvw_state_chat" \
        || fail "the water-filled vertical rail did not author glass at (6,245,0): $rvw_state"
fi
rvw_reply=$(lc "fill 0 242 0 16 247 16 minecraft:air replace minecraft:glass" 2>&1 || true)
rvw_chat=$(echo "$rvw_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vertical-water fill: $(echo "$rvw_reply" | jq -c . 2>/dev/null | head -c 180)"
rvw_count=$(echo "$rvw_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rvw_count=${rvw_count:-0}
echo "vertical-water-authored glass count: $rvw_count"
vanilla_rvw_reply=$(ctl command "fill 0 242 0 16 247 16 minecraft:air replace minecraft:glass" 2>&1 || true)
vanilla_rvw_chat=$(echo "$vanilla_rvw_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise glass control (twentieth band): $(echo "$vanilla_rvw_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rvw_count=$(echo "$vanilla_rvw_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rvw_count=${vanilla_rvw_count:-0}
echo "vanilla-noise glass count (twentieth band): $vanilla_rvw_count"
if [ "$RAILVERTWATER_SELFTEST" = 1 ]; then
    [ "$rvw_count" -eq 0 ] \
        || fail "RAILVERTWATER_SELFTEST (selftest: must fail): the part authored $rvw_count glass block(s); the inverted assertion expected 0"
    echo "RAILVERTWATER_SELFTEST: no glass-authored blocks (unexpected)"
else
    [ "$rvw_count" -eq 85 ] \
        || fail "the water-filled vertical rail authored $rvw_count glass block(s), expected exactly 85: $rvw_reply"
    [ "$vanilla_rvw_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rvw_count glass block(s): $vanilla_rvw_reply"
fi

# Slice 23: the twenty-first, six-layer water-filled horizontal rail is laid
# at RAILHORZWATER_BASE_Y=24 (spanning y=24..29, the free band between the
# three-way split at y=18..23 and the rail bend at y=36..41). Its `+` char
# reuses slice 21's merged glass palette verbatim (the jar's
# palettes/glass_full.json entry), so it writes the same minecraft:glass id
# as the vertical-water part above (already cleared at y=242..247); the
# differential is this disjoint height band. Byte census (864 non-space
# cells): `+` 144 at dy=3/4,dz=3/11 and dy=5,dz=5..9, all x=0..15 — so the
# inclusive 17x17 window picks up the 144 in-chunk cells plus the nine local
# x=0 cells at world x=16 from chunk (1,0), and nothing at z=16 (no `+` at
# local z=0): exactly 153, verified by simulating the window over the part
# bytes. The read-back at (0,27,3) pins the first `+` cell (dy=3 -> y=27);
# the vanilla-noise control must report `No blocks were filled`;
# RAILHORZWATER_SELFTEST inverts the count.
say "six-layer water-filled horizontal rail authors glass at y=24..29"
rhw_state=$(lc "execute if block 0 27 3 minecraft:glass" 2>&1 || true)
rhw_state_chat=$(echo "$rhw_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "glass read-back at (0,27,3): $(echo "$rhw_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$RAILHORZWATER_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$rhw_state_chat" \
        || fail "the water-filled horizontal rail did not author glass at (0,27,3): $rhw_state"
fi
rhw_reply=$(lc "fill 0 24 0 16 29 16 minecraft:air replace minecraft:glass" 2>&1 || true)
rhw_chat=$(echo "$rhw_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "horizontal-water fill: $(echo "$rhw_reply" | jq -c . 2>/dev/null | head -c 180)"
rhw_count=$(echo "$rhw_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
rhw_count=${rhw_count:-0}
echo "horizontal-water-authored glass count: $rhw_count"
vanilla_rhw_reply=$(ctl command "fill 0 24 0 16 29 16 minecraft:air replace minecraft:glass" 2>&1 || true)
vanilla_rhw_chat=$(echo "$vanilla_rhw_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise glass control (twenty-first band): $(echo "$vanilla_rhw_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_rhw_count=$(echo "$vanilla_rhw_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_rhw_count=${vanilla_rhw_count:-0}
echo "vanilla-noise glass count (twenty-first band): $vanilla_rhw_count"
if [ "$RAILHORZWATER_SELFTEST" = 1 ]; then
    [ "$rhw_count" -eq 0 ] \
        || fail "RAILHORZWATER_SELFTEST (selftest: must fail): the part authored $rhw_count glass block(s); the inverted assertion expected 0"
    echo "RAILHORZWATER_SELFTEST: no glass-authored blocks (unexpected)"
else
    [ "$rhw_count" -eq 153 ] \
        || fail "the water-filled horizontal rail authored $rhw_count glass block(s), expected exactly 153: $rhw_reply"
    [ "$vanilla_rhw_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_rhw_count glass block(s): $vanilla_rhw_reply"
fi

# Slice 24: the twenty-second, two-layer station part is laid at
# STATIONOPEN_BASE_Y=30 (spanning y=30..31, the free band between the
# water-filled horizontal rail at y=24..29 and the rail bend at y=36..41). Its
# `Q` char resolves through the merged station palette (the shared rail
# palette plus the one verbatim palettes/default.json entry) to
# minecraft:quartz_block — an id earlier parts write only at y=116..121 and
# above, already cleared by their legs — so the y=30..31 fill counts this
# part alone: 112 in-chunk `Q` cells plus the seven local-x=0 cells the
# inclusive 17x17 window picks up at world x=16 from chunk (1,0), and nothing
# at z=16 (no `Q` at local z=0): exactly 119, verified by simulating the
# window over the part bytes. The read-back at (0,31,1) pins the first `Q`
# cell (dy=1 -> y=31); the vanilla-noise control must report
# `No blocks were filled`; STATIONOPEN_SELFTEST inverts the count.
say "two-layer station part authors quartz blocks at y=30..31"
so_state=$(lc "execute if block 0 31 1 minecraft:quartz_block" 2>&1 || true)
so_state_chat=$(echo "$so_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (0,31,1): $(echo "$so_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STATIONOPEN_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$so_state_chat" \
        || fail "the station part did not author a quartz block at (0,31,1): $so_state"
fi
so_reply=$(lc "fill 0 30 0 16 31 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
so_chat=$(echo "$so_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "station quartz fill: $(echo "$so_reply" | jq -c . 2>/dev/null | head -c 180)"
so_count=$(echo "$so_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
so_count=${so_count:-0}
echo "station-authored quartz count: $so_count"
vanilla_so_reply=$(ctl command "fill 0 30 0 16 31 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
vanilla_so_chat=$(echo "$vanilla_so_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (twenty-second band): $(echo "$vanilla_so_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_so_count=$(echo "$vanilla_so_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_so_count=${vanilla_so_count:-0}
echo "vanilla-noise quartz count (twenty-second band): $vanilla_so_count"
if [ "$STATIONOPEN_SELFTEST" = 1 ]; then
    [ "$so_count" -eq 0 ] \
        || fail "STATIONOPEN_SELFTEST (selftest: must fail): the part authored $so_count quartz block(s); the inverted assertion expected 0"
    echo "STATIONOPEN_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$so_count" -eq 119 ] \
        || fail "the station part authored $so_count quartz block(s), expected exactly 119: $so_reply"
    [ "$vanilla_so_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_so_count quartz block(s): $vanilla_so_reply"
fi

# Slice 25: the twenty-third, one-layer street-bend part is laid at
# STREETBEND_BASE_Y=32 (spanning y=32..32, the free band between the
# station part at y=30..31 and the rail bend at y=36..41). Its `S` char
# resolves through the carried street palette (the same verbatim
# palettes/default.json entry the straight street uses at y=90) to
# minecraft:smooth_stone_slab[type=double] — an id earlier parts write
# only at y=90 and above slab cells elsewhere, already cleared by their
# legs — so the y=32 fill counts this part alone: 128 in-chunk `S`
# cells plus the eight local-x=0 cells at world x=16 from chunk (1,0)
# and the eight local-z=0 cells at world z=16 from chunk (0,1), and
# nothing at the (16,16) corner (the (0,0) cell is `b`): exactly 144,
# verified by simulating the inclusive 17x17 window over the part
# bytes. The read-back at (4,32,0) pins the first `S` cell; the
# vanilla-noise control must report `No blocks were filled`;
# STREETBEND_SELFTEST inverts the count.
say "one-layer street-bend part authors double slabs at y=32"
sb_state=$(lc "execute if block 4 32 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
sb_state_chat=$(echo "$sb_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "slab read-back at (4,32,0): $(echo "$sb_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETBEND_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$sb_state_chat" \
        || fail "the street-bend part did not author a double slab at (4,32,0): $sb_state"
fi
sb_reply=$(lc "fill 0 32 0 16 32 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
sb_chat=$(echo "$sb_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-bend slab fill: $(echo "$sb_reply" | jq -c . 2>/dev/null | head -c 180)"
sb_count=$(echo "$sb_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
sb_count=${sb_count:-0}
echo "street-bend-authored slab count: $sb_count"
vanilla_sb_reply=$(ctl command "fill 0 32 0 16 32 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_sb_chat=$(echo "$vanilla_sb_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (twenty-third band): $(echo "$vanilla_sb_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_sb_count=$(echo "$vanilla_sb_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_sb_count=${vanilla_sb_count:-0}
echo "vanilla-noise slab count (twenty-third band): $vanilla_sb_count"
if [ "$STREETBEND_SELFTEST" = 1 ]; then
    [ "$sb_count" -eq 0 ] \
        || fail "STREETBEND_SELFTEST (selftest: must fail): the part authored $sb_count smooth stone slab(s); the inverted assertion expected 0"
    echo "STREETBEND_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$sb_count" -eq 144 ] \
        || fail "the street-bend part authored $sb_count smooth stone slab(s), expected exactly 144: $sb_reply"
    [ "$vanilla_sb_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_sb_count smooth stone slab(s): $vanilla_sb_reply"
fi

# Slice 26: the twenty-fourth, one-layer street-end part is laid at
# STREETEND_BASE_Y=33 (spanning y=33..33, the free band between the
# street bend at y=32..32 and the rail bend at y=36..41). Its `S` char
# resolves through the carried street palette (the same verbatim
# palettes/default.json entry the straight street uses at y=90) to
# minecraft:smooth_stone_slab[type=double] — an id earlier parts write
# only at y=90 and above slab cells elsewhere, already cleared by their
# legs — so the y=33 fill counts this part alone: 96 in-chunk `S`
# cells plus the eight local-x=0 cells at world x=16 from chunk (1,0),
# and nothing at z=16 (no `S` at local z=0; the (0,0) cell is `b`):
# exactly 104, verified by simulating the inclusive 17x17 window over
# the part bytes. The read-back at (0,33,4) pins the first `S` cell;
# the vanilla-noise control must report `No blocks were filled`;
# STREETEND_SELFTEST inverts the count.
say "one-layer street-end part authors double slabs at y=33"
se_state=$(lc "execute if block 0 33 4 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
se_state_chat=$(echo "$se_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "slab read-back at (0,33,4): $(echo "$se_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETEND_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$se_state_chat" \
        || fail "the street-end part did not author a double slab at (0,33,4): $se_state"
fi
se_reply=$(lc "fill 0 33 0 16 33 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
se_chat=$(echo "$se_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-end slab fill: $(echo "$se_reply" | jq -c . 2>/dev/null | head -c 180)"
se_count=$(echo "$se_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
se_count=${se_count:-0}
echo "street-end-authored slab count: $se_count"
vanilla_se_reply=$(ctl command "fill 0 33 0 16 33 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_se_chat=$(echo "$vanilla_se_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (twenty-fourth band): $(echo "$vanilla_se_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_se_count=$(echo "$vanilla_se_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_se_count=${vanilla_se_count:-0}
echo "vanilla-noise slab count (twenty-fourth band): $vanilla_se_count"
if [ "$STREETEND_SELFTEST" = 1 ]; then
    [ "$se_count" -eq 0 ] \
        || fail "STREETEND_SELFTEST (selftest: must fail): the part authored $se_count smooth stone slab(s); the inverted assertion expected 0"
    echo "STREETEND_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$se_count" -eq 104 ] \
        || fail "the street-end part authored $se_count smooth stone slab(s), expected exactly 104: $se_reply"
    [ "$vanilla_se_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_se_count smooth stone slab(s): $vanilla_se_reply"
fi

# Slice 27: the twenty-fifth, one-layer street-T part is laid at
# STREETT_BASE_Y=34 (spanning y=34..34, the free band between the
# street end at y=33..33 and the rail bend at y=36..41). Its `S` char
# resolves through the carried street palette (the same verbatim
# palettes/default.json entry the straight street uses at y=90) to
# minecraft:smooth_stone_slab[type=double] — an id earlier parts write
# only at y=90 and above slab cells elsewhere, already cleared by their
# legs — so the y=34 fill counts this part alone: 160 in-chunk `S`
# cells plus the eight local-x=0 cells at world x=16 from chunk (1,0)
# and the eight local-z=0 cells at world z=16 from chunk (0,1), and
# nothing at the (16,16) corner (the (0,0) cell is `b`): exactly 176,
# verified by simulating the inclusive 17x17 window over the part
# bytes. The read-back at (4,34,0) pins the first `S` cell; the
# vanilla-noise control must report `No blocks were filled`;
# STREETT_SELFTEST inverts the count.
say "one-layer street-T part authors double slabs at y=34"
st_state=$(lc "execute if block 4 34 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
st_state_chat=$(echo "$st_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "slab read-back at (4,34,0): $(echo "$st_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETT_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$st_state_chat" \
        || fail "the street-T part did not author a double slab at (4,34,0): $st_state"
fi
st_reply=$(lc "fill 0 34 0 16 34 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
st_chat=$(echo "$st_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-T slab fill: $(echo "$st_reply" | jq -c . 2>/dev/null | head -c 180)"
st_count=$(echo "$st_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
st_count=${st_count:-0}
echo "street-T-authored slab count: $st_count"
vanilla_st_reply=$(ctl command "fill 0 34 0 16 34 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_st_chat=$(echo "$vanilla_st_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (twenty-fifth band): $(echo "$vanilla_st_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_st_count=$(echo "$vanilla_st_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_st_count=${vanilla_st_count:-0}
echo "vanilla-noise slab count (twenty-fifth band): $vanilla_st_count"
if [ "$STREETT_SELFTEST" = 1 ]; then
    [ "$st_count" -eq 0 ] \
        || fail "STREETT_SELFTEST (selftest: must fail): the part authored $st_count smooth stone slab(s); the inverted assertion expected 0"
    echo "STREETT_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$st_count" -eq 176 ] \
        || fail "the street-T part authored $st_count smooth stone slab(s), expected exactly 176: $st_reply"
    [ "$vanilla_st_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_st_count smooth stone slab(s): $vanilla_st_reply"
fi

# Slice 29: the twenty-sixth, one-layer street-all part is laid at
# STREETALL_BASE_Y=35 (spanning y=35..35, the free band between the
# street T at y=34..34 and the rail bend at y=36..41). Its `S` char
# resolves through the carried street palette (the same verbatim
# palettes/default.json entry the straight street uses at y=90) to
# minecraft:smooth_stone_slab[type=double] — an id earlier parts write
# only at y=90 and above slab cells elsewhere, already cleared by their
# legs — so the y=35 fill counts this part alone: 192 in-chunk `S`
# cells plus the eight local-x=0 cells at world x=16 from chunk (1,0)
# and the eight local-z=0 cells at world z=16 from chunk (0,1), and
# nothing at the (16,16) corner (the (0,0) cell is `b`): exactly 208,
# verified by simulating the inclusive 17x17 window over the part
# bytes (gate log). The read-back at (4,35,0) pins the first `S` cell;
# the vanilla-noise control must report `No blocks were filled`;
# STREETALL_SELFTEST inverts the count.
say "one-layer street-all part authors double slabs at y=35"
sa_state=$(lc "execute if block 4 35 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
sa_state_chat=$(echo "$sa_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "slab read-back at (4,35,0): $(echo "$sa_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETALL_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$sa_state_chat" \
        || fail "the street-all part did not author a double slab at (4,35,0): $sa_state"
fi
sa_reply=$(lc "fill 0 35 0 16 35 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
sa_chat=$(echo "$sa_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-all slab fill: $(echo "$sa_reply" | jq -c . 2>/dev/null | head -c 180)"
sa_count=$(echo "$sa_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
sa_count=${sa_count:-0}
echo "street-all-authored slab count: $sa_count"
vanilla_sa_reply=$(ctl command "fill 0 35 0 16 35 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_sa_chat=$(echo "$vanilla_sa_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (twenty-sixth band): $(echo "$vanilla_sa_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_sa_count=$(echo "$vanilla_sa_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_sa_count=${vanilla_sa_count:-0}
echo "vanilla-noise slab count (twenty-sixth band): $vanilla_sa_count"
if [ "$STREETALL_SELFTEST" = 1 ]; then
    [ "$sa_count" -eq 0 ] \
        || fail "STREETALL_SELFTEST (selftest: must fail): the part authored $sa_count smooth stone slab(s); the inverted assertion expected 0"
    echo "STREETALL_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$sa_count" -eq 208 ] \
        || fail "the street-all part authored $sa_count smooth stone slab(s), expected exactly 208: $sa_reply"
    [ "$vanilla_sa_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_sa_count smooth stone slab(s): $vanilla_sa_reply"
fi

# Slice 30: the twenty-seventh, six-layer fourth building part is laid
# at BUILDING14_BASE_Y=42 (spanning y=42..47, the free band between the
# rail bend at y=36..41 and the horizontal rail line at y=54..59). Its
# `l` char resolves through the carried building palette to
# minecraft:ladder[facing=north] — earlier buildings write ladders only
# at their own bands (y=72.., y=176..), already cleared by their legs —
# so the y=42..47 fill counts this part alone: exactly the six `l`
# cells at (7, dy 0..5, 9), and no rim contribution, because no ladder
# cell sits at local x=0 or z=0 (byte-derived in the gate log). The
# read-back at (7,42,9) pins the first ladder cell; the vanilla-noise
# control must report `No blocks were filled`; BUILDING14_SELFTEST
# inverts the count.
say "six-layer fourth building part authors ladders at y=42..47"
b14_state=$(lc "execute if block 7 42 9 minecraft:ladder[facing=north]" 2>&1 || true)
b14_state_chat=$(echo "$b14_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,42,9): $(echo "$b14_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING14_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b14_state_chat" \
        || fail "the fourth building part did not author a ladder at (7,42,9): $b14_state"
fi
b14_reply=$(lc "fill 0 42 0 16 47 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b14_chat=$(echo "$b14_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fourth-building ladder fill: $(echo "$b14_reply" | jq -c . 2>/dev/null | head -c 180)"
b14_count=$(echo "$b14_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b14_count=${b14_count:-0}
echo "fourth-building-authored ladder count: $b14_count"
vanilla_b14_reply=$(ctl command "fill 0 42 0 16 47 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b14_chat=$(echo "$vanilla_b14_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (twenty-seventh band): $(echo "$vanilla_b14_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b14_count=$(echo "$vanilla_b14_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b14_count=${vanilla_b14_count:-0}
echo "vanilla-noise ladder count (twenty-seventh band): $vanilla_b14_count"
if [ "$BUILDING14_SELFTEST" = 1 ]; then
    [ "$b14_count" -eq 0 ] \
        || fail "BUILDING14_SELFTEST (selftest: must fail): the part authored $b14_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING14_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b14_count" -eq 6 ] \
        || fail "the fourth building part authored $b14_count ladder(s), expected exactly 6: $b14_reply"
    [ "$vanilla_b14_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b14_count ladder(s): $vanilla_b14_reply"
fi

# Slice 31: the twenty-eighth, six-layer fifth building part is laid at
# BUILDING15_BASE_Y=48 (spanning y=48..53, the free band between the
# fourth building at y=42..47 and the horizontal rail line at y=54..59).
# Its one `C` char resolves through the merged building palette to
# minecraft:chest[facing=north] and its six `X` cells to
# minecraft:infested_stone_bricks; neither id is written by any other
# decoded part, so the y=48..53 fill counts this part alone: exactly the
# one `C` cell at (7, dy 1, 11), and no rim contribution, because no
# chest cell sits at local x=0 or z=0 (byte-derived in the gate log).
# The read-back at (7,49,11) pins it; the vanilla-noise control must
# report `No blocks were filled`; BUILDING15_SELFTEST inverts the count.
say "six-layer fifth building part authors a chest at y=48..53"
b15_state=$(lc "execute if block 7 49 11 minecraft:chest[facing=north]" 2>&1 || true)
b15_state_chat=$(echo "$b15_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest read-back at (7,49,11): $(echo "$b15_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING15_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b15_state_chat" \
        || fail "the fifth building part did not author a chest at (7,49,11): $b15_state"
fi
b15_reply=$(lc "fill 0 48 0 16 53 16 minecraft:air replace minecraft:chest" 2>&1 || true)
b15_chat=$(echo "$b15_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fifth-building chest fill: $(echo "$b15_reply" | jq -c . 2>/dev/null | head -c 180)"
b15_count=$(echo "$b15_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b15_count=${b15_count:-0}
echo "fifth-building-authored chest count: $b15_count"
vanilla_b15_reply=$(ctl command "fill 0 48 0 16 53 16 minecraft:air replace minecraft:chest" 2>&1 || true)
vanilla_b15_chat=$(echo "$vanilla_b15_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise chest control (twenty-eighth band): $(echo "$vanilla_b15_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b15_count=$(echo "$vanilla_b15_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b15_count=${vanilla_b15_count:-0}
echo "vanilla-noise chest count (twenty-eighth band): $vanilla_b15_count"
if [ "$BUILDING15_SELFTEST" = 1 ]; then
    [ "$b15_count" -eq 0 ] \
        || fail "BUILDING15_SELFTEST (selftest: must fail): the part authored $b15_count chest(s); the inverted assertion expected 0"
    echo "BUILDING15_SELFTEST: no chest-authored blocks (unexpected)"
else
    [ "$b15_count" -eq 1 ] \
        || fail "the fifth building part authored $b15_count chest(s), expected exactly 1: $b15_reply"
    [ "$vanilla_b15_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b15_count chest(s): $vanilla_b15_reply"
fi

# Slice 32: the twenty-ninth, six-layer sixth building part is laid at
# BUILDING16_BASE_Y=60 (spanning y=60..65, the free band between the
# horizontal rail line at y=54..59 and the first building at y=72..77).
# Its six `l` chars resolve through the carried building palette to
# minecraft:ladder[facing=north]; no other decoded part writes a ladder in
# this band, so the y=60..65 fill counts this part alone: exactly the six
# `l` cells at (7, dy 0..5, 9), and no rim contribution, because no ladder
# cell sits at local x=0 or z=0 (byte-derived in the gate log).
# The read-back at (7,60,9) pins it; the vanilla-noise control must
# report `No blocks were filled`; BUILDING16_SELFTEST inverts the count.
say "six-layer sixth building part authors ladders at y=60..65"
b16_state=$(lc "execute if block 7 60 9 minecraft:ladder[facing=north]" 2>&1 || true)
b16_state_chat=$(echo "$b16_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,60,9): $(echo "$b16_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING16_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b16_state_chat" \
        || fail "the sixth building part did not author a ladder at (7,60,9): $b16_state"
fi
b16_reply=$(lc "fill 0 60 0 16 65 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b16_chat=$(echo "$b16_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "sixth-building ladder fill: $(echo "$b16_reply" | jq -c . 2>/dev/null | head -c 180)"
b16_count=$(echo "$b16_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b16_count=${b16_count:-0}
echo "sixth-building-authored ladder count: $b16_count"
vanilla_b16_reply=$(ctl command "fill 0 60 0 16 65 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b16_chat=$(echo "$vanilla_b16_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (twenty-ninth band): $(echo "$vanilla_b16_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b16_count=$(echo "$vanilla_b16_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b16_count=${vanilla_b16_count:-0}
echo "vanilla-noise ladder count (twenty-ninth band): $vanilla_b16_count"
if [ "$BUILDING16_SELFTEST" = 1 ]; then
    [ "$b16_count" -eq 0 ] \
        || fail "BUILDING16_SELFTEST (selftest: must fail): the part authored $b16_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING16_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b16_count" -eq 6 ] \
        || fail "the sixth building part authored $b16_count ladder(s), expected exactly 6: $b16_reply"
    [ "$vanilla_b16_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b16_count ladder(s): $vanilla_b16_reply"
fi

# Slice 33: the thirtieth, six-layer seventh building part is laid at
# BUILDING17_BASE_Y=66 (spanning y=66..71, the free band between the
# sixth building at y=60..65 and the big building at y=72..77).
# Its six `l` chars resolve through the carried building palette to
# minecraft:ladder[facing=north]; the sixth building's ladder fill already
# cleared its own y=60..65 band, so the y=66..71 fill counts this part
# alone: exactly the six `l` cells at (7, dy 0..5, 9), and no rim
# contribution, because no ladder cell sits at local x=0 or z=0
# (byte-derived in the gate log).
# The read-back at (7,66,9) pins it; the vanilla-noise control must
# report `No blocks were filled`; BUILDING17_SELFTEST inverts the count.
say "six-layer seventh building part authors ladders at y=66..71"
b17_state=$(lc "execute if block 7 66 9 minecraft:ladder[facing=north]" 2>&1 || true)
b17_state_chat=$(echo "$b17_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,66,9): $(echo "$b17_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING17_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b17_state_chat" \
        || fail "the seventh building part did not author a ladder at (7,66,9): $b17_state"
fi
b17_reply=$(lc "fill 0 66 0 16 71 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b17_chat=$(echo "$b17_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "seventh-building ladder fill: $(echo "$b17_reply" | jq -c . 2>/dev/null | head -c 180)"
b17_count=$(echo "$b17_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b17_count=${b17_count:-0}
echo "seventh-building-authored ladder count: $b17_count"
vanilla_b17_reply=$(ctl command "fill 0 66 0 16 71 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b17_chat=$(echo "$vanilla_b17_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (thirtieth band): $(echo "$vanilla_b17_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b17_count=$(echo "$vanilla_b17_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b17_count=${vanilla_b17_count:-0}
echo "vanilla-noise ladder count (thirtieth band): $vanilla_b17_count"
if [ "$BUILDING17_SELFTEST" = 1 ]; then
    [ "$b17_count" -eq 0 ] \
        || fail "BUILDING17_SELFTEST (selftest: must fail): the part authored $b17_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING17_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b17_count" -eq 6 ] \
        || fail "the seventh building part authored $b17_count ladder(s), expected exactly 6: $b17_reply"
    [ "$vanilla_b17_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b17_count ladder(s): $vanilla_b17_reply"
fi

# Slice 34: the thirty-first, six-layer eighth building part is laid at
# BUILDING18_BASE_Y=78 (spanning y=78..83, the free band between the
# big building at y=72..77 and the street at y=90).
# Its fifteen `:` chars resolve through the carried building palette to
# minecraft:iron_bars; no other part spans the band, so the y=78..83 fill
# counts this part alone: exactly the fifteen `:` cells at
# (x=10..14, dy 1..3, z=6), and no rim contribution, because no iron-bars
# cell sits at local x=0 or z=0 (byte-derived in the gate log).
# The read-back at (10,79,6) pins it; the vanilla-noise control must
# report `No blocks were filled`; BUILDING18_SELFTEST inverts the count.
say "six-layer eighth building part authors iron bars at y=78..83"
b18_state=$(lc "execute if block 10 79 6 minecraft:iron_bars" 2>&1 || true)
b18_state_chat=$(echo "$b18_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-bars read-back at (10,79,6): $(echo "$b18_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING18_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b18_state_chat" \
        || fail "the eighth building part did not author iron bars at (10,79,6): $b18_state"
fi
b18_reply=$(lc "fill 0 78 0 16 83 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
b18_chat=$(echo "$b18_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "eighth-building iron-bars fill: $(echo "$b18_reply" | jq -c . 2>/dev/null | head -c 180)"
b18_count=$(echo "$b18_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b18_count=${b18_count:-0}
echo "eighth-building-authored iron-bars count: $b18_count"
vanilla_b18_reply=$(ctl command "fill 0 78 0 16 83 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
vanilla_b18_chat=$(echo "$vanilla_b18_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-bars control (thirty-first band): $(echo "$vanilla_b18_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b18_count=$(echo "$vanilla_b18_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b18_count=${vanilla_b18_count:-0}
echo "vanilla-noise iron-bars count (thirty-first band): $vanilla_b18_count"
if [ "$BUILDING18_SELFTEST" = 1 ]; then
    [ "$b18_count" -eq 0 ] \
        || fail "BUILDING18_SELFTEST (selftest: must fail): the part authored $b18_count iron bar(s); the inverted assertion expected 0"
    echo "BUILDING18_SELFTEST: no iron-bars-authored blocks (unexpected)"
else
    [ "$b18_count" -eq 15 ] \
        || fail "the eighth building part authored $b18_count iron bar(s), expected exactly 15: $b18_reply"
    [ "$vanilla_b18_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b18_count iron bar(s): $vanilla_b18_reply"
fi

# Slice 35: the thirty-second, six-layer ninth building part is laid at
# BUILDING19_BASE_Y=84 (spanning y=84..89, the free band between the
# eighth building at y=78..83 and the street at y=90).
# Its seven `X` chars resolve through the aliased building1_5 palette to
# minecraft:infested_stone_bricks; no other part spans the band, so the
# y=84..89 fill counts this part alone: exactly the seven `X` cells at
# dy 0..1, and no rim contribution, because no X cell sits at local x=0
# or z=0 (byte-derived in the gate log).
# The read-back at (4,84,10) pins it; the vanilla-noise control must
# report `No blocks were filled`; BUILDING19_SELFTEST inverts the count.
say "six-layer ninth building part authors infested stone bricks at y=84..89"
b19_state=$(lc "execute if block 4 84 10 minecraft:infested_stone_bricks" 2>&1 || true)
b19_state_chat=$(echo "$b19_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "infested-stone-bricks read-back at (4,84,10): $(echo "$b19_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING19_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b19_state_chat" \
        || fail "the ninth building part did not author infested stone bricks at (4,84,10): $b19_state"
fi
b19_reply=$(lc "fill 0 84 0 16 89 16 minecraft:air replace minecraft:infested_stone_bricks" 2>&1 || true)
b19_chat=$(echo "$b19_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ninth-building infested-stone-bricks fill: $(echo "$b19_reply" | jq -c . 2>/dev/null | head -c 180)"
b19_count=$(echo "$b19_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b19_count=${b19_count:-0}
echo "ninth-building-authored infested-stone-bricks count: $b19_count"
vanilla_b19_reply=$(ctl command "fill 0 84 0 16 89 16 minecraft:air replace minecraft:infested_stone_bricks" 2>&1 || true)
vanilla_b19_chat=$(echo "$vanilla_b19_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise infested-stone-bricks control (thirty-second band): $(echo "$vanilla_b19_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b19_count=$(echo "$vanilla_b19_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b19_count=${vanilla_b19_count:-0}
echo "vanilla-noise infested-stone-bricks count (thirty-second band): $vanilla_b19_count"
if [ "$BUILDING19_SELFTEST" = 1 ]; then
    [ "$b19_count" -eq 0 ] \
        || fail "BUILDING19_SELFTEST (selftest: must fail): the part authored $b19_count infested stone brick(s); the inverted assertion expected 0"
    echo "BUILDING19_SELFTEST: no infested-stone-bricks-authored blocks (unexpected)"
else
    [ "$b19_count" -eq 7 ] \
        || fail "the ninth building part authored $b19_count infested stone brick(s), expected exactly 7: $b19_reply"
    [ "$vanilla_b19_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b19_count infested stone brick(s): $vanilla_b19_reply"
fi

# Slice 36: the thirty-third part, the first part of the second building family,
# is laid at BUILDING21_BASE_Y=122 (spanning y=122..127, the free band between
# the second building at y=116..121 and the first city centre at y=128..133).
# Its forty `$` chars resolve through the merged palette to
# minecraft:smooth_stone_slab[type=double]; no other part spans the band, so the
# y=122..127 fill counts this part alone: forty in-chunk `$` cells plus ten
# local-x=0 and ten local-z=0 rim cells (no corner is a $ cell) = 60.
# The read-back at (1,122,0) pins it; the vanilla-noise control must report
# `No blocks were filled`; BUILDING21_SELFTEST inverts the count.
say "second building family part authors double slabs at y=122..127"
b21_state=$(lc "execute if block 1 122 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
b21_state_chat=$(echo "$b21_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (1,122,0): $(echo "$b21_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING21_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b21_state_chat" \
        || fail "the second building family's first part did not author a double slab at (1,122,0): $b21_state"
fi
b21_reply=$(lc "fill 0 122 0 16 127 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
b21_chat=$(echo "$b21_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-building-family double-slab fill: $(echo "$b21_reply" | jq -c . 2>/dev/null | head -c 180)"
b21_count=$(echo "$b21_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b21_count=${b21_count:-0}
echo "second-building-family-authored double-slab count: $b21_count"
vanilla_b21_reply=$(ctl command "fill 0 122 0 16 127 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_b21_chat=$(echo "$vanilla_b21_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise double-slab control (thirty-third band): $(echo "$vanilla_b21_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b21_count=$(echo "$vanilla_b21_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b21_count=${vanilla_b21_count:-0}
echo "vanilla-noise double-slab count (thirty-third band): $vanilla_b21_count"
if [ "$BUILDING21_SELFTEST" = 1 ]; then
    [ "$b21_count" -eq 0 ] \
        || fail "BUILDING21_SELFTEST (selftest: must fail): the part authored $b21_count double slab(s); the inverted assertion expected 0"
    echo "BUILDING21_SELFTEST: no double-slab-authored blocks (unexpected)"
else
    [ "$b21_count" -eq 60 ] \
        || fail "the second building family's first part authored $b21_count double slab(s), expected exactly 60: $b21_reply"
    [ "$vanilla_b21_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b21_count double slab(s): $vanilla_b21_reply"
fi

# Slice 37: the thirty-fourth part, the second part of the second building family,
# is laid at BUILDING22_BASE_Y=134 (spanning y=134..139, the free band between
# the first city centre at y=128..133 and the shopping-open front at y=140..145).
# Its forty `$` chars resolve through the merged palette to
# minecraft:smooth_stone_slab[type=double]; no other part spans the band, so the
# y=134..139 fill counts this part alone: forty in-chunk `$` cells plus ten
# local-x=0 and ten local-z=0 rim cells (no corner is a $ cell) = 60.
# The read-back at (1,134,0) pins it; the vanilla-noise control must report
# `No blocks were filled`; BUILDING22_SELFTEST inverts the count.
say "second building family second part authors double slabs at y=134..139"
b22_state=$(lc "execute if block 1 134 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
b22_state_chat=$(echo "$b22_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (1,134,0): $(echo "$b22_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING22_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b22_state_chat" \
        || fail "the second building family's second part did not author a double slab at (1,134,0): $b22_state"
fi
b22_reply=$(lc "fill 0 134 0 16 139 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
b22_chat=$(echo "$b22_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-building-family-second-part double-slab fill: $(echo "$b22_reply" | jq -c . 2>/dev/null | head -c 180)"
b22_count=$(echo "$b22_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b22_count=${b22_count:-0}
echo "second-building-family-second-part-authored double-slab count: $b22_count"
vanilla_b22_reply=$(ctl command "fill 0 134 0 16 139 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_b22_chat=$(echo "$vanilla_b22_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise double-slab control (thirty-fourth band): $(echo "$vanilla_b22_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b22_count=$(echo "$vanilla_b22_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b22_count=${vanilla_b22_count:-0}
echo "vanilla-noise double-slab count (thirty-fourth band): $vanilla_b22_count"
if [ "$BUILDING22_SELFTEST" = 1 ]; then
    [ "$b22_count" -eq 0 ] \
        || fail "BUILDING22_SELFTEST (selftest: must fail): the part authored $b22_count double slab(s); the inverted assertion expected 0"
    echo "BUILDING22_SELFTEST: no double-slab-authored blocks (unexpected)"
else
    [ "$b22_count" -eq 60 ] \
        || fail "the second building family's second part authored $b22_count double slab(s), expected exactly 60: $b22_reply"
    [ "$vanilla_b22_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b22_count double slab(s): $vanilla_b22_reply"
fi

# Slice 38: the thirty-fifth part, the third part of the second building family,
# is laid at BUILDING23_BASE_Y=146 (spanning y=146..151, the free band between
# the shopping-open front at y=140..145 and the stone stair at y=152..158).
# Its forty `$` chars resolve through the merged palette to
# minecraft:smooth_stone_slab[type=double]; no other part spans the band, so the
# y=146..151 fill counts this part alone: forty in-chunk `$` cells plus ten
# local-x=0 and ten local-z=0 rim cells (no corner is a $ cell) = 60.
# The read-back at (1,146,0) pins it; the vanilla-noise control must report
# `No blocks were filled`; BUILDING23_SELFTEST inverts the count.
say "second building family third part authors double slabs at y=146..151"
b23_state=$(lc "execute if block 1 146 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
b23_state_chat=$(echo "$b23_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (1,146,0): $(echo "$b23_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING23_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b23_state_chat" \
        || fail "the second building family's third part did not author a double slab at (1,146,0): $b23_state"
fi
b23_reply=$(lc "fill 0 146 0 16 151 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
b23_chat=$(echo "$b23_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-building-family-third-part double-slab fill: $(echo "$b23_reply" | jq -c . 2>/dev/null | head -c 180)"
b23_count=$(echo "$b23_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b23_count=${b23_count:-0}
echo "second-building-family-third-part-authored double-slab count: $b23_count"
vanilla_b23_reply=$(ctl command "fill 0 146 0 16 151 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_b23_chat=$(echo "$vanilla_b23_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise double-slab control (thirty-fifth band): $(echo "$vanilla_b23_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b23_count=$(echo "$vanilla_b23_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b23_count=${vanilla_b23_count:-0}
echo "vanilla-noise double-slab count (thirty-fifth band): $vanilla_b23_count"
if [ "$BUILDING23_SELFTEST" = 1 ]; then
    [ "$b23_count" -eq 0 ] \
        || fail "BUILDING23_SELFTEST (selftest: must fail): the part authored $b23_count double slab(s); the inverted assertion expected 0"
    echo "BUILDING23_SELFTEST: no double-slab-authored blocks (unexpected)"
else
    [ "$b23_count" -eq 60 ] \
        || fail "the second building family's third part authored $b23_count double slab(s), expected exactly 60: $b23_reply"
    [ "$vanilla_b23_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b23_count double slab(s): $vanilla_b23_reply"
fi

# Slice 39: the thirty-sixth part, the fourth part of the second building family,
# is laid at BUILDING24_BASE_Y=206 (spanning y=206..211, the free band between
# the library at y=200..205 and the first rail dungeon at y=212..217).
# Its forty `$` chars resolve through the merged palette to
# minecraft:smooth_stone_slab[type=double]; no other part spans the band, so the
# y=206..211 fill counts this part alone: forty in-chunk `$` cells plus ten
# local-x=0 and ten local-z=0 rim cells (no corner is a $ cell) = 60.
# The read-back at (1,206,0) pins it; the vanilla-noise control must report
# `No blocks were filled`; BUILDING24_SELFTEST inverts the count.
say "second building family fourth part authors double slabs at y=206..211"
b24_state=$(lc "execute if block 1 206 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
b24_state_chat=$(echo "$b24_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (1,206,0): $(echo "$b24_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING24_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b24_state_chat" \
        || fail "the second building family's fourth part did not author a double slab at (1,206,0): $b24_state"
fi
b24_reply=$(lc "fill 0 206 0 16 211 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
b24_chat=$(echo "$b24_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-building-family-fourth-part double-slab fill: $(echo "$b24_reply" | jq -c . 2>/dev/null | head -c 180)"
b24_count=$(echo "$b24_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b24_count=${b24_count:-0}
echo "second-building-family-fourth-part-authored double-slab count: $b24_count"
vanilla_b24_reply=$(ctl command "fill 0 206 0 16 211 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_b24_chat=$(echo "$vanilla_b24_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise double-slab control (thirty-sixth band): $(echo "$vanilla_b24_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b24_count=$(echo "$vanilla_b24_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b24_count=${vanilla_b24_count:-0}
echo "vanilla-noise double-slab count (thirty-sixth band): $vanilla_b24_count"
if [ "$BUILDING24_SELFTEST" = 1 ]; then
    [ "$b24_count" -eq 0 ] \
        || fail "BUILDING24_SELFTEST (selftest: must fail): the part authored $b24_count double slab(s); the inverted assertion expected 0"
    echo "BUILDING24_SELFTEST: no double-slab-authored blocks (unexpected)"
else
    [ "$b24_count" -eq 60 ] \
        || fail "the second building family's fourth part authored $b24_count double slab(s), expected exactly 60: $b24_reply"
    [ "$vanilla_b24_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b24_count double slab(s): $vanilla_b24_reply"
fi

# Slice 40: the thirty-seventh part, the first part of the third building
# family, is laid at BUILDING31_BASE_Y=218 (spanning y=218..223, the free band
# between the first rail dungeon at y=212..217 and the second at y=224..229).
# Its six `l` chars resolve through the merged palette to
# minecraft:ladder[facing=north]; no other part spans the band, so the
# y=218..223 fill counts this part alone: exactly the six `l` cells at
# (7, dy 0..5, 9), and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-back at (7,218,9)
# pins the first ladder cell; the vanilla-noise control must report
# `No blocks were filled`; BUILDING31_SELFTEST inverts the count.
# The later street_stair part (last writer, y=219..225) overwrites five of
# these ladders, so the exact count is 1: the standing ruling's single
# approved fill-count update, recorded at the street_stair leg below.
say "third building family first part authors ladders at y=218..223"
b31_state=$(lc "execute if block 7 218 9 minecraft:ladder[facing=north]" 2>&1 || true)
b31_state_chat=$(echo "$b31_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,218,9): $(echo "$b31_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING31_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b31_state_chat" \
        || fail "the third building family's first part did not author a ladder at (7,218,9): $b31_state"
fi
b31_reply=$(lc "fill 0 218 0 16 223 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b31_chat=$(echo "$b31_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-building-family-first-part ladder fill: $(echo "$b31_reply" | jq -c . 2>/dev/null | head -c 180)"
b31_count=$(echo "$b31_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b31_count=${b31_count:-0}
echo "third-building-family-first-part-authored ladder count: $b31_count"
vanilla_b31_reply=$(ctl command "fill 0 218 0 16 223 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b31_chat=$(echo "$vanilla_b31_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (thirty-seventh band): $(echo "$vanilla_b31_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b31_count=$(echo "$vanilla_b31_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b31_count=${vanilla_b31_count:-0}
echo "vanilla-noise ladder count (thirty-seventh band): $vanilla_b31_count"
if [ "$BUILDING31_SELFTEST" = 1 ]; then
    [ "$b31_count" -eq 0 ] \
        || fail "BUILDING31_SELFTEST (selftest: must fail): the part authored $b31_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING31_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b31_count" -eq 1 ] \
        || fail "the third building family's first part authored $b31_count ladder(s), expected exactly 1: $b31_reply"
    [ "$vanilla_b31_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b31_count ladder(s): $vanilla_b31_reply"
fi

# Slice 41: the thirty-eighth part, the second part of the third building
# family, is laid at BUILDING32_BASE_Y=230 (spanning y=230..235, the first free
# six-layer band above the second rail dungeon at y=224..229 and below the rail
# end cap at y=236..241).
# Its six `l` chars resolve through the merged palette to
# minecraft:ladder[facing=north]; no other part spans the band, so the
# y=230..235 fill counts this part alone: exactly the six `l` cells at
# (7, dy 0..5, 9), and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-back at (7,230,9)
# pins the first ladder cell; the vanilla-noise control must report
# `No blocks were filled`; BUILDING32_SELFTEST inverts the count.
# Slice 70: the eleventh library part (LIBRARY0103_BASE_Y=231) is the last
# writer and overwrites exactly one of these six ladders; the exact four-chunk
# sequential simulation proves every read-back and every other fill count
# unchanged, so this one literal moves 6 -> 5 (the standing ruling's single
# approved fill-count update).
say "third building family second part authors ladders at y=230..235"
b32_state=$(lc "execute if block 7 230 9 minecraft:ladder[facing=north]" 2>&1 || true)
b32_state_chat=$(echo "$b32_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,230,9): $(echo "$b32_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING32_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b32_state_chat" \
        || fail "the third building family's second part did not author a ladder at (7,230,9): $b32_state"
fi
b32_reply=$(lc "fill 0 230 0 16 235 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b32_chat=$(echo "$b32_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-building-family-second-part ladder fill: $(echo "$b32_reply" | jq -c . 2>/dev/null | head -c 180)"
b32_count=$(echo "$b32_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b32_count=${b32_count:-0}
echo "third-building-family-second-part-authored ladder count: $b32_count"
vanilla_b32_reply=$(ctl command "fill 0 230 0 16 235 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b32_chat=$(echo "$vanilla_b32_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (thirty-eighth band): $(echo "$vanilla_b32_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b32_count=$(echo "$vanilla_b32_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b32_count=${vanilla_b32_count:-0}
echo "vanilla-noise ladder count (thirty-eighth band): $vanilla_b32_count"
if [ "$BUILDING32_SELFTEST" = 1 ]; then
    [ "$b32_count" -eq 0 ] \
        || fail "BUILDING32_SELFTEST (selftest: must fail): the part authored $b32_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING32_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b32_count" -eq 5 ] \
        || fail "the third building family's second part authored $b32_count ladder(s), expected exactly 5: $b32_reply"
    [ "$vanilla_b32_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b32_count ladder(s): $vanilla_b32_reply"
fi

# Slice 42: the thirty-ninth part, the third part of the third building
# family, is laid at BUILDING33_BASE_Y=182 (spanning y=182..187, the first
# exactly-six free band re-derived against all thirty-eight existing parts;
# above y=235 only 254..255 remains, two layers, so no six-layer slot exists
# there).
# Its six `l` chars resolve through the merged palette to
# minecraft:ladder[facing=north]; no other part spans the band, so the
# y=182..187 fill counts this part alone: exactly the six `l` cells at
# (7, dy 0..5, 9), and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-back at (7,182,9)
# pins the first ladder cell; the vanilla-noise control must report
# `No blocks were filled`; BUILDING33_SELFTEST inverts the count.
say "third building family third part authors ladders at y=182..187"
b33_state=$(lc "execute if block 7 182 9 minecraft:ladder[facing=north]" 2>&1 || true)
b33_state_chat=$(echo "$b33_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,182,9): $(echo "$b33_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING33_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b33_state_chat" \
        || fail "the third building family's third part did not author a ladder at (7,182,9): $b33_state"
fi
b33_reply=$(lc "fill 0 182 0 16 187 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b33_chat=$(echo "$b33_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-building-family-third-part ladder fill: $(echo "$b33_reply" | jq -c . 2>/dev/null | head -c 180)"
b33_count=$(echo "$b33_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b33_count=${b33_count:-0}
echo "third-building-family-third-part-authored ladder count: $b33_count"
vanilla_b33_reply=$(ctl command "fill 0 182 0 16 187 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b33_chat=$(echo "$vanilla_b33_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (thirty-ninth band): $(echo "$vanilla_b33_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b33_count=$(echo "$vanilla_b33_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b33_count=${vanilla_b33_count:-0}
echo "vanilla-noise ladder count (thirty-ninth band): $vanilla_b33_count"
if [ "$BUILDING33_SELFTEST" = 1 ]; then
    [ "$b33_count" -eq 0 ] \
        || fail "BUILDING33_SELFTEST (selftest: must fail): the part authored $b33_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING33_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b33_count" -eq 6 ] \
        || fail "the third building family's third part authored $b33_count ladder(s), expected exactly 6: $b33_reply"
    [ "$vanilla_b33_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b33_count ladder(s): $vanilla_b33_reply"
fi

# Slice 43: the fortieth part, the fourth and last part of the third building
# family, is laid at BUILDING34_BASE_Y=194 (spanning y=194..199, the only
# exactly-six free band left after 182..187; between center00_2's 188..193 and
# library10_2's 200..205).
# Its six `l` chars resolve through the merged palette to
# minecraft:ladder[facing=north]; no other part spans the band, so the
# y=194..199 fill counts this part alone: exactly the six `l` cells at
# (7, dy 0..5, 9), and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-back at (7,194,9)
# pins the first ladder cell; the vanilla-noise control must report
# `No blocks were filled`; BUILDING34_SELFTEST inverts the count.
say "third building family fourth part authors ladders at y=194..199"
b34_state=$(lc "execute if block 7 194 9 minecraft:ladder[facing=north]" 2>&1 || true)
b34_state_chat=$(echo "$b34_state" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,194,9): $(echo "$b34_state" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING34_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b34_state_chat" \
        || fail "the third building family's fourth part did not author a ladder at (7,194,9): $b34_state"
fi
b34_reply=$(lc "fill 0 194 0 16 199 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b34_chat=$(echo "$b34_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-building-family-fourth-part ladder fill: $(echo "$b34_reply" | jq -c . 2>/dev/null | head -c 180)"
b34_count=$(echo "$b34_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b34_count=${b34_count:-0}
echo "third-building-family-fourth-part-authored ladder count: $b34_count"
vanilla_b34_reply=$(ctl command "fill 0 194 0 16 199 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b34_chat=$(echo "$vanilla_b34_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (fortieth band): $(echo "$vanilla_b34_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b34_count=$(echo "$vanilla_b34_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b34_count=${vanilla_b34_count:-0}
echo "vanilla-noise ladder count (fortieth band): $vanilla_b34_count"
if [ "$BUILDING34_SELFTEST" = 1 ]; then
    [ "$b34_count" -eq 0 ] \
        || fail "BUILDING34_SELFTEST (selftest: must fail): the part authored $b34_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING34_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b34_count" -eq 6 ] \
        || fail "the third building family's fourth part authored $b34_count ladder(s), expected exactly 6: $b34_reply"
    [ "$vanilla_b34_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b34_count ladder(s): $vanilla_b34_reply"
fi

# Slice 44: the forty-first part, the first part of the fourth building
# family, is laid at BUILDING41_BASE_Y=91 (spanning y=91..96, the bottom six
# layers of the first free run with at least six layers, 91..99, after the
# full base-y table is re-derived against all forty existing parts).
# Its twelve `c` and six `d` chars resolve through the merged palette to
# minecraft:stone_brick_stairs (south/bottom/straight and north/top/straight);
# no other part spans the band, so the y=91..96 fill counts this part alone:
# exactly 18 cells, and no rim contribution, because no stair cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-backs at
# (10,91,13) (a c cell) and (10,92,9) (a d cell) pin both property sets; the
# vanilla-noise control must report `No blocks were filled`;
# BUILDING41_SELFTEST inverts the count.
say "fourth building family first part authors stone-brick stairs at y=91..96"
b41_c=$(lc "execute if block 10 91 13 minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
b41_c_chat=$(echo "$b41_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair c read-back at (10,91,13): $(echo "$b41_c" | jq -c . 2>/dev/null | head -c 180)"
b41_d=$(lc "execute if block 10 92 9 minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]" 2>&1 || true)
b41_d_chat=$(echo "$b41_d" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair d read-back at (10,92,9): $(echo "$b41_d" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING41_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b41_c_chat" \
        || fail "the fourth building family's first part did not author the c stair at (10,91,13): $b41_c"
    grep -q 'Test passed' <<<"$b41_d_chat" \
        || fail "the fourth building family's first part did not author the d stair at (10,92,9): $b41_d"
fi
b41_reply=$(lc "fill 0 91 0 16 96 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
b41_chat=$(echo "$b41_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fourth-building-family-first-part stair fill: $(echo "$b41_reply" | jq -c . 2>/dev/null | head -c 180)"
b41_count=$(echo "$b41_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b41_count=${b41_count:-0}
echo "fourth-building-family-first-part-authored stair count: $b41_count"
vanilla_b41_reply=$(ctl command "fill 0 91 0 16 96 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
vanilla_b41_chat=$(echo "$vanilla_b41_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise stair control (forty-first band): $(echo "$vanilla_b41_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b41_count=$(echo "$vanilla_b41_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b41_count=${vanilla_b41_count:-0}
echo "vanilla-noise stair count (forty-first band): $vanilla_b41_count"
if [ "$BUILDING41_SELFTEST" = 1 ]; then
    [ "$b41_count" -eq 0 ] \
        || fail "BUILDING41_SELFTEST (selftest: must fail): the part authored $b41_count stone-brick stair(s); the inverted assertion expected 0"
    echo "BUILDING41_SELFTEST: no stair-authored blocks (unexpected)"
else
    [ "$b41_count" -eq 18 ] \
        || fail "the fourth building family's first part authored $b41_count stone-brick stair(s), expected exactly 18: $b41_reply"
    [ "$vanilla_b41_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b41_count stone-brick stair(s): $vanilla_b41_reply"
fi

# Slice 46: the forty-third part, the third part of the fourth building
# family, is laid at BUILDING43_BASE_Y=171 (spanning y=171..176; the full
# forty-two-part base-y table re-derived at this gate has no six-layer free
# run, so y=176 is shared with building13's 176..181 - whose counted id is
# water, which this part does not author - and every existing band count
# stays unchanged).
# Its twelve `c` and six `d` chars resolve through the merged palette to
# minecraft:stone_brick_stairs (south/bottom/straight and north/top/straight);
# the y=171..176 fill counts this part alone: exactly 18 cells, and no rim
# contribution, because no stair cell sits at local x=0 or z=0 (byte-derived
# in the gate log). The read-backs at (10,171,13) (a c cell) and (10,172,9)
# (a d cell) pin both property sets; the vanilla-noise control must report
# `No blocks were filled`; BUILDING43_SELFTEST inverts the count.
say "fourth building family third part authors stone-brick stairs at y=171..176"
b43_c=$(lc "execute if block 10 171 13 minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
b43_c_chat=$(echo "$b43_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair c read-back at (10,171,13): $(echo "$b43_c" | jq -c . 2>/dev/null | head -c 180)"
b43_d=$(lc "execute if block 10 172 9 minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]" 2>&1 || true)
b43_d_chat=$(echo "$b43_d" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair d read-back at (10,172,9): $(echo "$b43_d" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING43_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b43_c_chat" \
        || fail "the fourth building family's third part did not author the c stair at (10,171,13): $b43_c"
    grep -q 'Test passed' <<<"$b43_d_chat" \
        || fail "the fourth building family's third part did not author the d stair at (10,172,9): $b43_d"
fi
b43_reply=$(lc "fill 0 171 0 16 176 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
b43_chat=$(echo "$b43_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fourth-building-family-third-part stair fill: $(echo "$b43_reply" | jq -c . 2>/dev/null | head -c 180)"
b43_count=$(echo "$b43_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b43_count=${b43_count:-0}
echo "fourth-building-family-third-part-authored stair count: $b43_count"
vanilla_b43_reply=$(ctl command "fill 0 171 0 16 176 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
vanilla_b43_chat=$(echo "$vanilla_b43_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise stair control (forty-third band): $(echo "$vanilla_b43_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b43_count=$(echo "$vanilla_b43_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b43_count=${vanilla_b43_count:-0}
echo "vanilla-noise stair count (forty-third band): $vanilla_b43_count"
if [ "$BUILDING43_SELFTEST" = 1 ]; then
    [ "$b43_count" -eq 0 ] \
        || fail "BUILDING43_SELFTEST (selftest: must fail): the part authored $b43_count stone-brick stair(s); the inverted assertion expected 0"
    echo "BUILDING43_SELFTEST: no stair-authored blocks (unexpected)"
else
    [ "$b43_count" -eq 18 ] \
        || fail "the fourth building family's third part authored $b43_count stone-brick stair(s), expected exactly 18: $b43_reply"
    [ "$vanilla_b43_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b43_count stone-brick stair(s): $vanilla_b43_reply"
fi

# Slice 47: the forty-fourth part, the fourth and last part of the fourth
# building family, is laid at BUILDING44_BASE_Y=0 (spanning y=0..5; the full
# forty-three-part base-y table re-derived at this gate has no six-layer free
# run, so y=4..5 is shared with rails_down2's 4..21 - whose counted id is a
# rail, which this part does not author - and every existing band count stays
# unchanged).
# Its twelve `c` and six `d` chars resolve through the merged palette to
# minecraft:stone_brick_stairs (south/bottom/straight and north/top/straight);
# the y=0..5 fill counts this part alone: exactly 18 cells, and no rim
# contribution, because no stair cell sits at local x=0 or z=0 (byte-derived
# in the gate log). The read-backs at (10,0,13) (a c cell) and (10,1,9)
# (a d cell) pin both property sets; the vanilla-noise control must report
# `No blocks were filled`; BUILDING44_SELFTEST inverts the count.
say "fourth building family fourth part authors stone-brick stairs at y=0..5"
b44_c=$(lc "execute if block 10 0 13 minecraft:stone_brick_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
b44_c_chat=$(echo "$b44_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair c read-back at (10,0,13): $(echo "$b44_c" | jq -c . 2>/dev/null | head -c 180)"
b44_d=$(lc "execute if block 10 1 9 minecraft:stone_brick_stairs[facing=north,half=top,shape=straight]" 2>&1 || true)
b44_d_chat=$(echo "$b44_d" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "stone-brick stair d read-back at (10,1,9): $(echo "$b44_d" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING44_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b44_c_chat" \
        || fail "the fourth building family's fourth part did not author the c stair at (10,0,13): $b44_c"
    grep -q 'Test passed' <<<"$b44_d_chat" \
        || fail "the fourth building family's fourth part did not author the d stair at (10,1,9): $b44_d"
fi
b44_reply=$(lc "fill 0 0 0 16 5 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
b44_chat=$(echo "$b44_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fourth-building-family-fourth-part stair fill: $(echo "$b44_reply" | jq -c . 2>/dev/null | head -c 180)"
b44_count=$(echo "$b44_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b44_count=${b44_count:-0}
echo "fourth-building-family-fourth-part-authored stair count: $b44_count"
vanilla_b44_reply=$(ctl command "fill 0 0 0 16 5 16 minecraft:air replace minecraft:stone_brick_stairs" 2>&1 || true)
vanilla_b44_chat=$(echo "$vanilla_b44_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise stair control (forty-fourth band): $(echo "$vanilla_b44_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b44_count=$(echo "$vanilla_b44_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b44_count=${vanilla_b44_count:-0}
echo "vanilla-noise stair count (forty-fourth band): $vanilla_b44_count"
if [ "$BUILDING44_SELFTEST" = 1 ]; then
    [ "$b44_count" -eq 0 ] \
        || fail "BUILDING44_SELFTEST (selftest: must fail): the part authored $b44_count stone-brick stair(s); the inverted assertion expected 0"
    echo "BUILDING44_SELFTEST: no stair-authored blocks (unexpected)"
else
    [ "$b44_count" -eq 18 ] \
        || fail "the fourth building family's fourth part authored $b44_count stone-brick stair(s), expected exactly 18: $b44_reply"
    [ "$vanilla_b44_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b44_count stone-brick stair(s): $vanilla_b44_reply"
fi

# Slice 48: the forty-fifth part, the first part of the fifth building
# family, is laid at BUILDING51_BASE_Y=110 (spanning y=110..115; the full
# forty-four-part base-y table re-derived at this gate has no six-layer free
# run, so y=110..111 is shared with rails_down1's 100..111 - whose counted id
# is iron bars, which this part does not author - and every existing band
# count stays unchanged).
# Its six `l` chars resolve through the merged palette to
# minecraft:ladder[facing=north]; the y=110..115 fill counts this part alone:
# exactly 6 cells, and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-backs at
# (7,110,9) and (7,115,9) pin the property; the vanilla-noise control must
# report `No blocks were filled`; BUILDING51_SELFTEST inverts the count.
say "fifth building family first part authors ladders at y=110..115"
b51_a=$(lc "execute if block 7 110 9 minecraft:ladder[facing=north]" 2>&1 || true)
b51_a_chat=$(echo "$b51_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,110,9): $(echo "$b51_a" | jq -c . 2>/dev/null | head -c 180)"
b51_b=$(lc "execute if block 7 115 9 minecraft:ladder[facing=north]" 2>&1 || true)
b51_b_chat=$(echo "$b51_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,115,9): $(echo "$b51_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING51_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b51_a_chat" \
        || fail "the fifth building family's first part did not author the ladder at (7,110,9): $b51_a"
    grep -q 'Test passed' <<<"$b51_b_chat" \
        || fail "the fifth building family's first part did not author the ladder at (7,115,9): $b51_b"
fi
b51_reply=$(lc "fill 0 110 0 16 115 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b51_chat=$(echo "$b51_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fifth-building-family-first-part ladder fill: $(echo "$b51_reply" | jq -c . 2>/dev/null | head -c 180)"
b51_count=$(echo "$b51_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b51_count=${b51_count:-0}
echo "fifth-building-family-first-part-authored ladder count: $b51_count"
vanilla_b51_reply=$(ctl command "fill 0 110 0 16 115 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b51_chat=$(echo "$vanilla_b51_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (forty-fifth band): $(echo "$vanilla_b51_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b51_count=$(echo "$vanilla_b51_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b51_count=${vanilla_b51_count:-0}
echo "vanilla-noise ladder count (forty-fifth band): $vanilla_b51_count"
if [ "$BUILDING51_SELFTEST" = 1 ]; then
    [ "$b51_count" -eq 0 ] \
        || fail "BUILDING51_SELFTEST (selftest: must fail): the part authored $b51_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING51_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b51_count" -eq 6 ] \
        || fail "the fifth building family's first part authored $b51_count ladder(s), expected exactly 6: $b51_reply"
    [ "$vanilla_b51_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b51_count ladder(s): $vanilla_b51_reply"
fi

# Slice 49: the forty-sixth part, the second part of the fifth building
# family, is laid at BUILDING52_BASE_Y=97 (spanning y=97..102; the full
# forty-five-part base-y table re-derived at this gate has no six-layer free
# run, so y=100..102 is shared with rails_down1's 100..111 - whose counted id
# is iron bars, which this part does not author - and every existing band
# count stays unchanged).
# Its six `l` chars resolve through the carried fifth-family palette to
# minecraft:ladder[facing=north]; the y=97..102 fill counts this part alone:
# exactly 6 cells, and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-backs at
# (7,97,9) and (7,102,9) pin the property; the vanilla-noise control must
# report `No blocks were filled`; BUILDING52_SELFTEST inverts the count.
say "fifth building family second part authors ladders at y=97..102"
b52_a=$(lc "execute if block 7 97 9 minecraft:ladder[facing=north]" 2>&1 || true)
b52_a_chat=$(echo "$b52_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,97,9): $(echo "$b52_a" | jq -c . 2>/dev/null | head -c 180)"
b52_b=$(lc "execute if block 7 102 9 minecraft:ladder[facing=north]" 2>&1 || true)
b52_b_chat=$(echo "$b52_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,102,9): $(echo "$b52_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING52_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b52_a_chat" \
        || fail "the fifth building family's second part did not author the ladder at (7,97,9): $b52_a"
    grep -q 'Test passed' <<<"$b52_b_chat" \
        || fail "the fifth building family's second part did not author the ladder at (7,102,9): $b52_b"
fi
b52_reply=$(lc "fill 0 97 0 16 102 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b52_chat=$(echo "$b52_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fifth-building-family-second-part ladder fill: $(echo "$b52_reply" | jq -c . 2>/dev/null | head -c 180)"
b52_count=$(echo "$b52_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b52_count=${b52_count:-0}
echo "fifth-building-family-second-part-authored ladder count: $b52_count"
vanilla_b52_reply=$(ctl command "fill 0 97 0 16 102 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b52_chat=$(echo "$vanilla_b52_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (forty-sixth band): $(echo "$vanilla_b52_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b52_count=$(echo "$vanilla_b52_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b52_count=${vanilla_b52_count:-0}
echo "vanilla-noise ladder count (forty-sixth band): $vanilla_b52_count"
if [ "$BUILDING52_SELFTEST" = 1 ]; then
    [ "$b52_count" -eq 0 ] \
        || fail "BUILDING52_SELFTEST (selftest: must fail): the part authored $b52_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING52_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b52_count" -eq 6 ] \
        || fail "the fifth building family's second part authored $b52_count ladder(s), expected exactly 6: $b52_reply"
    [ "$vanilla_b52_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b52_count ladder(s): $vanilla_b52_reply"
fi

# Slice 50: the forty-seventh part, the third part of the fifth building
# family, is laid at BUILDING53_BASE_Y=250 (spanning y=250..255; the full
# forty-six-part base-y table re-derived at this gate has no six-layer free
# run, so y=250..253 is shared with rails_vertical's 248..253 - whose counted
# id is a rail, which this part does not author - and every existing band
# count stays unchanged; the two free layers 254..255 are filled).
# Its six `l` chars resolve through the carried fifth-family palette to
# minecraft:ladder[facing=north]; the y=250..255 fill counts this part alone:
# exactly 6 cells, and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-backs at
# (7,250,9) and (7,255,9) pin the property; the vanilla-noise control must
# report `No blocks were filled`; BUILDING53_SELFTEST inverts the count.
say "fifth building family third part authors ladders at y=250..255"
b53_a=$(lc "execute if block 7 250 9 minecraft:ladder[facing=north]" 2>&1 || true)
b53_a_chat=$(echo "$b53_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,250,9): $(echo "$b53_a" | jq -c . 2>/dev/null | head -c 180)"
b53_b=$(lc "execute if block 7 255 9 minecraft:ladder[facing=north]" 2>&1 || true)
b53_b_chat=$(echo "$b53_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,255,9): $(echo "$b53_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING53_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b53_a_chat" \
        || fail "the fifth building family's third part did not author the ladder at (7,250,9): $b53_a"
    grep -q 'Test passed' <<<"$b53_b_chat" \
        || fail "the fifth building family's third part did not author the ladder at (7,255,9): $b53_b"
fi
b53_reply=$(lc "fill 0 250 0 16 255 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b53_chat=$(echo "$b53_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fifth-building-family-third-part ladder fill: $(echo "$b53_reply" | jq -c . 2>/dev/null | head -c 180)"
b53_count=$(echo "$b53_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b53_count=${b53_count:-0}
echo "fifth-building-family-third-part-authored ladder count: $b53_count"
vanilla_b53_reply=$(ctl command "fill 0 250 0 16 255 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b53_chat=$(echo "$vanilla_b53_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (forty-seventh band): $(echo "$vanilla_b53_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b53_count=$(echo "$vanilla_b53_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b53_count=${vanilla_b53_count:-0}
echo "vanilla-noise ladder count (forty-seventh band): $vanilla_b53_count"
if [ "$BUILDING53_SELFTEST" = 1 ]; then
    [ "$b53_count" -eq 0 ] \
        || fail "BUILDING53_SELFTEST (selftest: must fail): the part authored $b53_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING53_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b53_count" -eq 6 ] \
        || fail "the fifth building family's third part authored $b53_count ladder(s), expected exactly 6: $b53_reply"
    [ "$vanilla_b53_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b53_count ladder(s): $vanilla_b53_reply"
fi

# Slice 51: the forty-eighth part, the fourth and last part of the fifth
# building family, is laid at BUILDING54_BASE_Y=6 (spanning y=6..11; the full
# forty-seven-part base-y table re-derived at this gate is occupied 256 of
# 256 - no free run at all - so all six layers are shared with rails_down2's
# 4..21, whose counted id is an ascending-east rail, which this part does not
# author, and every existing band count stays unchanged).
# Its six `l` chars resolve through the carried fifth-family palette to
# minecraft:ladder[facing=north]; the y=6..11 fill counts this part alone:
# exactly 6 cells, and no rim contribution, because no ladder cell sits at
# local x=0 or z=0 (byte-derived in the gate log). The read-backs at
# (7,6,9) and (7,11,9) pin the property; the vanilla-noise control must
# report `No blocks were filled`; BUILDING54_SELFTEST inverts the count.
say "fifth building family fourth part authors ladders at y=6..11"
b54_a=$(lc "execute if block 7 6 9 minecraft:ladder[facing=north]" 2>&1 || true)
b54_a_chat=$(echo "$b54_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,6,9): $(echo "$b54_a" | jq -c . 2>/dev/null | head -c 180)"
b54_b=$(lc "execute if block 7 11 9 minecraft:ladder[facing=north]" 2>&1 || true)
b54_b_chat=$(echo "$b54_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ladder read-back at (7,11,9): $(echo "$b54_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$BUILDING54_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$b54_a_chat" \
        || fail "the fifth building family's fourth part did not author the ladder at (7,6,9): $b54_a"
    grep -q 'Test passed' <<<"$b54_b_chat" \
        || fail "the fifth building family's fourth part did not author the ladder at (7,11,9): $b54_b"
fi
b54_reply=$(lc "fill 0 6 0 16 11 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
b54_chat=$(echo "$b54_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fifth-building-family-fourth-part ladder fill: $(echo "$b54_reply" | jq -c . 2>/dev/null | head -c 180)"
b54_count=$(echo "$b54_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
b54_count=${b54_count:-0}
echo "fifth-building-family-fourth-part-authored ladder count: $b54_count"
vanilla_b54_reply=$(ctl command "fill 0 6 0 16 11 16 minecraft:air replace minecraft:ladder" 2>&1 || true)
vanilla_b54_chat=$(echo "$vanilla_b54_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise ladder control (forty-eighth band): $(echo "$vanilla_b54_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_b54_count=$(echo "$vanilla_b54_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_b54_count=${vanilla_b54_count:-0}
echo "vanilla-noise ladder count (forty-eighth band): $vanilla_b54_count"
if [ "$BUILDING54_SELFTEST" = 1 ]; then
    [ "$b54_count" -eq 0 ] \
        || fail "BUILDING54_SELFTEST (selftest: must fail): the part authored $b54_count ladder(s); the inverted assertion expected 0"
    echo "BUILDING54_SELFTEST: no ladder-authored blocks (unexpected)"
else
    [ "$b54_count" -eq 6 ] \
        || fail "the fifth building family's fourth part authored $b54_count ladder(s), expected exactly 6: $b54_reply"
    [ "$vanilla_b54_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_b54_count ladder(s): $vanilla_b54_reply"
fi

# Slice 52: the forty-ninth part, the third and last city-centre variant, is
# laid at CENTER003_BASE_Y=12 (spanning y=12..17; the full forty-eight-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run -
# so the band is shared with rails_down2's 4..21, whose counted id is an
# ascending-east rail this part does not author; the full e2e re-simulation
# shows every existing count unchanged and this part's own quartz-stair
# window empty before it).
# Its twelve `)` chars resolve through the carried second-centre palette to
# minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]; the
# y=12..17 fill counts this part alone (its only band; the two sibling
# centres sit at 128..133 and 188..193) and requires exactly 12, with no rim
# contribution, because no `)` cell sits at local x=0 or z=0 (byte-derived in
# the gate log). The read-backs at (13,12,14) and (14,17,13) pin the
# property; the vanilla-noise control must report `No blocks were filled`;
# CENTER003_SELFTEST inverts the count.
say "third city-centre part authors quartz stairs at its own Y"
c003_a=$(lc "execute if block 13 12 14 minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
c003_a_chat=$(echo "$c003_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz-stairs read-back at (13,12,14): $(echo "$c003_a" | jq -c . 2>/dev/null | head -c 180)"
c003_b=$(lc "execute if block 14 17 13 minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
c003_b_chat=$(echo "$c003_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz-stairs read-back at (14,17,13): $(echo "$c003_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER003_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c003_a_chat" \
        || fail "the third city-centre part did not author the quartz stairs at (13,12,14): $c003_a"
    grep -q 'Test passed' <<<"$c003_b_chat" \
        || fail "the third city-centre part did not author the quartz stairs at (14,17,13): $c003_b"
fi
c003_reply=$(lc "fill 0 12 0 16 17 16 minecraft:air replace minecraft:quartz_stairs" 2>&1 || true)
c003_chat=$(echo "$c003_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-centre quartz-stairs fill: $(echo "$c003_reply" | jq -c . 2>/dev/null | head -c 180)"
c003_count=$(echo "$c003_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c003_count=${c003_count:-0}
echo "third-centre-authored quartz-stairs count: $c003_count"
vanilla_c003_reply=$(ctl command "fill 0 12 0 16 17 16 minecraft:air replace minecraft:quartz_stairs" 2>&1 || true)
vanilla_c003_chat=$(echo "$vanilla_c003_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz-stairs control (forty-ninth band): $(echo "$vanilla_c003_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c003_count=$(echo "$vanilla_c003_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c003_count=${vanilla_c003_count:-0}
echo "vanilla-noise quartz-stairs count (forty-ninth band): $vanilla_c003_count"
if [ "$CENTER003_SELFTEST" = 1 ]; then
    [ "$c003_count" -eq 0 ] \
        || fail "CENTER003_SELFTEST (selftest: must fail): the part authored $c003_count quartz staircase(s); the inverted assertion expected 0"
    echo "CENTER003_SELFTEST: no quartz-stairs-authored blocks (unexpected)"
else
    [ "$c003_count" -eq 12 ] \
        || fail "the third city-centre part authored $c003_count quartz staircase(s), expected exactly 12: $c003_reply"
    [ "$vanilla_c003_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c003_count quartz staircase(s): $vanilla_c003_reply"
fi

# Slice 53: the fiftieth part, the first of the second centre family, is laid
# at CENTER011_BASE_Y=18 (spanning y=18..23; the full forty-nine-part base-y
# table re-derived at this gate is occupied 256 of 256 - no free run - so the
# band is shared with rails_3split's 18..23 and rails_down2's 4..21, whose
# counted ids are rails this part does not author; the full e2e re-simulation
# shows every existing count unchanged and this part's own glass window empty
# before it).
# Its 96 `a` chars resolve through the carried first-centre palette to
# minecraft:glass; the y=18..23 fill counts this part alone (its only band; no
# other window overlaps it) and requires exactly 120: 96 in-chunk cells plus
# the 24 at local x=0, which the inclusive 17x17 window counts twice.
# The read-backs at (6,18,15) and (8,23,15) span the band; the vanilla-noise
# control must report `No blocks were filled`; CENTER011_SELFTEST inverts the
# count.
say "second centre family's first part authors glass at its own Y"
c011_a=$(lc "execute if block 6 18 15 minecraft:glass" 2>&1 || true)
c011_a_chat=$(echo "$c011_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "glass read-back at (6,18,15): $(echo "$c011_a" | jq -c . 2>/dev/null | head -c 180)"
c011_b=$(lc "execute if block 8 23 15 minecraft:glass" 2>&1 || true)
c011_b_chat=$(echo "$c011_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "glass read-back at (8,23,15): $(echo "$c011_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER011_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c011_a_chat" \
        || fail "the second centre family's first part did not author glass at (6,18,15): $c011_a"
    grep -q 'Test passed' <<<"$c011_b_chat" \
        || fail "the second centre family's first part did not author glass at (8,23,15): $c011_b"
fi
c011_reply=$(lc "fill 0 18 0 16 23 16 minecraft:air replace minecraft:glass" 2>&1 || true)
c011_chat=$(echo "$c011_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-centre-family first-part glass fill: $(echo "$c011_reply" | jq -c . 2>/dev/null | head -c 180)"
c011_count=$(echo "$c011_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c011_count=${c011_count:-0}
echo "second-centre-family-first-part-authored glass count: $c011_count"
vanilla_c011_reply=$(ctl command "fill 0 18 0 16 23 16 minecraft:air replace minecraft:glass" 2>&1 || true)
vanilla_c011_chat=$(echo "$vanilla_c011_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise glass control (fiftieth band): $(echo "$vanilla_c011_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c011_count=$(echo "$vanilla_c011_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c011_count=${vanilla_c011_count:-0}
echo "vanilla-noise glass count (fiftieth band): $vanilla_c011_count"
if [ "$CENTER011_SELFTEST" = 1 ]; then
    [ "$c011_count" -eq 0 ] \
        || fail "CENTER011_SELFTEST (selftest: must fail): the part authored $c011_count glass block(s); the inverted assertion expected 0"
    echo "CENTER011_SELFTEST: no glass-authored blocks (unexpected)"
else
    [ "$c011_count" -eq 120 ] \
        || fail "the second centre family's first part authored $c011_count glass block(s), expected exactly 120: $c011_reply"
    [ "$vanilla_c011_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c011_count glass block(s): $vanilla_c011_reply"
fi

# Slice 54: the fifty-first part, the second of the second centre family, is
# laid at CENTER012_BASE_Y=188 (spanning y=188..193; the full fifty-part base-y
# table re-derived at this gate is occupied 256 of 256 - no free run - so the
# band is shared with the second city centre's 188..193, whose counted id is a
# chest this part does not author; the full e2e re-simulation shows every
# existing count unchanged and this part's own iron-bars window empty before
# it).
# Its 72 `:` chars resolve through the merged centre palette to
# minecraft:iron_bars; the y=188..193 fill counts this part alone and requires
# exactly 72, with no rim contribution, because no `:` cell sits at local x=0
# or z=0 (byte-derived in the gate log). The read-backs at (8,189,1) and
# (12,192,11) pin the iron bars and (2,188,0) the property-exact double slab;
# the vanilla-noise control must report `No blocks were filled`;
# CENTER012_SELFTEST inverts the count.
say "second centre family's second part authors iron bars at its own Y"
c012_a=$(lc "execute if block 8 189 1 minecraft:iron_bars" 2>&1 || true)
c012_a_chat=$(echo "$c012_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-bars read-back at (8,189,1): $(echo "$c012_a" | jq -c . 2>/dev/null | head -c 180)"
c012_b=$(lc "execute if block 12 192 11 minecraft:iron_bars" 2>&1 || true)
c012_b_chat=$(echo "$c012_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-bars read-back at (12,192,11): $(echo "$c012_b" | jq -c . 2>/dev/null | head -c 180)"
c012_c=$(lc "execute if block 2 188 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
c012_c_chat=$(echo "$c012_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (2,188,0): $(echo "$c012_c" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER012_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c012_a_chat" \
        || fail "the second centre family's second part did not author iron bars at (8,189,1): $c012_a"
    grep -q 'Test passed' <<<"$c012_b_chat" \
        || fail "the second centre family's second part did not author iron bars at (12,192,11): $c012_b"
    grep -q 'Test passed' <<<"$c012_c_chat" \
        || fail "the double slab at (2,188,0) is not type=double: $c012_c"
fi
c012_reply=$(lc "fill 0 188 0 16 193 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
c012_chat=$(echo "$c012_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "second-centre-family second-part iron-bars fill: $(echo "$c012_reply" | jq -c . 2>/dev/null | head -c 180)"
c012_count=$(echo "$c012_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c012_count=${c012_count:-0}
echo "second-centre-family-second-part-authored iron-bars count: $c012_count"
vanilla_c012_reply=$(ctl command "fill 0 188 0 16 193 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
vanilla_c012_chat=$(echo "$vanilla_c012_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-bars control (fifty-first band): $(echo "$vanilla_c012_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c012_count=$(echo "$vanilla_c012_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c012_count=${vanilla_c012_count:-0}
echo "vanilla-noise iron-bars count (fifty-first band): $vanilla_c012_count"
if [ "$CENTER012_SELFTEST" = 1 ]; then
    [ "$c012_count" -eq 0 ] \
        || fail "CENTER012_SELFTEST (selftest: must fail): the part authored $c012_count iron-bars block(s); the inverted assertion expected 0"
    echo "CENTER012_SELFTEST: no iron-bars-authored blocks (unexpected)"
else
    [ "$c012_count" -eq 72 ] \
        || fail "the second centre family's second part authored $c012_count iron-bars block(s), expected exactly 72: $c012_reply"
    [ "$vanilla_c012_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c012_count iron-bars block(s): $vanilla_c012_reply"
fi

# Slice 55: the fifty-second part, the first of the third centre family, is
# laid at CENTER101_BASE_Y=48 (spanning y=48..53; the full fifty-one-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run
# at all - so the band is shared with the fifth building's 48..53, whose
# counted id is a chest this part does not author; the full e2e re-simulation
# shows every existing count unchanged and this part's own slab window empty
# before it).
# Its 102 `S` chars resolve through the carried first-centre palette to
# minecraft:smooth_stone_slab[type=double]; the y=48..53 fill counts this part
# alone and requires exactly 109: 102 in-chunk cells plus the 7 at local x=0,
# which the inclusive 17x17 window counts (no `S` cell is at local z=0, so the
# corner adds nothing). The read-backs at (7,48,1) and (13,48,15) pin the
# property-exact double slabs; the vanilla-noise control must report
# `No blocks were filled`; CENTER101_SELFTEST inverts the count.
say "third centre family's first part authors double slabs at its own Y"
c101_a=$(lc "execute if block 7 48 1 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
c101_a_chat=$(echo "$c101_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (7,48,1): $(echo "$c101_a" | jq -c . 2>/dev/null | head -c 180)"
c101_b=$(lc "execute if block 13 48 15 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
c101_b_chat=$(echo "$c101_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (13,48,15): $(echo "$c101_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER101_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c101_a_chat" \
        || fail "the third centre family's first part did not author a double slab at (7,48,1): $c101_a"
    grep -q 'Test passed' <<<"$c101_b_chat" \
        || fail "the third centre family's first part did not author a double slab at (13,48,15): $c101_b"
fi
c101_reply=$(lc "fill 0 48 0 16 53 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
c101_chat=$(echo "$c101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-centre-family first-part slab fill: $(echo "$c101_reply" | jq -c . 2>/dev/null | head -c 180)"
c101_count=$(echo "$c101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c101_count=${c101_count:-0}
echo "third-centre-family-first-part-authored slab count: $c101_count"
vanilla_c101_reply=$(ctl command "fill 0 48 0 16 53 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_c101_chat=$(echo "$vanilla_c101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (fifty-second band): $(echo "$vanilla_c101_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c101_count=$(echo "$vanilla_c101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c101_count=${vanilla_c101_count:-0}
echo "vanilla-noise slab count (fifty-second band): $vanilla_c101_count"
if [ "$CENTER101_SELFTEST" = 1 ]; then
    [ "$c101_count" -eq 0 ] \
        || fail "CENTER101_SELFTEST (selftest: must fail): the part authored $c101_count double slab(s); the inverted assertion expected 0"
    echo "CENTER101_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$c101_count" -eq 109 ] \
        || fail "the third centre family's first part authored $c101_count double slab(s), expected exactly 109: $c101_reply"
    [ "$vanilla_c101_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c101_count double slab(s): $vanilla_c101_reply"
fi

# Slice 56: the fifty-third part, the second of the third centre family, is
# laid at CENTER102_BASE_Y=48 (spanning y=48..53; the full fifty-two-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run at
# all - so the band is shared with the fifth building's 48..53, whose counted id
# is a chest this part does not author, and with the third centre family's
# first part, whose slab window stays exactly 109 because every center10_1
# slab cell is also a center10_2 slab cell; the full e2e re-simulation shows
# every existing count unchanged and this part's own spawner window empty
# before it).
# Its two `1` chars resolve through the carried second-centre palette to
# minecraft:spawner; the y=48..53 fill counts this part alone and requires
# exactly 2. Spawners have no state properties, so the read-back is the
# id-exact form (an empty property set). The vanilla-noise control must report
# `No blocks were filled`; CENTER102_SELFTEST inverts the count.
say "third centre family's second part authors spawners at its own Y"
c102_a=$(lc "execute if block 5 49 7 minecraft:spawner" 2>&1 || true)
c102_a_chat=$(echo "$c102_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "spawner read-back at (5,49,7): $(echo "$c102_a" | jq -c . 2>/dev/null | head -c 180)"
c102_b=$(lc "execute if block 7 49 8 minecraft:spawner" 2>&1 || true)
c102_b_chat=$(echo "$c102_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "spawner read-back at (7,49,8): $(echo "$c102_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER102_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c102_a_chat" \
        || fail "the third centre family's second part did not author a spawner at (5,49,7): $c102_a"
    grep -q 'Test passed' <<<"$c102_b_chat" \
        || fail "the third centre family's second part did not author a spawner at (7,49,8): $c102_b"
fi
c102_reply=$(lc "fill 0 48 0 16 53 16 minecraft:air replace minecraft:spawner" 2>&1 || true)
c102_chat=$(echo "$c102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-centre-family second-part spawner fill: $(echo "$c102_reply" | jq -c . 2>/dev/null | head -c 180)"
c102_count=$(echo "$c102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c102_count=${c102_count:-0}
echo "third-centre-family-second-part-authored spawner count: $c102_count"
vanilla_c102_reply=$(ctl command "fill 0 48 0 16 53 16 minecraft:air replace minecraft:spawner" 2>&1 || true)
vanilla_c102_chat=$(echo "$vanilla_c102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise spawner control (fifty-third band): $(echo "$vanilla_c102_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c102_count=$(echo "$vanilla_c102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c102_count=${vanilla_c102_count:-0}
echo "vanilla-noise spawner count (fifty-third band): $vanilla_c102_count"
if [ "$CENTER102_SELFTEST" = 1 ]; then
    [ "$c102_count" -eq 0 ] \
        || fail "CENTER102_SELFTEST (selftest: must fail): the part authored $c102_count spawner(s); the inverted assertion expected 0"
    echo "CENTER102_SELFTEST: no spawner-authored blocks (unexpected)"
else
    [ "$c102_count" -eq 2 ] \
        || fail "the third centre family's second part authored $c102_count spawner(s), expected exactly 2: $c102_reply"
    [ "$vanilla_c102_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c102_count spawner(s): $vanilla_c102_reply"
fi

# Slice 57: the fifty-fourth part, the third of the third centre family, is
# laid at CENTER103_BASE_Y=48 (spanning y=48..53; the full fifty-three-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run at
# all - so the band is shared with the fifth building's 48..53, whose counted id
# is a chest this part does not author, and with the third centre family's first
# and second parts; the full e2e re-simulation shows every existing count
# unchanged and this part's own iron-bars window empty before it).
# Its `:` chars resolve through the carried second-centre palette to
# minecraft:iron_bars; the y=48..53 fill counts this part alone and requires
# exactly 64 (none on the rim). `T` is minecraft:wall_torch[facing=north], so
# the read-back is property-exact. The vanilla-noise control must report
# `No blocks were filled`; CENTER103_SELFTEST inverts the count.
say "third centre family's third part authors iron bars at its own Y"
c103_a=$(lc "execute if block 3 50 4 minecraft:wall_torch[facing=north]" 2>&1 || true)
c103_a_chat=$(echo "$c103_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (3,50,4): $(echo "$c103_a" | jq -c . 2>/dev/null | head -c 180)"
c103_b=$(lc "execute if block 9 50 4 minecraft:wall_torch[facing=north]" 2>&1 || true)
c103_b_chat=$(echo "$c103_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (9,50,4): $(echo "$c103_b" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER103_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c103_a_chat" \
        || fail "the third centre family's third part did not author a wall torch at (3,50,4): $c103_a"
    grep -q 'Test passed' <<<"$c103_b_chat" \
        || fail "the third centre family's third part did not author a wall torch at (9,50,4): $c103_b"
fi
c103_reply=$(lc "fill 0 48 0 16 53 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
c103_chat=$(echo "$c103_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-centre-family third-part iron-bars fill: $(echo "$c103_reply" | jq -c . 2>/dev/null | head -c 180)"
c103_count=$(echo "$c103_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c103_count=${c103_count:-0}
echo "third-centre-family-third-part-authored iron-bars count: $c103_count"
vanilla_c103_reply=$(ctl command "fill 0 48 0 16 53 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
vanilla_c103_chat=$(echo "$vanilla_c103_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-bars control (fifty-fourth band): $(echo "$vanilla_c103_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c103_count=$(echo "$vanilla_c103_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c103_count=${vanilla_c103_count:-0}
echo "vanilla-noise iron-bars count (fifty-fourth band): $vanilla_c103_count"
if [ "$CENTER103_SELFTEST" = 1 ]; then
    [ "$c103_count" -eq 0 ] \
        || fail "CENTER103_SELFTEST (selftest: must fail): the part authored $c103_count iron bar(s); the inverted assertion expected 0"
    echo "CENTER103_SELFTEST: no iron-bars-authored blocks (unexpected)"
else
    [ "$c103_count" -eq 64 ] \
        || fail "the third centre family's third part authored $c103_count iron bar(s), expected exactly 64: $c103_reply"
    [ "$vanilla_c103_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c103_count iron bar(s): $vanilla_c103_reply"
fi

# Slice 58: the fifty-fifth part, the fourth of the third centre family, is
# laid at CENTER104_BASE_Y=158 (spanning y=158..163; the full fifty-four-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run at
# all - so the band is shared with the stair part's 152..158 and the fourth
# building family's second part's 158..163, whose counted ids (stone stairs and
# stone-brick stairs) this part does not author; the full e2e re-simulation
# shows every existing count unchanged and this part's own quartz window empty
# before it).
# Its `Q` chars resolve through the merged centre palette to
# minecraft:quartz_block; the y=158..163 fill counts this part alone and
# requires exactly 109 (102 in-chunk + 7 at local x=0, no Q at local z=0).
# `T` is minecraft:wall_torch[facing=north], `C` a north-facing chest and `4` a
# spawner, so the read-backs are property-exact (torch/chest) and id-exact
# (quartz/spawner). The vanilla-noise control must report `No blocks were
# filled`; CENTER104_SELFTEST inverts the count.
say "third centre family's fourth part authors quartz at its own Y"
c104_q=$(lc "execute if block 6 158 1 minecraft:quartz_block" 2>&1 || true)
c104_q_chat=$(echo "$c104_q" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (6,158,1): $(echo "$c104_q" | jq -c . 2>/dev/null | head -c 180)"
c104_t=$(lc "execute if block 7 160 4 minecraft:wall_torch[facing=north]" 2>&1 || true)
c104_t_chat=$(echo "$c104_t" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (7,160,4): $(echo "$c104_t" | jq -c . 2>/dev/null | head -c 180)"
c104_c=$(lc "execute if block 8 159 6 minecraft:chest[facing=north]" 2>&1 || true)
c104_c_chat=$(echo "$c104_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest read-back at (8,159,6): $(echo "$c104_c" | jq -c . 2>/dev/null | head -c 180)"
c104_s=$(lc "execute if block 7 159 6 minecraft:spawner" 2>&1 || true)
c104_s_chat=$(echo "$c104_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "spawner read-back at (7,159,6): $(echo "$c104_s" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER104_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c104_q_chat" \
        || fail "the third centre family's fourth part did not author quartz at (6,158,1): $c104_q"
    grep -q 'Test passed' <<<"$c104_t_chat" \
        || fail "the third centre family's fourth part did not author a wall torch at (7,160,4): $c104_t"
    grep -q 'Test passed' <<<"$c104_c_chat" \
        || fail "the third centre family's fourth part did not author a chest at (8,159,6): $c104_c"
    grep -q 'Test passed' <<<"$c104_s_chat" \
        || fail "the third centre family's fourth part did not author a spawner at (7,159,6): $c104_s"
fi
c104_reply=$(lc "fill 0 158 0 16 163 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
c104_chat=$(echo "$c104_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "third-centre-family fourth-part quartz fill: $(echo "$c104_reply" | jq -c . 2>/dev/null | head -c 180)"
c104_count=$(echo "$c104_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c104_count=${c104_count:-0}
echo "third-centre-family-fourth-part-authored quartz count: $c104_count"
vanilla_c104_reply=$(ctl command "fill 0 158 0 16 163 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
vanilla_c104_chat=$(echo "$vanilla_c104_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (fifty-fifth band): $(echo "$vanilla_c104_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c104_count=$(echo "$vanilla_c104_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c104_count=${vanilla_c104_count:-0}
echo "vanilla-noise quartz count (fifty-fifth band): $vanilla_c104_count"
if [ "$CENTER104_SELFTEST" = 1 ]; then
    [ "$c104_count" -eq 0 ] \
        || fail "CENTER104_SELFTEST (selftest: must fail): the part authored $c104_count quartz block(s); the inverted assertion expected 0"
    echo "CENTER104_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$c104_count" -eq 109 ] \
        || fail "the third centre family's fourth part authored $c104_count quartz block(s), expected exactly 109: $c104_reply"
    [ "$vanilla_c104_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c104_count quartz block(s): $vanilla_c104_reply"
fi

# Slice 59: the fifty-sixth part, the first of the fourth centre family, is
# laid at CENTER111_BASE_Y=165 (spanning y=165..170; the full fifty-five-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run at
# all - so the band shares all six layers with the large stone stair part
# (164..170), whose counted id is stone stairs and which this part does not
# author; the full e2e re-simulation shows every existing count unchanged and
# this part's own iron-bars window empty before it).
# Its `:` chars resolve through the carried second-centre palette to
# minecraft:iron_bars; the y=165..170 fill counts this part alone and requires
# exactly 69 (44 in-chunk + 12 at local x=0 + 12 at local z=0, the corner cell
# counted once more). `Q` is minecraft:quartz_block, `S` a double slab and `a`
# glass, so the read-backs are id-exact (iron bars/quartz/glass) and
# property-exact (the slab). The vanilla-noise control must report `No blocks
# were filled`; CENTER111_SELFTEST inverts the count.
say "fourth centre family's first part authors iron bars at its own Y"
c111_i=$(lc "execute if block 0 166 0 minecraft:iron_bars" 2>&1 || true)
c111_i_chat=$(echo "$c111_i" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "iron-bars read-back at (0,166,0): $(echo "$c111_i" | jq -c . 2>/dev/null | head -c 180)"
c111_q=$(lc "execute if block 1 165 0 minecraft:quartz_block" 2>&1 || true)
c111_q_chat=$(echo "$c111_q" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (1,165,0): $(echo "$c111_q" | jq -c . 2>/dev/null | head -c 180)"
c111_s=$(lc "execute if block 0 165 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
c111_s_chat=$(echo "$c111_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (0,165,0): $(echo "$c111_s" | jq -c . 2>/dev/null | head -c 180)"
c111_a=$(lc "execute if block 15 165 6 minecraft:glass" 2>&1 || true)
c111_a_chat=$(echo "$c111_a" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "glass read-back at (15,165,6): $(echo "$c111_a" | jq -c . 2>/dev/null | head -c 180)"
if [ "$CENTER111_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$c111_i_chat" \
        || fail "the fourth centre family's first part did not author iron bars at (0,166,0): $c111_i"
    grep -q 'Test passed' <<<"$c111_q_chat" \
        || fail "the fourth centre family's first part did not author quartz at (1,165,0): $c111_q"
    grep -q 'Test passed' <<<"$c111_s_chat" \
        || fail "the fourth centre family's first part did not author a double slab at (0,165,0): $c111_s"
    grep -q 'Test passed' <<<"$c111_a_chat" \
        || fail "the fourth centre family's first part did not author glass at (15,165,6): $c111_a"
fi
c111_reply=$(lc "fill 0 165 0 16 170 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
c111_chat=$(echo "$c111_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "fourth-centre-family first-part iron-bars fill: $(echo "$c111_reply" | jq -c . 2>/dev/null | head -c 180)"
c111_count=$(echo "$c111_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
c111_count=${c111_count:-0}
echo "fourth-centre-family-first-part-authored iron-bars count: $c111_count"
vanilla_c111_reply=$(ctl command "fill 0 165 0 16 170 16 minecraft:air replace minecraft:iron_bars" 2>&1 || true)
vanilla_c111_chat=$(echo "$vanilla_c111_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise iron-bars control (fifty-sixth band): $(echo "$vanilla_c111_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_c111_count=$(echo "$vanilla_c111_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_c111_count=${vanilla_c111_count:-0}
echo "vanilla-noise iron-bars count (fifty-sixth band): $vanilla_c111_count"
if [ "$CENTER111_SELFTEST" = 1 ]; then
    [ "$c111_count" -eq 0 ] \
        || fail "CENTER111_SELFTEST (selftest: must fail): the part authored $c111_count iron bar(s); the inverted assertion expected 0"
    echo "CENTER111_SELFTEST: no iron-bars-authored blocks (unexpected)"
else
    [ "$c111_count" -eq 69 ] \
        || fail "the fourth centre family's first part authored $c111_count iron bar(s), expected exactly 69: $c111_reply"
    [ "$vanilla_c111_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_c111_count iron bar(s): $vanilla_c111_reply"
fi

# Slice 64's visual evidence (owner ruling 2026-12-19: screenshots are part of
# this same default e2e leg). It is captured here, before the first library
# fill, because the band's bookshelves (this part's 48 included) are consumed
# by the earlier library legs' bookshelf fills before slice 64's own section.
# The camera stands inside the sixth library part's room at y=238..243 facing
# the shelf wall; the glowstone cell is structure void, so it changes no fill
# count. The agent read-opens the PNG, records the verdict and sha256 as text,
# then deletes it.
if [ "$SELFTEST" != 1 ] && [ "$LIBRARY1101_SELFTEST" != 1 ]; then
    say "visual: facing the sixth library part's shelves"
    lc "setblock 12 240 7 minecraft:glowstone" >/dev/null
    lc "tp @s 12.5 240 5.5 90 0" >/dev/null
    ctl wait 40 >/dev/null
    l1101_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l1101_dim"
    [ "$l1101_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l1101_dim"
    ctl screenshot "$SHOT_DIR/library1101-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library1101-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi

# Slice 66: the seventh library part, `library11_2`, is laid at
# LIBRARY1102_BASE_Y=238 at write position 54 (see lib.rs), decided by the
# orchestrator ruling of 2026-12-20: the exact four-chunk sequential
# simulation over 62 write positions x 251 bases finds no placement that keeps
# every old assertion, and the closest candidate changes exactly one
# shared-band literal - the quartz fill below, 156 -> 187 - with every
# read-back intact and 583/708 of this part's cells surviving, including its
# 32 bookshelves and the cobweb at (7,242,6). The bookshelf count is not
# asserted here: this part's L cells land exactly on cells the earlier library
# parts already author as bookshelf (measured), so a bookshelf fill would only
# consume the surviving l1003 count (84) that this slice must keep. This leg
# asserts what is attributable to the part - the band's only cobweb - plus the
# two shared read-backs, and LIBRARY1102_SELFTEST inverts the cobweb count.
say "seventh library part shares the band (cobweb read-back, approved quartz count)"
l1102_cw=$(lc "execute if block 7 242 6 minecraft:cobweb" 2>&1 || true)
l1102_cw_chat=$(echo "$l1102_cw" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "cobweb read-back at (7,242,6): $(echo "$l1102_cw" | jq -c . 2>/dev/null | head -c 180)"
l1102_b=$(lc "execute if block 6 239 4 minecraft:bookshelf" 2>&1 || true)
l1102_b_chat=$(echo "$l1102_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf read-back at (6,239,4): $(echo "$l1102_b" | jq -c . 2>/dev/null | head -c 180)"
l1102_q=$(lc "execute if block 6 239 5 minecraft:quartz_block" 2>&1 || true)
l1102_q_chat=$(echo "$l1102_q" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (6,239,5): $(echo "$l1102_q" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1102_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1102_cw_chat" \
        || fail "the seventh library part did not author a cobweb at (7,242,6): $l1102_cw"
    grep -q 'Test passed' <<<"$l1102_b_chat" \
        || fail "the seventh library part's band has no bookshelf at (6,239,4): $l1102_b"
    grep -q 'Test passed' <<<"$l1102_q_chat" \
        || fail "the seventh library part did not author quartz at (6,239,5): $l1102_q"
fi

# Visual evidence (owner ruling 2026-12-19): captured in this same default leg
# after the read-backs, from the room's air chamber facing the shelf wall, lit
# by one placed glowstone at a cell no assertion reads. The agent read-opens
# the PNG, records the verdict and the sha256 as text, then deletes it.
if [ "$LIBRARY1102_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the seventh library part's room"
    lc "setblock 12 242 5 minecraft:glowstone" >/dev/null
    lc "tp @s 12.5 240 5.5 90 0" >/dev/null
    ctl wait 40 >/dev/null
    l1102_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l1102_dim"
    [ "$l1102_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l1102_dim"
    ctl screenshot "$SHOT_DIR/library1102-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library1102-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l1102_reply=$(lc "fill 0 238 0 16 243 16 minecraft:air replace minecraft:cobweb" 2>&1 || true)
l1102_chat=$(echo "$l1102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "cobweb library fill: $(echo "$l1102_reply" | jq -c . 2>/dev/null | head -c 180)"
l1102_count=$(echo "$l1102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1102_count=${l1102_count:-0}
echo "seventh-library-part-authored cobweb count: $l1102_count"
vanilla_l1102_reply=$(ctl command "fill 0 238 0 16 243 16 minecraft:air replace minecraft:cobweb" 2>&1 || true)
vanilla_l1102_chat=$(echo "$vanilla_l1102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise cobweb control (sixty-second band): $(echo "$vanilla_l1102_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1102_count=$(echo "$vanilla_l1102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1102_count=${vanilla_l1102_count:-0}
echo "vanilla-noise cobweb count (sixty-second band): $vanilla_l1102_count"
if [ "$LIBRARY1102_SELFTEST" = 1 ]; then
    [ "$l1102_count" -eq 0 ] \
        || fail "LIBRARY1102_SELFTEST (selftest: must fail): the part authored $l1102_count cobweb block(s); the inverted assertion expected 0"
    echo "LIBRARY1102_SELFTEST: no cobweb-authored blocks (unexpected)"
else
    [ "$l1102_count" -eq 1 ] \
        || fail "the seventh library part authored $l1102_count cobweb block(s), expected exactly 1: $l1102_reply"
    [ "$vanilla_l1102_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1102_count cobweb block(s): $vanilla_l1102_reply"
fi

# Slice 67: the eighth library part, `library00_1`, is laid at
# LIBRARY0001_BASE_Y=238 at write position 60 (after the sixth library part
# `library11_1`, before the third `library10_4`): the exact four-chunk
# sequential simulation over 63 write positions x 251 bases admits 33 clean
# pairs with every old read-back and every exact fill count unchanged, and the
# library band's pairs leave 561 of the part's 697 cells surviving with no
# shared-band literal changing. Its `w` cobblestone walls are authored by no
# other part in this band, so the fill below counts exactly this part's five
# surviving cells (no rim cell: every w sits at x=12), and `)` quartz stairs are
# read back property-exact at (13,239,9), a cell the 62-part world holds as
# structure void. LIBRARY0001_SELFTEST inverts the wall count.
say "eighth library part shares the band (quartz-stair read-back, cobblestone-wall count)"
l0001_s=$(lc "execute if block 13 239 9 minecraft:quartz_stairs[facing=south,half=bottom,shape=straight]" 2>&1 || true)
l0001_s_chat=$(echo "$l0001_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz-stairs read-back at (13,239,9): $(echo "$l0001_s" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY0001_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l0001_s_chat" \
        || fail "the eighth library part did not author quartz stairs at (13,239,9): $l0001_s"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera inside the eighth library part's room facing the shelf
# wall, lit by glowstone at a cell no assertion reads. The agent read-opens the
# PNG, records the verdict and sha256 as text, then deletes it.
if [ "$LIBRARY0001_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the eighth library part's room"
    lc "setblock 8 241 12 minecraft:glowstone" >/dev/null
    lc "tp @s 8.5 240 13.5 180 0" >/dev/null
    ctl wait 40 >/dev/null
    l0001_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l0001_dim"
    [ "$l0001_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l0001_dim"
    ctl screenshot "$SHOT_DIR/library0001-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library0001-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l0001_reply=$(lc "fill 0 238 0 16 243 16 minecraft:air replace minecraft:cobblestone_wall" 2>&1 || true)
l0001_chat=$(echo "$l0001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "cobblestone-wall library fill: $(echo "$l0001_reply" | jq -c . 2>/dev/null | head -c 180)"
l0001_count=$(echo "$l0001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l0001_count=${l0001_count:-0}
echo "eighth-library-part-authored cobblestone-wall count: $l0001_count"
vanilla_l0001_reply=$(ctl command "fill 0 238 0 16 243 16 minecraft:air replace minecraft:cobblestone_wall" 2>&1 || true)
vanilla_l0001_chat=$(echo "$vanilla_l0001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise cobblestone-wall control (sixty-third band): $(echo "$vanilla_l0001_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l0001_count=$(echo "$vanilla_l0001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l0001_count=${vanilla_l0001_count:-0}
echo "vanilla-noise cobblestone-wall count (sixty-third band): $vanilla_l0001_count"
if [ "$LIBRARY0001_SELFTEST" = 1 ]; then
    [ "$l0001_count" -eq 0 ] \
        || fail "LIBRARY0001_SELFTEST (selftest: must fail): the part authored $l0001_count cobblestone wall(s); the inverted assertion expected 0"
    echo "LIBRARY0001_SELFTEST: no cobblestone-wall-authored blocks (unexpected)"
else
    [ "$l0001_count" -eq 5 ] \
        || fail "the eighth library part authored $l0001_count cobblestone wall(s), expected exactly 5: $l0001_reply"
    [ "$vanilla_l0001_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l0001_count cobblestone wall(s): $vanilla_l0001_reply"
fi

# LIBRARY0101_BASE_Y=238 at write position 61 (after the eighth library part
# `library00_1`, before the third `library10_4`): the exact four-chunk
# sequential simulation over 64 write positions x 251 bases admits five clean
# pairs (positions 55-58 and 61, all base 238) with every old read-back and
# every exact fill count unchanged; position 61 leaves 515 of the part's 691
# cells surviving. Its two T cells resolve to wall_torch[facing=north]; one of
# them, at (11,240,10), lands on a cell the 63-part world holds as structure
# void (the other coincides with an earlier part's torch), and no fill targets
# wall torches, so the single-cell fill below counts exactly that one authored
# torch. LIBRARY0101_SELFTEST inverts the count.
say "ninth library part shares the band (wall-torch read-back, single authored torch)"
l0101_s=$(lc "execute if block 11 240 10 minecraft:wall_torch[facing=north]" 2>&1 || true)
l0101_s_chat=$(echo "$l0101_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (11,240,10): $(echo "$l0101_s" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY0101_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l0101_s_chat" \
        || fail "the ninth library part did not author a north-facing wall torch at (11,240,10): $l0101_s"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera inside the ninth library part's room facing the shelf
# wall, lit by glowstone at a cell no assertion reads. The agent read-opens the
# PNG, records the verdict and sha256 as text, then deletes it.
if [ "$LIBRARY0101_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the ninth library part's room"
    lc "setblock 8 241 12 minecraft:glowstone" >/dev/null
    lc "tp @s 8.5 240 13.5 180 0" >/dev/null
    ctl wait 40 >/dev/null
    l0101_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l0101_dim"
    [ "$l0101_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l0101_dim"
    ctl screenshot "$SHOT_DIR/library0101-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library0101-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l0101_reply=$(lc "fill 11 240 10 11 240 10 minecraft:air replace minecraft:wall_torch" 2>&1 || true)
l0101_chat=$(echo "$l0101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "ninth-library-part wall-torch fill: $(echo "$l0101_reply" | jq -c . 2>/dev/null | head -c 180)"
l0101_count=$(echo "$l0101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l0101_count=${l0101_count:-0}
echo "ninth-library-part-authored wall-torch count: $l0101_count"
vanilla_l0101_reply=$(ctl command "fill 11 240 10 11 240 10 minecraft:air replace minecraft:wall_torch" 2>&1 || true)
vanilla_l0101_chat=$(echo "$vanilla_l0101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise wall-torch control (sixty-fourth band): $(echo "$vanilla_l0101_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l0101_count=$(echo "$vanilla_l0101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l0101_count=${vanilla_l0101_count:-0}
echo "vanilla-noise wall-torch count (sixty-fourth band): $vanilla_l0101_count"
if [ "$LIBRARY0101_SELFTEST" = 1 ]; then
    [ "$l0101_count" -eq 0 ] \
        || fail "LIBRARY0101_SELFTEST (selftest: must fail): the part authored $l0101_count wall torch(es); the inverted assertion expected 0"
    echo "LIBRARY0101_SELFTEST: no wall-torch-authored blocks (unexpected)"
else
    [ "$l0101_count" -eq 1 ] \
        || fail "the ninth library part authored $l0101_count wall torch(es), expected exactly 1: $l0101_reply"
    [ "$vanilla_l0101_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l0101_count wall torch(es): $vanilla_l0101_reply"
fi

# LIBRARY0102_BASE_Y=224 as the last writer (position 64, after `library1001`):
# the exact four-chunk sequential simulation over 65 write positions x 251
# bases admits seven clean pairs (positions 55-58 and 62-64, all base 224) with
# every old read-back and every exact fill count unchanged; all 676 of the
# part's cells survive. Base 224 is the rail dungeon's band (224..229), whose
# counted iron block this part does not author. Its four `*` cells resolve to
# minecraft:potted_cactus, a block id no other part in the window authors, so
# the fill below counts exactly four. LIBRARY0102_SELFTEST inverts the count.
say "tenth library part authors potted cactus in its own band"
l0102_p=$(lc "execute if block 7 226 5 minecraft:potted_cactus" 2>&1 || true)
l0102_p_chat=$(echo "$l0102_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "potted-cactus read-back at (7,226,5): $(echo "$l0102_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY0102_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l0102_p_chat" \
        || fail "the tenth library part did not author a potted cactus at (7,226,5): $l0102_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera inside the tenth library part's room facing the shelf
# wall, lit by glowstone at a cell no assertion reads. The agent read-opens the
# PNG, records the verdict and sha256 as text, then deletes it.
if [ "$LIBRARY0102_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the tenth library part's room"
    lc "setblock 10 226 4 minecraft:glowstone" >/dev/null
    lc "tp @s 10.5 226 5.5 270 0" >/dev/null
    ctl wait 40 >/dev/null
    l0102_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l0102_dim"
    [ "$l0102_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l0102_dim"
    ctl screenshot "$SHOT_DIR/library0102-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library0102-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l0102_reply=$(lc "fill 0 224 0 16 229 16 minecraft:air replace minecraft:potted_cactus" 2>&1 || true)
l0102_chat=$(echo "$l0102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "potted-cactus library fill: $(echo "$l0102_reply" | jq -c . 2>/dev/null | head -c 180)"
l0102_count=$(echo "$l0102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l0102_count=${l0102_count:-0}
echo "tenth-library-part-authored potted-cactus count: $l0102_count"
vanilla_l0102_reply=$(ctl command "fill 0 224 0 16 229 16 minecraft:air replace minecraft:potted_cactus" 2>&1 || true)
vanilla_l0102_chat=$(echo "$vanilla_l0102_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise potted-cactus control (sixty-fifth band): $(echo "$vanilla_l0102_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l0102_count=$(echo "$vanilla_l0102_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l0102_count=${vanilla_l0102_count:-0}
echo "vanilla-noise potted-cactus count (sixty-fifth band): $vanilla_l0102_count"
if [ "$LIBRARY0102_SELFTEST" = 1 ]; then
    [ "$l0102_count" -eq 0 ] \
        || fail "LIBRARY0102_SELFTEST (selftest: must fail): the part authored $l0102_count potted cactus(es); the inverted assertion expected 0"
    echo "LIBRARY0102_SELFTEST: no potted-cactus-authored blocks (unexpected)"
else
    [ "$l0102_count" -eq 4 ] \
        || fail "the tenth library part authored $l0102_count potted cactus(es), expected exactly 4: $l0102_reply"
    [ "$vanilla_l0102_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l0102_count potted cactus(es): $vanilla_l0102_reply"
fi

# LIBRARY0103_BASE_Y=231 as the last writer (position 65, after `library0102`):
# the band is saturated (256 of 256), so the exact four-chunk sequential
# simulation admits no clean pair over all 66 write positions x 251 bases, and
# the standing ruling's single approved fill-count update applies: the third
# building family's second part's ladder fill moves 6 -> 5 (this part
# overwrites exactly one of its ladders, see that leg's comment), with every
# read-back intact and all 726 of this part's cells surviving. Its `T` cell
# resolves to a north-facing wall torch at (7,233,12) - a cell the 65-part
# world holds as air, so the read-back is fail-capable - and its 18 `L` cells
# are the only bookshelves in the window, so the bookshelf fill below counts
# exactly 18. LIBRARY0103_SELFTEST inverts that count.
say "eleventh library part authors bookshelves and a north-facing wall torch"
l0103_p=$(lc "execute if block 7 233 12 minecraft:wall_torch[facing=north]" 2>&1 || true)
l0103_p_chat=$(echo "$l0103_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (7,233,12): $(echo "$l0103_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY0103_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l0103_p_chat" \
        || fail "the eleventh library part did not author a north-facing wall torch at (7,233,12): $l0103_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera inside the eleventh library part's room facing the shelf
# wall, lit by glowstone at a cell no assertion reads. The agent read-opens the
# PNG, records the verdict and sha256 as text, then deletes it.
if [ "$LIBRARY0103_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the eleventh library part's room"
    lc "setblock 8 233 11 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 233 12.5 90 0" >/dev/null
    ctl wait 40 >/dev/null
    l0103_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l0103_dim"
    [ "$l0103_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l0103_dim"
    ctl screenshot "$SHOT_DIR/library0103-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library0103-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l0103_reply=$(lc "fill 0 231 0 16 236 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
l0103_chat=$(echo "$l0103_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf library fill: $(echo "$l0103_reply" | jq -c . 2>/dev/null | head -c 180)"
l0103_count=$(echo "$l0103_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l0103_count=${l0103_count:-0}
echo "eleventh-library-part-authored bookshelf count: $l0103_count"
vanilla_l0103_reply=$(ctl command "fill 0 231 0 16 236 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
vanilla_l0103_chat=$(echo "$vanilla_l0103_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise bookshelf control (sixty-sixth band): $(echo "$vanilla_l0103_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l0103_count=$(echo "$vanilla_l0103_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l0103_count=${vanilla_l0103_count:-0}
echo "vanilla-noise bookshelf count (sixty-sixth band): $vanilla_l0103_count"
if [ "$LIBRARY0103_SELFTEST" = 1 ]; then
    [ "$l0103_count" -eq 0 ] \
        || fail "LIBRARY0103_SELFTEST (selftest: must fail): the part authored $l0103_count bookshelf block(s); the inverted assertion expected 0"
    echo "LIBRARY0103_SELFTEST: no bookshelf-authored blocks (unexpected)"
else
    [ "$l0103_count" -eq 18 ] \
        || fail "the eleventh library part authored $l0103_count bookshelf block(s), expected exactly 18: $l0103_reply"
    [ "$vanilla_l0103_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l0103_count bookshelf block(s): $vanilla_l0103_reply"
fi

# STREETNONE: the first of the remaining street family is the LAST writer
# (write position 66, after `library0103`) at STREETNONE_BASE_Y=203. The band
# is saturated (256 of 256 base-y layers occupied), so the exact four-chunk
# sequential simulation over all 67 write positions x 251 bases decides the
# placement: (66, 203) is a clean pair - every old read-back and every exact
# fill count unchanged - and it is the sparsest clean layer (41 partner cells
# in its 16x16 layer), with all 64 of this part's S cells surviving. Its S
# cells occupy local x=4..11 / z=4..11, so no rim copy counts in the 17x17
# window: the slab fill below is exactly 64. The read-back at (4,203,4) is
# fail-capable (the 66-part world does not hold a slab there) and
# STREETNONE_SELFTEST inverts the count.
say "first remaining street part authors 64 double slabs in its own layer"
sn_p=$(lc "execute if block 4 203 4 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
sn_p_chat=$(echo "$sn_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (4,203,4): $(echo "$sn_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETNONE_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$sn_p_chat" \
        || fail "the first remaining street part did not author a double slab at (4,203,4): $sn_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the slab floor looking down at it, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETNONE_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the first remaining street part's slab floor"
    lc "setblock 8 204 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 204 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    sn_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $sn_dim"
    [ "$sn_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $sn_dim"
    ctl screenshot "$SHOT_DIR/street-none-floor.png" \
        || fail "the street-none floor screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-none-floor.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
sn_reply=$(lc "fill 0 203 0 16 203 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
sn_chat=$(echo "$sn_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-none floor slab fill: $(echo "$sn_reply" | jq -c . 2>/dev/null | head -c 180)"
sn_count=$(echo "$sn_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
sn_count=${sn_count:-0}
echo "first-remaining-street-part slab count: $sn_count"
vanilla_sn_reply=$(ctl command "fill 0 203 0 16 203 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_sn_chat=$(echo "$vanilla_sn_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (sixty-seventh band): $(echo "$vanilla_sn_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_sn_count=$(echo "$vanilla_sn_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_sn_count=${vanilla_sn_count:-0}
echo "vanilla-noise slab count (sixty-seventh band): $vanilla_sn_count"
if [ "$STREETNONE_SELFTEST" = 1 ]; then
    [ "$sn_count" -eq 0 ] \
        || fail "STREETNONE_SELFTEST (selftest: must fail): the part authored $sn_count slab block(s); the inverted assertion expected 0"
    echo "STREETNONE_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$sn_count" -eq 64 ] \
        || fail "the first remaining street part authored $sn_count slab block(s), expected exactly 64: $sn_reply"
    [ "$vanilla_sn_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_sn_count slab block(s): $vanilla_sn_reply"
fi

# STREETFULL: the second of the remaining street family is the LAST writer
# (write position 67, after `street_none`) at STREETFULL_BASE_Y=204. The band
# is saturated (256 of 256 base-y layers occupied), so the exact four-chunk
# sequential simulation over all 68 write positions x 251 bases decides the
# placement: (67, 204) is a clean pair - every old read-back and every exact
# fill count unchanged - and it is the sparsest clean layer (31 partner cells
# in its 16x16 layer). Its S ring touches every rim (16 at x=0, 16 at z=0, one
# corner), so the 17x17 window counts 60 + 16 + 16 + 1 = 93. The read-back at
# (0,204,0) is fail-capable (the 67-part world does not hold a slab there) and
# STREETFULL_SELFTEST inverts the count.
say "second remaining street part authors 60 double slabs around its brick interior"
sf_p=$(lc "execute if block 0 204 0 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
sf_p_chat=$(echo "$sf_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (0,204,0): $(echo "$sf_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETFULL_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$sf_p_chat" \
        || fail "the second remaining street part did not author a double slab at (0,204,0): $sf_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the street ring looking down at it, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETFULL_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the second remaining street part's slab ring"
    lc "setblock 8 205 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 206 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    sf_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $sf_dim"
    [ "$sf_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $sf_dim"
    ctl screenshot "$SHOT_DIR/street-full-ring.png" \
        || fail "the street-full ring screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-full-ring.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
sf_reply=$(lc "fill 0 204 0 16 204 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
sf_chat=$(echo "$sf_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-full ring slab fill: $(echo "$sf_reply" | jq -c . 2>/dev/null | head -c 180)"
sf_count=$(echo "$sf_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
sf_count=${sf_count:-0}
echo "second-remaining-street-part slab count: $sf_count"
vanilla_sf_reply=$(ctl command "fill 0 204 0 16 204 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_sf_chat=$(echo "$vanilla_sf_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (sixty-eighth band): $(echo "$vanilla_sf_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_sf_count=$(echo "$vanilla_sf_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_sf_count=${vanilla_sf_count:-0}
echo "vanilla-noise slab count (sixty-eighth band): $vanilla_sf_count"
if [ "$STREETFULL_SELFTEST" = 1 ]; then
    [ "$sf_count" -eq 0 ] \
        || fail "STREETFULL_SELFTEST (selftest: must fail): the part authored $sf_count slab block(s); the inverted assertion expected 0"
    echo "STREETFULL_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$sf_count" -eq 93 ] \
        || fail "the second remaining street part authored $sf_count slab block(s), expected exactly 93: $sf_reply"
    [ "$vanilla_sf_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_sf_count slab block(s): $vanilla_sf_reply"
fi

# Slice 60: the fifty-seventh part, the second of the library family, is laid
# at LIBRARY1003_BASE_Y=238 (spanning y=238..243; the full fifty-six-part
# base-y table re-derived at this gate is occupied 256 of 256 - no free run at
# all - so the band shares four layers with the rail end cap (236..241) and two
# with the water-filled vertical rail (242..247), whose counted ids this part
# does not author in their windows; the full e2e re-simulation shows every
# existing count unchanged and this part's own bookshelf window empty before
# it).
# Its L chars resolve through the carried second-centre palette to
# minecraft:bookshelf; the y=238..243 fill counts this part alone and requires
# exactly 84 (no rim cell contributes). `C` is the north-facing chest at
# (11,239,8) and the four weighted `%` cells all pick air, read back at
# (11,239,6). The vanilla-noise control must report `No blocks were filled`;
# LIBRARY1003_SELFTEST inverts the bookshelf count.
say "second library part authors bookshelves at its own Y"
l1003_b=$(lc "execute if block 5 239 4 minecraft:bookshelf" 2>&1 || true)
l1003_b_chat=$(echo "$l1003_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf read-back at (5,239,4): $(echo "$l1003_b" | jq -c . 2>/dev/null | head -c 180)"
l1003_c=$(lc "execute if block 11 239 8 minecraft:chest[facing=north]" 2>&1 || true)
l1003_c_chat=$(echo "$l1003_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest read-back at (11,239,8): $(echo "$l1003_c" | jq -c . 2>/dev/null | head -c 180)"
l1003_p=$(lc "execute if block 11 239 6 minecraft:air" 2>&1 || true)
l1003_p_chat=$(echo "$l1003_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "air read-back at (11,239,6): $(echo "$l1003_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1003_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1003_b_chat" \
        || fail "the second library part did not author bookshelves at (5,239,4): $l1003_b"
    grep -q 'Test passed' <<<"$l1003_c_chat" \
        || fail "the second library part did not author a north-facing chest at (11,239,8): $l1003_c"
    grep -q 'Test passed' <<<"$l1003_p_chat" \
        || fail "the weighted % cell at (11,239,6) did not resolve to air: $l1003_p"
fi
l1003_reply=$(lc "fill 0 238 0 16 243 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
l1003_chat=$(echo "$l1003_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf library fill: $(echo "$l1003_reply" | jq -c . 2>/dev/null | head -c 180)"
l1003_count=$(echo "$l1003_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1003_count=${l1003_count:-0}
echo "second-library-part-authored bookshelf count: $l1003_count"
vanilla_l1003_reply=$(ctl command "fill 0 238 0 16 243 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
vanilla_l1003_chat=$(echo "$vanilla_l1003_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise bookshelf control (fifty-seventh band): $(echo "$vanilla_l1003_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1003_count=$(echo "$vanilla_l1003_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1003_count=${vanilla_l1003_count:-0}
echo "vanilla-noise bookshelf count (fifty-seventh band): $vanilla_l1003_count"
if [ "$LIBRARY1003_SELFTEST" = 1 ]; then
    [ "$l1003_count" -eq 0 ] \
        || fail "LIBRARY1003_SELFTEST (selftest: must fail): the part authored $l1003_count bookshelf block(s); the inverted assertion expected 0"
    echo "LIBRARY1003_SELFTEST: no bookshelf-authored blocks (unexpected)"
else
    [ "$l1003_count" -eq 84 ] \
        || fail "the second library part authored $l1003_count bookshelf block(s), expected exactly 84: $l1003_reply"
    [ "$vanilla_l1003_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1003_count bookshelf block(s): $vanilla_l1003_reply"
fi

# Slice 61: the fifty-eighth part, the third of the library family, is laid at
# LIBRARY1004_BASE_Y=238 - the same band as library10_3 - because the jar's
# library10_4.json is byte-identical to it (2,618 B, sha256 ed29c078...) and the
# full fifty-seven-part base-y table is occupied 256 of 256: base 238 is the
# only one of the 251 candidate bases whose re-simulation changes none of the
# 57 existing windows (every other base changes exactly one asserted window).
# The two copies write the same cells, so this leg asserts the band invariant
# on an id the earlier library leg does not consume: the quartz window held
# 156 (144 in-chunk + 12 at local x=0, no z=0 quartz) until slice 66; the
# seventh library part (library11_2, write position 54) adds 31 in-window
# quartz cells, so under the orchestrator ruling of 2026-12-20 the expected
# count is exactly 187. The vanilla-noise control must report `No blocks were
# filled`; LIBRARY1004_SELFTEST inverts the quartz count.
say "third library part shares the second's band (quartz invariant)"
l1004_q=$(lc "execute if block 0 238 4 minecraft:quartz_block" 2>&1 || true)
l1004_q_chat=$(echo "$l1004_q" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (0,238,4): $(echo "$l1004_q" | jq -c . 2>/dev/null | head -c 180)"
l1004_c=$(lc "execute if block 11 239 8 minecraft:chest[facing=north]" 2>&1 || true)
l1004_c_chat=$(echo "$l1004_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest read-back at (11,239,8): $(echo "$l1004_c" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1004_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1004_q_chat" \
        || fail "the third library part's band has no quartz at (0,238,4): $l1004_q"
    grep -q 'Test passed' <<<"$l1004_c_chat" \
        || fail "the third library part's band has no north-facing chest at (11,239,8): $l1004_c"
fi
l1004_reply=$(lc "fill 0 238 0 16 243 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
l1004_chat=$(echo "$l1004_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz library fill: $(echo "$l1004_reply" | jq -c . 2>/dev/null | head -c 180)"
l1004_count=$(echo "$l1004_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1004_count=${l1004_count:-0}
echo "third-library-part-band quartz count: $l1004_count"
vanilla_l1004_reply=$(ctl command "fill 0 238 0 16 243 16 minecraft:air replace minecraft:quartz_block" 2>&1 || true)
vanilla_l1004_chat=$(echo "$vanilla_l1004_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (fifty-eighth band): $(echo "$vanilla_l1004_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1004_count=$(echo "$vanilla_l1004_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1004_count=${vanilla_l1004_count:-0}
echo "vanilla-noise quartz count (fifty-eighth band): $vanilla_l1004_count"
if [ "$LIBRARY1004_SELFTEST" = 1 ]; then
    [ "$l1004_count" -eq 0 ] \
        || fail "LIBRARY1004_SELFTEST (selftest: must fail): the band authored $l1004_count quartz block(s); the inverted assertion expected 0"
    echo "LIBRARY1004_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$l1004_count" -eq 187 ] \
        || fail "the third library part's band authored $l1004_count quartz block(s), expected exactly 187 (156 + the seventh library part's 31 in-window cells): $l1004_reply"
    [ "$vanilla_l1004_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1004_count quartz block(s): $vanilla_l1004_reply"
fi

# Slice 62: the fifty-ninth part, the fourth of the library family, is laid at
# LIBRARY1005_BASE_Y=152 and is written FIRST in the chunk (see lib.rs): every
# append-order base changes at least one existing asserted window, while with
# the part written before its partners base 152 leaves all 58 windows
# unchanged (full re-simulation, inclusive rim rule). The band shares its six
# layers with the normal stone stair (152..158), whose counted id is stone
# stairs - this part authors none. Its L chars resolve through the carried
# merged library palette to minecraft:bookshelf; the y=152..157 fill counts
# this part alone and requires exactly 33 (no rim cell contributes). The C
# chars are north-facing chests, T the north-facing wall torch at (3,154,3)
# and the four weighted % cells all resolve to air. The vanilla-noise control
# must report `No blocks were filled`; LIBRARY1005_SELFTEST inverts the
# bookshelf count.
say "fourth library part authors its own room (shelves, chests, torch)"
l1005_b=$(lc "execute if block 5 153 3 minecraft:bookshelf" 2>&1 || true)
l1005_b_chat=$(echo "$l1005_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf read-back at (5,153,3): $(echo "$l1005_b" | jq -c . 2>/dev/null | head -c 180)"
l1005_c=$(lc "execute if block 5 153 7 minecraft:chest[facing=north]" 2>&1 || true)
l1005_c_chat=$(echo "$l1005_c" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "chest read-back at (5,153,7): $(echo "$l1005_c" | jq -c . 2>/dev/null | head -c 180)"
l1005_t=$(lc "execute if block 3 154 3 minecraft:wall_torch[facing=north]" 2>&1 || true)
l1005_t_chat=$(echo "$l1005_t" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "wall-torch read-back at (3,154,3): $(echo "$l1005_t" | jq -c . 2>/dev/null | head -c 180)"
l1005_p=$(lc "execute if block 5 156 7 minecraft:air" 2>&1 || true)
l1005_p_chat=$(echo "$l1005_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "air read-back at (5,156,7): $(echo "$l1005_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1005_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1005_b_chat" \
        || fail "the fourth library part did not author a bookshelf at (5,153,3): $l1005_b"
    grep -q 'Test passed' <<<"$l1005_c_chat" \
        || fail "the fourth library part did not author a north-facing chest at (5,153,7): $l1005_c"
    grep -q 'Test passed' <<<"$l1005_t_chat" \
        || fail "the fourth library part did not author a north-facing wall torch at (3,154,3): $l1005_t"
    grep -q 'Test passed' <<<"$l1005_p_chat" \
        || fail "the weighted % cell at (5,156,7) did not resolve to air: $l1005_p"
fi

# Visual evidence (owner ruling 2026-12-19): captured in this same default leg
# after the assertions passed. The camera stands in the library room's air
# chamber, lit by one placed glowstone, facing the chest/shelf wall to the
# north; the band is otherwise buried in the fully occupied 256-of-256 stack,
# so this interior is the only place the part can be seen. The agent
# read-opens the PNG, records the verdict and the sha256 as text, then deletes
# it.
if [ "$LIBRARY1005_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: inside the fourth library part's room"
    lc "setblock 7 156 10 minecraft:glowstone" >/dev/null
    lc "tp @s 7 153 10 180 10" >/dev/null
    # The cross-dimension teleport needs the client to receive and mesh the
    # level again; two ticks left the camera in the old level (measured: the
    # first frame showed the End arena), so wait two seconds.
    ctl wait 40 >/dev/null
    l1005_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l1005_dim"
    [ "$l1005_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l1005_dim"
    ctl screenshot "$SHOT_DIR/library1005-room.png" \
        || fail "the library room screenshot leg captured no frame (offscreen)"
    echo "screenshot: library1005-room.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l1005_reply=$(lc "fill 0 152 0 16 157 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
l1005_chat=$(echo "$l1005_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf library fill: $(echo "$l1005_reply" | jq -c . 2>/dev/null | head -c 180)"
l1005_count=$(echo "$l1005_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1005_count=${l1005_count:-0}
echo "fourth-library-part-authored bookshelf count: $l1005_count"
vanilla_l1005_reply=$(ctl command "fill 0 152 0 16 157 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
vanilla_l1005_chat=$(echo "$vanilla_l1005_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise bookshelf control (fifty-ninth band): $(echo "$vanilla_l1005_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1005_count=$(echo "$vanilla_l1005_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1005_count=${vanilla_l1005_count:-0}
echo "vanilla-noise bookshelf count (fifty-ninth band): $vanilla_l1005_count"
if [ "$LIBRARY1005_SELFTEST" = 1 ]; then
    [ "$l1005_count" -eq 0 ] \
        || fail "LIBRARY1005_SELFTEST (selftest: must fail): the part authored $l1005_count bookshelf block(s); the inverted assertion expected 0"
    echo "LIBRARY1005_SELFTEST: no bookshelf-authored blocks (unexpected)"
else
    [ "$l1005_count" -eq 33 ] \
        || fail "the fourth library part authored $l1005_count bookshelf block(s), expected exactly 33: $l1005_reply"
    [ "$vanilla_l1005_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1005_count bookshelf block(s): $vanilla_l1005_reply"
fi

# Slice 63: the sixtieth part, the fifth of the library family, is laid at
# LIBRARY1001_BASE_Y=212 as the LAST writer (see lib.rs). The placement is
# decided by the sequential harness simulation (fills applied in order, every
# read-back checked when it runs): base 188 overwrote the second centre
# family's second part's double-slab read-back at (2,188,0) (hosted run
# 50551760785 failed exactly there), and no write position at 188 keeps every
# read-back; base 212 as last writer keeps every old read-back, every exact
# fill count and all of the part's own cells. Its six layers are shared with
# the first rail dungeon (212..217), whose counted id is iron block - not
# authored in its read-back cells. The L chars resolve through the carried
# merged library palette to minecraft:bookshelf; the y=212..217 fill counts
# this part alone and requires exactly 36 (no rim cell contributes). The
# weighted % cells resolve to air and the S char reads back as a
# property-exact double slab. The vanilla-noise control must report
# `No blocks were filled`; LIBRARY1001_SELFTEST inverts the bookshelf count.
say "fifth library part authors its own shelves (bookshelves, slab, air)"
l1001_b=$(lc "execute if block 5 213 4 minecraft:bookshelf" 2>&1 || true)
l1001_b_chat=$(echo "$l1001_b" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf read-back at (5,213,4): $(echo "$l1001_b" | jq -c . 2>/dev/null | head -c 180)"
l1001_s=$(lc "execute if block 0 212 1 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
l1001_s_chat=$(echo "$l1001_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (0,212,1): $(echo "$l1001_s" | jq -c . 2>/dev/null | head -c 180)"
l1001_p=$(lc "execute if block 7 216 8 minecraft:air" 2>&1 || true)
l1001_p_chat=$(echo "$l1001_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "air read-back at (7,216,8): $(echo "$l1001_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1001_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1001_b_chat" \
        || fail "the fifth library part did not author a bookshelf at (5,213,4): $l1001_b"
    grep -q 'Test passed' <<<"$l1001_s_chat" \
        || fail "the fifth library part did not author a double slab at (0,212,1): $l1001_s"
    grep -q 'Test passed' <<<"$l1001_p_chat" \
        || fail "the weighted % cell at (7,216,8) did not resolve to air: $l1001_p"
fi

# Visual evidence (owner ruling 2026-12-19): captured in this same default leg
# after the assertions passed. The band is fully occupied, so the camera stands
# in a structure_void cavity of the part's interior facing north toward the
# shelf wall five blocks away, lit by one placed glowstone. The agent
# read-opens the PNG, records the verdict and the sha256 as text, then deletes
# it.
if [ "$LIBRARY1001_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: facing the fifth library part's shelves"
    lc "setblock 5 216 13 minecraft:glowstone" >/dev/null
    lc "tp @s 5.5 214 13.5 180 0" >/dev/null
    ctl wait 40 >/dev/null
    l1001_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $l1001_dim"
    [ "$l1001_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $l1001_dim"
    ctl screenshot "$SHOT_DIR/library1001-shelves.png" \
        || fail "the library shelves screenshot leg captured no frame (offscreen)"
    echo "screenshot: library1001-shelves.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
l1001_reply=$(lc "fill 0 212 0 16 217 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
l1001_chat=$(echo "$l1001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "bookshelf fifth-library fill: $(echo "$l1001_reply" | jq -c . 2>/dev/null | head -c 180)"
l1001_count=$(echo "$l1001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1001_count=${l1001_count:-0}
echo "fifth-library-part-authored bookshelf count: $l1001_count"
vanilla_l1001_reply=$(ctl command "fill 0 212 0 16 217 16 minecraft:air replace minecraft:bookshelf" 2>&1 || true)
vanilla_l1001_chat=$(echo "$vanilla_l1001_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise bookshelf control (sixtieth band): $(echo "$vanilla_l1001_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1001_count=$(echo "$vanilla_l1001_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1001_count=${vanilla_l1001_count:-0}
echo "vanilla-noise bookshelf count (sixtieth band): $vanilla_l1001_count"
if [ "$LIBRARY1001_SELFTEST" = 1 ]; then
    [ "$l1001_count" -eq 0 ] \
        || fail "LIBRARY1001_SELFTEST (selftest: must fail): the part authored $l1001_count bookshelf block(s); the inverted assertion expected 0"
    echo "LIBRARY1001_SELFTEST: no bookshelf-authored blocks (unexpected)"
else
    [ "$l1001_count" -eq 36 ] \
        || fail "the fifth library part authored $l1001_count bookshelf block(s), expected exactly 36: $l1001_reply"
    [ "$vanilla_l1001_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1001_count bookshelf block(s): $vanilla_l1001_reply"
fi

# Slice 64: the sixty-first part, the sixth of the library family, is laid at
# LIBRARY1101_BASE_Y=238 as the fifty-eighth writer (after library10_3, before
# library10_4 and library10_1). The full sixty-part base-y table re-derived at
# this gate is occupied 256 of 256 - no free run at all - and the exact
# sequential harness simulation (four chunk copies, so the rim copies of the
# inclusive 17x17 fill window are counted as the game counts them) admits
# exactly the five write positions 54..58 at base 238 and no other pair. The
# band is shared with library10_3/10_4 and the two rail parts; the earlier
# library fills consume the band's bookshelf and quartz before this leg, so it
# asserts the band's surviving double-slab invariant. The S char resolves
# through the carried merged library palette to
# minecraft:smooth_stone_slab[type=double]; the y=238..243 fill-replace counts
# exactly 58 slabs (28 of them this part's, the rest partners', rim copies
# included - the exact model reproduces the harness's known
# 144/104/176/208/119 literals). The weighted % cells resolve to air. The
# vanilla-noise control must report `No blocks were filled`;
# LIBRARY1101_SELFTEST inverts the slab count.
say "sixth library part shares its band; the surviving slab invariant holds"
l1101_s=$(lc "execute if block 13 238 1 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
l1101_s_chat=$(echo "$l1101_s" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (13,238,1): $(echo "$l1101_s" | jq -c . 2>/dev/null | head -c 180)"
l1101_p=$(lc "execute if block 6 242 5 minecraft:air" 2>&1 || true)
l1101_p_chat=$(echo "$l1101_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "air read-back at (6,242,5): $(echo "$l1101_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$LIBRARY1101_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$l1101_s_chat" \
        || fail "the sixth library part did not share a double slab at (13,238,1): $l1101_s"
    grep -q 'Test passed' <<<"$l1101_p_chat" \
        || fail "the weighted % cell at (6,242,5) did not resolve to air: $l1101_p"
fi
l1101_reply=$(lc "fill 0 238 0 16 243 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
l1101_chat=$(echo "$l1101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "library band slab fill: $(echo "$l1101_reply" | jq -c . 2>/dev/null | head -c 180)"
l1101_count=$(echo "$l1101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
l1101_count=${l1101_count:-0}
echo "sixth-library-part band slab count: $l1101_count"
vanilla_l1101_reply=$(ctl command "fill 0 238 0 16 243 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_l1101_chat=$(echo "$vanilla_l1101_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (sixty-first band): $(echo "$vanilla_l1101_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_l1101_count=$(echo "$vanilla_l1101_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_l1101_count=${vanilla_l1101_count:-0}
echo "vanilla-noise slab count (sixty-first band): $vanilla_l1101_count"
if [ "$LIBRARY1101_SELFTEST" = 1 ]; then
    [ "$l1101_count" -eq 0 ] \
        || fail "LIBRARY1101_SELFTEST (selftest: must fail): the band authored $l1101_count slab block(s); the inverted assertion expected 0"
    echo "LIBRARY1101_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$l1101_count" -eq 58 ] \
        || fail "the sixth library part's band authored $l1101_count slab block(s), expected exactly 58: $l1101_reply"
    [ "$vanilla_l1101_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_l1101_count slab block(s): $vanilla_l1101_reply"
fi

say "carried block tag #lostcities:notbreakable matches bedrock"
end "setblock 50 80 50 minecraft:bedrock" >/dev/null
ctl wait 5
tag_reply=$(ctl command "execute if block 50 80 50 #lostcities:notbreakable" 2>&1 || true)
tag_chat=$(echo "$tag_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "tag reply: $(echo "$tag_reply" | jq -c . 2>/dev/null | head -c 160)"
if [ "$TAG_SELFTEST" = 1 ]; then
    grep -q 'Test passed' <<<"$tag_chat" \
        && fail "TAG_SELFTEST (selftest: must fail): the tag matched; the inverted assertion expected no match"
    echo "TAG_SELFTEST: no match (unexpected)"
else
    grep -q 'Test passed' <<<"$tag_chat" \
        || fail "the carried tag did not match bedrock: $tag_reply"
fi
# Differential: an unknown tag is refused by the registry. `ctl command`
# answers ok:true for a refused command, so the chat text is the assertion.
unknown=$(ctl command "execute if block 50 80 50 #lostcities:no_such_tag" 2>&1 || true)
unknown_chat=$(echo "$unknown" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "unknown tag differential: $unknown_chat"
grep -q 'Unknown block tag' <<<"$unknown_chat" \
    || fail "an unknown tag id was not refused: $unknown"

say "omitted #lostcities:easybreakable tag is absent while carried tags resolve"
# The jar's easybreakable table is generated from Minecraft's registry, so it is
# omitted from the archive (Rule 4); deriving it at data load was measured
# impossible at this pin (destroy-speed reads answer None during
# data_pack_files — see notes.md). Bedrock (50 80 50, set above), dirt and
# glass were all members of the jar's table; the tag itself must now be refused
# as unknown, in the same game where #lostcities:notbreakable matched bedrock
# above — that pair is the differential.
end "setblock 51 80 50 minecraft:dirt" >/dev/null
end "setblock 53 80 50 minecraft:glass" >/dev/null
ctl wait 5
easy_bedrock=$(ctl command "execute if block 50 80 50 #lostcities:easybreakable" 2>&1 || true)
easy_bedrock_chat=$(echo "$easy_bedrock" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
easy_dirt=$(ctl command "execute if block 51 80 50 #lostcities:easybreakable" 2>&1 || true)
easy_dirt_chat=$(echo "$easy_dirt" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
easy_glass=$(ctl command "execute if block 53 80 50 #lostcities:easybreakable" 2>&1 || true)
easy_glass_chat=$(echo "$easy_glass" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "easybreakable bedrock: $easy_bedrock_chat | dirt: $easy_dirt_chat | glass: $easy_glass_chat"
if [ "$EASYBREAKABLE_SELFTEST" = 1 ]; then
    grep -q 'Unknown block tag' <<<"$easy_dirt_chat" \
        && fail "EASYBREAKABLE_SELFTEST (selftest: must fail): #lostcities:easybreakable is absent (unknown tag at dirt, destroy speed 0.5); the inverted assertion expected the tag to match"
    echo "EASYBREAKABLE_SELFTEST: tag unexpectedly present (unexpected)"
else
    grep -q 'Unknown block tag' <<<"$easy_bedrock_chat" \
        || fail "the omitted easybreakable tag unexpectedly resolves for bedrock: $easy_bedrock"
    grep -q 'Unknown block tag' <<<"$easy_dirt_chat" \
        || fail "the omitted easybreakable tag unexpectedly resolves for dirt: $easy_dirt"
    grep -q 'Unknown block tag' <<<"$easy_glass_chat" \
        || fail "the omitted easybreakable tag unexpectedly resolves for glass: $easy_glass"
fi

# Visual: the tag differential blocks are in view - bedrock (a member of
# #lostcities:notbreakable), dirt and glass (both refused by the omitted
# #lostcities:easybreakable). The arena is already meshed, so this frame
# cannot suffer the cross-dimension camera lag; read-open, verdict recorded,
# PNG deleted.
if [ "$EASYBREAKABLE_SELFTEST" != 1 ] && [ "$TAG_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: the tag differential blocks"
    end "tp @s 52 80 54 180 15" >/dev/null
    ctl wait 20 >/dev/null
    ctl screenshot "$SHOT_DIR/tag-differential.png" \
        || fail "the tag differential screenshot leg captured no frame (offscreen)"
    echo "screenshot: tag-differential.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi

# STREETLARGESTAIR: the second of the nine large-street family is the LAST writer
# (write position 70, after `street_large_none`) at STREETLARGESTAIR_BASE_Y=219.
# The band is saturated (256 of 256) and the exact four-chunk sequential
# simulation over all 71 write positions x 251 bases admits four clean pairs, all
# at base 219 - but every one is vacuous: street_stair's slab fill consumes this
# part whole (0 surviving slab cells), so a slab-based selftest would have
# nothing to invert. The only one-update candidates with surviving cells sit at
# base 103, where the down-1 iron-bar fill would go 30 -> 0 and its selftest
# could no longer fail - the case the standing ruling forbids. At (70, 219) every
# read-back is intact and the single approved fill-count update is street_stair's
# slab fill 616 -> 936 (320 of this part's 852 slab cells; still non-zero, so
# that selftest stays able to fail). All 128 q cells (a two-column wall, 14 of
# them at local x=0) survive the fills, none at local z=0 or the corner, so the
# 17x7x2 window quartz fill is exactly 142 = 128 + 14. The read-back at
# (0,219,7) is fail-capable (the 70-part world holds no quartz there) and
# STREETLARGESTAIR_SELFTEST inverts the count.
#
# This leg runs BEFORE the STREETSTAIR leg (the parts are written in lib.rs
# order regardless; only the harness ops are ordered): street_stair's slab fill
# covers this part's whole band, so a screenshot taken after it would show the
# mutilated band instead of the part. Running first keeps the frame on the
# intact part, and the quartz fill below removes no slab, so street_stair's
# count is still 936.
say "second large-street part authors a seven-layer quartz wall"
sls_p=$(lc "execute if block 0 219 7 minecraft:smooth_quartz" 2>&1 || true)
sls_p_chat=$(echo "$sls_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (0,219,7): $(echo "$sls_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGESTAIR_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$sls_p_chat" \
        || fail "the second large-street part did not author smooth quartz at (0,219,7): $sls_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back and before any fill touches the band, camera above the part looking
# down at it, lit by glowstone one layer above the band (y=226 is outside every
# fill window - the same camera/light pair the STREETSTAIR frame proves). The
# agent read-opens the PNG, records the verdict and sha256 as text, then deletes
# it.
if [ "$STREETLARGESTAIR_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the second large-street part's quartz wall"
    lc "setblock 8 226 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 227 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    sls_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $sls_dim"
    [ "$sls_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $sls_dim"
    ctl screenshot "$SHOT_DIR/street-large-stair.png" \
        || fail "the street-large-stair screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-stair.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
sls_reply=$(lc "fill 0 219 7 16 225 8 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
sls_chat=$(echo "$sls_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-stair quartz fill: $(echo "$sls_reply" | jq -c . 2>/dev/null | head -c 180)"
sls_count=$(echo "$sls_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
sls_count=${sls_count:-0}
echo "second-large-street-part quartz count: $sls_count"
vanilla_sls_reply=$(ctl command "fill 0 219 7 16 225 8 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
vanilla_sls_chat=$(echo "$vanilla_sls_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (seventy-first band): $(echo "$vanilla_sls_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_sls_count=$(echo "$vanilla_sls_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_sls_count=${vanilla_sls_count:-0}
echo "vanilla-noise quartz count (seventy-first band): $vanilla_sls_count"
if [ "$STREETLARGESTAIR_SELFTEST" = 1 ]; then
    [ "$sls_count" -eq 0 ] \
        || fail "STREETLARGESTAIR_SELFTEST (selftest: must fail): the part authored $sls_count quartz block(s); the inverted assertion expected 0"
    echo "STREETLARGESTAIR_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$sls_count" -eq 142 ] \
        || fail "the second large-street part authored $sls_count quartz block(s), expected exactly 142: $sls_reply"
    [ "$vanilla_sls_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_sls_count quartz block(s): $vanilla_sls_reply"
fi

# STREETSTAIR: the third of the remaining street family is written at
# position 68 (after `street_full`) at STREETSTAIR_BASE_Y=219. The band
# is saturated (256 of 256 base-y layers occupied) and the exact four-chunk
# sequential simulation over all 69 write positions x 251 bases admitted no
# clean pair (harness-sim-exact.log) at its dispatch, so the standing ruling's single approved
# fill-count update applied then: the third building family's first part's ladder
# fill moved 6 -> 1 (this part overwrote five of its ladders), with every
# read-back intact and all 512 S + 48 `_` cells surviving (one-update-scan.log).
# The next slice (`street_large_stair`) added 320 slab cells inside this fill's
# window, so its count is now 936 = 616 + 320 (approved single update, still
# non-zero so this selftest stays able to fail).
# Its S runs start at local x=0 in all 8 rows of all 7 slices (56 cells), no S
# cell sits at local z=0 or the corner, so the 17x17x7 window counts
# 512 + 48 + 56 = 616 without the large-street stair.
# The property-exact read-back at (0,219,4) is fail-capable (the 70-part world
# does not hold a double slab there) and STREETSTAIR_SELFTEST inverts the count.
say "third remaining street part authors a seven-layer stair of 560 slabs"
ss_p=$(lc "execute if block 0 219 4 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
ss_p_chat=$(echo "$ss_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (0,219,4): $(echo "$ss_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETSTAIR_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$ss_p_chat" \
        || fail "the third remaining street part did not author a double slab at (0,219,4): $ss_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the stair looking down at it, lit by glowstone one
# layer above a cell no assertion reads. The agent read-opens the PNG, records
# the verdict and sha256 as text, then deletes it.
if [ "$STREETSTAIR_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the third remaining street part's stair"
    lc "setblock 8 226 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 227 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    ss_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $ss_dim"
    [ "$ss_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $ss_dim"
    ctl screenshot "$SHOT_DIR/street-stair.png" \
        || fail "the street-stair screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-stair.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
ss_reply=$(lc "fill 0 219 0 16 225 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
ss_chat=$(echo "$ss_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-stair slab fill: $(echo "$ss_reply" | jq -c . 2>/dev/null | head -c 180)"
ss_count=$(echo "$ss_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
ss_count=${ss_count:-0}
echo "third-remaining-street-part slab count: $ss_count"
vanilla_ss_reply=$(ctl command "fill 0 219 0 16 225 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_ss_chat=$(echo "$vanilla_ss_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (sixty-ninth band): $(echo "$vanilla_ss_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_ss_count=$(echo "$vanilla_ss_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_ss_count=${vanilla_ss_count:-0}
echo "vanilla-noise slab count (sixty-ninth band): $vanilla_ss_count"
if [ "$STREETSTAIR_SELFTEST" = 1 ]; then
    [ "$ss_count" -eq 0 ] \
        || fail "STREETSTAIR_SELFTEST (selftest: must fail): the part authored $ss_count slab block(s); the inverted assertion expected 0"
    echo "STREETSTAIR_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$ss_count" -eq 936 ] \
        || fail "the third remaining street part authored $ss_count slab block(s), expected exactly 936: $ss_reply"
    [ "$vanilla_ss_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_ss_count slab block(s): $vanilla_ss_reply"
fi

# STREETLARGENONE: the first of the nine large-street family is written at
# position 69 (after `street_stair`) at STREETLARGENONE_BASE_Y=103. The
# band is saturated (256 of 256 base-y layers occupied), so the exact four-chunk
# sequential simulation over all 70 write positions x 251 bases decided the
# placement: (69, 103) was a clean pair - every old read-back and every exact
# fill count unchanged - and the sparsest clean layer (36 partner cells
# in its 16x16 layer), with all 192 l and 4 q cells surviving. Its l cells are
# the interior only (no cell at local x=0 or z=0), so no rim copy counts in
# the 17x17 window: the slab fill below is exactly 192. The read-back at (1,103,1)
# is fail-capable (the 69-part world does not hold a slab there) and
# STREETLARGENONE_SELFTEST inverts the count.
say "first large-street part authors 192 double slabs around its quartz core"
slg_p=$(lc "execute if block 1 103 1 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
slg_p_chat=$(echo "$slg_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (1,103,1): $(echo "$slg_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGENONE_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slg_p_chat" \
        || fail "the first large-street part did not author a double slab at (1,103,1): $slg_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the slab floor looking down at it, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGENONE_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the first large-street part's slab floor"
    lc "setblock 8 104 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 104 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    slg_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slg_dim"
    [ "$slg_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slg_dim"
    ctl screenshot "$SHOT_DIR/street-large-none-floor.png" \
        || fail "the street-large-none floor screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-none-floor.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slg_reply=$(lc "fill 0 103 0 16 103 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
slg_chat=$(echo "$slg_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-none floor slab fill: $(echo "$slg_reply" | jq -c . 2>/dev/null | head -c 180)"
slg_count=$(echo "$slg_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slg_count=${slg_count:-0}
echo "first-large-street-part slab count: $slg_count"
vanilla_slg_reply=$(ctl command "fill 0 103 0 16 103 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_slg_chat=$(echo "$vanilla_slg_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (seventieth band): $(echo "$vanilla_slg_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slg_count=$(echo "$vanilla_slg_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slg_count=${vanilla_slg_count:-0}
echo "vanilla-noise slab count (seventieth band): $vanilla_slg_count"
if [ "$STREETLARGENONE_SELFTEST" = 1 ]; then
    [ "$slg_count" -eq 0 ] \
        || fail "STREETLARGENONE_SELFTEST (selftest: must fail): the part authored $slg_count slab block(s); the inverted assertion expected 0"
    echo "STREETLARGENONE_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$slg_count" -eq 192 ] \
        || fail "the first large-street part authored $slg_count slab block(s), expected exactly 192: $slg_reply"
    [ "$vanilla_slg_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slg_count slab block(s): $vanilla_slg_reply"
fi

# STREETLARGESTRAIGHT: the third of the nine large-street family is written
# last (write position 71, after `street_large_stair`) at
# STREETLARGESTRAIGHT_BASE_Y=105. The band is saturated (256 of 256) and the
# exact four-chunk sequential simulation over all 72 write positions x 251
# bases admits 139 clean pairs; the one taken is (71, 105), where all 192 l and
# all 32 q cells survive every existing fill, no old read-back fails and no old
# fill count changes (56 partner cells in its layer). Its l cells have 12 at
# local x=0, none at z=0 or the corner, so the 17x17 window slab fill is exactly
# 204 = 192 + 12. The read-back at (0,105,1) is fail-capable (the 71-part world
# holds no double slab there) and STREETLARGESTRAIGHT_SELFTEST inverts the
# count. No shared-band fill-count update is needed.
say "third large-street part authors slab rows around a quartz cross-street"
slg2_p=$(lc "execute if block 0 105 1 minecraft:smooth_stone_slab[type=double]" 2>&1 || true)
slg2_p_chat=$(echo "$slg2_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "double-slab read-back at (0,105,1): $(echo "$slg2_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGESTRAIGHT_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slg2_p_chat" \
        || fail "the third large-street part did not author a double slab at (0,105,1): $slg2_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the slab floor looking down at it, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGESTRAIGHT_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the third large-street part's slab floor"
    lc "setblock 8 106 8 minecraft:glowstone" >/dev/null
    lc "tp @s 9.5 106 12.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    slg2_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slg2_dim"
    [ "$slg2_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slg2_dim"
    ctl screenshot "$SHOT_DIR/street-large-straight.png" \
        || fail "the street-large-straight screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-straight.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slg2_reply=$(lc "fill 0 105 0 16 105 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
slg2_chat=$(echo "$slg2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-straight slab fill: $(echo "$slg2_reply" | jq -c . 2>/dev/null | head -c 180)"
slg2_count=$(echo "$slg2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slg2_count=${slg2_count:-0}
echo "third-large-street-part slab count: $slg2_count"
vanilla_slg2_reply=$(ctl command "fill 0 105 0 16 105 16 minecraft:air replace minecraft:smooth_stone_slab" 2>&1 || true)
vanilla_slg2_chat=$(echo "$vanilla_slg2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise slab control (seventy-second band): $(echo "$vanilla_slg2_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slg2_count=$(echo "$vanilla_slg2_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slg2_count=${vanilla_slg2_count:-0}
echo "vanilla-noise slab count (seventy-second band): $vanilla_slg2_count"
if [ "$STREETLARGESTRAIGHT_SELFTEST" = 1 ]; then
    [ "$slg2_count" -eq 0 ] \
        || fail "STREETLARGESTRAIGHT_SELFTEST (selftest: must fail): the part authored $slg2_count slab block(s); the inverted assertion expected 0"
    echo "STREETLARGESTRAIGHT_SELFTEST: no slab-authored blocks (unexpected)"
else
    [ "$slg2_count" -eq 204 ] \
        || fail "the third large-street part authored $slg2_count slab block(s), expected exactly 204: $slg2_reply"
    [ "$vanilla_slg2_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slg2_count slab block(s): $vanilla_slg2_reply"
fi

# STREETLARGEFULL: the fourth of the nine large-street family is written
# last (write position 72, after `street_large_straight`) at
# STREETLARGEFULL_BASE_Y=244. The band is saturated (256 of 256) and the
# exact four-chunk sequential simulation over all 73 write positions x 251
# bases admits 182 clean pairs; the one taken is (72, 244), where all 192 l
# and all 60 q cells survive every existing fill, no old read-back fails and
# no old fill count changes (80 partner cells in its layer, none of them
# slabs or quartz). Its q cross-street has 2 cells at local x=0 and 2 at z=0
# (none at the corner), so the 17x17 window quartz fill is exactly
# 64 = 60 + 2 + 2. The read-back at (7,244,0) is fail-capable (the 72-part
# world holds no quartz there) and STREETLARGEFULL_SELFTEST inverts the
# count. No shared-band fill-count update is needed.
say "fourth large-street part authors a quartz cross-street between slab rows"
slg3_p=$(lc "execute if block 7 244 0 minecraft:smooth_quartz" 2>&1 || true)
slg3_p_chat=$(echo "$slg3_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (7,244,0): $(echo "$slg3_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGEFULL_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slg3_p_chat" \
        || fail "the fourth large-street part did not author quartz at (7,244,0): $slg3_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the quartz cross-street looking down at it, lit by
# glowstone one layer above a cell no assertion reads. The agent read-opens
# the PNG, records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGEFULL_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the fourth large-street part's quartz cross-street"
    lc "setblock 2 245 7 minecraft:glowstone" >/dev/null
    lc "tp @s 5.5 245 7.5 90 45" >/dev/null
    ctl wait 40 >/dev/null
    slg3_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slg3_dim"
    [ "$slg3_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slg3_dim"
    ctl screenshot "$SHOT_DIR/street-large-full.png" \
        || fail "the street-large-full screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-full.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slg3_reply=$(lc "fill 0 244 0 16 244 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
slg3_chat=$(echo "$slg3_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-full quartz fill: $(echo "$slg3_reply" | jq -c . 2>/dev/null | head -c 180)"
slg3_count=$(echo "$slg3_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slg3_count=${slg3_count:-0}
echo "fourth-large-street-part quartz count: $slg3_count"
vanilla_slg3_reply=$(ctl command "fill 0 244 0 16 244 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
vanilla_slg3_chat=$(echo "$vanilla_slg3_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (seventy-third band): $(echo "$vanilla_slg3_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slg3_count=$(echo "$vanilla_slg3_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slg3_count=${vanilla_slg3_count:-0}
echo "vanilla-noise quartz count (seventy-third band): $vanilla_slg3_count"
if [ "$STREETLARGEFULL_SELFTEST" = 1 ]; then
    [ "$slg3_count" -eq 0 ] \
        || fail "STREETLARGEFULL_SELFTEST (selftest: must fail): the part authored $slg3_count quartz block(s); the inverted assertion expected 0"
    echo "STREETLARGEFULL_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$slg3_count" -eq 64 ] \
        || fail "the fourth large-street part authored $slg3_count quartz block(s), expected exactly 64: $slg3_reply"
    [ "$vanilla_slg3_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slg3_count quartz block(s): $vanilla_slg3_reply"
fi

# STREETLARGEALL: the fifth of the nine large-street family is written last
# (write position 73, after `street_large_full`) at STREETLARGEALL_BASE_Y=163.
# It is the byte-identical twin of `street_large_full` (same 511 B, sha256
# `bdef92db…`, one 16x16 layer, census b 4 / l 192 / q 60). The band is
# saturated (256 of 256) and the exact four-chunk sequential simulation over all
# 74 write positions x 251 bases admits 223 clean pairs
# (harness-sim-exact.log); the one taken is (73, 163), where all 192 l and all
# 60 q cells survive every existing fill, no old read-back fails and no old fill
# count changes (256 partner cells in its layer, every one overwritten by this
# last writer), and it is the only clean base whose camera column
# (5,164..168,7) is clear (camera-rank.log). Its q cross-street has 2 cells at
# local x=0 and 2 at z=0 (none at the corner), so the 17x17 window quartz fill
# is exactly 64 = 60 + 2 + 2. The read-back at (7,163,0) is fail-capable (the
# 73-part world holds glass there) and STREETLARGEALL_SELFTEST inverts the
# count. No shared-band fill-count update is needed.
say "fifth large-street part authors a quartz cross-street between slab rows"
slga_p=$(lc "execute if block 7 163 0 minecraft:smooth_quartz" 2>&1 || true)
slga_p_chat=$(echo "$slga_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (7,163,0): $(echo "$slga_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGEALL_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slga_p_chat" \
        || fail "the fifth large-street part did not author quartz at (7,163,0): $slga_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the quartz cross-street looking along it, lit by
# glowstone one layer above a cell no assertion reads. The agent read-opens the
# PNG, records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGEALL_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the fifth large-street part's quartz cross-street"
    lc "setblock 9 164 7 minecraft:glowstone" >/dev/null
    lc "tp @s 5.5 164 7.5 270 45" >/dev/null
    ctl wait 40 >/dev/null
    slga_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slga_dim"
    [ "$slga_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slga_dim"
    ctl screenshot "$SHOT_DIR/street-large-all.png" \
        || fail "the street-large-all screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-all.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slga_reply=$(lc "fill 0 163 0 16 163 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
slga_chat=$(echo "$slga_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-all quartz fill: $(echo "$slga_reply" | jq -c . 2>/dev/null | head -c 180)"
slga_count=$(echo "$slga_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slga_count=${slga_count:-0}
echo "fifth-large-street-part quartz count: $slga_count"
vanilla_slga_reply=$(ctl command "fill 0 163 0 16 163 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
vanilla_slga_chat=$(echo "$vanilla_slga_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (seventy-fourth band): $(echo "$vanilla_slga_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slga_count=$(echo "$vanilla_slga_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slga_count=${vanilla_slga_count:-0}
echo "vanilla-noise quartz count (seventy-fourth band): $vanilla_slga_count"
if [ "$STREETLARGEALL_SELFTEST" = 1 ]; then
    [ "$slga_count" -eq 0 ] \
        || fail "STREETLARGEALL_SELFTEST (selftest: must fail): the part authored $slga_count quartz block(s); the inverted assertion expected 0"
    echo "STREETLARGEALL_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$slga_count" -eq 64 ] \
        || fail "the fifth large-street part authored $slga_count quartz block(s), expected exactly 64: $slga_reply"
    [ "$vanilla_slga_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slga_count quartz block(s): $vanilla_slga_reply"
fi

# STREETLARGEBEND: the sixth of the nine large-street family is written last
# (write position 74, after `street_large_all`) at STREETLARGEBEND_BASE_Y=162.
# It is the family's first corner shape (511 B, sha256 `cf88bec4…`, one 16x16
# layer, census b 68 / l 156 / q 32). The band is saturated (256 of 256) and the
# exact four-chunk sequential simulation over all 75 write positions x 251 bases
# admits 261 clean pairs (harness-sim-exact.log); the one taken is (74, 162),
# where all 156 l and all 32 q cells survive every existing fill, no old
# read-back fails and no old fill count changes (253 partner cells in its layer,
# every one overwritten by this last writer), and it is the only clean base at
# that position whose camera column (5,163..167,7) is clear (camera-rank.log).
# Its q bend has 2 cells at local x=0 and 2 at z=0 (none at the corner), so the
# 17x17 window quartz fill is exactly 36 = 32 + 2 + 2. The read-back at
# (7,162,0) is fail-capable (the 74-part world holds no quartz there) and
# STREETLARGEBEND_SELFTEST inverts the count. No shared-band fill-count update
# is needed.
say "sixth large-street part authors a quartz bend around the L corner"
slgb_p=$(lc "execute if block 7 162 0 minecraft:smooth_quartz" 2>&1 || true)
slgb_p_chat=$(echo "$slgb_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (7,162,0): $(echo "$slgb_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGEBEND_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slgb_p_chat" \
        || fail "the sixth large-street part did not author quartz at (7,162,0): $slgb_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the quartz bend looking along it, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGEBEND_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the sixth large-street part's quartz bend"
    lc "setblock 2 163 7 minecraft:glowstone" >/dev/null
    lc "tp @s 5.5 163 7.5 270 45" >/dev/null
    ctl wait 40 >/dev/null
    slgb_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slgb_dim"
    [ "$slgb_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slgb_dim"
    ctl screenshot "$SHOT_DIR/street-large-bend.png" \
        || fail "the street-large-bend screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-bend.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slgb_reply=$(lc "fill 0 162 0 16 162 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
slgb_chat=$(echo "$slgb_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-bend quartz fill: $(echo "$slgb_reply" | jq -c . 2>/dev/null | head -c 180)"
slgb_count=$(echo "$slgb_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slgb_count=${slgb_count:-0}
echo "sixth-large-street-part quartz count: $slgb_count"
vanilla_slgb_reply=$(ctl command "fill 0 162 0 16 162 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
vanilla_slgb_chat=$(echo "$vanilla_slgb_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (seventy-fifth band): $(echo "$vanilla_slgb_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slgb_count=$(echo "$vanilla_slgb_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slgb_count=${vanilla_slgb_count:-0}
echo "vanilla-noise quartz count (seventy-fifth band): $vanilla_slgb_count"
if [ "$STREETLARGEBEND_SELFTEST" = 1 ]; then
    [ "$slgb_count" -eq 0 ] \
        || fail "STREETLARGEBEND_SELFTEST (selftest: must fail): the part authored $slgb_count quartz block(s); the inverted assertion expected 0"
    echo "STREETLARGEBEND_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$slgb_count" -eq 36 ] \
        || fail "the sixth large-street part authored $slgb_count quartz block(s), expected exactly 36: $slgb_reply"
    [ "$vanilla_slgb_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slgb_count quartz block(s): $vanilla_slgb_reply"
fi

# STREETLARGEEND: the seventh of the nine large-street family is written last
# (write position 75, after `street_large_bend`) at STREETLARGEEND_BASE_Y=161.
# It is the family's end shape (511 B, sha256 `4406a4d2…`, one 16x16 layer,
# census b 46 / l 182 / q 28). The band is saturated (256 of 256) and the exact
# four-chunk sequential simulation over all 76 write positions x 251 bases
# admits 292 clean pairs (harness-sim-exact.log); the one taken is (75, 161),
# where all 182 l and all 28 q cells survive every existing fill, no old
# read-back fails and no old fill count changes, and it is the only clean base
# at that position whose camera column (5,162..166,7) is clear
# (camera-rank.log). Its q rows have 2 cells at local x=0 and none at z=0 or
# the corner, so the 17x17 window quartz fill is exactly 30 = 28 + 2. The
# read-back at (7,161,7) is fail-capable (the 75-part world holds no quartz
# there) and STREETLARGEEND_SELFTEST inverts the count. No shared-band
# fill-count update is needed.
say "seventh large-street part authors quartz end rows inside its border"
slge_p=$(lc "execute if block 7 161 7 minecraft:smooth_quartz" 2>&1 || true)
slge_p_chat=$(echo "$slge_p" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "quartz read-back at (7,161,7): $(echo "$slge_p" | jq -c . 2>/dev/null | head -c 180)"
if [ "$STREETLARGEEND_SELFTEST" != 1 ]; then
    grep -q 'Test passed' <<<"$slge_p_chat" \
        || fail "the seventh large-street part did not author quartz at (7,161,7): $slge_p"
fi

# Visual evidence (owner ruling 2026-12-19): same default leg, after the
# read-back, camera above the quartz rows looking along them, lit by glowstone
# one layer above a cell no assertion reads. The agent read-opens the PNG,
# records the verdict and sha256 as text, then deletes it.
if [ "$STREETLARGEEND_SELFTEST" != 1 ] && [ "$SELFTEST" != 1 ]; then
    say "visual: above the seventh large-street part's quartz rows"
    lc "setblock 2 162 7 minecraft:glowstone" >/dev/null
    lc "tp @s 5.5 162 7.5 270 45" >/dev/null
    ctl wait 40 >/dev/null
    slge_dim=$(ctl state 2>/dev/null | jq -r '.dimension // ""' 2>/dev/null || echo "")
    echo "screenshot camera dimension: $slge_dim"
    [ "$slge_dim" = "lostcities:lostcity" ] \
        || fail "the screenshot camera did not enter the lostcity level: $slge_dim"
    ctl screenshot "$SHOT_DIR/street-large-end.png" \
        || fail "the street-large-end screenshot leg captured no frame (offscreen)"
    echo "screenshot: street-large-end.png (read-open by the agent, never committed)"
    end "tp @s 8.5 80 8.5" >/dev/null
    ctl wait 20 >/dev/null
fi
slge_reply=$(lc "fill 0 161 0 16 161 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
slge_chat=$(echo "$slge_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "street-large-end quartz fill: $(echo "$slge_reply" | jq -c . 2>/dev/null | head -c 180)"
slge_count=$(echo "$slge_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
slge_count=${slge_count:-0}
echo "seventh-large-street-part quartz count: $slge_count"
vanilla_slge_reply=$(ctl command "fill 0 161 0 16 161 16 minecraft:air replace minecraft:smooth_quartz" 2>&1 || true)
vanilla_slge_chat=$(echo "$vanilla_slge_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "vanilla-noise quartz control (seventy-sixth band): $(echo "$vanilla_slge_reply" | jq -c . 2>/dev/null | head -c 180)"
vanilla_slge_count=$(echo "$vanilla_slge_chat" | grep -oE 'Successfully filled [0-9]+ block' | grep -oE '[0-9]+' || echo 0)
vanilla_slge_count=${vanilla_slge_count:-0}
echo "vanilla-noise quartz count (seventy-sixth band): $vanilla_slge_count"
if [ "$STREETLARGEEND_SELFTEST" = 1 ]; then
    [ "$slge_count" -eq 0 ] \
        || fail "STREETLARGEEND_SELFTEST (selftest: must fail): the part authored $slge_count quartz block(s); the inverted assertion expected 0"
    echo "STREETLARGEEND_SELFTEST: no quartz-authored blocks (unexpected)"
else
    [ "$slge_count" -eq 30 ] \
        || fail "the seventh large-street part authored $slge_count quartz block(s), expected exactly 30: $slge_reply"
    [ "$vanilla_slge_count" -eq 0 ] \
        || fail "the vanilla-noise control unexpectedly had $vanilla_slge_count quartz block(s): $vanilla_slge_reply"
fi

say "carried loot tables yield items (26.3 entry shape)"
inv_before=$(ctl inventory 2>/dev/null | jq -r '[.slots[]? | select(.id != null)] | length' 2>/dev/null || echo 0)
echo "inventory before loot: $inv_before"
loot_reply=$(ctl command "loot give @p loot lostcities:chests/lostcitychest" 2>&1 || true)
loot_chat=$(echo "$loot_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "lostcitychest: $loot_chat"
grep -qE 'Dropped [1-9][0-9]* (items|\[)' <<<"$loot_chat" \
    || fail "the carried city chest yielded no items (the 1.21.1 entry shape defect): $loot_reply"
loot2_reply=$(ctl command "loot give @p loot lostcities:chests/raildungeonchest" 2>&1 || true)
loot2_chat=$(echo "$loot2_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "raildungeonchest: $loot2_chat"
grep -qE 'Dropped [1-9][0-9]* (items|\[)' <<<"$loot2_chat" \
    || fail "the carried rail dungeon chest yielded no items: $loot2_reply"
ctl wait 3 >/dev/null
inv_after=$(ctl inventory 2>/dev/null | jq -r '[.slots[]? | select(.id != null)] | length' 2>/dev/null || echo 0)
echo "inventory after loot: $inv_after (informational: creative-mode loot give drops at feet)"
unknown_loot=$(ctl command "loot give @p loot lostcities:chests/no_such_table" 2>&1 || true)
unknown_loot_chat=$(echo "$unknown_loot" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "unknown loot differential: $unknown_loot_chat"
grep -q "Can't find element" <<<"$unknown_loot_chat" \
    || fail "an unknown loot table id was not refused: $unknown_loot"

say "carried data summary"
echo "tags=$(find "$PORT/data/lostcities/tags" -name '*.json' | wc -l) " \
     "loot=$(find "$PORT/data/lostcities/loot_table" -name '*.json' | wc -l) " \
     "lang=$(find "$PORT/assets/lostcities/lang" -name '*.json' | wc -l)"

echo "PASS: the lostcity dimension answered, all seventy-six decoded parts authored their own blocks in it (slabs, bookshelves, east_west rails, the bend's north_south rails, the split's north_east rails, the descent's ascending_east rails, the first descent's iron bars, the second building's quartz blocks, the city centre's quartz stairs, the shopping part's cobblestone walls, the stair part's stone stairs, the large stair's stone stairs in its own height band, the third building's water, the second city centre's north-facing chest, the library's oak fences and oak pressure plates, the rail dungeon's seventeen iron blocks, the second rail dungeon's three iron blocks in its own height band, the rail end cap's east-west rails in its own height band, the vertical rail's north-south rails in its own height band, the water-filled vertical rail's glass in its own height band, the water-filled horizontal rail's glass in its own height band, the station part's 119 quartz blocks in its own height band, the street bend's 144 double slabs in its own height band, the street end's 104 double slabs in its own height band, the street T's 176 double slabs in its own height band, the street all part's 208 double slabs in its own height band, the fourth building's 6 ladders in its own height band, the fifth building's 1 chest in its own height band, the sixth building's 6 ladders in its own height band and the seventh building's 6 ladders in its own height band and the eighth building's 15 iron bars in its own height band and the ninth building's 7 infested stone bricks in its own height band and the second building family's first part's 60 double slabs in its own height band and the second building family's second part's 60 double slabs in its own height band and the second building family's third part's 60 double slabs in its own height band and the second building family's fourth part's 60 double slabs in its own height band and the third building family's first part's 1 ladder in its own height band and the third building family's second part's 5 ladders in its own height band and the third building family's third part's 6 ladders in its own height band and the third building family's fourth part's 6 ladders in its own height band and the fourth building family's first part's 18 stone-brick stairs in its own height band and the fourth building family's second part's 18 stone-brick stairs in its own height band and the fourth building family's third part's 18 stone-brick stairs in its own height band and the fourth building family's fourth part's 18 stone-brick stairs in its own height band and the fifth building family's first part's 6 ladders in its own height band and the fifth building family's second part's 6 ladders in its own height band and the fifth building family's third part's 6 ladders in its own height band and the fifth building family's fourth part's 6 ladders in its own height band and the third city centre's twelve quartz stairs in its own height band and the second centre family's first part's glass in its own height band and the second centre family's second part's iron bars in its own height band and the third centre family's first part's double slabs in its own height band and the third centre family's second part's spawners in its own height band and the third centre family's third part's iron bars in its own height band and the third centre family's fourth part's quartz blocks in its own height band and the fourth centre family's first part's iron bars in its own height band, the second library part's 84 bookshelves in its own height band, the third library part's 187 quartz blocks in the shared library band, the fourth library part's 33 bookshelves in its own room band, the fifth library part's 36 bookshelves in its own height band, the seventh library part's cobweb in the shared library band, the eighth library part's five cobblestone walls in the shared library band, the ninth library part's wall torch in the shared library band, the tenth library part's potted cacti in the rail dungeon's band, the eleventh library part's bookshelves and wall torch in its own band, the first remaining street part's 64 double slabs in its own layer, the second remaining street part's 60 double slabs around its brick interior in its own layer, the third remaining street part's seven-layer stair of 512 double slabs and 48 bottom slabs in its own band, the first large-street part's 192 double slabs around its quartz core in its own layer, the second large-street part's seven-layer quartz wall in its own band, the third large-street part's 192 double slabs around its quartz cross-street in its own layer, the fourth large-street part's 192 double slabs around its 60-cell quartz cross-street in its own layer, the fifth large-street part's 192 double slabs around its 60-cell quartz cross-street in its own layer, the sixth large-street part's 156 double slabs around its 32-cell quartz bend in its own layer, the seventh large-street part's 182 double slabs around its 28-cell quartz rows in its own layer), #lostcities:notbreakable matched bedrock, #lostcities:easybreakable is absent (the generated table is omitted), and both carried loot tables yielded items"
