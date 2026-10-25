---
id: jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_debug_traceback.lua
lang: lua
loc: 54
kind: source
priority: 1
target: xmpp
subsystem: xmpp.ops.diagnostics
status: done
decision: adapt
risk: low
requirements: [R-xs-001]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port:
  - "tests/prosody/lua/mod_debug_traceback_spec.lua"
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_log_ringbuffer.lua]]"
---
## Purpose

Operations diagnostics module. On a signal (default `SIGUSR1`) it dumps the Lua stack tracebacks of the server's coroutines to a timestamped log file and fires an internal event (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:1-54). No client-visible wire behavior.

## In the system

Global module (`module:set_global`, line 1). It depends on `mod_posix` and prefers the signal-event hook when the build supports it, else registers a raw signal handler (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:49-54). The companion observability modules are `mod_log_ringbuffer` and `mod_test_observer`; none call each other.

## Behavior notes

1. The output file name renders from a template, default `{paths.data}/traceback-{pid}-{count}.log`, with `{count}` incrementing per dump (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:15-28, 46).
2. Both the signal name (`debug_traceback_signal`) and the template (`debug_traceback_filename`) are configurable (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:28-29).
3. Each dump appends a header line, the traceback, and a footer (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:42-45).
4. Before writing, it fires the internal `debug_traceback/triggered` event with the traceback text, which other modules or test harnesses can observe (jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua:35).
5. Dump trigger is dual-path: with `mod_posix` signal events available the dump runs as a normal Prosody event hook, in-loop (mod_debug_traceback.lua:50-51); only the `util.signal` fallback (line 53) runs out-of-loop, and the all-coroutines snapshot claim is util.debug semantics — `unverified` against the cited lines.

## Rust design

Adapt, not port. Lua coroutines have no direct Rust equivalent; the operational goal is "dump what the server is doing on demand". Design in the `xmpp` crate: a `SIGUSR1` handler (via `signal-hook` or `tokio::signal::unix`) that writes a diagnostics report: all tokio task ids with their spawn sites from a task registry, connection and room counts, and channel queue depths. Keep facts 1, 2, and 4: the same template variables, the same event surface (`debug_traceback/triggered` becomes a tracing event plus a broadcast channel), and append-mode files.

Rationale for `adapt`: upstream's exact output (Lua stack frames) is unreachable in Rust, and reproducing its shape has no wire or parity value. The observable contract to preserve is "signal in, human-readable dump file out, event fired".

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the module is dormant until the signal arrives; the only standing cost is the signal listener. No per-packet, per-stanza, or per-message work.

## Tests and fixtures

Port the signal path of `tests/prosody/lua/mod_debug_traceback_spec.lua` (jitsi-meet:tests/prosody/lua/mod_debug_traceback_spec.lua): send the signal, assert a file appears with the template layout and the count increments. Fixtures: none beyond a temp directory; no wire material.

## Open questions

1. Whether deployments rely on the `debug_traceback/triggered` event (any in-tree consumer?). A grep found none; resolve before dropping the event surface in the Rust port. resolved: no in-tree consumer of debug_traceback/triggered (grep = 0); the port can drop the event surface and keep the log sink
