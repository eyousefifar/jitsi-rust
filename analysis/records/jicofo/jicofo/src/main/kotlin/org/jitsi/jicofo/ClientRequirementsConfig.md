---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ClientRequirementsConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ClientRequirementsConfig.kt
lang: kt
loc: 152
kind: source
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: []
rust_crates: [config, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
---
## Purpose

Configuration for the client capabilities the focus requires participants to advertise: the base requirement list (in code), per-feature overrides (in config), and the enforcement switch (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ClientRequirementsConfig.kt:44-57).

## In the system

Singleton `ClientRequirementsConfig.config` (ClientRequirementsConfig.kt:128-129). Sole consumer: `ClientRequirementsHandler`, which checks each joining member's advertised features against `requirements` and notifies or skips endpoints (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt). `Features` supplies the feature vocabulary (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt).

## Behavior notes

1. A `ClientRequirement` is (feature, level, details?, url?); details and url are English text and a URL sent to the client (ClientRequirementsConfig.kt:30-37).
2. `enforce=false` downgrades hard-requirement misses: the endpoint is only logged, counted, and notified as if the requirement were soft (ClientRequirementsConfig.kt:52-57).
3. The effective `requirements` list is computed lazily: defaults overridden by config; a null or `"off"` level removes a requirement; a new feature name adds one; omitted details/url inherit the defaults; the result sorts by feature name (ClientRequirementsConfig.kt:72-91, 113-117).
4. `parseOverrides` logs and skips unknown feature names, non-object values, and invalid levels instead of failing startup (ClientRequirementsConfig.kt:93-123).
5. `defaultRequirements` is an empty list in code; deployments add entries by editing source, then adjust with config (ClientRequirementsConfig.kt:136-150).

## Rust design

A serde `ClientRequirementsConfig` parsed once at startup: `enabled`, `enforce`, and a `HashMap<String, Override>`. Build the effective list at startup (not lazily) and store it in application state as `Vec<ClientRequirement>` sorted by feature name. Keep the config keys and the tolerant parse-error behavior (log and skip) so existing deployment files work unchanged.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Computed once; the per-join check lives in ClientRequirementsHandler, not here (docs/10-performance-playbook.md#5). |

## Tests and fixtures

No direct upstream test; `ClientRequirementsHandlerTest` (jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt) covers the consumer and pins the merge semantics indirectly. decision: port with this written reason — add a unit test for the override merge (remove/replace/add, invalid entries skipped) when the config module lands.

## Open questions

1. Upstream ships `defaultRequirements = emptyList` — the feature is config-only until a deployment edits code. Confirm whether the Rust port should instead make the default list configurable (source-compatible behavior is "empty"). blocked: product call: keep upstream default (empty, code-only) vs making it configurable in Rust; source-compatible default is empty
