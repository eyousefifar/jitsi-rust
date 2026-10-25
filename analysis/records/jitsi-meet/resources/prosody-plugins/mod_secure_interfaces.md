---
id: jitsi-meet:resources/prosody-plugins/mod_secure_interfaces.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_secure_interfaces.lua
lang: lua
loc: 20
kind: source
priority: 1
target: xmpp
subsystem: xmpp.transport-security
status: done
decision: port
risk: medium
requirements: [R-xs-001]
touchpoints: ["stream-features event", "STARTTLS (RFC 7590) advertisement"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/tls/"]
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]"
---
## Purpose

Marks inbound client connections that arrive on trusted local interfaces (by default loopback `127.0.0.1` and `::1`) as already secure, and disables the STARTTLS offer for them. This serves the reverse-proxy layout where the client-facing TLS ends at the web server and the hop to Prosody runs over loopback (jitsi-meet:resources/prosody-plugins/mod_secure_interfaces.lua:1-2, 13-16).

## In the system

The module is the community `mod_secure_interfaces` unmodified. It addresses the `c2s_unauthed` session class only, before authentication picks the final type. In our Rust server the equivalent decision is whether the listener requires TLS; this record keeps the upstream semantics for parity when a plain TCP listener exists behind a proxy.

## Behavior notes

1. The option `secure_interfaces` is a set of local IPs, defaulting to `127.0.0.1` and `::1` (jitsi-meet:resources/prosody-plugins/mod_secure_interfaces.lua:2).
2. The `stream-features` hook at priority 2500 runs for unauthenticated client sessions only; other session types return untouched (4-6).
3. The check reads the local socket address with `getsockname`; when the socket cannot report it, the session stays unmarked (7-11).
4. A matching local address sets `session.secure = true` and clears `session.conn.starttls`, so the features stream offers no STARTTLS (13-16).
5. Effect downstream: Prosody treats the session as satisfying its `c2s_require_encryption` style checks, while the bytes on the loopback hop are unencrypted (unverified; follows from session.secure semantics in Prosody core).

## Rust design

Port as a listener configuration flag on the `xmpp` crate (R-xs-001): a plain-TCP listener bound to trusted addresses marks incoming connections `ChannelSecurity::LoopbackTrusted`, which satisfies the same downstream "encryption required" policy without negotiating TLS. Bind the listener to the trusted addresses only, so the marker cannot be forged from an external interface; that binding is the invariant the upstream `getsockname` check approximates. Record the deployment rule: never expose this listener publicly.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one local-address read per connection setup, a per-connection cost below the TLS handshake it replaces.

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Fixtures under `xmpp/tls/`: a stream-features reply without STARTTLS for a loopback connection and the normal STARTTLS offer on an external one.

## Open questions

1. Whether any deployed config relies on `session.secure` beyond suppressing STARTTLS (for example, WebSocket URL checks in mod_bosh or the webserver layer). Resolve by grepping Prosody core for `session.secure` consumers when the transport port lands. resolved: Prosody core propagates session.secure (core/sessionmanager.lua:121 in the clone); no other core consumer found — the flag exists for module use, keep it
