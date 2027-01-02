# Tokens4GBA

**New work for the Game Boy Advance, made with everything we know now.**

Bright, quick and a little cheeky. This was pixel art in its prime, in your hands, with sprites that could stretch, spin and squash. It also holds a real 32-bit processor that still has plenty left to give.

Now we can plan every cycle of a scanline and build whole scenes from baked light. We are also working on small crews of agents that argue, plan and change their minds inside the cartridge while the game keeps moving. No phone, no server.

We want you to say "wow, I had no idea it could do that", and then to refuse to hand it back because you love it.

Tokens4GBA is games, apps and the tools to make your own, in ARM assembly for a stock console.

**Where it is today.** One whole game and an early prototype. Night Ferry Dispatch plays from title to ending at full speed in an emulator. No model is in it, and no hardware pass is claimed. This is independent homebrew, not affiliated with or endorsed by the hardware makers. Platform names describe compatibility.

**Plan:** [Roadmap](ROADMAP.md) · [Design guide](docs/design-guide.md) · [Hardware budget](docs/hardware-budget.md) · [Model plan](docs/model-plan.md) · [Prior art](docs/prior-art.md)

## Night Ferry Dispatch

![The ferry crosses a dark harbor, and the lighthouse beam sweeps the whole map.](docs/captures/nightferry_beam.png)

Saltmere Harbor, 1931. You are the voice on the radio. You never steer. You tell
Wren, the mate of the *Marigold*, where to go, for whom, and what would change your
mind, and she tells you what the water will allow. Then she goes, and you watch the
little boat cross in the dark with a doctor and a goat aboard.

Eight nights and an ending, then 24 shifts of open water with no script, where
people remember how you treated them.

| | |
| --- | --- |
| ![Title](docs/captures/nightferry_title.png) | ![A plan, with its arrival time](docs/captures/nightferry_plan.png) |
| ![Fog over the harbor](docs/captures/nightferry_fog.png) | ![The palette for a screen with no light](docs/captures/nightferry_bright.png) |

### Why it belongs on this machine

It is a game for one person, late, on a small screen, a few minutes at a time.
The handheld does what it was good at. The tide is a palette that moves one step a
minute, the lighthouse is a hardware window cut again on every line, and the town's
reflection is the town, drawn once. Nine voices are mixed in software. Everything on
the cartridge is ARM assembly, and every picture, note and instrument is computed by
the Rust build.

Wren is an agent in the plain sense. She reads the harbor, proposes, asks, acts and
changes course. She is a set of written rules. She is not a model, and she does not
write her own sentences. [How she works](docs/crew-agent.md).

### Play it

