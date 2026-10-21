---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/mod_firewall.lua
lang: lua
loc: 784
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.engine
status: done
decision: port
risk: high
requirements: [R-xs-024, R-xs-011]
touchpoints: ["pre-message/pre-presence/pre-iq event chains", "message/presence/iq event chains", "route/remote chain", "firewall/chains/<name> event"]
rust_crates: [tokio, tracing, governor, regex]
perf_items: 2
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/definitions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/test.lib.lua]]"
---

## Purpose

A stanza firewall DSL engine, vendored from the Prosody community module. It reads `.pfw` rule scripts, parses them into chains of rules, and compiles each chain to Lua code that runs as an event handler on the stanza path. The Rust `xmpp` crate re-implements the same rule semantics as a compiled rule program, not as code generation (jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua:1-45, 543-568).

## In the system

The engine binds four libraries: `definitions.lib.lua` (definition handlers ZONE, RATE, LIST, PATTERN, SEARCH), `conditions.lib.lua` (condition handlers), `actions.lib.lua` (action handlers), and `marks.lib.lua` (persistent user marks) (mod_firewall.lua:315-321). `test.lib.lua` is the offline harness of the `prosodyctl mod_firewall test` command (lines 696-699). No jitsi-meet config or test enables firewall scripts; deployments supply `firewall_scripts` themselves (grep over reference/jitsi-meet found no consumer, `unverified` beyond that). The handler contracts match the hook events that the jitsi filter plugins also use, so firewall rules and plugins compose through the same event chain order.

## The DSL vocabulary (extracted for the Rust re-implementation)

Chains (mod_firewall.lua:24-45, 368-380):

| Chain | Events | Priority |
|---|---|---|
| `preroute` | pre-message, pre-presence, pre-iq, each bare/full/host | 0.1 |
| `deliver` (default) | message, presence, iq, each bare/full/host | 0.1 |
| `deliver_remote` | route/remote | 0.1 |
| `user/<name>` | custom; fires as `firewall/chains/user/<name>` | 1, pass_return false |
| config `firewall_extra_chains` | user-supplied event chains | as configured |

Definitions, one `%TYPE name: value` line each (mod_firewall.lua:381-411; definitions.lib.lua:17-63, 311-333): `ZONE` (host name set; built-in `$local` is every local host, mod_firewall.lua:17-22), `RATE` (`rate (burst N) (entries N) (allow overflow)`, returns single or per-key throttles), `LIST` (backends `memory`, `http`/`https`, `file`, `pubsubitemid`; options `limit`, `ttl`, `pattern`, `hash`, `checkcert`, `missing`, `filter` with `upper`, `lower`, `md5`, `sha1`, `sha256`, `prep`, `bare`, `log`), `PATTERN` (validated Lua pattern), `SEARCH` (stanza find path). A definition value may come from a file with `:<path>` (mod_firewall.lua:390-398).

Conditions, `name: arg` lines with an optional `NOT` word modifier (mod_firewall.lua:442-463; conditions.lib.lua:24-384): `KIND`, `TO`, `FROM`, `FROM_FULL_JID`, `TO_FULL_JID`, `FROM_EXACTLY`, `TO_EXACTLY`, `TO_SELF`, `TYPE`, `ENTERING zone`, `LEAVING zone`, `IN_ROSTER`, `IN_ROSTER_GROUP`, `SUBSCRIBED`, `PENDING_SUBSCRIPTION_FROM_SENDER`, `PAYLOAD ns`, `INSPECT path[=~/$value]`, `FROM_GROUP`, `TO_GROUP`, `CROSSING_GROUPS`, `FROM_ADMIN[_OF]`, `TO_ADMIN[_OF]` (deprecated), `MAY permission`, `FROM_ROLE`, `TO_ROLE`, `DAY`, `TIME`, `LIMIT name [on expr]`, `ORIGIN_MARKED name [(Ns)]`, `USER_MARKED name [(Ns)]`, `SENT_DIRECTED_PRESENCE_TO_SENDER`, `CHECK_LIST list contains expr`, `SCAN search for pattern in list`, `COUNT pattern in search op N`.

Actions, `NAME = arg` lines (mod_firewall.lua:412-432; actions.lib.lua:57-278): `PASS` (returns pass_return), `DROP` (returns true), `DEFAULT` (returns false), `RETURN`, `STRIP tag [ns]`, `INJECT xml`, `BOUNCE error[:type] [(text)]`, `REDIRECT jid`, `COPY jid`, `REPLY text`, `FORWARD jid`, `LOG [[level] text]`, `RULEDEP dep`, `EVENT name`, `JUMP_EVENT name`, `JUMP_CHAIN name`, `MARK_ORIGIN name`, `UNMARK_ORIGIN name`, `MARK_USER name`, `UNMARK_USER name`, `ADD_TO list value`, `UNSUBSCRIBE_SENDER`, `REPORT_TO jid [spam|abuse] [text]`. JID match parts accept `<regex>`, `*` wildcard-to-any, and `?` (conditions.lib.lua:29-49).

