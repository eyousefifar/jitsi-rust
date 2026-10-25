---
id: jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt
lang: kt
loc: 203
kind: source
priority: 1
target: recorder
subsystem: recorder.config
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [serde, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-config/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
---
## Purpose

Defines the legacy JSON configuration schema and the XMPP environment model: `XmppCredentials`, `XmppMuc`, `XmppEnvironmentConfig`, and the root `JibriConfig` (jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt:32-186). Also maps the same environment from HOCON for the new config source.

## In the system

`Main` loads the legacy file with `loadConfigFromFile` and stores the result as `Config.legacyConfigSource` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:222-226). `Main` resolves `xmppEnvironments` from either source and builds a single `XmppApi` taking the whole environment list (Main.kt:149-153); the per-environment MUC clients are created inside `XmppApi.start`. `jibriId`, `singleUseMode`, and `enableStatsD` come from here via fallback properties (Main.kt:168-171; jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:111-112; jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt:23-26). `XmppEnvironmentConfig` fields drive `XmppApi` connections and the health `EnvironmentContext` name (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:527-528).

## Behavior notes

1. `XmppCredentials`: `domain`, optional `port`, `username`, `password`, `randomizeUsername` (default false). Its `toString` redacts the password (JibriConfig.kt:32-40).
2. HOCON mapping for credentials: `port` and `randomize-username` are optional; the rest are required paths (JibriConfig.kt:42-48).
3. `XmppEnvironmentConfig` fields and their JSON keys (JibriConfig.kt:63-133): `name`; `xmpp_server_hosts` -> hosts list; `xmpp_domain` -> domain; `baseUrl` optional; `control_login` -> `XmppCredentials`; `control_muc` -> `XmppMuc`; `sip_control_muc` optional; `call_login` -> `XmppCredentials`; `room_jid_domain_string_to_strip_from_start`; `usage_timeout` in minutes, 0 means unlimited; `always_trust_certs` default true; `security_mode` optional Smack enum.
4. HOCON mapping details (JibriConfig.kt:135-160): `usage-timeout` is a duration converted to whole minutes; `sip-control-muc`, `base-url`, and `security-mode` are optional via `hasPath`.
5. Legacy root `JibriConfig` keys (JibriConfig.kt:162-186): `jibri_id`, `recording_directory`, `single_use_mode`, `enable_stats_d`, `finalize_recording_script_path`, `xmpp_environments`. All nullable; consumers use `!!` and rely on the fallback chain.
6. Parsing is strict (JibriConfig.kt:188-203): Jackson with `ALLOW_COMMENTS` (line 190). A missing required field, an unknown property, or a bad value type each log an error and return null; `Main` then runs without the legacy source (Main.kt:222-226).
7. Unknown-property strictness means old config files with stale keys are rejected wholesale, not ignored (JibriConfig.kt:197-200).
8. `XmppMuc` JSON key `room_name` differs from the HOCON path `room-name` (JibriConfig.kt:50-55, 57-61): the two schemes use different spellings throughout.

## Rust design

One serde module per scheme, shared value types.

- `#[derive(Deserialize)]` structs with `#[serde(rename)]` to the exact JSON keys of facts 3, 5, and 8. Use `#[serde(deny_unknown_fields)]` to reproduce strictness (fact 7) and `default` attributes for `always_trust_certs` and `randomizeUsername`.
- Comment support: strip `//` and `/* */` comments before `serde_json` parse, or use `json5`-style tolerant parsing; upstream only enables Jackson comment support (JibriConfig.kt:190).
- Parse errors return a typed error with the upstream's three categories (missing key, unknown key, bad format) and the same null-handling behavior in the loader ([jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt] record).
- `security_mode` maps the Smack enum; the exact accepted strings are unverified in this record (see Open questions).
- Keep `XmppCredentials` debug/display redaction of the password (fact 1); the detail reaches logs and IQs.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Config parses once at startup.

## Tests and fixtures

Reason tests_to_port is empty: no upstream unit test targets this file. Fixtures (`jibri-config/`): a full legacy `jibri.json` with comments covering every key of fact 5, a minimal one (missing required key -> reject), one with an unknown key -> reject, and the equivalent HOCON `jibri.api.xmpp.environments` block for fact 4. These lock the schema for the recorder crate.

## Open questions

1. The accepted `security-mode` strings come from Smack's `ConnectionConfiguration.SecurityMode` (`required`, `ifpossible`, `disabled`); exact serialization is unverified here. Resolve by grepping reference/jibri config examples or Smack sources when porting. blocked: grepping reference/jibri config examples or smack sources when porting — not answerable statically in this pass

## 