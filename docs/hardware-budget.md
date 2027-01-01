# Hardware budget

What a stock Game Boy Advance can hold and how fast it can multiply, with the arithmetic shown. This page is the input to [model-plan.md](model-plan.md) and the [roadmap](../ROADMAP.md).

Every number has one of these tags.

- **[source]** read from a linked page.
- **[derived]** follows from sourced numbers by the arithmetic shown.
- **[estimate]** rests on an assumption that is stated beside it.
- **[measured]** produced by a committed check in this repository.

There is no [measured] cycle count here yet. The repository's ARM replay counts instructions, not bus cycles. The kernel bench in the roadmap replaces the estimates below.

## Clock and frame

From [GBATEK](https://mgba-emu.github.io/gbatek/) [source]:

| Quantity | Cycles |
| --- | ---: |
| CPU clock, per second | 16,777,216 |
| One scanline | 1,232 |
| Visible part of a frame, 160 lines | 197,120 |
| VBlank, 68 lines | 83,776 |
| Whole frame, about 59.737 per second | 280,896 |

## Memory

| Region | Size | Bus | Cycles for 8, 16, 32 bits | Use |
| --- | ---: | --- | --- | --- |
| IWRAM | 32 KiB | 32 bit | 1, 1, 1 | Kernels, interrupt code, current vectors, mix buffer, stack |
| EWRAM | 256 KiB | 16 bit | 3, 3, 6 | Attention cache, audio source buffers, game state |
| VRAM | 96 KiB | 16 bit | 1, 1, 2, plus 1 when the display is reading | Screen. Byte writes are not supported |
| Cartridge ROM | up to 32 MiB | 16 bit | 5, 5, 8 at the boot default | Weights, tables, art, code |
| Cartridge SRAM | 64 KiB window, 32 KiB for the common `SRAM_V` type | 8 bit | 5 for a byte | Saves |

All of it is [source] GBATEK. The top 256 bytes of IWRAM are reserved for the BIOS and interrupt vector.

### Cartridge wait states

The `WAITCNT` register starts at 0, which gives the cartridge 4 wait states on a first access and 2 on each following one, with prefetch off. GBATEK gives `0x4317` as the setting used by manufactured cartridges: 3 and 1, prefetch on [source].

**No image in this repository writes `WAITCNT` today.** All four run at the boot default. The `WS0 3/1 + prefetch` profile printed by `ferry lowwater` describes a planned configuration, not the built cartridge.

Reading weights with a four word `LDM` from ROM, kernel code in IWRAM [derived]:

- At 3 and 1: first halfword 4 cycles, then seven at 2, is 18. The instruction adds one internal and one fetch cycle. 20 cycles for 16 bytes.
- At the boot default: first halfword 5, then seven at 3, is 26. Plus 2 is 28 cycles for 16 bytes.
- From EWRAM: four words at 6, plus 2, is 26 cycles for 16 bytes.
- From IWRAM: four words at 1, plus 2, is 6 cycles for 16 bytes.

GBATEK also notes that a burst crossing a 128 KiB ROM boundary restarts with a first access [source].

Prefetch helps code that runs from ROM. It does nothing for data reads, or for code already in IWRAM [source].

## Multiplying

From the GBATEK instruction table [source], with code in IWRAM so every fetch is one cycle:

| Instruction | Cycles | With a multiplier in -128..127 (m = 1) |
| --- | --- | ---: |
| `MUL` | 1S + m | 2 |
| `MLA` | 1S + (m + 1)I | 3 |
| `SMULL` | 1S + (m + 1)I | 3 |
| `SMLAL` | 1S + (m + 2)I | 4 |

`m` depends on the top bytes of the multiplier operand only. The other operand can be a full 32 bit value at no extra cost. So the small activation goes in the multiplier and the wide operand can carry more than one weight.

Issue [#1](https://github.com/pueo-labs/tokens4gba/issues/1) asks for operand ordering to be measured only where it can differ. This is where it can: two packed weights are wide, and an activation is narrow.

### Four kernels

Costs are for the inner loop only, fully unrolled, weights in ROM at 3 and 1 with code and activations in IWRAM. They are [derived] from the tables above, not measured.

| Kernel | Arithmetic per column | Weights in it | Cycles per multiply-accumulate |
| --- | --- | ---: | ---: |
| One int8 weight per `MLA` | see below | 1 | 7.0 |
| Two int8 weights per `SMLAL` | 2 x (`AND` 1 + `SMLAL` 4) + 5 ROM + 2 activation = 17 | 4 | 4.25 |
| Two int4 weights per `MLA` | 4 x (`AND` 1 + `MLA` 3) + 5 ROM + 2 activation = 23 | 8 | 2.875 |
| Ternary, table lookup | see below | 4 per index | about 2.2 [estimate] |

**One weight per `MLA`.** Sixteen weights: a 20 cycle ROM burst, four activation bursts at 6, sixteen pairs of `AND` and `MLA` at 4, and 4 for the loop. 20 + 24 + 64 + 4 = 112, or 7.0 each. This is the shape of the inner loop [ChatGBA publishes](https://huggingface.co/gszauer/ChatGBA/blob/main/source/dot.s).

**Two int8 weights per `SMLAL`.** Put two weights 24 bits apart in one register. Multiplying by one activation does both products at once, and a 64 bit accumulator keeps the two sums apart. One 24 bit lane holds a signed sum below 2^23, and 127 x 127 x 520 = 8,387,080, so any row up to 520 columns is safe without looking at its weights. [token-boy](https://github.com/sfitzgerald-x1/token-boy) runs this on the GBA.

**Two int4 weights per `MLA`.** Lanes are 16 bits, so a group is limited to 32 columns: 8 x 127 x 32 = 32,512. Each group then needs a split and a rescale, which the 2.875 leaves out.

**Ternary lookup.** Take four columns of the activation vector and store all 81 signed sums in a table. Each row then does `AND`, `LDR` from IWRAM, `ADD` and a pointer step for four weights. That is 1 + 3 + 1 + 1 = 6, or 1.5 each, plus about 0.3 for the ROM read. Building the table costs about 81 x 3 cycles for four columns, or 61 per column. Spread over 172 rows that is 0.35. The sum is near 2.2. For 128 columns the tables take 32 x 81 x 4 = 10,368 bytes of IWRAM, a third of it. [T-MAC](https://arxiv.org/abs/2407.00088) is the idea at desktop scale.

### What placement is worth

The same two lane int8 kernel with the weights moved [derived]:

| Weights in | Cycles per multiply-accumulate |
| --- | ---: |
| IWRAM | 3.38 |
| ROM, 3 and 1 | 4.25 |
| EWRAM | 4.63 |
| ROM, boot default | 4.75 |

Two things follow. Copying weights to IWRAM saves about a fifth and is rarely worth the space. EWRAM is only about 9% slower than ROM, so a model small enough to fit in 256 KiB could run on a console with no cartridge at all.

The kernel code is a different matter. ARM code at the boot default costs 6 cycles per sequential instruction fetch instead of 1, so a kernel left in ROM is several times slower. Use Thumb for code that stays in ROM.

## From kernel to token

Kernel cycles are not token cycles. Norms, rescaling, softmax, rotary terms and sampling come on top. One published measurement lets us size that:

- token-boy reports 9.01 tokens a second for an int8 `stories260K` over 64 greedy tokens, under mGBA 0.11.0 timing, not hardware [source].
- That is 16,777,216 / 9.01 = 1,862,066 cycles a token [derived].
- `stories260K` needs 259,328 + 640 x (t + 1) multiply-accumulates at position t ([NES math](https://github.com/pueo-labs/Tokens4NES/blob/main/docs/math.md)). Averaged over positions 0 to 63 that is 280,128.
- 280,128 x 4.25 = 1,190,544 kernel cycles. 1,862,066 / 1,190,544 = **1.56**.

So this plan uses a factor of **1.5** on kernel cycles [estimate]. It comes from one engine and one model. Larger matrices should do better and small ones worse. The NES found its overhead was 76% where it had guessed 15%, so treat the factor as the first thing to measure.

## Where a frame goes

A planning split, to be replaced by measurement [estimate]:

| Work | Share | Cycles per frame |
| --- | ---: | ---: |
| Audio mixing and FIFO service | 10% | 28,090 |
| Input, game rules, drawing, interrupts | 20% | 56,179 |
| Model | 70% | 196,627 |

The audio share is plausible. [Maxmod reports](https://blocksds.skylyrac.net/maxmod/md_documentation_2cpu__usage.html) 2.6% plus about 2% a channel at 16 kHz with `WAITCNT` at `0x4317`, so four channels is near 10.6% [source]. The [agb mixer docs](https://docs.rs/agb/0.23.1/agb/sound/mixer/index.html) say 6% to 10% [source].

Sample rates that divide a frame exactly avoid drift [derived]:

| Timer period | Rate | Samples per frame | FIFO bursts of 16 per frame |
| ---: | ---: | ---: | ---: |
| 1,254 | 13,379 Hz | 224 | 14 |
| 924 | 18,157 Hz | 304 | 19 |

### Interrupts change the design

The NES kit slices a token by hand, because its display interrupt is short and its kernels own the machine. The GBA can run the model in the foreground and let interrupts preempt it: VBlank runs input, rules and drawing, and a timer or DMA interrupt refills audio. The model never has to guess how long a slice takes.

That needs three rules. Interrupt code lives in IWRAM and saves every register it uses. The interrupt side never reads a half-written model result, only a completed one with its request number. Cancellation is a flag that the kernel tests between row panels. A four row panel of 64 columns is about 4 x 64 x 4.25 = 1,088 cycles, so a cancel can take effect well inside one frame.

## The current prototypes against this budget

`asm/ferry.s` redraws its moving parts after each accepted input. That is 1,964 pixels [derived, from the rectangles in the source]. At the boot default a `STRH` from ROM code costs 9 cycles, `SUBS` 6 and a taken `BNE` 20, so 35 a pixel, or 68,740 cycles. That is **82% of VBlank before row and call overhead** [estimate]. The picture probably fits and has little room left. Nothing in the repository would notice if it did not. The 16 KiB per VBlank ceiling used in the budget studies is a limit on bytes moved by DMA. It says nothing about code that stores one pixel at a time.

## What would change this page

- A kernel bench result more than 15% from a [derived] figure. Find out why before using either number.
- A measured overhead factor outside 1.3 to 1.8.
- Two emulators that disagree by more than 2% on the same loop. Use the slower one until hardware settles it. mGBA's author wrote in 2015 that [no emulator had come close to emulating prefetch accurately](https://mgba.io/2015/06/27/cycle-counting-prefetch/). That is old, and a reason to keep timed kernels in IWRAM.