Meta interpolation inside quoted action and condition arguments (mod_firewall.lua:75-135): `$(expr)` Lua escape, `$<path>` stanza lookup with `@attr`, `name#` child text, generic `stanza:find`, function chain `|bare |node |host |resource`, and `||"default"` fallback; `$$name` template substitution (actions.lib.lua:3-4).

## Behavior notes

1. Script parsing is a line state machine: comments start with `#` or `;`, a trailing backslash joins lines, blank lines end a rule, `::name` switches chain, `%TYPE name: value` defines, `NAME = ...` is an action, anything else is a condition (jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua:330-467).
2. Rules within a chain evaluate in order; conditions AND together; a rule with conditions compiles to one `if` and a rule without conditions is unconditional (mod_firewall.lua:496-522).
3. The compiler dedups repeated condition expressions within a chain into one cached local (mod_firewall.lua:489-513).
4. Dependencies between conditions, actions, and generated locals resolve through `available_deps` with circular-dependency detection (mod_firewall.lua:159-313).
5. Each compiled chain handler receives `event.stanza` and `event.origin` and returns true (DROP), false (DEFAULT), pass_return (PASS), or nil (fall through to the next rule) (mod_firewall.lua:529-535, 552-568).
6. Every chain is also hooked as the event `firewall/chains/<name>`, which `JUMP_CHAIN` and the test harness call (mod_firewall.lua:619-621; test.lib.lua:42).
7. Script reload tracks file modification time and swaps handlers on `config-reloaded` (mod_firewall.lua:582-626, 684-686).
8. The admin console exposes `firewall:mark` and `firewall:unmark`, which fire the same user-mark events the actions use (mod_firewall.lua:749-784).
9. Both console functions reference an undefined `session` variable, a vendored bug that makes them fail at runtime when reached (mod_firewall.lua:761, 778).

## Rust design

Port as the rule engine of the `xmpp` crate (R-xs-024). Pipeline: parse `.pfw` text into `RulesFile { definitions: Definitions, chains: BTreeMap<ChainName, Vec<Rule>> }`, where `Rule { conditions: Vec<Condition>, actions: Vec<Action> }`. `Condition` and `Action` are enums with one variant per DSL keyword, in `crates/xmpp::firewall`. Evaluation replaces code generation: a chain is `Vec<CompiledRule>` where `CompiledRule` pre-binds its dependencies (split JIDs, zone sets, list handles, throttle handles) once at load, then runs as `fn eval(&self, ctx: &mut StanzaCtx) -> Verdict` with `Verdict { Pass, Drop, Default, FallThrough }`. Conditions short-circuit AND; actions run in order and return the verdict (facts 2, 5).

The meta expression of the DSL becomes a small `MetaExpr` enum (`Attr`, `ChildText`, `Find`, plus `Bare`, `Node`, `Host`, `Resource` wrappers and a default) parsed once at load. JID match parts become a `JidMatchPart` enum (`Exact`, `Regex`, `Any`, `Absent`) checked against the pre-split stanza JIDs (conditions.lib.lua:31-60). Lua patterns in `PATTERN` and `INSPECT ~` translate to `regex` or a small Lua-pattern crate at load time; reject unsupported patterns at startup rather than at stanza time.

Semantics to keep exact: the event-hook points and priorities of the chains table, the `firewall/chains/<name>` indirection, the verdict mapping of fact 5, and the per-chain condition dedup (an optimization the port keeps as shared subexpression pre-binding). Marks land in the marks port (`marks.lib.lua` record); RATE maps to the throttle port (definitions record).

The `session` bug of fact 9 is not ported; the console API takes the JID as an argument.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Compile rules once to pre-bound closures or a flat opcode program; no per-stanza string parsing of rules | Zero DSL cost at stanza time | low | Checklist (docs/10-performance-playbook.md#5) item 1: upstream already amortizes parsing by generating Lua once (facts 1-3); the port must match that, not interpret the DSL text per stanza |
| Pre-split and cache `to`/`from` JIDs once per stanza evaluation | One split per JID per stanza instead of one per condition | low | Checklist item 1: conditions.lib.lua expresses every JID condition against precomputed locals (mod_firewall.lua:170-183); the port's `StanzaCtx` computes `node/host/resource` lazily but memoizes on first use |

Item 5: at the 10k-client gate, a chain of N rules costs N cheap predicate calls per stanza; keep predicates branch-light and allocation-free on the pass-through path.

## Tests and fixtures

No upstream spec exists for this module; `tests_to_port` is empty. The offline harness (`test.lib.lua`) is itself the upstream test tool: port it as `cargo test`-driven golden files. Fixtures under `firewall/rules/`: one script per feature (zones, lists, rate limits, marks, inspect, bounce, redirect, jump chain) with paired input stanzas and expected verdicts, matching the harness semantics of processing lines and counting dropped and passed.

## Open questions

1. Whether any production jitsi deployment ships firewall scripts we must stay compatible with. Resolve from docker-jitsi-meet configs; if none, the DSL is a capability port, not a conformance gate.
2. The exact verdict a `user/` chain return produces in the caller (pass_return false for user chains, fact 5). Resolve when the event-chain port lands; keep the harness fixtures as the reference.
