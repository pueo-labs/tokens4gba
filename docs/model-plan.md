# Model plan

**Status of this page:** background. Designing and training a custom model is one separate open item, and no milestone, tool, app or game waits for it. The shapes, costs and training notes below are sizing examples, not work in progress. `stories260K` is kept as a parity fixture and is not the model for any app or game.

Which models fit a stock Game Boy Advance, what each could do in a game, and the order to try them. Costs come from [hardware-budget.md](hardware-budget.md). Nothing here has run on the target. Every speed below is an estimate unless it names a source.

## The speed formula

    cycles per token = (weight MACs x kernel cost + attention MACs x 4.25) x 1.5
    tokens per second = cycles available / cycles per token

A MAC is one multiply-accumulate. Attention uses the int8 kernel because keys and values are int8. The 1.5 covers everything outside the inner loop. "Full" gives the model the whole machine. "In game" gives it 70% and leaves 30% for audio, rules and drawing.

## Candidates

Transformer rows are at position 64. Head is tied to the embedding.

| Candidate | Shape | Weight MACs | Attention MACs | Cache per position |
| --- | --- | ---: | ---: | ---: |
| `stories260K` | dim 64, hidden 172, 5 layers, 8 heads, 4 KV heads, vocab 512 | 259,328 | 41,600 | 320 B |
| Half million | dim 96, hidden 256, 4 layers, 6 heads, 3 KV heads, vocab 1,024 | 503,808 | 49,920 | 384 B |
| One million | dim 128, hidden 352, 5 layers, 8 heads, 4 KV heads, vocab 1,024 | 1,052,672 | 83,200 | 640 B |
| Two million | dim 192, hidden 512, 5 layers, 6 heads, 2 KV heads, vocab 1,024 | 2,162,688 | 124,800 | 640 B |
| Recurrent | dim 192, 3 layers of gate, candidate and a 384 wide feed-forward, vocab 1,024 | 860,160 | 0 | 576 state values in total |

Worked example, one million at int4 in game: (1,052,672 x 2.875 + 83,200 x 4.25) x 1.5 = 5,070,048 cycles. 0.7 x 16,777,216 / 5,070,048 = 2.32 tokens a second.

Estimated tokens per second, full then in game:

| Candidate | One int8 lane | Two int8 lanes | Two int4 lanes | Ternary lookup |
| --- | ---: | ---: | ---: | ---: |
| `stories260K` | 5.6, 3.9 | 8.8, 6.1 | 12.1, 8.5 | 15.0, 10.5 |
| Half million | 3.0, 2.1 | 4.8, 3.3 | 6.7, 4.7 | 8.5, 5.9 |
| One million | 1.5, 1.0 | 2.3, 1.6 | 3.3, 2.3 | 4.2, 2.9 |
| Two million | 0.7, 0.5 | 1.2, 0.8 | 1.7, 1.2 | 2.1, 1.5 |
| Recurrent | 1.9, 1.3 | 3.1, 2.1 | 4.5, 3.2 | 5.9, 4.1 |

Reality check. token-boy reports 9.01 tokens a second for `stories260K` at int8 and 10.42 at int4, under mGBA timing. The int8 estimate is calibrated on that result, so its agreement is not evidence. The int4 figure is a fair test. At the same average position the formula gives (259,328 x 2.875 + 20,800 x 4.25) x 1.5 = 1,250,952 cycles, or 13.4 tokens a second, which is 29% too fast. The formula leaves out int4 group splitting. Expect the int4 and ternary columns to shrink.

### Memory check

256 KiB of EWRAM must hold the cache, audio source buffers and game state. The one million shape stores 640 bytes a position, plus 80 for one 16 bit scale per key and value vector (5 layers x 4 heads x 2 x 2). 720 x 192 positions is 138,240 bytes, which leaves 123,904. Attention cost also grows with position, so a short context is a speed choice as well as a memory one. 128 positions is the planning default.

ROM is not the constraint. 32 MiB holds the two million model at int8 fifteen times over. Time is.

## What each design is good for

**Small transformer.** First, because `stories260K` is a published checkpoint with two sister implementations to compare against. Its attention can look up an exact earlier word, which matters when a player names a berth. Its cost grows with context.

