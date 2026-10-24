# GOAL — Docs Completion & Port Readiness (Phase M0.9)

You are the orchestrator of the documentation-completion phase. The analysis loop is DONE: 1668/1668
records in `analysis/worklist.json` are `status: done`, lint-clean, committed (see `analysis/STATE.md`
batches 0-107 and `docs/12-upstream-defect-ledger.md`). Your job is to close everything the analysis
loop deferred, so that M1 (`crates/protocol`) can start against finished docs and real fixtures.
`analysis/ANCHOR.md` is the mission; never contradict it. Use subagents for parallelism.

## Done-so-far (do not redo)

- 1668 knowledge records, all sections, one per worklist file; ~25 `-notes.md` sidecars.
- `analysis/indexes/by-target/{bridge,client,focus,protocol,recorder,shared,sip,xmpp}.md` (dependency order).
- `analysis/indexes/protocol-index.json` (771 elements), `analysis/indexes/by-requirement.md`.
- `tools/build_indexes.py --lint` passes 1668/1668. `coverage.md` reports 100%.
- `docs/12-upstream-defect-ledger.md` consolidates 40 verified upstream defects with port stances.
- `analysis/DOC-UPDATE-FLAGS.json` lists 11 concrete docs/04(2,3) corrections with evidence.

## Phase 1 — Apply the doc-update pass (docs/00-12)

Apply every correction the analysis records proved, into the docs. Evidence lives in the cited records;
docs/04 is the main target. The authoritative flag list is `analysis/DOC-UPDATE-FLAGS.json` plus these
sweeps (grep the records, do not trust memory):

1. **docs/04 corrections** (each flag: edit the doc, cite the record that proved it):
   a. Fix `password equals the ICE pwd` (line ~105): colibri WS password is a random 24-char URL-safe
      string, constant per endpoint/relay lifetime, ICE-independent (ColibriWebSocketPassword.md).
   b. Rewrite the colibri2 `<endpoint>` attribute row (~line 63): shipped keys are `stats-id`,
      `muc-role`, `diarize` (+ inherited id/create/expire); `visitor`/`ready`/`ice-controlling` are NOT
      element attributes (visitor state travels as capability + vnode routing).
   c. Add missing wire elements, each with namespace, example, and the record link:
      `colibri-relay-ws` URL scheme + component; `ice-generation` transport-info attribute (jitsi
      extension, not in XEP-0166); `jitsi-participant-metadata` presence container +
      `jitsi_participant_e2ee.enabled/.idKey.<type>` dotted children; `XEP-0425` message-moderation
      element (fasten v0.2 / moderate v0.3); RTMP URL touchpoint; rayo `urn:xmpp:rayo:1` dial IQ;
      `<visitors focusjid='...'>` attribute (Smack round-trip drops it — flag for the Rust model).
   d. Extend the colibriClass catalog (line ~103) to the full 19-type set incl.
      `ReceiverAudioSubscriptionMessage`, `VideoTypeMessage`, `ReceiverVideoConstraintsMessage`,
      `SenderSourceConstraintsMessage`, `SyntheticSourceSendingChangeEvent` (BridgeChannelMessage.md).
   e. Annotate the dead packages (COIN, jingle-info, input-evt, thumbnail, vcardavatar, condesc,
      colibri1 JSON) as zero-consumer/dropped, with the record links.
2. **Requirement registries**: add transcription/translation requirement IDs to docs/03 (the jigasi
   transcription records carry `requirements: []` + a doc-gap comment). Re-run
   `python3 tools/build_indexes.py` after; fix any record requirements that now resolve.
3. **docs/02**: add the `jitsi_participant_codecList` case asymmetry and the visitor focusjid gap.
4. **docs/00**: no changes expected. **docs/05**: add the E2EE frame format summary (30-byte overhead,
   16-slot key ring) from Context.md. **docs/07**: confirm crate plan counts still match
   `coverage.md` (they do as of the audit).
5. Constraint: a doc change must cite the record(s) that proved it (`analysis/records/...` path inline).
   Never import new claims without a record.

Definition of done: every entry in `analysis/DOC-UPDATE-FLAGS.json` applied; a fresh grep for each
flagged string ("password equals the ICE pwd", "visitor/ready/ice-controlling", etc.) returns nothing;
docs/04 sections 3-6 name every element in `protocol-index.json`.

## Phase 2 — Fixture capture (unblocks every record's Tests section)

