# The crew agent

Wren is the mate of the night ferry. She is an agent in the plain sense: she
reads the harbor, uses a small set of tools, proposes a plan, acts when you say
yes, watches what happens and turns or stops when it changes.

Her policy is a set of written rules in ARM assembly. It is not a learned
model, it does not write its own sentences, and nothing here claims otherwise.
Everything runs on the console.

## The order

You give her a berth, a reason and an exception.

| Part | Choices |
| --- | --- |
| Berth | seven places on the chart |
| Reason | for the doctor, for the train, to get home, for the cargo |
| Exception | none, unless the tide shuts it, unless fog shuts it, unless it is taken |

The reason decides which other berths would do as well. It has to be true: if
somebody is aboard or waiting at the berth, one of them has to need it. The slip
opens on the reason of somebody aboard for that berth, then of somebody waiting
there, then "to get home", so an honest order takes no extra presses. The
exception is leave: without it she never turns to another berth, she asks.

## Who may land

One rule, for a direct order and for a turn by leave. People may land at the
berth on their card, or at any other berth that serves their need, unless the
card says "nowhere else". East Pier is kept for the medic. Cargo may use it only
while Town Quay is under water. Each card's second line is written from the rule
by the build, and a test compares every card with every berth, dry and flooded.

Landing at the berth on the card, or by leave that you gave before the trouble,
is worth full points. Another berth chosen without leave, or a late landing, is
worth less. When somebody stays aboard or cannot come aboard, she says who and
why. The ferry carries two.

## The interface

The agent and the game share one block of memory. The policy reads five words
and writes five words.

| Asks | Meaning |
| --- | --- |
| `a_start`, `a_time` | where and when a new order takes hold |
| `a_place`, `a_why`, `a_unless` | the order |

| Answers | Meaning |
| --- | --- |
| `p_verdict` | 0 go, 1 divert, 2 hold, 3 refuse |
| `p_place` | where the ferry will go, or a berth that would do |
| `p_cause` | 0 none, 1 tide, 2 fog, 3 taken, 4 kept for the medic, 5 already there, 6 nobody here needs that |
| `p_eta`, `p_wait` | minute of arrival, minutes to hold |

`crew_policy` in `asm/game/crew.s` is the policy. `crew_validate` checks any
answer against the harbor rules. An answer that breaks a rule becomes a
refusal. The arrival time is always worked out again by the harbor. So another
policy can be put behind the same ten words without being trusted.

## The tools

| Tool | Reads |
| --- | --- |
| `crew_level` | the tide table for a minute |
| `crew_route` | the channel chart: earliest arrival over tide, fog and light |
| `crew_check` | the berth book and every harbor rule |

There are no others. None of them moves the ferry. Only `accept_plan` does, and
it is called from your A button, or by an order you already accepted.

## What she does with an order

1. Check that the reason is true of somebody. If it is not, refuse and say so.
   Ask the harbor if the berth is open for it.
2. If it is, go. If you gave leave for fog and the berth is in fog, look for
   another first.
3. If it is not, and the trouble is the one you gave leave for, divert to the
   quickest berth that serves the same reason.
4. If the trouble is the tide, look ahead 90 minutes for water and offer to
   hold.
5. Otherwise refuse, say what is in the way, and name a berth that would do if
   you gave leave.

She asks the same question again at every mark on the way. A change may turn
her, hold her or stop her, and each is reported and written in the log.

## Bounds

- Each question looks at 14 channels and 7 berths and at most 10 tide steps.
- B stops her while she works, refuses a plan, and under way tells her to lie
  at the next mark.
- The clock waits while she thinks, while you decide, and while a message is up.
- She speaks one event at a time, in order. Each line about the past is chosen
  from the event the rules recorded, not from the script of the night.
- Lying at a mark and starting again costs ten minutes, so stopping is not free.
- SELECT lists everybody aboard and waiting, where to and by when, and then her
  log: tools, choices, boardings and landings, last 32 entries.

## Memory

The save keeps two things about you. She offers the exception you have most
often used with a reason, and she warns you about a berth that has turned you
away twice or more. Starting over clears both.

## Proof

`src/game/rules.rs` states the same rules in Rust. `tests/game_rules.rs` runs
the ARM routines on a processor model and compares thousands of random orders
and 160 random nights. It also feeds the validator guesses and known bad plans,
which have to be refused.

`tests/game_play.rs` lets a careless dispatcher loose on nine shifts, early, late
and out of order, and compares every line she says with the record kept by the
Rust rules.
