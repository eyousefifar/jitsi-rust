# jitsi-rust

A full Rust port of the Jitsi server stack: the video bridge (SFU), the conference focus, and the XMPP server with its Jitsi behavioral plugins. Wire-compatible with stock Jitsi clients (web, `@jitsi/react-native-sdk`, `lib-jitsi-meet`). Documentation set follows ASD-STE100 Simplified Technical English.

## Status

The code that exists is `jitsi-protocol` (workspace crate under `crates/protocol/`): typed models plus a byte-exact XML round-trip for the Colibri2 `conference-modify` IQ. M2–M9 are not in progress. See `docs/07-rust-port-architecture.md` for the milestone roadmap (M0 to M9).

## Directory map

| Path | Content |
|---|---|
| `docs/` | The research and architecture document set (00 to 08). Start at `docs/README.md`. |
| `analysis/` | Per-file analysis records, manifests, wire fixtures. |
| `tools/` | Inventory and analysis tooling. |
| `reference/` | Upstream Jitsi clones (gitignored; refresh with `git clone --depth 1`). |
| `crates/`, `apps/`, `tests/` | Rust workspace (created at M1). |

## Quick start

```sh
git clone --depth 1 https://github.com/jitsi/jitsi-videobridge reference/jitsi-videobridge   # + other repos, see docs/01
python3 tools/inventory.py          # regenerate analysis/manifests/
```

## Decisions on record

1. Full Rust stack, including the XMPP server (Prosody replacement). Prosody serves as the test oracle until each module passes conformance.
2. Full feature parity target, tracked as the conformance matrix in `docs/06-topology.md`.
3. Hybrid topology: P2P for 1:1, SFU for 3+, with upstream's switch rules.
4. Client strategy: stock Jitsi client stack plus Nitro Modules acceleration for React Native (`docs/05-client-integration-rn.md`).
5. Media core: str0m first, isolated behind `bridge::transport` (`docs/07-rust-port-architecture.md`).
