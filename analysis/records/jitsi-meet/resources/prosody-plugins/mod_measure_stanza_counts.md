---
id: jitsi-meet:resources/prosody-plugins/mod_measure_stanza_counts.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_measure_stanza_counts.lua
lang: lua
loc: 32
kind: source
priority: 1
target: xmpp
subsystem: xmpp.observability
status: done
decision: port
risk: low
requirements: []
touchpoints: ["MUC presence", "stanzas in/out counters"]
rust_crates: [metrics]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
---

## Purpose

Counts every top-level message, presence, and IQ stanza in and out of Prosody, per session type and stanza kind. It exposes two labeled counter families `received` and `sent` (jitsi-meet:resources/prosody-plugins/mod_measure_stanza_counts.lua:1-14).

## In the system

It is a global module that hooks every session through `util.filters` (mod_measure_stanza_counts.lua:27-32). The domain mapper and allowners install their own stanza filters on the same `stanzas/in` and `stanzas/out` streams, so this module observes every stanza they see. It is the per-session counterpart of host-level Prosody metrics.

## Behavior notes

1. Counters carry labels `session_type` and `stanza_kind`; the family is created once at load (mod_measure_stanza_counts.lua:5-14).
2. Only stanzas without an `xmlns` attribute and with name `message`, `presence`, or `iq` count (mod_measure_stanza_counts.lua:16, 20-22).
3. Each filter passes the stanza through unchanged after counting; it never drops or rewrites (mod_measure_stanza_counts.lua:19-24).
4. Filters attach on every session at `stanzas/in` and `stanzas/out` through `filters.add_filter_hook` (mod_measure_stanza_counts.lua:27-32).

## Rust design

Port as a metrics layer in the `xmpp` crate stanza pipeline. Count on the same pass that runs routing filters: one `metrics` counter family `jitsi_stanzas{direction, session_type, kind}` incremented per stanza. The `metrics` crate stores per-label keys; reuse a fixed three-kind enum so label allocation is absent.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Count with a pre-resolved per-connection counter triple, not a label lookup | Removes one hash lookup per stanza | low | Checklist (docs/10-performance-playbook.md#5) item 1: the count runs per stanza, so zero per-stanza allocation matters at 10k clients (docs/10 gate M5). `metrics` local key handles resolve once per session |

## Tests and fixtures

No upstream spec exists (none under tests/prosody). Fixtures: one replayed session that asserts the in/out counts per kind match the stanza replay script totals.

## Open questions

none.
