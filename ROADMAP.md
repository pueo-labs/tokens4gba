# Roadmap

From four authored ARM prototypes to a finished kit: a native model runtime, a prompt bench, several original games, a music tool, and a model maker for the Game Boy Advance.

Issue [#1](https://github.com/pueo-labs/tokens4gba/issues/1) holds the full agreed scope. This page breaks it into milestones and does not shrink it. Every milestone ends in evidence that can fail. Speeds on this page are targets from the [hardware budget](docs/hardware-budget.md), not results.

- [Hardware budget](docs/hardware-budget.md): memory, multiply cost, cycles per frame.
- [Model plan](docs/model-plan.md): candidates, estimated speeds, order of experiments.
- [Prior art](docs/prior-art.md): what others run on this machine, and what nobody has shown yet.

## The goal

Night Ferry Dispatch: you tell the dispatcher where to go, why, and what to avoid, and a useful, checked answer arrives within half a second of pressing A. The map keeps moving at full rate and the audio never gaps. The tide turns, and the dispatcher offers a different plan that still honors your reason.

A language model on this console already exists elsewhere. One that changes what happens in a good game, under load, with every token checked, is what this kit is for.

## Where things stand

| Image | What the checks prove | What they do not |
| --- | --- | --- |
| `nightferry.gba` | One whole game, title to ending and 24 open shifts, at full frame rate with sound and saves in an mGBA core. The rules match a second copy in Rust, and no spoken line was false in 1,000,000 simulated watches | Anything on a console, or how the music sounds. There is no model |
| `ferry.gba` | Every reachable input sequence of the authored dispatch, in an ARM instruction replay, with sampled pixels | Boot in an emulator, frame timing, sound |
| `vignette.gba` | Eight water cels, cancel within one replayed frame, a stand-in reply counter | Same, and there is no model |
| `survey.gba` | Eight baked views, one clue, a journal choice that survives reopening | Same, and no evidence yet that turning the camera helps a player |
| `lowwater.gba` | Four story histories, a checksummed save, model-on and model-off reach the same state | Same. Its look-back scorer uses 18 weights set in the source, with no training run behind them |

None of the four prototypes writes `WAITCNT`, uses an interrupt or plays Direct Sound. On 2027-01-01 all four drew a first screen in a local mGBA core, with no input and no timing. None has a controller replay or a timing receipt from a full emulator, and none has run on a console. There is no packed checkpoint, no integer reference and no token.

## Milestones

The order is a dependency order. Milestones 7 to 9 can run side by side once 5 is done. Nothing waits for a sister repository.

Custom model work is one separate open item, described by its limits and interface. Where a milestone mentions a trained model, its exit is reached with the best rules or authored version, and a model may take the slot later if it wins on held-out cases.

### 1. Boot for real

A shared ARM runtime that sets wait states and the stack, copies code to IWRAM, installs a VBlank interrupt and sleeps when idle. A header tool. A Rust harness that runs the built images in mGBA, with pad input, frames, sound and memory.

The boot path is legal and needs nothing proprietary. Development images leave the logo area blank and run on mGBA's built-in BIOS replacement. A second emulator uses an open replacement BIOS. See milestone 10 for consoles.

**Exit evidence**
- All four images boot in mGBA 0.11.0 or newer from a clean checkout in CI, and the existing ferry script reaches the same final pixels as the ARM replay.
- A planted image that never enables its display, and one that corrupts a berth color, both fail.
- Worst VBlank work is measured for all four images in cycles. An image padded with a delay loop past 83,776 cycles fails.

**Training needed:** none.

### 2. Measure the kernels

A bench cartridge that times each kernel with the hardware timers and checks every output against an independent Rust reference. It runs with the screen and audio off, then on.

**Exit evidence**
- Cycle counts for one lane int8, two lane int8, two lane int4 and ternary lookup, from ROM, EWRAM and IWRAM, at two wait settings.
- Two emulators agree within 2%, or the difference is published.
- One flipped weight bit, one wrong rescale and one overflowing row are each rejected.
- [hardware-budget.md](docs/hardware-budget.md) is updated with [measured] rows beside the estimates.

**Training needed:** none. Random weights.

### 3. First exact token

`stories260K` packed by a Rust tool and run by original ARM assembly. `docs/math.md` states every format and bound.

**Exit evidence**
- T0 kernels, T1 every layer, and T2 at least 64 greedy tokens for five prompts match the Rust reference bit for bit, in mGBA.
- T3: the integer reference agrees with the float model on a fixed 240 position set, with the gate declared before the run.
- A corrupted weight, a stale table and a swapped layer each fail closed.

**Training needed:** none. The checkpoint is published under MIT and is downloaded by the user, never committed.

### 4. Prompt bench

A cartridge that stands alone: type or compose a prompt on the pad, watch progress, read the answer, cancel, and open an inspector with the model's identity, memory and timing.

**Exit evidence**
- A controller replay types a prompt, gets the reference tokens, cancels a second job, and reads the inspector.
- B takes effect within two frames at the longest layer. A build that ignores the cancel flag fails.
- Music plays through generation with no FIFO underrun. A build that refills late fails.
- Typing stays responsive because each chosen word is read by the model at once.

**Training needed:** none.

### 5. Night Ferry Dispatch

**Status 2027-01-02:** the game is whole and plays from boot to an ending with rules alone. Still open: people playing it, a console, a composed-order comparison against an n-gram control, and any model.

The flagship. The player composes destination, reason and exception. A dispatcher written in rules picks from a small set of typed proposals, and a model may take that seat later. The game's own rules decide what is legal and move the boat.

**Exit evidence**
- The game is finished from boot to an ending, with sound and saves. Playtest notes say whether people wanted another shift.
- Held-out pairs with the same berth and a different reason or exception score the authored dispatcher and an n-gram control. Any later model ships on by default only if it beats both.
- Half a second or less from A to a validated answer in the worst harbor scene, at full frame rate. If that fails, the answer moves to a radio briefing and the page says so.
- A proposal finished after the tide changed never moves the boat. A build with the version check removed fails.

**Training needed:** none.

### 6. Model maker

Rust commands that take a maker from a model file to a cartridge: fit, data check, pack, evaluate, swap. The fit check rejects a shape that cannot fit or is too slow.

**Exit evidence**
- A clean checkout packs the same file twice with the same hash.
- The fit check rejects a model that overflows EWRAM, one that overflows an accumulator lane, and one that misses its deadline.
- A plausible candidate that is worse on held-out missions is rejected.

**Training needed:** none.

### 7. Music: Split Current

The breakbeat instrument in [#2](https://github.com/pueo-labs/tokens4gba/issues/2). First a Direct Sound engine that every game here uses, then a good groovebox with authored and rule-based arrangers.

**Exit evidence**
- Four voices at 18,157 Hz in 10% of a frame or less, with the lowest buffer level recorded over a whole track.
- A player finishes and saves a track with the model off.
- A blind, level-matched comparison of authored and rule-based arrangers. The result is published whichever wins.

**Training needed:** none.

### 8. Graphics and speech

Pictures composed from a caption as tiles, and a dispatcher who speaks. Both use written rules and original tables.

**Exit evidence**
- A spoken line built from original phoneme tables plays at a few percent of the CPU while the map runs. Listeners who have not seen the script can write down what was said, with the rate published.
- A caption becomes a tile picture, matching the Rust reference pixel for pixel. Target: about one second.
- Changing one word of a caption changes only the part of the picture that word owns. A build that ignores a word fails.

**Training needed:** none.

### 9. Second and third games

Pocket Campaigns from [#1](https://github.com/pueo-labs/tokens4gba/issues/1): a brief becomes a mission built from legal map parts, proved solvable, and playable without the model. Low Water from [#3](https://github.com/pueo-labs/tokens4gba/issues/3) gets sound, timing and its authored recollection.

**Exit evidence**
- Every exported mission is solvable by a checker that the model cannot influence. A sealed-exit mission is rejected.
- An exported mission plays in a build with no model in it.
- A person new to the repository changes one mission from the starter and verifies it, using only the docs.

**Training needed:** none.

### 10. Physical hardware

Stock consoles of each common type, a flash cartridge, recorded setup.

**Exit evidence**
- Kernel cycles from the cartridge's own timers, next to both emulators.
- The full parity run, a night of soak, a save that survives power loss, and a readable screen on a console with no backlight.
- Audio captured from the headphone jack during inference.

**Needs the owner.** A console's BIOS compares the header's logo bytes with its own copy and stops if they differ. This repository will not contain those bytes. Any route for local testing, and any public binary, needs a decision first.

## Kit work that runs alongside

- **Runtime contract.** One job at a time, a request number, read once, cancel, authored fallback. Frozen after milestone 5, when a real game has used it.
- **Starter.** A small cartridge that changes one mechanic in one file. It exists from milestone 1 and gains a model job at milestone 4.
- **Game-maker skill.** Optional, written after the commands and docs work for people.
- **Language rule check.** The image is original ARM and Thumb assembly plus generated tables. CI checks that.

## Not planned

- Help from a phone, computer or chip in the cartridge. The console does the work.
- Learning during play.
- Required add-ons, paid services or accounts.
- Proprietary BIOS files, commercial game assets or look-alike branding.
- A speed number without its parity tier and where it was measured.
