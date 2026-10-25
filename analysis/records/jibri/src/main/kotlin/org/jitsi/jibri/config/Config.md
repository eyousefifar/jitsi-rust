---
id: jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/config/Config.kt
lang: kt
loc: 46
kind: source
priority: 1
target: recorder
subsystem: recorder.config
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: [config, serde, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-config/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt]]"
---
## Purpose

Holds jibri's three configuration sources as global state: the new Typesafe/HOCON file, the legacy JSON file, and command-line arguments (jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt:24-46). Every `by config {}` property in jibri reads through one of these.

## In the system

`Config.configSource` is the default source for all new-style keys (`.from(Config.configSource)`); `Config.legacyConfigSource` is a parsed `JibriConfig` object used as a fallback source by old keys. Consumers span the whole tree, e.g. `MainConfig.jibriId` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:168-171), xmpp environments (Main.kt:138-146), `singleUseMode` (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:111-112), and `StatsConfig` (jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt:23-26). `Main` mutates two of them during startup: `commandLineArgs` (Main.kt:197) and `legacyConfigSource` (Main.kt:222-226); `configSource` is never reassigned.

## Behavior notes

1. `ConfigFromFile` loads the HOCON classpath/application config via `ConfigFactory.load()`; `configSource` starts as an alias to it (Config.kt:26-31).
2. The legacy source is not a file: it is a `JibriConfig` instance parsed from JSON, because the legacy JSON file allows comments and the new config library cannot parse them (Config.kt:33-38 comment; parsing at jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt:188-203).
3. `commandLineArgs` is a `MapConfigSource` with only two keys, `internal_http_port` and `http_api_port`, from the `--internal-http-port` and `--http-api-port` flags (Config.kt:44; Main.kt:175-204).
4. Fallback order is legacy first, new source second, at each property: e.g. `"JibriConfig::jibriId" { ... }` then `"jibri.id".from(Config.configSource)` (Main.kt:168-171; same shape at JibriManager.kt:111-112, StatsConfig.kt:23-26, Main.kt:138-145).
5. Sources are mutable global `var`s set once at startup, before any property resolves (Main.kt:197, 226).
6. A legacy config file that does not exist, or fails to parse, is skipped with a log line; startup continues without the legacy source (Main.kt:216-226).

## Rust design

Replace the three global vars with one `Settings` struct built once at startup and handed out as `Arc<Settings>`.

- Load order per key: CLI overrides, then the HOCON file (`config` crate), then the legacy JSON values (`serde_json` with comment stripping to match `ALLOW_COMMENTS`, JibriConfig.kt:190).
- Keep the exact key names of both schemes (`jibri.ffmpeg.command-linux-recording`, `jibri.stats.enable-stats-d`, and legacy `jibri_id`/`recording_directory`), so existing `/etc/jibri` configs keep working. This is the parity surface of the file.
- The decision is `adapt`, not `port`: the port removes the mutable global state and the metaconfig lazy-resolution machinery. Resolution moves to eager startup validation, which fails fast instead of throwing on first property access. No observable config semantics change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. This code runs once at startup. Checklist: no per-message work, no locks after construction, no syscalls after file reads.

## Tests and fixtures

No upstream unit test targets this file. Required fixtures (`jibri-config/`): a sample HOCON `jibri.conf` with the new keys, a legacy `jibri.json` with `//` comments, and one config exercising both sources for the same key to pin fallback order (fact 4).

## Open questions

1. Whether HOCON substitution or environment-variable overrides are used in docker-jitsi-meet deployments for these keys; resolve by grepping reference/docker-jitsi-meet when the recorder config module is written. blocked: grepping reference/docker-jitsi-meet when the recorder config module is written — not answerable statically in this pass

## 