**Recurrent.** Constant cost, tiny state that saves and restores in one frame, no cache in EWRAM. The SNES research [collected evidence](https://github.com/pueo-labs/tokens4snes/blob/main/docs/models/quantization-and-cores.md) that diagonal recurrent layers recall few items. That is a poor match for "remember the exception". Worth training only as an equal-cost control, or with one attention layer on top.

**Ternary.** Fastest in the table and the least proven here. It needs a model trained that way, and a third of IWRAM. Gate it on a kernel bench with random weights, before any training.

**n-gram and lookup.** A hashed table of 1,048,576 rows of 8 bytes is 8 MiB of ROM, a quarter of a cartridge. A lookup is a hash and a handful of ROM reads, so thousands of cycles rather than millions [estimate]. Alone it writes fluent nonsense. It earns a place as a control that any network must beat, as a source of draft tokens, and as an input feature.

**Large and sparse.** ROM can hold many times more weights than a token can afford to touch. One feed-forward expert per scene or speaker adds quality without adding cycles. Consider it after the one million model works.

### Two tokens in one pass

Ternary kernels only add. A 32 bit table entry can hold two 16 bit sums, one for each of two tokens, and a lane is safe to 258 columns because 127 x 258 = 32,766. The matrix work for two tokens then costs about the same as for one.

That helps in two places. Prompts can be read two tokens at a time. And a cheap n-gram can guess the next token, with the model checking the guess in the same pass, which gives exactly the same output as plain greedy decoding ([Leviathan and others](https://arxiv.org/abs/2211.17192)).

The gain is smaller than it sounds [estimate]. If matrix work is 1.0 of a 1.5 token and the remaining 0.5 doubles, a pair costs 2.0 / 1.5 = 1.33 tokens. Prompt reading gains 2 / 1.33 = 1.5 times. Drafting gains (1 + p) / 1.33 for acceptance rate p, so it breaks even at p = 0.33 and gives 1.2 times at p = 0.6. Int8 gains almost nothing, because each product still needs its own multiply.

## What a player would feel

Speed in tokens per second is the wrong target for Night Ferry Dispatch. The player composes an instruction from words on the pad. Each word can be read by the model as soon as it is chosen.

For the half million model at int4, reading one token without scoring the vocabulary is (405,504 x 2.875 + 49,920 x 4.25) x 1.5 = 2,066,976 cycles. At 70% that is 0.18 seconds [estimate]. Choosing the next word on a D-pad takes longer than that. When the player presses A, almost everything is already read. What remains is the last word and a score over a handful of legal proposals.

**The target is a useful, validated answer within half a second of pressing A, with the map moving at full rate and the audio clean.** The NES reference takes 9.48 to 19.56 seconds a token, depending on mapper and position, with token parity in its emulator ([NES cost model](https://github.com/pueo-labs/Tokens4NES/blob/main/docs/cost-model.md)).

## Order of work

| Step | Needs training | Decides |
| --- | --- | --- |
| 1. Four kernels on random weights | No | Which columns of the table above are real |
| 2. `stories260K` int8, one exact token | No, published weights | Formats, reference, parity ladder |
| 3. Same checkpoint at int4 | No | Whether int4 quality loss is acceptable before training for it |
| 4. n-gram control for the ferry's language | No, counting only | The bar a network must clear |
| 5. Half million ferry student | Yes, **waits for a free GPU machine** | Whether a network reads an exception better than rules |
| 6. Ternary or recurrent at equal cycles | Yes, **waits for a free GPU machine** | Which family the kit recommends |

Training runs use `cargo` commands on a development computer, never on the console.

## Rules for a student

- Fix the cycle and memory budget first. Compare shapes at equal cycles, not equal parameters.
- Train against the exact integer arithmetic the target runs. The SNES notes recommend integer-valued forward passes, rounding by magnitude and a zero-mismatch export check.
- Split by mission family before generating variations. Same endpoints with a different reason must land in the same split.
- Keep the authored dispatcher as the control. A student ships only if it reads held-out instructions better than the rules do.
- Report abstentions, late answers and illegal proposals, not only accuracy.

## What carries over from the NES and SNES

| From the sister kits | Here |
| --- | --- |
| int8 weights with one scale per row, int8 activations with one scale per vector | Same rule. Mantissas can be 16 bit because `SMULL` is cheap |
| Parity ladder: kernel, layer, token, then fidelity to the float model | Same four tiers, same names T0 to T3 |
| Planted failures in every check | Same |
| One request at a time, a request number, read once, cancel | Same contract, new ABI in ARM registers |
| Prompt prefix saved and restored | Store it in ROM, copy by DMA. ROM can hold one for every scene |
| Scoring allowed actions instead of generating JSON | Same. The NES measured 0 of 1 valid free-form JSON calls and 4 of 4 by scoring |
| Keep the base game good with the model off | Same |

| Does not carry over | Why |
| --- | --- |
| Quarter-square and 8 bit multiplier kernels | The ARM7TDMI has a 32 bit multiplier |
| 24 bit accumulators and 16 bit residuals | 32 bit registers. Use 32 bit fixed point with 16 fraction bits |
| Bank switching and bank layout | ROM is one flat 32 MiB window |
| Hand-sliced inference | Interrupts can preempt the kernel |
| `sim65` and the NES emulator | New harness, described in the roadmap |
| Golden token lists | Different rounding gives different tokens. Each kit checks against its own reference |
