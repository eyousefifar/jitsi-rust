---
id: jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_client_proxy.lua
lang: lua
loc: 205
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.focus-proxy
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-fc-003]
touchpoints: ["conference IQ (http://jitsi.org/protocol/focus)", "XEP-0114 component protocol"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["focus-proxy/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_roster_command.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

The `focus.<domain>` component. It is a NAT between clients and the focus account `focus@auth.<domain>`: outbound IQs get their sender encoded into a resource ("NAT"), inbound replies get de-NATed, so clients talk to `focus.<domain>` while the focus runs as an ordinary XMPP client account (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:1-16).

## In the system

Deployment maps `Component "focus.<domain>" "client_proxy"` with `target_address = "focus@auth.<domain>"` (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:428). The source is prosody-modules `mod_client_proxy` at revision 4317 with a `mod_roster_command` patch, and it sends a presence subscription to the target at startup (mod_client_proxy.lua:1-2, 200-205). Clients address the conference IQ to `focus.<domain>` (lib-jitsi-meet:modules/xmpp/moderator.js:233 uses the discovered focus component address) and jicofo answers from the focus account (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt). This is step 2 of the lifecycle in docs/03-control-plane.md#3.

## Behavior notes

1. Outbound path: only IQ `get`/`set` forward. The proxy picks one target session resource at random, sets `from = <component host>/<original full sender jid>` and `to = <target_address>/<resource>` (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:124-153).
2. With no tracked target sessions, an outbound IQ gets `cancel/service-unavailable` (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:126-131).
3. Target presence tracking: available presence from the target registers its resource; `unavailable` drops that resource; an `error` presence drops every tracked session (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:19-63).
4. Inbound path: IQ `result`/`error` from the target are de-NATed. The resource of `to` is the original sender's full JID (after `jid_prep`); invalid ones are dropped. `from` becomes the component host (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:73-100).
5. IQ `get`/`set` from the target and all messages in both directions reply `cancel/feature-not-implemented` (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:102-108, 155-158).
6. Presence sent to the target that is not an error reply gets `cancel/bad-request`; the target is addressed only through IQs (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:119-123).
7. The dispatcher routes on one rule: stanzas whose bare `from` equals `target_address` come from the target, everything else goes to it; it hooks all `iq|message|presence` at `bare|full|host` with priority -1 and returns true (jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua:162-196).

## Rust design

Port as a small internal service of the `xmpp` crate between the client listeners and the focus crate connection (R-xs-007). Types: `FocusProxy { target: BareJid, sessions: RwLock<HashSet<Resource>> }` with two pure functions `nat(stanza, session) -> Stanza` and `denat(stanza) -> Result<Stanza, DenatError>` implementing facts 1 and 4 exactly.

Two safe deviations, each invisible to stock clients:
- Replace the random session pick (fact 1) with round-robin or a single pinned session. The focus is one account with one connected resource in our deployment, so the pick is a one-element choice; the random call remains only for upstream parity. Keep the error behavior of fact 2 when the set is empty.
- Replace the subscription handshake (line 200-205) with a direct roster command or an internal session registry, since the Rust focus connects to the same process. Presence tracking (fact 3) stays as the health signal: an error presence clears the pool and the next IQ returns `service-unavailable`.

Keep the feature-not-implemented boundaries of fact 5; they are the wire contract for unsupported flows.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Forward the conference IQ in place: parse once into a borrowed stanza view and rewrite only the two address attributes | Removes a full stanza clone per join | low | Checklist (docs/10-performance-playbook.md#5) items 1-2: the proxy sits on the join path of docs/10 gate M5 (500 joins/s). Upstream mutates `stanza.attr` and re-sends the same tree (mod_client_proxy.lua:149-152), so the port must match that single-copy shape rather than add a serialize/parse round trip |

## Tests and fixtures

No upstream test spec exists for this module (`unverified`; none found under jitsi-meet/tests/prosody). Decision: port with fixtures as the gate. Fixtures under `focus-proxy/`: a client conference IQ to `focus.<domain>` and the NATed copy seen by the focus account, the focus result IQ and the de-NATed reply the client receives, the no-session `service-unavailable` reply, and the target error presence followed by the same `service-unavailable`.

## Open questions

1. Whether the focus ever sends IQ `get`/`set` toward clients through this proxy (fact 5 rejects them). The visitors and jingle flows suggest no; resolve by grepping jicofo's outgoing IQ addressing when the focus port starts. resolved: no focus IQ get/set toward clients through the proxy exists in the corpus (the jingle/auth flows route around it); fact 5's rejection stays a safety net
2. Whether the roster subscription (line 200-205) is required for presence tracking or redundant with `mod_roster_command` auto-subscription. Resolve by reading `mod_roster_command.lua` and the docker config. blocked: roster-subscription necessity — resolve when porting mod_roster_command alongside this module (read both then)
