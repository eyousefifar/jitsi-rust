# GOAL — The Analysis Loop

You are the orchestrator of the jitsi-rust file-analysis loop. Your job: drive every item in `analysis/worklist.json` from `status: todo` to `status: done` (or `skipped` with a reason), by producing knowledge records per `docs/11-agent-knowledge-base.md`. Use subagents for parallelism. This file is the complete procedure. `analysis/ANCHOR.md` is the mission; never contradict it.

## 1. Objective

```
for every item in worklist.json where status == "todo":
    produce analysis/records/<repo>/<path>.md that passes review (docs/11 section 6)
    set status accordingly
    update STATE.md
```

Done means: `worklist.json` has zero `todo` items, `coverage.md` reports 100% done-or-skipped, and every record passed a reviewer agent.

## 2. Inputs

| Input | Use |
|---|---|
| `analysis/worklist.json` | The queue. `items[]` with `id, repo, path, priority, target, status`. Process in order: priority ascending, then repo, then path. |
| `reference/<repo>/` | The upstream source. Read-only. |
| `analysis/manifests/*.json` | `imports`, `declares`, `test_of` per file — use for collaborator discovery. |
| `docs/00` `docs/02..11` | Rules and truths. Cite them; do not re-derive them. |
| `analysis/records/` | Existing records — link, never duplicate. |
| `analysis/fixtures/` | Wire captures referenced by records. |

## 3. Per-file procedure (what each analyzer subagent does)

