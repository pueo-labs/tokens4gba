# Running it on a console

The image is `target/nightferry.gba`. `ferry build` makes it.

Nobody has run this image on a real console yet. Everything below about a
console is from the published memory map and header rules, and every result in
this repository is from an emulator. If you try it, please report what you see.

## The boot logo

A console checks 156 bytes of its maker's logo in the cartridge header and will
not start without them. Those bytes are not ours, so the image leaves them
blank. Many flash cartridges start a game from their own menu and do not need
them.

If yours does, take the bytes from a cartridge you own and have dumped:

```sh
ferry logo target/nightferry.gba my-own-dump.gba target/nightferry-cart.gba
```

A file holding just the 156 bytes works too. Nothing else in the image changes.
Do not share the result.

The title, code, maker, fixed byte and checksum are already written. The code
`ZNFE` is a homebrew code and not a licensed one. If a tool has changed the
header, `ferry header IN OUT` writes ours again.

## What the cartridge needs

| Need | Value |
| --- | --- |
| ROM | under 1 MiB |
| Save | 32 KiB SRAM or FRAM, under 3 KiB used |
| Wait states | 3 then 1 with prefetch for ROM, 8 for the save |
| Extra hardware | none |

The image holds the string `SRAM_V113`, which flash cartridge menus use to pick
the save type. Choose SRAM by hand if yours asks. A cartridge whose memory is
slower than 3 and 1 waits may crash at once. Change the `0x4317` in
`asm/game/runtime.s` to `0x4003` for it. That is slower, and the missed frame
count has not been measured there.

## The save

The log is written at the end of each night and when you start over. Two copies
are kept and written in turn, each closed by a check word. If the power goes
while one is being written, the other is used and you lose that night only. If
both are damaged the game says so and starts a fresh log.

The second version of the log adds the screen, the lightning and the lit windows.
It opens a log from the first version and writes it back in the new form.

## Not tested yet

- Any console: original, SP, micro, or a DS slot
- Any flash cartridge, and its save battery or FRAM
- How the picture reads on an original unlit screen. The night is dark. The
  text panel, markers and berth lamps were given the strongest contrast, but
  only on a modern display. The Bright setting was made for such a screen and has
  not been seen on one either.
- The sound through the console speaker. Nobody has listened to it at all. It
  has only been measured.
- Power cuts during a save. They were imitated by damaging the save file.
