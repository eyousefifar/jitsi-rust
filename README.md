<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/readme/light.svg">
    <img alt="jitsi-rust — A ground-up Rust port of the Jitsi stack: video bridge, focus, and XMPP." src="docs/assets/readme/dark.svg" width="100%">
  </picture>
</p>

**A ground-up Rust port of the Jitsi server stack** — the video bridge (SFU), the conference focus, and the XMPP server with its Jitsi behavioral plugins. The target is wire compatibility with stock Jitsi clients: web, `@jitsi/react-native-sdk`, and `lib-jitsi-meet`.

The project is **research- and contract-first**. Every upstream behaviour is inventoried, recorded, and given a fixture before a crate claims it.

## Status

Early, and honest about it. What exists today is `jitsi-protocol` (in `crates/protocol/`): typed models plus a byte-exact XML round-trip for the Colibri2 `conference-modify` IQ. `cargo test --workspace` runs four integration tests against that contract.

Milestones M0–M9 (from protocol through media, focus, XMPP, and conformance) are defined in [`docs/07-rust-port-architecture.md`](docs/07-rust-port-architecture.md). M2–M9 are not in progress yet.

## Why port it

- **One stack instead of three services.** Replace Jitsi Videobridge (Java), Jicofo (Java/Kotlin), and Prosody (Lua) with one Rust workspace and static binaries.
- **Predictable tail latency.** No GC pauses in the media path; explicit queues and budgets in every hot-path record.
- **Memory safety where parsers meet untrusted input.** XML, Jingle, Colibri2, and SCTP framing are the attack surface.
- **A conformance oracle.** Prosody and the Java components stay as the test oracle until each Rust module passes the same wire fixtures.

## Decisions on record

1. Full Rust stack, including the XMPP server (Prosody replacement). Prosody is the test oracle until each module passes conformance.
2. Full feature-parity target, tracked as the conformance matrix in [`docs/06-topology.md`](docs/06-topology.md).
3. Hybrid topology: P2P for 1:1, SFU for 3+, with upstream's switch rules.
4. Client strategy: stock Jitsi client stack plus Nitro Modules acceleration for React Native ([`docs/05-client-integration-rn.md`](docs/05-client-integration-rn.md)).
5. Media core: `str0m` first, isolated behind `bridge::transport` ([`docs/07-rust-port-architecture.md`](docs/07-rust-port-architecture.md)).

## Repository map

```
crates/protocol/    typed Colibri2/IQ models + byte-exact XML round-trip (first crate)
docs/               research and architecture set (start at docs/README.md)
analysis/           per-file analysis records, manifests, wire fixtures
tools/              inventory, index, and analysis tooling
reference/          upstream Jitsi clones (gitignored; fetch locally)
```

## Quickstart

```bash
cargo test --workspace
```

To regenerate the analysis corpus, fetch the upstream references listed in [`docs/01-ecosystem-overview.md`](docs/01-ecosystem-overview.md) into `reference/`, then:

```bash
python3 tools/inventory.py          # regenerate analysis/manifests/
```

## Documentation

The docs are written in ASD-STE100 Simplified Technical English. Start at [`docs/README.md`](docs/README.md).

| Doc | What it answers |
| --- | --- |
| [`01-ecosystem-overview.md`](docs/01-ecosystem-overview.md) | What exists upstream, sizes, licenses, what we port |
| [`02-media-plane.md`](docs/02-media-plane.md) | How one packet flows; what the Rust bridge must do |
| [`03-control-plane.md`](docs/03-control-plane.md) | Jicofo and Prosody behavior; the future focus and XMPP crates |
| [`04-protocol-reference.md`](docs/04-protocol-reference.md) | Wire reference: IQs, Colibri2, Jingle, bridge channel, profiles |
| [`06-topology.md`](docs/06-topology.md) | P2P vs SFU vs hybrid, parity matrix, test strategy |
| [`07-rust-port-architecture.md`](docs/07-rust-port-architecture.md) | Workspace layout, dependency choices, M0–M9 roadmap, risks |
| [`08-file-analysis-system.md`](docs/08-file-analysis-system.md) | How upstream files are traversed, recorded, and linked |
| [`11-agent-knowledge-base.md`](docs/11-agent-knowledge-base.md) | Record format and how reimplementation agents consume it |
| [`12-upstream-defect-ledger.md`](docs/12-upstream-defect-ledger.md) | Verified upstream defects and the port stance for each |

## License

MIT. See [`LICENSE`](LICENSE). Upstream Jitsi components are Apache-2.0; attribution is kept in the analysis records.
