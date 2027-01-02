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
for Nell" or "I can reach
nowhere else that would do". The exception is leave.
Without it she never turns to another berth, she asks.

## Who may land

One rule, for a direct order and for a turn by leave. People may land at the
berth on their card, or at any other berth that serves their need, unless the
card says only that one will do. East Pier is kept for the medic. Cargo may use it only
while Town Quay is under water. Each card's second line is written from the rule
by the build, and a test compares every card with every berth, dry and flooded.

Whenever she lies at a berth, whoever belongs there lands, also after an order
is called off. Somebody for whom it would only do is asked about, once: you say
whether they get off. The person you named gets off without a question.

The berth on the card counts three, another that will do counts two, and late
counts one. A turn by leave counts three only if the berth shut after she sailed.
To order a berth that is shut already earns nothing extra. Nobody is put off
where they came aboard. When the person you named stays aboard, or somebody
cannot come aboard, she says who and why, once.

The ferry carries two. Whoever you sent her to fetch is seated first, and she
keeps a seat for them on the way. After that it is first come. If a voyage leaves
somebody on the quay, whether she goes to fetch or to land, she says whom before you
agree. That has to fit the panel, so it comes before smaller news: what else would
do, and, for somebody late, why she waits.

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
4. If the trouble is the tide or a ship in the berth, try every minute of the
   next 90 and offer to hold for the one that gets there first.
5. Otherwise refuse and say what is in the way. She names leave that would help
   only if it would change the plan and get that person ashore before one.

Before any of that is said, she looks at the landing. If the person could not land
at that berth at all, the answer is about that and not about the time: where they
came from, whom the berth is kept for, or the one place that will do. And when the
tide or a ship is in the way for longer than she would hold, she says when she could
be let in, or that it is not before one. Leave that she was given and did not need,
or could not use, gets a word too: "It is the tide. Say so, and Fort Isle would do".

She asks the same question again at every mark on the way. A change may turn
her, hold her or stop her, and each is reported and written in the log.

## Bounds

- Each question looks at 14 channels and 7 berths. To hold, she searches the
  chart again only for minutes when the tide opens or shuts something.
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

The save keeps four things. She offers the exception you have most often used for
a need like theirs. She warns you, once a watch, about a berth that has turned you
away twice or more. She knows how Mrs Lund and Old Brandt fared on the night of the
spring tide, and says so before the next watch and at the end. And it keeps how the
last trip went, on the rota or in open water, for each of the 16 people who turn up
in open water: in time at their own berth, in time at another, late or left behind,
and whether it was their usual kind of trip. When one of them calls there, they have
something to say about it. Starting over clears all four.

The fourth used to hold only in time, late or left, so somebody set down at a hearth
was remembered as having caught the train. The check missed it, because its own log
had the same three kinds. It now keeps where, when and for what each of them landed,
and reads the words that are heard against that.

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
  aboard at their own berth, or if a line is never heard at all. An order has to
  be carried out as it was worded: the person she went to fetch comes aboard, and
  whoever she said would find no seat does not. Advice to wait has to name the
  best minute, and "nowhere else" has to be so. Watches come in pairs that share
  a log, and what people remember, and what is said of them as they land, has to be
  what happened. `FERRY_PLAYS` sets the number of watches. Twelve false lines and
  choices and four false memories are planted, and each has to be caught.
- `tests/game_rules.rs` runs the ARM routines on a processor model. It compares
  random orders, single minutes from any state, and whole nights, in state and
  word for word. It also feeds the validator guesses and known bad plans, which
  have to be refused. And it plays the 60 fixed habits of `src/game/habits.rs`.
- `tests/game_play.rs` lets a careless dispatcher loose on nine shifts in a full
  emulator core and compares the words on the screen with the table.
