---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java
lang: java
loc: 376
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: replace
risk: medium
requirements: [R-fc-010]
touchpoints: []
rust_crates: [axum, tokio, tokio-rustls]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/rest-json/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java]]"
---
## Purpose

`AbstractJettyBundleActivator` starts and stops a Jetty HTTP(S) server inside OSGi. It builds one connector (plain HTTP or the hardened TLS set), mounts `/metrics` always, gives subclasses a hook for their servlets, and gates startup on a positive port (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java:125-147, 291-318).

## In the system

Two subclasses: `RESTBundleActivator` (prefix `org.jitsi.jigasi.rest`, adds `HandlerImpl` at `/*`) and `TranscriptServerBundleActivator` (prefix `org.jitsi.jigasi.transcription`, adds a static-file handler). Both are wired by `Main` (jigasi:src/main/java/org/jitsi/jigasi/Main.java:336-337). Config comes from `JettyBundleActivatorConfig` (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java:78, 98), an external jicoco-jetty class — its property names are `unverified`.

## Behavior notes

1. Startup gate: `willStart` returns true only when the configured port is > 0; otherwise the server never starts and a log line says so (AbstractJettyBundleActivator.java:323-338, 360-364). This is how `org.jitsi.jigasi.rest.jetty.port=0`-style configs disable the API.
2. TLS mode picks the TLS port, plain mode the plain port (AbstractJettyBundleActivator.java:169-179).
3. The TLS allowlist is explicit: TLSv1.2 and TLSv1.3, eight ECDHE/DHE GCM and ChaCha20 suites, renegotiation refused, optional mutual TLS via `needClientAuth` (AbstractJettyBundleActivator.java:217-234).
4. `/metrics` is registered on every instance before subclass servlets (AbstractJettyBundleActivator.java:299-301).
5. A subclass "extra" handler runs before the servlet context in a `Handler.Sequence` (AbstractJettyBundleActivator.java:304-315). `TranscriptServerBundleActivator` uses this slot for static files.
6. The static block mirrors the logger level of this class into the Jetty logging property (AbstractJettyBundleActivator.java:47-66). Pure JVM plumbing; nothing to port.
7. `doStop` stops the server and drops the reference; `stop` runs `willStop` first (AbstractJettyBundleActivator.java:154-162, 343-353).

## Rust design

Replace. OSGi activation and the Jetty server become the `sip` crate's startup: an `axum` `Router` assembled from the REST handlers plus a `/metrics` route, served by a `tokio` TCP listener; TLS via `tokio-rustls` with a `rustls` config restricted to TLS 1.2/1.3 and the eight named suites of fact 3, with `require-client-cert` mapped from `needClientAuth`. This is `replace` (docs/11 3.1 rule 3) because the class is 90% framework plumbing: the port keeps the observable contract — port gate (fact 1), `/metrics` always present (fact 4), extra static-file route before the JSON routes (fact 5), and the exact TLS profile (fact 3) since docker-jitsi-meet front-ends may rely on it. Bind host and port naming (`org.jitsi.jigasi.rest.jetty.*`) move into the `sip` config schema with the same keys for deployment parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One shared listener task; no per-request thread | Removes the Jetty thread pool (default 200 threads) | low | Checklist item 3: upstream allocates a pooled thread per connection; axum/tokio runs one task per connection with no pool sizing to tune |

Checklist (docs/10#5): request rate is scrape- and health-check driven; no per-message copies beyond body serialization; no locks (Jetty internals go away with the replacement). At 10x scrape rate, connection handling is the first cost and tokio amortizes it. No packet-path technique applies; this file never touches media bytes.

## Tests and fixtures

No upstream test boots `AbstractJettyBundleActivator` directly. Port-level acceptance: port 0 disables the server (fact 1); `/metrics` answers on both subclasses' servers (fact 4); TLS config parses and rejects a TLS 1.1 handshake (fact 3, needs one integration test with `rustls` client). Fixture `sip/rest-json/` pins response headers set here vs in handlers.

## Open questions

1. `JettyBundleActivatorConfig` property names and defaults (host key, TLS port key, keystore password key) are `unverified` — the class lives in jicoco-jetty, not `reference/`. Resolve from the jicoco GitHub source or a running jigasi's config dump before fixing the `sip` config schema. blocked: needs live capture or deployment survey — not statically answerable
2. Whether `needClientAuth=true` deployments exist in the wild (docker-jitsi-meet). `unverified`; check the docker templates in `reference/docker-jitsi-meet`. blocked: needs live capture or deployment survey — not statically answerable

## 