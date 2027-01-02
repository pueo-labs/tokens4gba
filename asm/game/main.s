@ Night Ferry Dispatch for a stock Game Boy Advance. ARM assembly throughout.
@ The art, songs, words and tables are packed by `ferry build`.

.syntax unified
.cpu arm7tdmi
.arm

.include "defs.inc"
.include "macros.inc"

.include "runtime.s"
.include "fast.s"
.include "sound.s"
.include "text.s"
.include "crew.s"
.include "clock.s"
.include "says.s"
.include "save.s"
.include "panorama.s"
.include "play.s"
.include "draw.s"

.section .rodata
.include "data.inc"
