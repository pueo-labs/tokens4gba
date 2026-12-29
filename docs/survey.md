# Low Water GBA: Baked-Camera Tide Survey (#5)

**Status: CPU-level ARM7TDMI Mode 0 replay and static GBATEK budget study.** No real-time mGBA playback, Direct Sound audio capture, VBlank scanline timing, trained model checkpoint, or physical GBA hardware pass is claimed here. Both `target/ferry.gba` (1,108 B) and `target/vignette.gba` (1,852 B) remain untouched byte-for-byte.

## What this experiment builds

`asm/survey.s` assembles an optional standalone GBA Mode 0 tiled ROM (`target/survey.gba`) alongside `ferry.gba` and `vignette.gba` in `build.sh`:

1. **Stock Mode 0 separated tiled layers (`DISPCNT = 0x0700`):**
   - `BG1` (`BG1CNT = 0x0802`, screenblock 8 at `0x0600_4000`, priority 2): separated water/tide backdrop filled once at boot (`TileWaterA`/`TileWaterB`) and never overwritten during camera turns.
   - `BG0` (`BG0CNT = 0x0901`, screenblock 9 at `0x0600_4800`, priority 1): 16 by 10 centered crossing/railing/stepping-stone viewport reusing one shared 24-tile 4bpp dictionary (`768 B` in charblock 0 at `0x0600_0000`). Transparent color index `0` lets the separated `BG1` water show directly behind iron railing pickets and around stepping stones.
   - `BG2` (`BG2CNT = 0x0A00`, screenblock 10 at `0x0600_5000`, priority 0): live HUD and field-journal strip (rows 13 through 18) locked at `BG2HOFS = 0`, `BG2VOFS = 0`, keeping the live player compass, fixed tide gauge, landmark badge, and journal route selector strictly separate from all baked art.
2. **Eight fixed baked views with a modest 2-frame transition:**
   - `views_table` stores eight 16 by 10 camera angles (`8 * 160 = 1,280 B`) orbiting 360 degrees around the flooded crossing. Only View 3 (Southeast) unoccludes the dry safe stepping stones (`TileStoneSafe`, tile 12) and the iron flood gauge landmark (`TileLandmark`, tile 13).
   - Turning with `Left` or `Right` swaps the 160 map entries (`320 B` VRAM write) in one VBlank and drives a modest 2-frame horizontal parallax settle (`BG0HOFS`: `+/-4 -> +/-2 -> 0`, `BG1HOFS`: `+/-2 -> +/-1 -> 0`) while `BG2HOFS` stays `0` and keypad polling stays active every frame.
3. **Authoritative game state in IWRAM (`0x0300_0000`, `64 B`):**
   - `tide_level` is fixed at `1` across all eight angles: orbiting changes what can be seen, never the tide.
   - `A` at View 3 notes the landmark idempotently (`landmark_noted = 1`, `clue_count = 1`; pressing `A` again or leaving and reopening never clears or duplicates the clue).
   - `Select` toggles the Field Journal (`ModeJournal`), where `Up`/`Down` picks a route and `A` commits `chosen_route` only after the landmark is noted (premature commits increment `journal_refusals` and leave `chosen_route = 0`).
   - `B` leaves cleanly to `ModeOutside` while preserving `landmark_noted`, `clue_count`, and `chosen_route` across reopens (`A`). `Start` zeroes all state with `tide_level = 1` while preserving `prev_pad` so held directions do not fire.

## Measured build receipts (GNU ARM binutils 2.42, `ubuntu:24.04`)

| Target | ROM size | SHA-256 | IWRAM state | VRAM (aligned / active) |
| --- | ---: | --- | ---: | ---: |
| `target/ferry.gba` (untouched baseline) | 1,108 B | `e7c85142d91a0d984b36ae967f66b279aac24140eb5dbcac2313cdd2b243ea32` | 0 B | 76,800 B / 76,800 B |
| `target/vignette.gba` (untouched vignette) | 1,852 B | `50831ca93d01213f8cde098f423c4850bb80f2da518b2d0b04a7405a4e708238` | 48 B | 76,800 B / 76,800 B |
| `target/survey.gba` (Mode 0 tide survey) | 3,940 B | `bdd359a9900f189ca27887740511cfcea798db6c63c6809fcaaf66b7c8d3eb5c` | 64 B | 22,528 B / 6,912 B |

