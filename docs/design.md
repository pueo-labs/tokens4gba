# Design

Night Ferry Dispatch is a game for one person, late, on a small screen. You are
the voice on the radio in Saltmere Harbor, 1931. You never steer. You say where,
for whom and unless, and the mate does the rest.

## Principles

- The harbor explains itself. Water, mud, fog, lamps and ships show the rules.
  Numbers come second.
- Every no has a reason and, where there is one, a way round.
- Nothing moves without your yes. Time waits while you choose, and while the
  ferry lies still unless you hold R.
- The mate never says what is not so. See [her lines](crew-agent.md#her-lines).
- Losing is mild. You go again, and after a second try you may simply go on.
- Carrying on leaves no gap. If the keeper never got out to the light, she says who
  rowed him there before the next night, or at the end.
- What you do lands on somebody. Everybody on the rota has words of their own for
  in time, second best, late and left behind, and two of them come back to it.
- Nobody is lost before they call. See [fair nights](#fair-nights).

## Shape

Eight nights, each adding one thing: the radio, the tide, the fog, other ships,
the dark lighthouse, the spring tide, two doctors, then all of it. Three stars a
night, counted from points, and the card names who was left behind, in Open Water
too. An ending
whose dawn is as bright as your stars, and which counts who got there. Then Open
Water, 24 more shifts with no script and a best card to beat, and people who
remember you.

A new player is asked once what they came for. By the card, nobody can wait. At
the kind pace everybody gives up to half an hour more, never past one, and a lost night never bars the
next one. Both are in the menu, both count the same stars, and neither is called
easy. At any pace the second lost try of a night offers to carry on, without a
star.

Night 1 is kind to everybody and ends on one small choice, with a goat in it.
Night 2 teaches leave.

### Fair nights

Four things hold for every night of the rota, and tests keep them so.

- There is one watch in which everybody is on time.
- For each of them alone it is early enough to start when the card goes up, from
  Town Quay and from most other berths.
- From night 3 on, somebody who weighs the cards that are up, knowing nothing of
  what is to come, earns two stars or three.
- From night 3 on, no fixed habit earns more than one. Sixty are played on every
  night: six ways to choose the next person, each with five ways to give leave and
  two answers on the quay. Two of the six are a thumb that takes the top of the list, or
  works its way down it.

| Night | Best found | One, two, three stars | Care | Best of 40 habits | Top of the list | Down the list |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 15 | 8 12 14 | 15 (3) | 15 (3) | 15 (3) | 15 (3) |
| 2 | 14 | 7 11 13 | 14 (3) | 14 (3) | 14 (3) | 14 (3) |
| 3 | 18 | 9 14 17 | 16 (2) | 12 (1) | 12 (1) | 12 (1) |
| 4 | 16 | 8 12 15 | 15 (3) | 11 (1) | 9 (1) | 11 (1) |
| 5 | 14 | 7 11 13 | 12 (2) | 9 (1) | 9 (1) | 9 (1) |
| 6 | 17 | 9 13 16 | 16 (3) | 11 (1) | 8 (0) | 11 (1) |
| 7 | 18 | 9 14 17 | 18 (3) | 12 (1) | 12 (1) | 11 (1) |
| 8 | 20 | 10 15 18 | 19 (3) | 13 (1) | 9 (0) | 4 (0) |

Points at the pace of the card, with the stars they earn. On nights 1 and 2 a habit
is enough, on purpose. At the kind pace habits do better too, and that is the point.

In Open Water people call in an order set by the shift, and each waits to call
until the ferry could fetch and land them in time from where she is, by the tide
table and the berth book, with half an hour in hand. Only fog that comes later can
spoil it. Calls come closer together when fewer than two people need anything, and
a shift with nobody left to call ends early. The 24 shifts were searched for the
same gap between care and habit as the rota.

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

Wren is plain, worried or smiling, and each word about a landing names the one it is said with.
She does not grin over somebody late or left behind.

The type is one original proportional face, nine dots high. Three lines at most.
Every message is checked at its widest against the panel.

People wait on the quay, wave more when they are late, walk aboard and walk
home. Each has a face on the card. Every passenger landed on a campaign night
lights a window in the title town, and the save keeps it lit.

A new player chooses between two screens: Night, and Bright for a screen with no
light. Bright has its own palettes and not one new tile, and its panel, clock and
tide board are ink on paper. Both are in the title
and pause menus, next to Full or Soft lightning. Fog is grayer there than it is
pale, so white walls and cards stand out in it.

The title is a brass sign over the harbor. The same sign, moon, lighthouse and
ferry are the label for any cartridge or box.

## The machine

| Layer | Title, briefing, ending | Harbor |
| --- | --- | --- |
| BG0 | radio panel, lighthouse air | the same |
| BG1 | water tint, or fog and cloud | fog |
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
- **A storm** swells the sea by line, rolls the ferry and thickens the rain.
  Lightning lifts the sea and blackens the land for a moment, through palettes.
  The panel stays still. Strikes are at least four seconds apart and never more
  than two flashes, and Soft leaves only a glimmer.
- **A flooded berth** goes under: water over the planks, foam, and the lamp post
  standing out.
- **The sky** is a color a line at dusk, midnight and dawn.

## Sound

Nine voices mixed on the console at 18157 samples a second: six of music, two of
cues and one of weather. Two quiet voices of the console's own sit beside them,
a glint of the keys on the left and a late echo of the tune on the right. They
are decoration, so one speaker loses nothing. Every instrument is computed by the
build, and the bass is doubled an octave up for a small speaker. Five songs, from
a slow waltz at the title, a little over a minute before it comes round, to
morning. A horn sounds in fog and the ferry answers
an order with her whistle. Cues are short and each means one
thing: a call, a landing, a turn, a refusal. Nobody has listened to it yet. It
was checked by measurement.

## Input

| Button | On watch | On the slip or a plan |
| --- | --- | --- |
| Pad | move between berths | change a line |
| A | write an order | ask, then say yes |
| B | ask to call the voyage off | back, or no |
| L | next card at this berth | |
| R | let time run, and run faster | |
| SELECT | everybody, and with left or right the mate's log | the same, and back |
| START | pause | the same, and back |

Leaving for the title keeps the watch as it stands, and so does the power going
off once an order is given. The title then offers to go back to it, until another
watch begins. The copy has a check word and the name of the build. A torn or
foreign one is not offered, and the player is told once that it could not be read.

A also steps past a message. Pad, A, B and R are all it takes. L is a comfort.
Night 1 teaches them, and "hold R" stands on the card while the clock waits.

## Budget

| Part | Used | Limit |
| --- | --- | --- |
| ROM | 857 KB | 32 MB |
| Fast memory, code and data | 18 KB | 31 KB before the stacks |
| Work memory | 12.2 KB | 256 KB |
| Busy lines in a frame, usual play | about 60 | 228 |
| Busy lines, worst seen | 186 | 228 |
| Missed frames in the test runs | 0 | 0 |

These are emulator readings. The tests fail if a frame is missed. Loading a scene
is in the count. Only the first frame after power on is not.
