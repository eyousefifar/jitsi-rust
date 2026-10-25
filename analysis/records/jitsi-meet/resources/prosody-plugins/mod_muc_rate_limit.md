---
id: jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_rate_limit.lua
lang: lua
loc: 273
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.rate-limit
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-024]
touchpoints: ["MUC occupant presence", "muc-occupant-left event"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_rate_limit_spec.js"]
fixtures_needed: ["muc/rate-limit/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_limit_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Per-room join and leave throttling for MUC components. It prevents presence storms in large meetings by holding excess join and leave presences in bounded FIFO queues and replaying them at the configured rate with 1-second recurring timers (jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua:1-6).

## In the system

The join hook runs at priority 9, after `mod_muc_max_occupants` at 10 and before the meeting-id jicofo lock at 8 (jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua:191-193; mod_muc_max_occupants.lua:71; mod_muc_meeting_id.lua:168 comment "just after the rate limit"). Queued replays go through `room:handle_normal_presence`, so all later hooks run again on the replay pass. Metrics publish under `/mod_muc_rate_limit/*` (51-62). Queued joins arrive with the delayed join already withheld from peers; the room's own roster state changes only when the replay runs.

## Behavior notes

1. Config: `muc_rate_joins` (default 3) and `muc_rate_leaves` (default 5) are events per second per room. The presence queue binds at 1000 entries (jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua:43-47).
2. Each room lazily owns a join token bucket (`util.throttle`, 1-second window) and a leave bucket (124-130, 207-214).
3. A throttled join pushes the event and stops processing (return true). The first queued event per room bumps the `rooms_with_queue` stat (130-140).
4. Replayed stanzas carry a `delayed_join_skip` flag that the hook clears on the replay pass, so a replay never re-queues itself (118-122, 156-158).
5. One timer per room starts on the first throttle miss. Each tick pops up to `rate` events and replays them through `room:handle_normal_presence`; events whose connection closed while queued are skipped (142-164). The timer returns 1 to reschedule while the queue holds events, and clears `join_rate_queue_timer` when empty (105-109, 161-163).
6. A timer error is caught with `pcall`, bumps `errors_processing_queue`, and reschedules so the queue survives (149-176).
7. While a join timer is active, even throttle-passing joins are queued to preserve FIFO ordering. If that queue is full the event proceeds anyway; upstream accepts re-ordering over loss (183-188). The initial overflow path behaves the same: a full queue logs and lets the join continue (137-140).
8. `muc-room-destroyed` at priority 1 marks both queues `empty = true` so in-flight timers skip a destroyed room (196-203).
9. A throttled leave first saves `event.orig_role`, sets `occupant.role = nil`, and calls `room:save_occupant(occupant)`, removing the occupant from the roster at once so in-progress joins are not blocked. The peer-facing unavailable presence is deferred (219-231).
10. The leave timer replays each event as `room:publicise_occupant_status(occupant, <muc#user x>, nil, nil, nil, orig_role)` followed by a `muc-occupant-left` event fire, then clears the timer when the queue empties (237-256).
11. Queue metrics: `longest_queue` (distribution), `rooms_with_queue`, `full_queue`, `errors_processing_queue` (50-62, 65, 74-86). Leave queues do not feed the longest-queue stat (222).

## Rust design

Port as a MUC presence admission stage in the `xmpp` crate (R-xs-010, R-xs-011, R-xs-024). Types: `PresenceThrottle { bucket: TokenBucket, queue: VecDeque<QueuedPresence>, timer_active: bool }` per room, with a shared `JoinGate`/`LeaveGate` enum. The replay task is a per-room `tokio::time::interval` tick of 1 second that drains up to `rate` items and calls the normal presence path; room destruction cancels the task (facts 5, 8). The overflow decision of fact 7 stays: full queue means pass-through with a metric, never a drop.

The leave fast-path of fact 9 (roster removal now, broadcast later) becomes explicit state: remove the occupant immediately, park a `DeferredLeave { occupant, orig_role, origin }` in the queue. The replay emits the unavailable presence with the saved role and fires the typed `OccupantLeft` event. Port the four metrics with the same names.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drive all room replay timers from one shared tick driver instead of one task per room | Bounded task count under the docs/10 gate M5 join storm (500 joins/s, 10k clients); one wakeup per second per active room, not per room forever | low | Checklist (docs/10-performance-playbook.md#5) item 5: at 10x scale the first thing that breaks is one live 1-second task per room with a queue. A single wheel over active queues keeps the same FIFO and rate semantics |

## Tests and fixtures

Port `tests/prosody/mod_muc_rate_limit_spec.js` (jitsi-meet:tests/prosody/mod_muc_rate_limit_spec.js). Fixtures under `muc/rate-limit/`: a burst of 10 joins into one room showing the 3/s replay and FIFO order, a leave burst showing the roster-removal-then-broadcast split of fact 9, a room destroy with a pending queue, and a full-queue pass-through.

## Open questions

1. The exact Prosody hook priority of the leave hook (registered without a priority argument, so Prosody's default). Resolve from Prosody's hook dispatch when the port orders pre-leave gates. resolved: hooks registered without a priority argument run at Prosody's default priority (core/modulemanager.lua hook ordering in the clone) — cite at the pre-leave gate port
2. Whether the leave replay of fact 10 needs status code 110 for the leaving client itself. Resolve with a fixture capturing a throttled self-leave. blocked: status-110 on throttled self-leave — needs a fixture capturing a throttled leave
