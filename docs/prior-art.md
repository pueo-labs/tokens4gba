# Prior art

What other people have built on or near this machine, read on 2027-01-01. Speeds are the authors' own, in the setting they state. We have not run any of it. Ideas are credited here. No code, art, weights or tools are taken, because this repository's target code is original assembly.

## Language models on the GBA

| Project | What it runs | Reported speed | Setting |
| --- | --- | --- | --- |
| [token-boy](https://github.com/sfitzgerald-x1/token-boy) (MIT) | `stories260K` at int8 and int4, `stories15M` at int4 and int8, C engine with ARM assembly kernels | 9.01 and 10.42 tokens a second for 260K. 0.56 and 0.46 for 15M | mGBA 0.11.0 timing, no hardware run |
| [LLM Boy Advance](https://github.com/202021042khj/llm-boy-advance) | `stories260K` int8 in C, beside a chat client for hosted models | about 2 to 3 tokens a second | README claim. Hardware testing under way |
| [ChatGBA](https://huggingface.co/gszauer/ChatGBA) (MIT) | A 4,003,264 parameter byte model trained for the job, int8, C with an ARM inner loop | about 37 million cycles a byte, 2.2 seconds | Author's figure |
| [Dragon Babble](https://ceur-ws.org/Vol-4371/short1.pdf), EXAG 2026 | A 312K parameter Llama-style model for character lines | up to 5 seconds a token on a GBA prototype | The authors moved the game to the Nintendo DS for speed |

So a language model on a GBA is not new. Being first is not available as a goal.

The spread is the useful part. Dragon Babble and token-boy run models of similar size, and one is about 45 times faster (5 s against 1 / 9.01 = 0.11 s). The models and builds differ, so this is only a rough comparison. Kernel and placement work decide whether this machine can do it at all.

### What to learn

- **token-boy** packs two weights into one long multiply and runs the kernel from IWRAM. It keeps part of its cache in unused VRAM, streams output rows without storing scores, and scores only the 8,192 likeliest of 32,000 tokens on its larger model. Its integer engine is one C file on host and console, and a hash of every hidden state is compared. Our reference must be written separately from the assembly, so that one mistake cannot pass on both sides.
- **ChatGBA** shows what purpose-built training buys: bytes as tokens, short attention windows in eight of ten layers, and a cache that fits in 192 KiB. It also shows the limit. At 2.2 seconds a letter a short sentence takes over a minute.
- **Dragon Babble** put generated lines in a role-playing game on real DS hardware. The authors report voices leaking between characters, and that only one battle offers decisions that matter. A model that changes only the words leaves the game the same.

### What is still missing

None of these pages reports model speed with a game and music running, a cancel time, or an independently written reference that the console output is checked against. None lets the player's own instruction change what a companion proposes, with the game checking it. That is the gap this kit aims at.

## Nearby machines

- [gbllm](https://github.com/bkase/gbllm) trains a ternary recurrent model for the original Game Boy, with six blocks 192 wide in an 8 MiB cartridge. Its README puts token latency around 22 seconds and explains each shape choice by a hardware limit.
- [gbc-transformer](https://github.com/maddiedreese/gbc-transformer) runs `stories260K` on a Game Boy Color at about 0.0059 tokens a second.
- [RetroChat](https://github.com/Krailon/retro-chat) (MIT) runs an int4 model on the Nintendo DS and lists a GBA version as planned.

## Other work on this hardware

- **3D.** [sm64-gba](https://github.com/Kodoque1/sm64-gba) runs another game's movement code bit for bit against a reference. It reports 30 frames a second on 99% of frames of a scripted tour in mGBA, and cross-checks timing in NanoBoyAdvance. Its author says the code and notes were written by an AI model and defends that with a strict oracle and deliberately broken builds. That verification pattern is worth copying. Its subject matter is not: this kit uses original worlds only.
- **Sound.** [Maxmod](https://blocksds.skylyrac.net/maxmod/md_documentation_2cpu__usage.html) publishes mixer cost per channel. [Nanoloop 2](https://www.nanoloop.com/two/) shows how small a good music interface can be.
- **No-code tools.** [EngineBoy Advance](https://github.com/METROPOLAR/EngineBoy-Advance) builds cartridges from a browser. Our maker path has to be as quick to a first change.

## Test tools

- [mGBA](https://github.com/mgba-emu/mgba) 0.11.0, released in December 2026, adds a [headless program](https://github.com/mgba-emu/mgba/blob/0.11.0/src/platform/headless-main.c). It can stop when the cartridge makes a chosen BIOS call and return a CPU register as the exit code. It is off by default in the build (`BUILD_HEADLESS`). Its [loader](https://github.com/mgba-emu/mgba/blob/master/src/gba/gba.c) accepts an image whose logo area is all zero, so it can boot our development images with its built-in BIOS replacement.
- [NanoBoyAdvance](https://github.com/nba-emu/NanoBoyAdvance) describes itself as cycle accurate, including prefetch. Development has moved to Codeberg. It needs a BIOS file and can use an unofficial one.
- [Cult-of-GBA BIOS](https://github.com/Cult-of-GBA/BIOS) is an open replacement written from scratch under an MIT style license. That gives the second emulator a legal boot path.

## Searches that found nothing

On 2027-01-01 we looked for a neural or formant speech synthesizer that runs on a GBA, and for a neural picture generator on one. We found neither. A few web searches are weak evidence. Repeat them before claiming a first.
