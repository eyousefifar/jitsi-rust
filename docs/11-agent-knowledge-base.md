# 11 — Agent Knowledge Base: Record Format, Links, and Consumption

| Field | Value |
|---|---|
| Document | 11-agent-knowledge-base |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | `analysis/records/`, `analysis/indexes/`, the analysis loop, and future reimplementation agents |

## 1. Purpose

This document defines the knowledge base that agent loops write and later read. It supersedes the schema details of document 08 sections 4 and 6. The design goals, in order:

1. **Agent-writable.** A subagent with file read access and no prior context can produce a valid record in one pass.
2. **Agent-readable.** A reimplementation agent can rebuild one Rust module from records plus fixtures, with fewer than five source lookups into `reference/`.
3. **Machine-checkable.** A linter can verify format, links, and coverage without understanding content.
4. **Resumable.** Any agent can stop and resume from `worklist.json` + `STATE.md` without a handover.

## 2. Layout

```
analysis/
  ANCHOR.md            # mission. read first, every session.
  GOAL.md              # the loop procedure for analysis agents
  STATE.md             # run state + batch log
  TODO.md              # rendered view of the worklist
  worklist.json        # source of truth for file scope and status
  coverage.md          # status rollup (generated)
  records/
    <repo>/<path>.md   # one record per in-scope file
  indexes/
    by-target/<crate>.md   # records grouped by rust crate, dependency order
    by-requirement.md      # requirement -> records
    protocol-index.json    # protocol element -> records, fixtures
  fixtures/            # captured wire material (docs/08 section 8)
```

The `id` of a file is `repo:relative/path`. Record paths mirror it: `analysis/records/<repo>/<relative-path>.md`. Records exist only for items in `worklist.json`. Files in `mode: crate` or `mode: exclude` repos get no records; they get one research note each, listed in `worklist.json` under `crate_level_notes`.

## 3. Record format

One record per file. Markdown with a YAML frontmatter block. Size budget: 60 lines for files under 150 loc, 150 lines for larger files. Write deeper material into a `*-notes.md` file next to the record and link it.

```markdown
---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt
lang: kotlin
loc: 410
kind: source            # source | test | config
priority: 0             # from worklist
target: bridge          # bridge | focus | xmpp | protocol | recorder | sip | shared | client
subsystem: media.pipeline
status: done            # todo | doing | done | blocked
decision: port          # port | adapt | replace | drop | reference
risk: medium            # low | medium | high
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP, SRTP, transport-cc]      # protocol elements (docs/04 names)
rust_crates: [tokio, bytes, str0m]
perf_items: 3           # count of accepted opportunities in the table below
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/TransceiverTest.kt"]
fixtures_needed: ["rtp/"]
links: ["[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"]
---

## Purpose
What this file does. Two to four sentences. Writing-guide rules apply.

## In the system
Who constructs and calls this type. What invariants it owns. Cite constructors and callers by path.

## Behavior notes
Numbered facts. Each fact cites a line range. Facts without a citation are marked `unverified`.

## Rust design
The port design: types, ownership, async model, error handling. Name crates from docs/07 section 3. Name what changes and why the change is safe.

## Performance opportunities
| Idea | Expected gain | Risk | First-principles reason |
Rows follow docs/10 section 5. Write "none applies" with a reason if empty.

## Tests and fixtures
Which upstream tests to port. Which fixtures must exist before the port passes.

## Open questions
Unresolved points. Each one names what would resolve it.
```

### 3.1 Field rules

1. `id`, `repo`, `path`, `lang`, `loc`, `kind`, `priority`, `target`, `status` must equal the `worklist.json` entry. The linter rejects mismatches.
2. `decision: port` requires `tests_to_port` to be non-empty, or a written reason in `Tests and fixtures`.
3. `decision: drop` or `replace` requires a one-paragraph reason in `Rust design`.
4. `risk: high` requires at least one fixture or one test in `Tests and fixtures`.
5. `requirements` must reference IDs that exist in documents 02 to 07. The linter checks the prefix and a registry file.

## 4. Linking rules

