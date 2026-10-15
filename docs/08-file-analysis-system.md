# 08 — File Analysis System Design

| Field | Value |
|---|---|
| Document | 08-file-analysis-system |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | `tools/`, `analysis/`, and any automated traversal work |

> **Superseded in part.** The record schema, linking rules, and consumption workflow are now specified in `docs/11-agent-knowledge-base.md`, which wins on any conflict. The executable loop procedure lives in `analysis/GOAL.md`, and the mission anchor lives in `analysis/ANCHOR.md`. This document remains the authority for the overall system design, manifests, and fixtures.

## 1. Purpose

This document designs the system that traverses the upstream codebase and "thinks on each file". The system produces a complete, machine-checkable analysis corpus. The corpus drives the port: every port decision traces back to a file record. The project owner builds and runs this system; this document fixes its design.

## 2. Inputs and outputs

Inputs:

1. The clones in `reference/` (document 01 lists them).
2. The requirement IDs from documents 02 to 07.

Outputs (all under `analysis/`):

| Artifact | Path pattern | Machine or human |
|---|---|---|
| Per-repo manifest | `analysis/manifests/<repo>.json` | Machine |
| Per-file record | `analysis/records/<repo>/<relative-path>.md` | Human + machine |
| Protocol touchpoint index | `analysis/protocol-index.json` | Machine |
| Coverage report | `analysis/coverage.md` | Human |

## 3. Manifest schema (`analysis/manifests/<repo>.json`)

The tool `tools/inventory.py` generates manifests. One JSON object per repository:

```json
{
  "repo": "jitsi-videobridge",
  "commit": "<git sha of the clone>",
  "generated": "2026-10-15T12:00:00Z",
  "files": [
    {
      "path": "jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt",
      "lang": "kotlin",
      "loc": 412,
      "imports": ["org.jitsi.nlj.transform...", "..."],
      "declares": ["class Transceiver", "..."],
      "test_of": null
    }
  ]
}
```

Rules:

1. `imports` and `declares` come from text scans, not from a full compiler. The schema tolerates misses.
2. `test_of` links a test file to the source file it tests by naming convention.
3. The manifest is regenerable. Nothing hand-written goes into it.

## 4. Per-file record schema

One record per analyzed source file. Markdown with a YAML frontmatter block:

```markdown
---
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt
lang: kotlin
loc: 412
decision: port            # port | adapt | replace | drop
target: bridge/transport  # Rust crate/module that owns the ported logic
risk: high
requirements: [R-mx-006, R-mx-008]
touchpoints: [RTP, SRTP, transport-cc]
upstream_tests:
  - jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/TransceiverTest.kt
status: analyzed          # pending | analyzed | reviewed | ported
---

## Purpose
One paragraph, writing guide rules R1-R12.

## Key structures
Table: name, kind, fields, invariant.

## Behavior notes
Numbered facts with line citations.

## Port notes
What changes in Rust. What tests must exist before the port starts.

## Open questions
Anything unverified.
```

Rules:

1. [R-fa-001] A record must cite line numbers for every behavior claim. Claims without citations are `unverified` and must say so.
2. [R-fa-002] `decision: drop` requires a one-sentence reason.
3. [R-fa-003] `decision: port` requires `target` and `upstream_tests`.
4. [R-fa-004] Records follow the writing guide (document 00, section 7).
5. [R-fa-005] Record size budget: 60 lines for small files, 150 for large ones. Depth goes into linked notes under the same directory when needed.

## 5. Traversal order

Analyze dependency-first so later records can reference earlier ones:

1. `jitsi-xmpp-extensions` (protocol models; feeds `protocol` crate)
2. `jitsi-videobridge:rtp/` (packet model)
3. `jitsi-srtp`, `ice4j` (transport primitives; skim, crate-level records are enough)
4. `jitsi-videobridge:jitsi-media-transform/` (pipelines, codecs, BWE)
5. `jitsi-videobridge:jvb/` (conference, routing, cc, colibri2, websocket, rest)
6. `jicofo` (focus logic)
7. `jitsi-meet:resources/prosody-plugins/` (XMPP server behavioral layer)
8. `docker-jitsi-meet` config (deployment topology; few records)
9. `lib-jitsi-meet` (client half; read-only reference records, decision `adapt`)

The record count is roughly: jitsi-xmpp-extensions 233, videobridge 574, jicofo 228, plugins ~78, so about 1,100 records at full coverage. Crate-level and package-level records cover the leaf libraries.

## 6. Pipeline design

```
                 +------------+
reference/ ----->| inventory  |----> analysis/manifests/*.json
clones           | (tool)     |
                 +------------+
                        |
                        v  work list ordered by section 5
                 +------------+
                 | analyze    |    one record per file
                 | (agents)   |---> analysis/records/...
                 +------------+
                        |
                        v
                 +------------+
                 | review     |    checks R-fa-001..005, requirement IDs,
                 | (agents)   |    cross-references, coverage
                 +------------+
                        |
                        v
                 analysis/coverage.md + protocol-index.json
```

Rules for the analyze stage:

1. Batch files by package. Ten to twenty files per batch.
2. Each batch prompt carries: the file contents, the manifest entry, the requirement list from docs 02-04, and the record schema.
3. The reviewer stage re-reads records against the source. It rejects records with uncited claims.
4. Every run must be resumable. The work list skips files with `status: reviewed`.
5. Coverage report counts: records per repo, decisions distribution, open questions.

## 7. Protocol touchpoint index

`analysis/protocol-index.json` maps each protocol element (from document 04) to the records that reference it:

```json
{
  "conference-modify@jitsi:colibri2": {
    "records": ["jitsi-videobridge/...Colibri2ConferenceHandler.kt", "jicofo/...Colibri2Session.kt"],
    "requirements": ["R-mx-009", "R-fc-005"],
    "fixtures": ["analysis/fixtures/colibri2/create-1.xml"]
  }
}
```

This index is the port's completeness check: every element must own at least one record and one fixture before its milestone.

## 8. Fixtures

`analysis/fixtures/` holds captured wire material grouped by protocol:

| Directory | Content | Source |
|---|---|---|
| `xmpp/` | IQs, presence, MUC stanzas | Captured from a docker-jitsi-meet deployment |
| `colibri2/` | conference-modify variants | Same |
| `jingle/` | session-initiate/accept/transport-info | Same |
| `colibri-ws/` | Bridge channel JSON messages | Captured from stock clients |
| `rtp/` | Packet samples: simulcast layers, RTX, RED, AV1 DD | Generated with a bot client |

Rule: [R-fa-010] A fixture set must exist before the code that consumes it passes its milestone gate.

## 9. Tooling now vs later

Now (this phase):

1. `tools/inventory.py`: generates manifests. Done in this phase.
2. Directory scaffolding for records and fixtures. Done in this phase.

Later (owner-driven, per document 08 design):

1. `tools/analyze/`: the orchestration for the analyze and review stages. Can run as batched agent workflows (for example, ZCode dynamic workflows) once fixtures exist.
2. `tools/coverage.py`: builds `coverage.md` from records.

## Sources

- Document 00 (record writing rules), 02-04 (requirements), 06 (test strategy), 07 (milestone gates).
