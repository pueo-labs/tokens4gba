# Design

Night Ferry Dispatch is a game for one person, late, on a small screen. You are
the voice on the radio in Saltmere Harbor, 1931. You never steer. You say where,
why and unless, and the mate does the rest.

## Principles

- The harbor explains itself. Water, mud, fog, lamps and ships show the rules.
  Numbers come second.
- Every no has a reason and, where there is one, a way round.
- Nothing moves without your yes. Time waits while you choose.
- Losing is mild. A bad night is a card torn up, and you go again.

## Shape

Eight nights, each adding one thing: the radio, the tide, the fog, other ships,
the dark lighthouse, the spring tide, two doctors, then all of it. Three stars a
night. An ending at dawn that depends on your stars. Then Open Water, 24 more
shifts with no script and a best card to beat.

## Picture

| Use | Colors |
| --- | --- |
| Night water and panel | `0c1636`, `1b2a58` |
| Panel edge and quiet text | `5f74ac`, `8f9cc0` |
| Words | `f6eedc` |
| Names, places, anything to act on | `ffc860` |
| Stop, flag, lamp house | red, used small |

Warm means people: windows, lamps, names. Cold means the sea. Art is drawn by
the Rust build at native size, on the pixel grid, in 15 colors a tile.

The type is one original proportional face, nine dots high. Three lines at most.
Every message is checked at its widest against the panel.

The title is a brass sign over the harbor. The same sign, moon, lighthouse and
ferry are the label for any cartridge or box.

## The machine

| Layer | Title, briefing, ending | Harbor |
| --- | --- | --- |
| BG0 | radio panel, lighthouse air | the same |
| BG1 | water tint | fog |
| BG2 | town | land and buildings |
| BG3 | sky and stars | the sea floor |

- **The tide is a palette.** The sea floor is stored as height bands. There is a
  palette for each of 160 tide heights, so water creeps over the flats a little
  every minute and costs 32 bytes a frame.
- **The light is a window.** A hardware window is cut again on every line by
  DMA, to the exact edges of two rays from the lamp. The air inside it is
  blended over the harbor. This is the signature moment: the beam sweeps the
  whole map, over the fog, at full speed, while you play.
- **The reflection is the town.** Below the horizon each line scrolls to its
  mirror line, with a ripple that grows toward you. No second copy is drawn.
- **Fog drifts by line**, and its edge is the same number the rules use.
- **The ferry turns** through affine sprites and trails a wake.
- **The sky** is a color a line at dusk, midnight and dawn.

## Sound

Nine voices mixed on the console at 18157 samples a second: six of music, two of
cues and one of weather. Every instrument is computed by the build. Five songs,
from a slow waltz at the title to morning. Cues are short and each means one
thing: a call, a landing, a turn, a refusal. Nobody has listened to it yet. It
was checked by measurement.

## Input

| Button | On watch | On the slip or a plan |
| --- | --- | --- |
| Pad | move between berths | change a line |
| A | write an order | ask, then say yes |
| B | forget the order | back, or no |
| L | next card at this berth | |
| R | let the hours run while held | |
| SELECT | the mate's log | |
| START | pause | |

Everything works with the pad, A and B. R and L are comforts.

## Budget

| Part | Used | Limit |
| --- | --- | --- |
| ROM | 548 KB | 32 MB |
| Fast memory, code and data | 13 KB | 31 KB before the stacks |
| Work memory | 9.4 KB | 256 KB |
| Busy lines in a frame, usual play | about 70 | 228 |
| Busy lines, worst seen, scene load | 223 | 228 |
| Missed frames in the test runs | 0 | 0 |

These are emulator readings. The tests fail if a frame is missed.
