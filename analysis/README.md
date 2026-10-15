# analysis/

Generated and hand-written analysis artifacts. Schema: `docs/08-file-analysis-system.md`.

| Directory | Content | Origin |
|---|---|---|
| `manifests/` | Per-repo source inventories (JSON). Regenerate with `python3 tools/inventory.py`. | Generated |
| `records/` | One analysis record per upstream source file. | Hand/agent written |
| `fixtures/` | Captured wire material: `xmpp/`, `colibri2/`, `jingle/`, `colibri-ws/`, `rtp/`. | Captured from upstream deployments |
| `protocol-index.json` | Protocol element → records/requirements/fixtures map. | Generated later |

Coverage status lives in `coverage.md` (written by the review stage).
