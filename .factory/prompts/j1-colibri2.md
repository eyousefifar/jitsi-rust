# J1 — Colibri2 protocol slice

Build one library crate that round-trips two existing fixtures. This is the code program for this repo. Do not start a videobridge, a focus, or an XMPP server.

## Create only these files

- `Cargo.toml` — workspace, member `crates/protocol`, resolver 2
- `crates/protocol/Cargo.toml` — package name `jitsi-protocol`, edition 2021, dependency `quick-xml` only
- `crates/protocol/src/lib.rs`
- `crates/protocol/src/colibri2.rs`
- `crates/protocol/tests/colibri2_iq.rs`
- `NOTICE` — one short paragraph: the fixture text is from the Jitsi project, Apache-2.0
- a status edit in `README.md`: the code that exists is `jitsi-protocol`; M2–M9 are not in progress

Do not add other crates. Do not edit `reference/`, `analysis/`, or `tools/`. Do not run `tools/fixture_report.py` or `tools/build_indexes.py`. Do not copy source from `reference/rustdesk` (AGPL) or `reference/xmpp-rs` (MPL). Reading the two fixtures and `reference/jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` is allowed.

## Fixtures

- `analysis/fixtures/colibri2/conference-modify-create.xml`
- `analysis/fixtures/colibri2/conference-modify-expire.xml`

Each file has HTML comment lines, then one XML line. That line is the Java `expectedXml` literal.

## Test rules

`crates/protocol/tests/colibri2_iq.rs` must:

1. Strip lines that are only `<!-- ... -->` comments.
2. Parse the remaining line into a typed model.
3. Serialize the model and require byte equality with that remaining line, including the redundant `xmlns='jitsi:colibri2'` on `<endpoint>`.
4. Parse the serialized bytes again and require the same model. A function that returns the file bytes without parsing fails this assert.

Cover the fields that appear: `id`, `type`, `meeting-id`, `name`, `create`, `expire`, endpoint `id` and `stats-id`, audio payload-type `name` / `clockrate` / `channels`, `transport` `ice-controlling`, empty `sctp`, `media-source` id and type, source `ssrc`, `force-mute` audio and video, `capability` name, `initial-last-n` value.

No Jingle test. No JSON catalog. No pretty-printer.

## Gate

```bash
cargo test -p jitsi-protocol --test colibri2_iq
```

`CARGO_BUILD_JOBS` is already set.

## Stop

Two failures of that command, then write `BLOCKED.md` with the compiler or test output and stop. Do not invent a third fixture. Do not weaken the byte compare.

## Done

Commit the crate, NOTICE, and the README status edit. Message: `j1: colibri2 round-trip of the two IQ fixtures`. Do not push. Do not stage `analysis/` or `reference/`.
