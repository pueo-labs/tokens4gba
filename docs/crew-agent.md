# The crew agent

Wren is the mate of the night ferry. She is an agent in the plain sense: she
reads the harbor, uses a small set of tools, proposes a plan, acts when you say
yes, watches what happens and turns or stops when it changes.

Her policy is a set of written rules in ARM assembly. It is not a learned
model, it does not write its own sentences, and nothing here claims otherwise.
Everything runs on the console.

## The order

You give her a berth, a person and an exception.

| Part | Choices |
| --- | --- |
| Berth | seven places on the chart |
| Person | somebody aboard, somebody waiting at that berth, or nobody if there is nobody |
| Exception | none, unless the tide shuts it, unless fog shuts it, unless it is taken |

The person is whom she looks after when the plan breaks. She turns only to a
berth where they can land at the minute she would get there. If there is none,
she waits or stops, and says so before you agree: "If not, Fort Isle would do
for Nell" or "I can reach nowhere else for Ede, mind". The exception is leave.
Without it she never turns to another berth, she asks.

## Who may land

One rule, for a direct order and for a turn by leave. People may land at the
berth on their card, or at any other berth that serves their need, unless the
card says "nowhere else". East Pier is kept for the medic. Cargo may use it only
while Town Quay is under water. Each card's second line is written from the rule
by the build, and a test compares every card with every berth, dry and flooded.

Whenever she lies at a berth, whoever belongs there lands, also after an order
is called off. Somebody for whom it would only do is asked about, once: you say
whether they get off. The person you named gets off without a question.

Landing at the berth on the card, or by leave that you gave before the trouble,
is worth full points. Another berth chosen without leave, or a late landing, is
worth less. Nobody is put off where they came aboard. When somebody stays aboard
or cannot come aboard, she says who and why, once. The ferry carries two.

## The interface

The agent and the game share one block of memory. The policy reads five words
and writes six.

| Asks | Meaning |
| --- | --- |
| `a_start`, `a_time` | where and when a new order takes hold |
| `a_place`, `a_serve`, `a_unless` | the order |

| Answers | Meaning |
| --- | --- |
| `p_verdict` | 0 go, 1 divert, 2 hold, 3 refuse |
| `p_place` | where the ferry will go |
| `p_other` | another berth that would do for that person, if there is one |
| `p_cause` | 0 none, 1 tide, 2 fog, 3 taken, 4 kept for the medic, 5 already there, 6 nobody to serve there |
| `p_eta`, `p_wait` | minute of arrival, minutes to hold |

`crew_policy` in `asm/game/crew.s` is the policy. `crew_validate` checks any
answer against the harbor rules. An answer that breaks a rule becomes a
refusal. The arrival time is always worked out again by the harbor. So another
policy can be put behind the same eleven words without being trusted.

## The tools

| Tool | Reads |
| --- | --- |
| `crew_level` | the tide table for a minute |
| `crew_route` | the channel chart: earliest arrival over tide, fog and light |
| `crew_check` | the berth book and every harbor rule |

There are no others. None of them moves the ferry. Only `accept_plan` does, and
it is called from your A button, or by an order you already accepted.

## What she does with an order

1. Check that the person is aboard, or waiting at that berth. Ask the harbor if
   the berth is open.
2. If it is, go. If you gave leave for fog and the berth is in fog, look for
   another first.
3. If it is not, and the trouble is the one you gave leave for, divert to the
   quickest berth where that person can land.
4. If the trouble is the tide or a ship in the berth, look ahead 90 minutes and
   offer to hold.
5. Otherwise refuse and say what is in the way. She names leave that would help
   only if it would change the plan and get that person ashore before one.

She asks the same question again at every mark on the way. A change may turn
her, hold her or stop her, and each is reported and written in the log.

## Bounds

- Each question looks at 14 channels and 7 berths and at most 10 tide steps.
- B stops her while she works and refuses a plan. Under way it asks whether to
  call the voyage off, and she lies at the next mark.
- The clock runs while she sails, and while R is held. Lying still it waits, and
  it always waits while she thinks, while you decide, and while a message is up.
- If the time she gave changes, she says so and gives the new one. If a plan
  would miss somebody's time, she says that before you agree.
- She speaks one event at a time, in order. Each line about the past is chosen
  from the event the rules recorded, not from the script of the night.
- Lying at a mark and starting again costs ten minutes, so stopping is not free.
- SELECT lists everybody aboard and waiting, where to and by when, and then her
  log: tools, choices, boardings and landings, last 32 entries.

## Memory

The save keeps two things about you. She offers the exception you have most
often used for a need like theirs, and she warns you about a berth that has turned you
away twice or more. Starting over clears both.

## Her lines

Every line she can say is in one table, `src/game/says.rs`. Each has the facts
it needs, the facts that rule it out, and a condition over the harbor that has to
hold when it is heard. The build turns the first two into the table that the
cartridge chooses from. The condition is for the tests. Where it can, it works
things out its own way: arrival times come from a spread over the chart minute
by minute, not from the routine that made the plan.

## Proof

`src/game/rules.rs` states the same rules in Rust.

- `tests/game_words.rs` plays whole watches, good and careless, on the authored
  nights and in weather nobody would write. It fails if a line is heard while
  its condition is false, if a time slips and she does not say so, if somebody
  lands late without a warning, if advice would help nobody, if anybody is left
  aboard at their own berth, or if a line is never heard at all. `FERRY_PLAYS`
  sets the number of watches. Nine false lines and choices are planted, and each
  has to be caught.
- `tests/game_rules.rs` runs the ARM routines on a processor model. It compares
  random orders, single minutes from any state, and whole nights, in state and
  word for word. It also feeds the validator guesses and known bad plans, which
  have to be refused.
- `tests/game_play.rs` lets a careless dispatcher loose on nine shifts in a full
  emulator core and compares the words on the screen with the table.