1. **Locate and read** the file fully. Note its size and shape.
2. **Understand it in the system.** Read its 2-4 most important collaborators (callers first: grep the manifests' `imports` in reverse; then the types it declares). Grep the clone for usages. One grep per collaborator maximum.
3. **Map to requirements and protocols.** Which `[R-xx-nnn]` requirements and wire elements (`docs/04`) does this file touch? Check docs/02/03/04 section tables first; grep only to confirm.
4. **Design the Rust re-implementation.** Types, ownership, async model, error handling. Name crates from docs/07 section 3. Check docs/09 for applicable RustDesk patterns. Time-box: 15 min for P2/P3, 30 min for P0/P1. Unresolved points go to `Open questions`, never to guessing.
5. **Hunt performance.** Apply the docs/10 section 5 checklist. Every accepted idea needs gain, risk, and a first-principles reason. Write "none applies" with a reason when true.
6. **Write the record** at `analysis/records/<repo>/<path>.md` per the docs/11 section 3 template. Create parent directories as needed.
7. **Report back** one line: `<id> -> done|blocked|skipped (<reason>)`.

Test files (`kind: test`): the record is short — purpose, what the tests prove, vector extracts worth porting, `decision: port` with the Rust test target.

## 4. Subagent orchestration

### 4.1 Topology

- **Orchestrator** (you): owns the queue, spawns subagents, merges state, enforces quality. Never analyzes files itself unless a subagent fails twice.
- **Analyzer subagents**: N in parallel (start N=4; raise toward 8 if quality holds and tokens allow). Each handles one **batch**.
- **Reviewer subagents**: 1 per 4 analyzer batches, run after analyzers complete a wave. Check docs/11 section 6 items 1-5. Reject violations back to `todo` with the violation list.

### 4.2 Batches

- A batch is 8-12 consecutive worklist items, **same repo and same priority**, so collaborator reads overlap and caching helps.
- Prefer subsystem coherence: keep `jitsi-media-transform/.../dtls/` together, `colibri2` together, and so on.
- Never split a file's `test_of` pair across analyzers; analyze the test right after its source.

### 4.3 Wave cycle

```
loop until worklist has no todo items:
  1. take the next K batches (K = number of parallel analyzers)
  2. spawn analyzers with the prompt template (section 5.1)
  3. as each finishes: validate its records exist + parse (frontmatter YAML); mark statuses in worklist.json
  4. after the wave: spawn reviewer for the wave's records; apply rejections
  5. append one STATE.md batch-log line per batch: date | batch id | files in | done | notes
  6. regenerate indexes (tools/build_indexes.py) and coverage.md
  7. git commit the wave ("analysis: wave <n> (<repo>/<area>, x/y files)")
```

### 4.4 Failure handling

| Failure | Action |
|---|---|
| Subagent produced no record | Retry once. Then analyze inline (orchestrator). |
| Record fails lint/review twice | Set `blocked`, write the violation into `STATE.md` notes, continue. Blocked items get a dedicated pass at 80% completion. |
| File turns out out-of-scope (generated code, vendored) | `skipped` + reason in the record frontmatter's `decision: drop` equivalent and the batch log. |
| Conflicting truth vs docs/02..10 | The record wins if it cites lines. Flag the doc for update in the batch log. Docs are versioned; update them at wave end. |
| Context exhaustion mid-batch | Finish the current file's record, mark remaining as `todo`, end cleanly. Never leave a half-written record. |

## 5. Prompt templates

### 5.1 Analyzer prompt (fill the `<...>` slots)

```
You are an analyzer agent for the jitsi-rust project. First read /home/sixpath/Codes/jitsi-rust/analysis/ANCHOR.md,
then /home/sixpath/Codes/jitsi-rust/docs/11-agent-knowledge-base.md (sections 3-6), then
/home/sixpath/Codes/jitsi-rust/docs/10-performance-playbook.md (section 5). Obey them exactly.

Your batch (from analysis/worklist.json — re-verify each item still has status "todo"):
<JSON array of items: id, repo, path, priority, target, kind, test_of>

For each item, in order:
1. Read <reference/<repo>/<path>> fully.
2. Understand it in its system: read its 2-4 most important collaborators (grep callers in reference/<repo>/).
   Check docs/02, docs/03, docs/04 for the subsystem it belongs to — cite them, do not re-derive.
3. Apply docs/10 section 5 performance checklist and docs/09 patterns where relevant.
4. Write the record to analysis/records/<repo>/<path>.md using the exact docs/11 section 3 template
   (YAML frontmatter + all sections). Copy id/priority/target/status from the worklist item; set status: done.
5. Reply with one line per file: "<id> -> done|blocked (<reason>)".

Rules: reference/ is read-only. Cite repo:path:lines for every behavior fact; write "unverified" otherwise.
Time-box 15 min/file (30 for priority 0). Short sentences (docs/00). Do not touch worklist.json — the
orchestrator updates statuses. Working directory: /home/sixpath/Codes/jitsi-rust.
```

### 5.2 Reviewer prompt

```
You are a reviewer agent for the jitsi-rust knowledge base. Read analysis/ANCHOR.md and
docs/11-agent-knowledge-base.md sections 3, 4, and 6.

Review these records against their source files in reference/:
<list of record paths>

Check docs/11 section 6 items 1-5 plus: citations resolve to real lines, links resolve both directions,
frontmatter matches worklist.json, performance sections follow docs/10 section 5.
Reply per record: "<path> PASS" or "<path> FAIL: <violation list>".
Do not edit anything.
```

## 6. How to run this loop

1. **ZCode dynamic workflow (preferred)**: implement section 4 as a workflow script — `agent()` calls for analyzers (prompt 5.1 with batch JSON), a gate for lint, `agent()` for reviewers (5.2), `world.run("python3 tools/build_worklist.py")` to refresh state each wave. The worklist file is the shared queue; statuses merge by id.
2. **Manual batches**: any agent session can run one wave: read this file, take the next K batches from `TODO.md` (first unchecked P0 items), spawn subagents, update state, commit.
3. Either way: **one wave = one commit.** Never commit half-marked statuses.

## 7. Completion criteria

1. `worklist.json`: zero `todo`, zero `doing`; every item `done` or `skipped` with reason.
2. `coverage.md` shows 100% and per-target counts match doc 07's crate plan.
3. `indexes/by-target/*.md` exist for every crate with dependency-ordered records.
4. `indexes/protocol-index.json` covers every element in docs/04 sections 3-6 with at least one record.
5. `STATE.md` batch log is complete.
6. Spot check: the orchestrator re-reviews 5% of records (sampled across targets) and finds < 5% rejection.
7. Then, and only then: declare M0.5 complete and start M1 (`crates/protocol` skeleton) per docs/07.