| Link type | Syntax | Meaning |
|---|---|---|
| Record link | `[[repo:relative/path]]` | Points at another record (or the source file if no record exists). Renders as a relative path by the index builder. |
| Requirement | `[R-xx-nnn]` | Points at the requirement registries in docs 02 to 07. |
| Protocol element | backtick-quoted element name plus namespace | e.g. `` `conference-modify@jitsi:colibri2` ``. The protocol index aggregates these. |
| Doc anchor | `docs/NN-file.md#section` | For patterns, e.g. `docs/09-rustdesk-transport-lessons.md#3.2`. |
| Upstream line cite | `repo:path:start-end` inside prose | Every behavior fact cites lines like this. |

Rules:

1. Link forward and backward. If file A calls file B, both records link each other. One-directional links are a review failure.
2. Do not link to whole directories. Link to files.
3. Never invent a path. The linter resolves every link against manifests and `reference/`. Unresolvable links fail review.

## 5. Writing rules for agents

1. Obey the writing guide (docs/00). Short sentences, active voice, no ambiguity.
2. Read the file completely before writing. Then read its three most important collaborators (callers or callees). Grep for usages instead of guessing.
3. Cite lines for every behavior claim. Mark `unverified` when you did not confirm something.
4. Time-box research per file: 15 minutes for P2/P3, 30 for P0/P1. A record with a full `Open questions` section is better than an overdue perfect record. `Open questions` are fuel for a second pass.
5. Never modify files under `reference/`. It is read-only.
6. One record per file. Batch records for tiny files of the same package into one pass, but keep one file each.
7. After writing records for a batch, update `worklist.json` statuses (set `done`), append one line to the `STATE.md` batch log, and regenerate indexes.

## 6. Definition of done for a record

A record is `done` when:

1. The frontmatter is complete and matches the worklist.
2. Every section exists and is non-empty (except `Open questions`, which may say "none").
3. Every behavior fact cites lines.
4. Every accepted performance opportunity answers the docs/10 section 5 checklist or says "none applies".
5. Links resolve both directions.
6. A second agent (the reviewer) has checked items 1 to 5 and found no violations.

## 7. How reimplementation agents consume this corpus

The port loop (M1 onward) works per Rust module, not per file:

1. Read `analysis/ANCHOR.md`. Read `docs/07-rust-port-architecture.md` for the crate map.
2. Open `analysis/indexes/by-target/<crate>.md`. It lists records in dependency order: `protocol` models first, transport next, control last.
3. For one module: read its records top-down. Each record's `Rust design` gives the types; `Performance opportunities` gives the constraints; `Tests and fixtures` gives the acceptance checks.
4. Look into `reference/` only when a record's `Open questions` blocks you. Resolve the question, update the record, then continue.
5. Write the Rust code. Port the listed tests. Build the listed fixtures first (docs/08 section 8).
6. Verify every `[R-xx-nnn]` in the module's records is covered by a test or a fixture. Record coverage in the module's PR description.
7. A module is complete when its records' `tests_to_port` pass in Rust and its requirements have coverage.

This is why record quality matters: the reimplementation agent trusts `Rust design` and `Tests and fixtures` instead of re-reading upstream code.

## 8. Index generation

`tools/build_indexes.py` (part of the loop, runs after each batch) reads `worklist.json` + `records/` and writes:

1. `indexes/by-target/<crate>.md` — records sorted by (subsystem, priority, path), with status markers and `links` counts. Dependency order comes from the record `links` graph: records that are linked-as-dependency sort first.
2. `indexes/by-requirement.md` — for each requirement ID, the records that reference it, and a coverage flag.
3. `indexes/protocol-index.json` — for each touchpoint element, record IDs and fixture paths (docs/08 section 7).

The linter (same tool, `--lint` mode) enforces sections 3.1, 4, and 6.

## Sources

- docs/00 (writing rules), 02-07 (requirements), 08 (system design, fixtures), 09 (RustDesk patterns), 10 (performance checklist).
- `analysis/GOAL.md` (the loop that produces records at scale).