Build it as shown [below](#play-the-first-dispatch), then load `target/nightferry.gba`
in mGBA with the BIOS skipped. It saves to 32 KiB of battery memory. The build
leaves the logo area blank, so a console may not accept it as it is. See [running it on a console](docs/real-hardware.md).

1. Point at a berth with the pad and press A. Choose whom it is for, and what Wren may do if it goes wrong.
2. She answers with a plan and a time. Nothing moves until you say yes.
3. She carries two. The card says where somebody wants to be, by when, and whether another berth would do.
4. The clock runs while she sails. Lying still it waits. Hold R to let it run, and to run it faster under way.
5. SELECT lists everybody, and left or right from there is her log. START pauses, and leaving keeps the watch as it is.

A new player is asked whether they came for the puzzle or for the people. The kind
pace gives everybody up to half an hour more, never past one, and never bars the next night. It is in the
menu and can be changed there.

### What is measured, and what is not

These are results of automated tests and of an emulator.

- The assembly is compared with a second copy of the rules in Rust: orders, minutes and whole nights, in state and word for word.
- No line Wren says may be false when it is heard. A search of 1,000,000 watches found none, and the lies planted in it are all caught.
- On every night there is a watch in which everybody is on time. From the third night on, sixty fixed habits earn one star at most, and somebody who weighs the cards earns two or three.
- No frame was missed in the test runs. The busiest used 186 of 228 lines.
- It has not run on a console. Nobody has listened to the music, which was checked by measurement.

[Design notes](docs/design.md) hold the rules, the budget and the table of habits.

## The first prototype

[![Night Ferry Dispatch host showcase. The boat waits west while the green east berth is previewed.](docs/captures/fixed.svg)](docs/captures/native.svg)

[Unframed ARM replay](docs/captures/native.svg) ·
[Left](docs/captures/left.svg) · [Fixed](docs/captures/fixed.svg) · [Right](docs/captures/right.svg)

## Play the first dispatch

Install GNU ARM binutils (Ubuntu package binutils-arm-none-eabi) and Rust with Clippy and rustfmt. Run these commands from the checkout in a POSIX shell.

~~~sh
cargo fetch --locked
# Offline from here
sh build.sh
cargo fmt --check
cargo clippy --frozen --all-targets -- -D warnings
cargo test --frozen
~~~

For a manual check, load target/ferry.gba in mGBA with the BIOS skipped. The development image leaves the logo and header blank. Use only local builds. Do not distribute ROMs or expect a stock BIOS to accept one.

The white line marks focus. Green means available. The east berth under the cross stays reserved for medics unless the west berth floods. Release each key between taps.

1. Press Right then A. The red radio bar refuses east and the ferry stays west.
2. Select reverses the tide. Press A for a yellow preview. Holding A must never confirm it.
3. Cancel with B. Preview again, then press Select. The preview disappears and A refuses the now reserved berth.
4. Press Select, A, A. The boat moves east. Left and Right change focus independently of the boat.

That is the prototype in `target/ferry.gba`. The same build makes the game, `target/nightferry.gba`.

The display uses [Mode 3 and KEYINPUT](https://mgba-emu.github.io/gbatek/). To change the scene, edit the moon rectangles near the top of asm/ferry.s and rebuild. The map takes 76,800 bytes of VRAM. Dispatch state lives in registers, with no stack, IWRAM or EWRAM allocation. No audio, DMA, inference, save data or asynchronous requests yet.

### Verification scope

The Rust replay executes assembled ARM instructions at the cartridge entry with synthetic scanlines and keypad input, checking sampled pixels. It also compares all 1,536 combinations of focus, flood, response, last dock and six low button bits against a separate Rust rule. Dispatch rechecks the legal berth on every confirmation. Changes and cancellation clear previews before a simultaneous A can commit.

The [controller sweep](tests/reachable.rs) follows the [SNES held-button checks](https://github.com/pueo-labs/tokens4snes/blob/05fc717/tools/tokens4snes-cli/src/cancel_controls.rs) and starts at the ARM reset branch. Run `cargo test --frozen --test reachable -- --nocapture` after building. Each raw sample combines A (1), B (2), Select (4) and one direction (0, Right 16 or Left 32). Zero releases all buttons. Opposite directions, unused buttons and frame timing are outside this graph.

Breadth-first search finds 384 combinations of focus, flood, response, boat and previous pad. Each of the 24 next samples goes through the native keypad loop. After the draw, the test checks display mode, both focus lines, both berth lights, both boat positions and the radio bar. It saves CPU and memory at the VBlank poll and checks a snapshot against a fresh boot at every new depth. A failing edge prints the shortest frame sequence reaching it in this graph with expected and observed values.

| Route | Distinct state and raw pad pairs |
| --- | ---: |
| Original 14-sample script | 12 |
| 9,216 seeded random samples | 3,657 |
| Complete sweep, longest prefix nine samples | 9,216 |

The sweep covers 768 times as many pairs as the script. Three temporary instruction changes have short counterexamples. Holding A twice (1, 1) catches missing edge detection. A+B (3) catches ignored cancellation. A then Select (1, 4) catches a preview left on screen through a tide change. Both the clean and altered instructions replay from boot. These tests leave the built image unchanged. CI prints host sweep duration separately from cartridge evidence.

Local receipt with GNU ARM binutils 2.34 and Rust 1.99.1 used 1,108 bytes of ROM including header space. The build prints size and SHA-256. CPU tests cannot measure VBlank fit, real input latency or BIOS compatibility. Next for [issue 1](https://github.com/pueo-labs/tokens4gba/issues/1) are a normal-speed mGBA capture, measured deadlines, and an integer kernel bench before choosing a checkpoint. The synchronous authored control does not yet exercise stale model completions.

The oracle uses Rust std. Tests add armv4t_emu 0.1.3 (MIT, default features, only log 0.4.35 transitively, MIT or Apache-2.0) for portable instruction execution without a GUI debugger. A std-only rule test would miss assembly errors. Locked dependencies must be fetched once. No crate enters the image.

## Why this machine

Lean into full-color maps, motion, and portable audio. The fun is getting a personal answer while a game stays alive around it, not using the handheld as a terminal.

**First playable experiment with a model, still to come:** A dispatcher reads a player's route and a real in-game tide flag, then speaks a short response with a distinctive voice while the route map remains interactive. The scheduler and route choice remain deterministic.

**Baseline:** Stock GBA in ARM/Thumb assembly. Count model working storage, stack, screen and audio buffers separately across 32 KiB IWRAM and 256 KiB EWRAM; compare multiply-heavy kernels in IWRAM versus ordinary placement with measured ROM wait states. Do not assume a desktop emulator speed applies to a real handheld.

## Same promises across the family

- Target code, game framework, math kernels, and in-game agent harness in native assembly. Host-side model inspection, packing, integer reference, build and eval tools in Rust. Standard assemblers/linkers and emulators are tools, not runtime dependencies. No required Python, cloud inference, or cross-repo toolkit.
- A small, documented open-weight model on the target itself. Host arithmetic is a reference, not a hidden inference path. Record checkpoint/tokenizer rights, identity and hashes, quantization and packed sizes. A hardcoded or authored fallback is useful but never labeled inference.
- One example people can play, inspect, and build from source. Include a repeatable starter recipe and exact steps for an emulator replay before advertising the kit as usable.
- The game owns state, saves, and allowed actions. The on-target harness gives the model only relevant state, validates output, applies a fixed budget, and supports cancel and a truthful fallback. Model output never directly edits game state.
- Keep builds reproducible offline after explicit asset/tool acquisition. Record tool versions on receipts; test newer supported versions before adopting them. No proprietary firmware, commercial games, or borrowed art/audio in the repository. Audit weights, boot/header requirements, branding and assets before any public binary release.
- Keep separate receipts for host math, target math, visible gameplay, and physical hardware. Show measured input latency, memory and inference timing beside the exact build used. A synthetic kernel fixture is not a completed model, and an emulator pass is not a hardware pass.

## Check a local GBA build

Install Rust with Clippy and rustfmt. The inspector uses only the standard library; no ARM binutils, BIOS, emulator or network access are needed to run the inspector tests.

~~~sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen --test inspect
cargo run --frozen -- inspect target/ferry.gba --vram 76800
~~~

The inspector checks the [GBATEK cartridge header](https://mgba-emu.github.io/gbatek/#gbacartridgeheader) up to the 32 MiB stock ROM window (`0x08000000` through `0x09FFFFFF`), verifies 4-byte ARM word alignment and that the entry word at `0x00` is an unconditional ARM branch into the payload, distinguishes blank skip-BIOS development headers from formatted headers with fixed byte `0x96` (`0xB2`) and a matching complement checksum (`0xBD`), and checks optional IWRAM (32 KiB), EWRAM (256 KiB) and VRAM (96 KiB) reserves separately. No image-supplied string is printed or executed.

## Planned Rust tools

`ferry inspect` checks ROM layout, header checksums and static IWRAM/EWRAM/VRAM budgets; `ferry vignette` prints the static audiovisual/compositing budget study for the optional [ferry-radio vignette experiment](docs/vignette.md) (`asm/vignette.s` -> `target/vignette.gba`, verified in `tests/vignette.rs`); `ferry survey` prints the Mode 0 tiled budget and non-backlit LCD contrast study for the optional [Low Water baked-camera tide survey](docs/survey.md) (`asm/survey.s` -> `target/survey.gba`, verified in `tests/survey.rs`); `ferry lowwater` prints the stock GBA IWRAM/EWRAM/VRAM/SRAM placement, contrast, and four-history parity study for [Low Water GBA Chapter 1](docs/lowwater.md) (`asm/lowwater.s` -> `target/lowwater.gba`, verified in `tests/lowwater.rs`); `model pack` writes cartridge-friendly tables; `replay` checks pad edges, vblank/audio deadlines and outputs. Evaluate GNU ARM assembler/linker plus mGBA, recording exact versions.

## Host showcase

The canonical image is the unframed 240 by 160 display, shown at 3x.
Right, A, Select, A first refuses the reserved berth, reverses the tide,
then previews the crossing. The white marker is over the east dock. The
yellow radio bar means the boat is still waiting for confirmation.

Open the three framed SVGs at the same zoom. The water, housing and glass
move by different amounts. The display stays at (216, 90) in every
1152 by 660 view. The surround is an original host illustration. It is
absent from the cartridge. The capture uses synthetic scanlines, with no
claim about display timing, physical hardware or player readability.

After building the cartridge, run the check from the repository root.

~~~sh
cargo test --frozen --test reachable compare_views
~~~

To replace the four captures after an intentional art change, run that
command with `FERRY_REFRESH=1`, inspect the diff, then repeat without it.
The [Rust test](tests/support/showcase.rs) reads every Mode 3 pixel back
from the color runs, rejects gaps and overlaps, and checks the same screen
block is painted last in each saved view. A one-pixel change is a negative
control. The [NES capture checks](https://github.com/pueo-labs/tokens4nes/blob/ea10c39/tools/tokens4nes-cli/src/readme_captures.rs)
likewise preserve native pixels. The [SNES comparison](https://github.com/pueo-labs/tokens4snes/blob/main/docs/previews/README.md#host-showcase)
also moves the surroundings independently of the screen.

## Build order

1. Measure the platform’s real memory and timing envelope; boot a visible original screen and play one fully authored interaction, including cancel.
2. Match the Rust reference on the target assembly kernels, verify packed weights, and generate one exact token from a real small checkpoint. A corrupted-weight or wrong-output fixture must fail.
3. Add the scoped agent interaction. Visible title boot and model-free dispatch loop first; exact Rust reference/ARM token next. Compare authored versus local model dialogue and measure worst-frame and audio behavior. Audit boot-header compatibility bytes before shipping ROMs.
4. Document a fresh checkout, first playable replay, and one modification from the starter. Publish a short capture, honest limits, and how to reproduce it. Real hardware and public ROM distribution are separate gates.

The [roadmap](ROADMAP.md) breaks this order into milestones with evidence that can fail.

References: [GBATEK](https://mgba-emu.github.io/gbatek/) and [mGBA](https://mgba.io/).

## License and material scope

Copyright (c) 2027 Nick Seal (Pueo Labs project).

From this revision, the original assembly, Rust implementation, build/test source, and original written documentation owned by Nick Seal are available under the [Apache License 2.0](LICENSE). This grants no new rights in third-party material and does not withdraw any prior grant or change previous releases.

Generated or imported assets, model weights and checkpoints, tokenizers, fixture data, fonts, graphics and music (including material embedded in source) are outside this new grant unless their rights are separately established. Existing upstream rights, license terms, and attribution continue to apply. Cargo license metadata identifies the original package code; publication, asset redistribution and binary release remain separate review gates.

The generated SVG views in `docs/captures/`, fixture data and audiovisual assets are not newly licensed as assets by this change. GNU ARM binutils, mGBA, the `armv4t_emu` test dependency, firmware/BIOS and logo bytes remain separate. The linked Tokens4SNES references retain their own terms and attribution.

Game Boy Advance and related platform names describe compatibility only. No endorsement or trademark permission is implied.