`analysis/fixtures/` has 5 `.gitkeep` stubs. Records reference **258 fixture families** (authoritative
list: grep `fixtures_needed:` across records, or `analysis/DOC-UPDATE-FLAGS.json` sibling to be
generated in Phase 1 step 0: run `tools/fixture_report.py` — write it first, ~40 lines, same pattern as
build_indexes.py).

Priority order (records are risk-ranked; risk:high fixtures first):

1. `colibri2/` — conference-modify create/transport-restart-refusal/error-responses (from
   ConferenceModifyIQTest.kt + Colibri2IQTest.java literals, already quoted in the records).
2. `jingle/` — session-initiate/accept/transport-info/source-add (from JingleOfferFactory + TPCUtils
   spec vectors already in the records).
3. `rtp/` — vp9-packets.hex (Vp9PacketTest.kt:90-780, 19 vectors), av1 DD hex (Av1DDPacketTest),
   rtx-packet.bin (RtxPacketTest 0xDEAD), red-audio, srtp samples (SrtpSample.kt golden bytes).
4. `xmpp/` — jid-cases.txt, colibri2-json-golden.json, presence-* series, conference-iq.xml.
5. `muc/` + `jibri/` + `sip/` + `webhooks/` + `config/` + the rest — many are literal XML/JSON blocks
   already embedded in records; extract them verbatim with a header comment naming the source record.

Rules: fixtures are text files with a 2-line provenance header (source file + record link). Binary
samples stay `.bin`/`.hex` with a sibling `.md` provenance note. Never invent a fixture: if the bytes
are not in the records or derivable from cited test code, leave the family listed in
`analysis/FIXTURE-TODO.md` with the blocking reason.

Definition of done: every `fixtures_needed` entry that is extractable from reference/ test code or
record literals exists under `analysis/fixtures/`; the remainder is listed in `analysis/FIXTURE-TODO.md`
with reasons; `tools/build_indexes.py` extended to report fixture coverage.

## Phase 3 — Open-questions & unverified resolution

711 records carry 683 open items; 484 records carry 611 `unverified` markers. Work in target order
(protocol, bridge, focus, then the rest):

1. Generate `analysis/OPEN-QUESTIONS.md` (write `tools/open_questions.py`, same pattern) grouping by
   target, with the answer where a later-wave record already resolved it (grep the corpus).
2. For each resolvable item: answer it IN the record (edit `Open questions` → move the resolution into
   `Behavior notes` with a citation, or mark `resolved: <record link>`), keeping the audit trail.
3. For each `unverified` marker in a risk:high or risk:medium record: verify against the source now
   (the file is in reference/), replace the marker with a real citation, or keep `unverified` with a
   one-line reason why it cannot be verified statically.
4. Definition of done: zero open items that are answerable from the corpus remain unanswered; every
   remaining one names its blocker (missing clone, needs wire capture, needs product call).

## Phase 4 — Consistency close-out

1. Re-run `python3 tools/build_indexes.py --lint` — 1668/1668 must pass.
2. Re-run the 5% spot check (sample across targets, verify lint + 3 citations each) — < 5% rejection.
3. Update `README.md`: analysis phase complete (1,668 records, 27 waves, corpus stats), next = M1.
4. Update `analysis/GOAL.md` header to point at the next phase (M1 crates/protocol per docs/07).
5. Commit each phase separately: `docs: doc-update pass (M0.9 phase 1)`, `fixtures: capture pass`,
   `analysis: open-questions resolution`, `docs: consistency close-out`.

## Failure handling

- A doc correction contradicts another doc: the record with line citations wins (GOAL analysis-loop
  §4.4 rule still applies); note the conflict in STATE.md.
- A fixture cannot be authored from the corpus: list in FIXTURE-TODO.md, never guess.
- An open question needs a wire capture or product call: keep it open with the blocker named.

## Completion criteria

1. `analysis/DOC-UPDATE-FLAGS.json` fully applied; docs/04 sections 3-6 == protocol-index.json keys.
2. `analysis/fixtures/` covers every extractable family; FIXTURE-TODO.md lists the rest with reasons.
3. `analysis/OPEN-QUESTIONS.md` shows zero answerable-but-unanswered items.
4. `unverified` markers reduced to those with named blockers; zero in risk:high records.
5. Lint 1668/1668; spot check < 5% rejection; STATE.md log updated per phase.
6. README.md + GOAL.md point at M1 as the next action.
