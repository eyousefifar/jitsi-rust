# analysis/

The knowledge base for the jitsi-rust port. Format: `docs/11-agent-knowledge-base.md`. Procedure: `GOAL.md`. Mission: `ANCHOR.md`.

| Path | Content | Origin |
|---|---|---|
| `ANCHOR.md` | Mission anchor. Read first, every session. | Hand-written |
| `GOAL.md` | The analysis-loop procedure with subagent prompt templates. | Hand-written |
| `worklist.json` | Source of truth: every in-scope file (1668 items) with priority, rust target, status. | `tools/build_worklist.py` |
| `TODO.md` | Rendered checkbox view of the worklist, priority order. | `tools/build_worklist.py` |
| `STATE.md` | Progress counters + append-only batch log. | Mixed |
| `coverage.md` | Status rollup per repo. | `tools/build_worklist.py` |
| `manifests/` | Per-repo source inventories (JSON). Regenerate with `python3 tools/inventory.py`. | Generated |
| `records/` | One analysis record per upstream file (docs/11 section 3 format). | Agent loop |
| `indexes/` | Per-crate and per-requirement indexes over records. | Loop tooling (pending) |
| `fixtures/` | Captured wire material: `xmpp/`, `colibri2/`, `jingle/`, `colibri-ws/`, `rtp/`. | Captured from upstream deployments |

Regenerate state artifacts: `python3 tools/build_worklist.py` (statuses survive; the batch log is preserved).
