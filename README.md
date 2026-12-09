# Tokens4GBA

Assembly language model and agent experiments for Game Boy Advance, with a Rust host toolkit.

**Status: design seed.** No executable, model, benchmark, or physical hardware pass is claimed. This is independent homebrew, not affiliated with or endorsed by the hardware makers. Platform names describe compatibility.

## Why this machine

Lean into full-color maps, motion, and portable audio. The fun is getting a personal answer while a game stays alive around it, not using the handheld as a terminal.

**First playable experiment:** Night Ferry Dispatch. A dispatcher reads a player's route and a real in-game tide flag, then speaks a short response with a distinctive voice while the route map remains interactive. The scheduler and route choice remain deterministic.

**Baseline:** Stock GBA in ARM/Thumb assembly. Count model working storage, stack, screen and audio buffers separately across 32 KiB IWRAM and 256 KiB EWRAM; compare multiply-heavy kernels in IWRAM versus ordinary placement with measured ROM wait states. Do not assume a desktop emulator speed applies to a real handheld.

## Same promises across the family

- Target code, game framework, math kernels, and in-game agent harness in native assembly. Host-side model inspection, packing, integer reference, build and eval tools in Rust. Standard assemblers/linkers and emulators are tools, not runtime dependencies. No required Python, cloud inference, or cross-repo toolkit.
- A small, documented open-weight model on the target itself. Host arithmetic is a reference, not a hidden inference path. Record checkpoint/tokenizer rights, identity and hashes, quantization and packed sizes. A hardcoded or authored fallback is useful but never labeled inference.
- One example people can play, inspect, and build from source. Include a repeatable starter recipe and exact steps for an emulator replay before advertising the kit as usable.
- The game owns state, saves, and allowed actions. The on-target harness gives the model only relevant state, validates output, applies a fixed budget, and supports cancel and a truthful fallback. Model output never directly edits game state.
- Keep builds reproducible offline after explicit asset/tool acquisition. Record tool versions on receipts; test newer supported versions before adopting them. No proprietary firmware, commercial games, or borrowed art/audio in the repository. Audit weights, boot/header requirements, branding and assets before any public binary release.
- Keep separate receipts for host math, target math, visible gameplay, and physical hardware. Show measured input latency, memory and inference timing beside the exact build used. A synthetic kernel fixture is not a completed model, and an emulator pass is not a hardware pass.

## This platform’s Rust tools

`rom inspect` reports layout and section placement; `model pack` writes cartridge-friendly tables; `replay` checks pad edges, vblank/audio deadlines and outputs. Evaluate GNU ARM assembler/linker plus mGBA, recording exact versions.

## Build order

1. Measure the platform’s real memory and timing envelope; boot a visible original screen and play one fully authored interaction, including cancel.
2. Match the Rust reference on the target assembly kernels, verify packed weights, and generate one exact token from a real small checkpoint. A corrupted-weight or wrong-output fixture must fail.
3. Add the scoped agent interaction. Visible title boot and model-free dispatch loop first; exact Rust reference/ARM token next. Compare authored versus local model dialogue and measure worst-frame and audio behavior. Audit boot-header compatibility bytes before shipping ROMs.
4. Document a fresh checkout, first playable replay, and one modification from the starter. Publish a short capture, honest limits, and how to reproduce it. Real hardware and public ROM distribution are separate gates.

References: [GBATEK](https://mgba-emu.github.io/gbatek/) and [mGBA](https://mgba.io/).
