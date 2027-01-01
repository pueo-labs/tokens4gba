# Low Water GBA: Tactical Crossings, Pocket Field Journal, and Bounded ARM7TDMI Look-Back (#3)

Companion Chapter 1 implementation and verification study for [issue 3](https://github.com/pueo-labs/tokens4gba/issues/3). `target/ferry.gba` (`1,108 B`), `target/vignette.gba` (`1,852 B`), `target/survey.gba` (`3,940 B`), and the four Night Ferry host showcase SVGs (`docs/captures/{native,left,fixed,right}.svg`) remain untouched byte-for-byte.

| Stage 0: Tactical Crossing & Pocket Field Journal | Stage 4: H0 Return Village (Ferry + Reserve) |
| --- | --- |
| [![Low Water GBA tactical crossing Mode 0 ARM replay](captures/lowwater_crossing.svg)](captures/lowwater_crossing.svg) | [![Low Water GBA H0 return village Mode 0 ARM replay](captures/lowwater_return_h0.svg)](captures/lowwater_return_h0.svg) |

## Verification tier and honest limits

- **Verified locally now (CPU-level ARM7TDMI replay + static GBATEK budget tier):**
  - Pure Rust stdlib Chapter 1 reference, signed 32-bit integer 3-step look-back oracle, `LW01` Cart SRAM `CRC-16/CCITT` encoder/verifier, stock GBA IWRAM/EWRAM/VRAM/SRAM & IWRAM-vs-ROM placement study, and non-backlit RGB555 contrast checks ([src/lowwater.rs](../src/lowwater.rs)).
  - Native ARM7TDMI Mode 0 ROM ([asm/lowwater.s](../asm/lowwater.s) -> `target/lowwater.gba`) assembled with GNU ARM binutils (`--fatal-warnings`) and checked via `ferry inspect` and `ferry lowwater`.
  - Bit-for-bit `armv4t_emu 0.1.3` ARM7TDMI replay ([tests/lowwater.rs](../tests/lowwater.rs)) through a strict `GbaBus` enforcing read-only Cart ROM and GBATEK 8-bit-only Cart SRAM (`0x0E00_0000`), verifying all four canonical histories (`H0..H3`) start-to-ending BOTH model-off and model-on, true cold-boot power-cycle recovery from Cart SRAM, idle vs VBlank-sliced vs Idle-burst scheduling, cancel/resume and late-budget fallback, native-size `240x160` Mode 0 SVG capture readback parity, and 5 planted negative controls.
- **Not claimed yet (open gates for issue 3):**
  - No normal-speed mGBA visual/audio capture, real-time VBlank scanline/DMA contention measurement, or Direct Sound FIFO underrun capture.
  - No human playtesting or blind authored-recombination vs learned-look-back player comparison.
  - No physical GBA hardware pass or stock BIOS logo boot. No proprietary firmware, borrowed art/audio, or public binary ROM distribution are included.

## Target profile and assembled ROM receipts

Baseline machine: stock Game Boy Advance (ARM7TDMI, `240 x 160` Mode 0 tiled PPU, `32 KiB` IWRAM, `256 KiB` EWRAM, `96 KiB` VRAM, `32 KiB` 8-bit Cart SRAM window, PSG Channel 1 + `13,379 Hz` Direct Sound FIFO DMA budget). Build tools recorded on receipt: `GNU assembler (2.42-1ubuntu1+23) 2.42`, `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `armv4t_emu 0.1.3` (test-only; root `ferry` library and CLI remain 100% Rust stdlib with zero external dependencies).

| Target | ROM size | SHA-256 | IWRAM state | EWRAM scratch | VRAM (aligned / active) | Status |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| `target/ferry.gba` (unchanged) | `1,108 B` | `e7c85142d91a0d984b36ae967f66b279aac24140eb5dbcac2313cdd2b243ea32` | `0 B` | `0 B` | `76,800 B / 76,800 B` | Intact, green |
| `target/vignette.gba` (unchanged) | `1,852 B` | `50831ca93d01213f8cde098f423c4850bb80f2da518b2d0b04a7405a4e708238` | `48 B` | `0 B` | `76,800 B / 76,800 B` | Intact, green |
| `target/survey.gba` (unchanged) | `3,940 B` | `bdd359a9900f189ca27887740511cfcea798db6c63c6809fcaaf66b7c8d3eb5c` | `64 B` | `0 B` | `22,528 B / 6,912 B` | Intact, green |
| `target/lowwater.gba` (new) | `5,800 B` | `a17e0d4f44a6e53ae56b87f398a38b00259b6b282ff30c0f77d25415b59623da` | `144 B` | `64 B` | `22,528 B / 6,912 B` | Verified, green |

`target/lowwater.gba` uses `192 B` blank skip-BIOS development header + `5,608 B` ARM7TDMI payload (`768 B` shared 24-tile 4bpp dictionary including the 3-tile original Tokens4 family mark glyph, `648 B` four pairwise-distinct 18x9 return-village tilemaps, `72 B` signed 32-bit look-back weights, `32 B` RGB555 palette + `20 B` accent table + `20 B` PSG motif table, and ARM7TDMI code/literal pools).

## Stock GBA memory, IWRAM-vs-ROM placement, and DMA/audio comparison (`ferry lowwater`)

Stock GBA limits: `32,768 B` IWRAM, `262,144 B` EWRAM, `98,304 B` VRAM, `32,768 B` Cart SRAM, conservative `16,384 B` per-VBlank VRAM transfer ceiling, and `224 B/frame` Direct Sound FIFO DMA budget (`13,379 Hz` 8-bit signed PCM double-buffered in EWRAM + `16 KiB` motif ring).

| Profile | Placement | IWRAM (kernel) | EWRAM (audio + ML) | VRAM aligned (active) | SRAM | VBlank peak | Audio DMA | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `gba-stock-model-off` | ROM authored only | `656 B` (`0 B`) | `17,280 B` | `22,528 B` (`6,912 B`) | `16 B` | `592 B/f` | `224 B/f` | Fits |
| `gba-stock-ml-rom` | ROM weights + EWRAM scratch (`WS0 3/1 + prefetch`) | `656 B` (`0 B`) | `21,440 B` | `22,528 B` (`6,912 B`) | `16 B` | `592 B/f` | `224 B/f` | Fits |
| `gba-stock-ml-iwram` | Hot kernel in 32-bit 0-wait IWRAM (`+1,024 B` displaced) | `1,680 B` (`1,024 B`) | `21,440 B` | `22,528 B` (`6,912 B`) | `16 B` | `592 B/f` | `224 B/f` | Fits |
| `gba-oversized-mode3-negative` | Negative comparator (Mode 3 full frames) | `1,680 B` (`1,024 B`) | `21,440 B` | `76,800 B` (`76,800 B`) | `16 B` | `76,800 B/f` | `224 B/f` | **Rejected (exceeds VBlank)** |

These profiles are plans, not the built cartridge. `target/lowwater.gba` never writes `WAITCNT`, so it runs at the boot default of 4 and 2 wait states with prefetch off. Its look-back loop runs from ROM and is not copied to IWRAM, and it has no Direct Sound code. The kernel bench in the [roadmap](../ROADMAP.md) measures the placements.

Mode 0 frees `54,272 B` of VRAM compared to Mode 3 (`22,528 B` vs `76,800 B`) and keeps peak VBlank writes at `592 B/frame` (`3.6%` of the conservative 16 KiB VBlank ceiling).

## Four-history canonical parity and model-off == model-on receipts (`armv4t_emu 0.1.3`)

Every chapter history (`H0..H3`) exercises a tactical crossing hazard slip/retry on `BG0` without losing story progress, resolves via one of the three named verbs (`Brace` North Dike, `Relay` Center Span, `Anchor` South Pilings), records Choice 1 (Gate: `Ferry` vs `Seed beds`) and Choice 2 (Aid with real cost or delay: `Reserve` `-2` supply vs `Convoy` `+2` delay cycles), reveals a pairwise-distinct return-village tilemap + RGB555 accent palette + PSG Channel 1 village motif *before* NPC explanation, browses the Pocket Field Journal (`L`), commits the authored ending (`A` at Stage 4), writes/verifies the 16-byte `LW01` `CRC-16/CCITT` save record over the 8-bit Cart SRAM bus (`Start`), and passes a cold-boot power-cycle restore test.

| History | Route (Verb / Gate / Aid) | Canonical digest | PSG motif ID | Village accent (`PALRAM[14..15]`) | Native ML class (score) | `off == on` canonical + BG0 + PAL + PSG | ARM7TDMI instrs (off / on) | Stack high-water |
| --- | --- | --- | ---: | --- | --- | --- | ---: | ---: |
| `H0` | Brace / Ferry / Reserve (`supply=3, delay=0`) | `0x9e20` | `1` | `0x03df, 0x7f54` | `1` (`24`) | `true` | `51,987 / 59,955` | `120 B` |
| `H1` | Relay / Ferry / Convoy (`supply=5, delay=2`) | `0xa354` | `2` | `0x029f, 0x6a90` | `3` (`12`) | `true` | `52,014 / 59,982` | `120 B` |
| `H2` | Anchor / Seeds / Reserve (`supply=3, delay=0`) | `0xdefa` | `3` | `0x03ea, 0x4f7c` | `2` (`17`) | `true` | `62,752 / 70,720` | `120 B` |
| `H3` | Relay / Seeds / Convoy (`supply=5, delay=2`) | `0x3f55` | `4` | `0x2774, 0x5b58` | `2` (`17`) | `true` | `57,419 / 65,387` | `120 B` |

The "Native ML class" is an integer scorer with 18 small weights set in the source. No training data or run is recorded for them, so this is a kernel and lifecycle test, not evidence of a learned model.

Note: ARM7TDMI instruction counts reflect `armv4t_emu` CPU steps only, not cycle-accurate bus waitstates or real-time mGBA frame timing.

## Idle vs VBlank-sliced vs Idle-burst scheduling receipt (`armv4t_emu 0.1.3`)

Measured on Stage 4 (`H0`) for identical `(history_id, event1_verb, event2_aid, promise_gate, seed)` inputs producing identical `(lb_class = 1, lb_score = 24)`:

| Scheduling case | ARM7TDMI instructions in VBlank | Notes |
| --- | ---: | --- |
| Idle VBlank (no input, model idle) | `34` | Keypad poll + frame counter only |
| Model OFF instant authored `R` (`AUTH`) | `817` | Zero EWRAM model work; HUD refresh only |
| VBlank-sliced model ON (`lb_sched_mode = 0`) | `[871, 817, 809]` (peak `871`) | 1 bounded MAC slice per VBlank; Pocket Journal (`L`) and cancel (`B`/`A+B`) stay live every frame |
| Idle-burst model ON (`lb_sched_mode = 1`) | `1,011` | All 3 MAC slices + argmax in one frame; strictly higher per-frame peak than VBlank-sliced |

## Native GBA controls (10-bit `KEYINPUT` `0x0400_0130`)

| GBA Button | Action |
| --- | --- |
| `Up` / `Down` | Move party token across tactical crossing lanes (`0=Brace`, `1=Relay`, `2=Anchor`) in Stages 0..1; pick choice in Stages 2..3; cycle look-back seed (`Up`) or toggle VBlank-sliced vs Idle-burst scheduling (`Down`) in Stages 4..5 |
| `Left` / `Right` | Select Gate (`Ferry` vs `Seed beds`) or Aid (`Reserve -2 supply` vs `Convoy +2 delay`) in Stages 2..3 |
| `A` | Execute active crossing verb (or trigger readable hazard slip/retry if on the telegraphed hazard lane), commit Gate/Aid choice, or commit authored Ending at Stage 4 |
| `B` (or `A+B`) | One-button cancel of active/cached look-back (`CANC`), wiping EWRAM scratch immediately without altering canonical state; `B` wins over simultaneous `A+B` |
| `L` | Cycle Pocket Field Journal cursor (`0..3`) without mutating canonical state |
| `R` | Trigger or resume bounded native ARM7TDMI look-back (`AUTH` instant when model OFF, `ABST` if ungrounded before Stage 4, `STEP 1..3 -> MLOK/ABST` when grounded) |
| `B + R` | Deterministic late / budget-exceeded abort (`LATE`) with instant authored fallback |
| `Select` | Toggle optional native ML look-back (`0` OFF / `1` ON), clearing ephemeral EWRAM scratch |
| `Start` | Save & Reopen checkpoint: writes 16-byte `LW01` `CRC-16/CCITT` record via 8-bit Cart SRAM writes, wipes EWRAM look-back cache, and reloads/verifies from SRAM |
| `Select + Start` | Soft chapter reset back to Stage 0 Arrival, invalidating stale look-back state across branches |

## Non-backlit GBA LCD contrast checks

All seven critical RGB555 tactical crossing and Pocket Field Journal color pairs pass `delta_luma >= 4,500` (`0..31,000` integer relative luminance scale):

- `party-yellow-vs-water` (`0x03ff` vs `0x3903`): `delta_luma = 20,277`
- `hazard-orange-vs-water` (`0x01df` vs `0x3903`): `delta_luma = 10,298`
- `stone-dike-vs-water` (`0x5ad6` vs `0x3903`): `delta_luma = 14,811`
- `safe-green-vs-hud` (`0x03e0` vs `0x0c42`): `delta_luma = 16,083`
- `cursor-white-vs-hud` (`0x7fff` vs `0x0c42`): `delta_luma = 28,886`
- `hazard-orange-vs-hud` (`0x01df` vs `0x0c42`): `delta_luma = 15,373`
- `relay-cyan-vs-hud` (`0x7fe0` vs `0x0c42`): `delta_luma = 19,617`

## Planted negative controls verified on `armv4t_emu 0.1.3`

`tests/lowwater.rs` verifies five planted negative controls that must fail closed:

1. **Planted canonical state corruption during look-back commit:** patches unique `mov r0, #2; str r0, [r5, #0x4c]` in `lb_finish` to overwrite `supply` (`+0x20`), executes on ARM7TDMI, and asserts canonical snapshot parity catches the corruption.
2. **Planted stale look-back leak after `B` cancel:** patches `bl clear_lookback` in `cmd_cancel` to `nop` (`0xe1a0_0000`), replays to `MLOK` then presses `B`, and asserts the leaked `lb_class` and EWRAM scratch are caught.
3. **Planted ephemeral look-back leak across `Start` Save & Reopen:** patches `bl clear_lookback` in `cmd_save_reopen` to `nop`, replays through `Start`, and asserts leaked EWRAM scratch is caught.
4. **Corrupted 8-bit Cart SRAM `LW01` CRC-16 on cold power-on:** flips 1 bit in saved `supply` byte `0x0E00_0009` without updating CRC-16, cold-boots ARM7TDMI, and asserts `sram_corrupt_count == 1`, `sram_save_count == 0`, and clean Stage 0 defaults remain untouched.
5. **Oversized Mode 3 negative comparator + 1-pixel SVG capture drift:** asserts `gba-oversized-mode3-negative` fails validation over the 16 KiB VBlank ceiling and a 1-pixel framebuffer mutation fails native SVG readback parity.

## Reproduce locally

~~~sh
sh build.sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen -- --nocapture
cargo run --frozen -- inspect target/lowwater.gba --iwram 144 --ewram 64 --vram 22528
cargo run --frozen -- lowwater
~~~

To regenerate the two native `240x160` Mode 0 SVG captures after an intentional art change, run `LOWWATER_REFRESH=1 cargo test --frozen --test lowwater native_mode0_captures`, inspect the diff, and re-run without `LOWWATER_REFRESH`.

## Remaining gates for #3

- Normal-speed mGBA playback with measured real-time input latency, VBlank/DMA scanline peaks, and Direct Sound/PSG audio capture across all four histories.
- Blind human playtest comparing authored recombination against optional native look-back after confirming the model-off crossing chapter earns replay.
- Physical GBA hardware capture and non-backlit reflective LCD readability check.
