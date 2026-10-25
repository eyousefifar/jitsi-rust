---
id: jitsi-meet:resources/prosody-plugins/mod_log_ringbuffer.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_log_ringbuffer.lua
lang: lua
loc: 124
kind: source
priority: 1
target: xmpp
subsystem: xmpp.observability
status: done
decision: drop
risk: low
requirements: []
touchpoints: ["Prosody log sink registry"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_debug_traceback.lua]]"
---
## Purpose

A custom Prosody log sink named `ringbuffer`. It keeps recent log lines in memory and writes them to a file when a configured OS signal or Prosody event fires. It is the post-mortem log capture for the server process (jitsi-meet:resources/prosody-plugins/mod_log_ringbuffer.lua:1-5).

## In the system

It is a vendored copy of the upstream `mod_log_ringbuffer` from prosody-modules (mod_log_ringbuffer.lua:4). It registers a sink type with the logging manager; no in-tree config enables it, so activation is a deployment choice (`unverified` for the docker images). `mod_debug_traceback` is the sibling dump-on-demand module; the two do not call each other (analysis record of mod_debug_traceback).

## Behavior notes

1. The sink is global (`module:set_global`) and registers with `loggingmanager.register_sink_type("ringbuffer", ...)` (jitsi-meet:resources/prosody-plugins/mod_log_ringbuffer.lua:5, 124).
2. Two buffer modes: a line queue when `lines = N` is configured, else a byte ring buffer with default size 100 KiB (mod_log_ringbuffer.lua:53-69).
3. The byte ring buffer discards oldest bytes to fit a new line; a line larger than the whole buffer keeps only its tail (mod_log_ringbuffer.lua:70-80).
4. The dump reads the buffer in 16 KiB chunks (`log_ringbuffer_chunk_size`) and appends to the target file with header and footer markers (mod_log_ringbuffer.lua:14, 81-92, 30-41).
5. Trigger is per sink config: an OS signal through `util.signal`, else a global Prosody event through `hook_global` (mod_log_ringbuffer.lua:112-116).
6. The default file name template is `{paths.data}/ringbuffer-logs-{pid}-{count}.log` with `{time}` renderable as `yyyymmdd` or `hhmmss` (mod_log_ringbuffer.lua:18-26, 43-51).
7. Each line is `timestamp\\tname\\tlevel\\tmessage` with `timestamps = false` disabling the prefix (mod_log_ringbuffer.lua:100-121).

## Rust design

Do not port this file. The `xmpp` crate uses `tracing`; the equivalent feature is a in-memory ring-buffer layer installed by a config flag, dumped on SIGUSR1 or an admin HTTP route. A `ringbuf` or fixed `VecDeque` of `String` lines behind a `Mutex` is enough; the dump task writes the file. This is operator tooling, not wire behavior.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the sink runs on log emit, not on the stanza or packet path. Cost is one string format and one push per log line. The Rust port must keep the lock free of async and cap the buffer so log storms cannot grow memory (fact 3 shows upstream caps bytes).

## Tests and fixtures

No upstream spec exists for this module (none found under tests/prosody). Decision: port with a small Rust unit test that writes lines, triggers a dump, and checks file content order.

## Open questions

1. Which production deployment configs enable the `ringbuffer` sink. Resolve by checking docker-jitsi-meet Prosody config templates. blocked: deployment survey: which configs enable the ringbuffer sink — docker-jitsi-meet template check