`target/survey.gba` uses `192 B` blank dev header + `3,748 B` ARM payload (`2,048 B` scene assets = `768 B` shared 24-tile 4bpp dictionary + `1,280 B` 8 baked views, `32 B` RGB555 palette, `1,668 B` ARM7TDMI code and literal pool).

## Equal-budget comparison (`ferry survey`)

Stock GBA limits: `32,768 B` IWRAM, `262,144 B` EWRAM, `98,304 B` VRAM, with a conservative `16,384 B` per-VBlank VRAM transfer ceiling and `224 B/frame` Direct Sound FIFO DMA budget (`13,379 Hz` 8-bit signed PCM double-buffered in EWRAM):

| Profile | ROM assets | VRAM aligned (active) | VBlank peak | IWRAM (full reserve) | EWRAM (audio + model) | Separated water/HUD | Angle occlusion | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| `mode0-8view-baked-survey` (implemented) | 2,048 B | 22,528 B (6,912 B) | 448 B/f | 4,672 B | 50,048 B | Yes | Yes | Fits |
| `mode0-static-topdown-map` (control) | 1,968 B | 20,480 B (4,864 B) | 128 B/f | 4,672 B | 50,048 B | Yes | No | Fits |
| `mode0-8view-unshared-packs` (control) | 7,424 B | 22,528 B (6,912 B) | 1,088 B/f | 4,672 B | 50,048 B | Yes | Yes | Fits |
| `mode3-8view-baked-frames` (control) | 614,400 B (300x) | 76,800 B (76,800 B) | 76,800 B/f | 4,672 B | 50,048 B | No | Yes | Exceeds VBlank |

**Decision readout:** Reusing one 24-tile Mode 0 dictionary across eight 16 by 10 views costs only `+80 B` of ROM assets over a single static 30 by 20 top-down map while unlocking railing/parapet occlusion reasoning, freeing `54,272 B` of VRAM compared to Mode 3 (`22,528 B` vs `76,800 B`), and keeping peak VBlank writes at `448 B/frame` (`2.7%` of the conservative 16 KiB VBlank ceiling).

## Non-backlit GBA LCD contrast checks

All six critical RGB555 foreground/background pairs pass a `>= 4,500` integer relative luminance delta (`0..31,000` scale) against water (`0x3903`), sunlit stone (`0x5ad6`), and the deep HUD panel (`0x0c42`):

- `safe-stones-vs-water` (`0x03e0` vs `0x3903`): `delta_luma = 11,008`
- `landmark-yellow-vs-water` (`0x03ff` vs `0x3903`): `delta_luma = 20,277`
- `iron-railing-vs-stone` (`0x1084` vs `0x5ad6`): `delta_luma = 18,000`
- `fixed-tide-cyan-vs-hud` (`0x7fe0` vs `0x0c42`): `delta_luma = 19,617`
- `active-compass-white-vs-hud` (`0x7fff` vs `0x0c42`): `delta_luma = 28,886`
- `refused-red-vs-hud` (`0x001f` vs `0x0c42`): `delta_luma = 7,155`

## Reproduce locally

~~~sh
sh build.sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen -- --nocapture
cargo run --frozen -- inspect target/survey.gba --iwram 64 --vram 22528
cargo run --frozen -- survey
~~~

## Remaining gates for #5

- Normal-speed mGBA playback with measured real-time input latency and Direct Sound audio glitch inspection during turns.
- Physical GBA hardware capture and real non-backlit LCD contrast inspection.
- Human playtest comparing whether the eight-view camera orbit improves route reasoning over a static top-down map.
