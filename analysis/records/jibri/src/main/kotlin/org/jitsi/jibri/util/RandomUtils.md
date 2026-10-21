---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/RandomUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/RandomUtils.kt
lang: kt
loc: 21
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [rand]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
---

## Purpose

One helper: `randomAlphaNum(len)` produces a random lowercase-alphanumeric string. It randomizes the XMPP username jibri's browser uses, so several jibris can join one call.

## In the system

One caller: `JibriSelenium` builds the browser's `xmpp_username_override` as `"<username>-<randomAlphaNum(8)>"` when `xmppCredentials.randomizeUsername` is set (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:36, 371-375). The value lands in the browser's localStorage and becomes the XMPP resource the stock client registers with.

## Behavior notes

1. The charset is lowercase `a`-`z` plus digits `0`-`9`: 36 symbols, no uppercase (jibri:src/main/kotlin/org/jitsi/jibri/util/RandomUtils.kt:20).
2. `randomAlphaNum` picks `len` symbols with `kotlin.random.Random` and joins them (RandomUtils.kt:21). This generator is not cryptographically secure.
3. Length at the call site is fixed at 8 (JibriSelenium.kt:373). The purpose is uniqueness among jibri participants, not secrecy.
4. The output is client-visible: the XMPP username override is consumed by the stock jitsi-meet page, so charset and length are behavior (JibriSelenium.kt:375).

## Rust design

One function in the recorder crate: `fn random_alpha_num(len: usize) -> String` over `rand::thread_rng()` sampling a `const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789"`. Keep the charset and the 8-char call-site length exactly (fact 4). Using a stronger generator than upstream's is safe — the value only needs uniqueness — but record the choice: `rand`'s thread RNG satisfies it.

## Performance opportunities

None applies. 8 random draws once per recording start.

## Tests and fixtures

No upstream test exists. Reason `tests_to_port` is empty: cover the port with one property test asserting length and charset membership. The username override format is asserted through the JibriSelenium port's tests, not here.

## Open questions

none.
