# Ferry-Radio Vignette Experiment (#6)

**Status: CPU-level ARM7TDMI replay and static GBATEK budget study.** No real-time mGBA audio capture, VBlank scanline measurement, trained model checkpoint, or physical GBA hardware pass is claimed here. The static Mode 3 authored baseline (`asm/ferry.s` -> `target/ferry.gba`, 1,108 bytes) remains untouched and green.

## What this experiment builds

`asm/vignette.s` builds an optional companion ROM (`target/vignette.gba`) alongside `target/ferry.gba` in `build.sh`, keeping Night Ferry Dispatch's Mode 3 harbor palette, berth lights, focus markers, boat docks, and authoritative keypad rules intact while adding:

1. **Compact 8-cel changing-region animation (`64 B` cel table):** updates only two harbor water-ripple strips (`16x2` at `y=58`, `14x2` at `y=66`) and a `4x4` lighthouse beacon (`x=118, y=6`), totaling `696 B` of VRAM writes per frame (clear + draw), strictly outside berth lights (`y=78..85`), focus lines (`y=89..91`), boat docks (`y=108..119`), and the radio bar (`y=136..143`).
2. **Explicit IWRAM state block (`0x03000000`, `48 B`):** zero-initialized on boot, storing authoritative route flags (`focus`, `flood`, `signal`, `boat_east`), previous pad state, frame/cel counters, and the bounded reply state (`reply_phase`, `reply_steps`, `reply_acc`, `reply_fact_tag`, `cancel_count`).
3. **Bounded 8-step cancellable integer reply:** pressing `A` on a legal berth enters `Preview` and runs at most one deterministic integer step per VBlank frame while the harbor keeps animating and keypad input is polled every frame. A tide change (`Select`), cancel (`B`, including simultaneous `A+B`), or focus move (`Left`/`Right`) aborts the pending reply on that exact frame with zero leaked draft or stale confirmation.
4. **Cadence-invariant integer oracle parity:** identical legal requests from identical `(focus, flood, boat_east)` facts produce the exact same 16-bit integer reply accumulator (`reply_acc`) regardless of which animation cel (`0..7`) was displayed when the player pressed `A`.

## Measured build receipts (GNU ARM binutils 2.42, `ubuntu:24.04`)

| Target | ROM size | Delta vs baseline | SHA-256 | IWRAM state | VRAM |
| --- | ---: | ---: | --- | ---: | ---: |
| `target/ferry.gba` (static baseline) | 1,108 B | 0 B | `e7c85142d91a0d984b36ae967f66b279aac24140eb5dbcac2313cdd2b243ea32` | 0 B | 76,800 B |
| `target/vignette.gba` (changing-region vignette) | 1,852 B | +744 B (`64 B` cels + `680 B` ARM code) | `50831ca93d01213f8cde098f423c4850bb80f2da518b2d0b04a7405a4e708238` | 48 B | 76,800 B |

## Equal-size and GBATEK compositing comparison (`ferry vignette`)

Stock GBA memory limits: `32,768 B` IWRAM, `262,144 B` EWRAM, `98,304 B` VRAM, with a conservative `16,384 B` per-VBlank VRAM transfer ceiling and `224 B/frame` Direct Sound FIFO DMA budget (`13,379 Hz` 8-bit signed PCM, double-buffered in EWRAM).

| Profile | ROM assets | VBlank write | IWRAM | EWRAM (audio + model) | VRAM | `BLDCNT` / `WIN0` HUD | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `mode3-changing-region-vignette` (implemented) | 64 B | 696 B/f | 4,656 B | 50,048 B | 76,800 B | Baked Mode 3 (`BLDCNT = 0`) | Fits |
| `mode3-8-prepacked-full-frames` (comparator) | 614,400 B (9,600x) | 76,800 B/f | 4,656 B | 50,048 B | 76,800 B | None | Exceeds VBlank |
| `mode0-tiled-bldcnt-win0-candidate` (future lighting study) | 8,704 B | 384 B/f | 4,672 B | 50,048 B | 16,384 B (-60,416 B) | Restricted `BLDCNT` + `WIN0` HUD | Fits (design study) |

Notes on GBATEK color special effects (`BLDCNT`, `BLDALPHA`, `BLDY`, `WIN0`):
- `asm/ferry.s` and `asm/vignette.s` use Mode 3 (`BG2` bitmap only), where hardware only has a single BG layer, so `BLDCNT` stays `0` and moon/water highlights are baked pixels.
- Moving to Mode 0 tiled layers frees `60,416 B` of VRAM and allows a dedicated water/cel BG layer with restricted `BLDCNT` brightness/alpha while keeping berth lights, focus lines, and text inside an unaffected `WIN0` HUD mask (hardware only blends eligible adjacent visible target layers; no arbitrary multi-layer or OBJ-to-OBJ blending is assumed).
- Every critical HUD color (`focus` white `0x7FFF`, `safe` green `0x03E0`, `preview` yellow `0x03FF`, `refused` red `0x001F`, `boat` hull `0x7FFF`) maintains at least `4,500` integer RGB555 luminance delta (`0..31,000` scale) against the harbor water (`0x3903`) and sky (`0x2082`) for non-backlit LCD legibility.

## Reproduce locally

~~~sh
sh build.sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen -- --nocapture
cargo run --frozen -- inspect target/vignette.gba --iwram 48 --vram 76800
cargo run --frozen -- vignette
~~~

## Remaining gates for #6

- Normal-speed mGBA replay with Direct Sound FIFO audio capture and measured scanline/DMA peaks under active inference.
- Mode 0 tiled + `BLDCNT`/`WIN0` visual A/B comparison against the baked Mode 3 scene.
- Physical GBA hardware capture and real non-backlit LCD readability check.
