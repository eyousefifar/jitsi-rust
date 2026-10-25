---
id: jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_firewall/actions.lib.lua
lang: lua
loc: 280
kind: source
priority: 1
target: xmpp
subsystem: xmpp.firewall.actions
status: done
decision: port
risk: medium
requirements: [R-xs-024]
touchpoints: ["stanza error replies (RFC 6120 defined-conditions)", "message forwarding (urn:xmpp:forward:0)", "abuse reporting (urn:xmpp:reporting:1)"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["firewall/rules/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/marks.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/definitions.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/mod_firewall.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_firewall/conditions.lib.lua]]"
---
## Purpose

Action handler table for the firewall DSL. Each handler turns one `ACTION = arg` line into Lua code plus dependencies. This file defines the action vocabulary: pass, drop, bounce, redirect, copy, reply, forward, strip, inject, log, marks, list writes, and chain jumps (jitsi-meet:resources/prosody-plugins/mod_firewall/actions.lib.lua:1-280).

## In the system

The engine calls `action_handlers[ACTION]` during parsing and embeds the code inside the rule's `if` block (mod_firewall.lua:412-432). The XML action argument (`INJECT`) is compiled into stanza-builder calls by `compile_xml` (actions.lib.lua:10-55). The `$$name` template action argument uses `util.interpolation` (actions.lib.lua:3-4).

## Behavior notes

1. Verdict actions: `PASS` returns `pass_return`, `DROP` returns `true` (stanza stopped), `DEFAULT` returns `false`, `RETURN` returns nil (fall through to later rules) (actions.lib.lua:57-71; mod_firewall.lua:529-535).
2. `BOUNCE` replies with an error stanza. The error name maps to a type through a fixed table of 23 RFC 6120 conditions; an explicit `name:type` overrides the table; default `service-unavailable` with type `cancel`. Optional trailing `(text)` becomes the error text. Error stanzas and iq results never bounce (actions.lib.lua:100-124, 137-157).
3. `REDIRECT jid` sends a clone of the stanza to the new destination through `core_post_stanza` and drops the original; `COPY jid` sends the clone and lets the original continue (actions.lib.lua:159-165, 127-135).
4. `REPLY text` builds a reply from the stanza with the given body (actions.lib.lua:167-169).
5. `FORWARD jid` wraps a clone of the stanza, with `xmlns` set to `jabber:client`, inside `<forwarded xmlns='urn:xmpp:forward:0'/>` in a message from the current host (actions.lib.lua:171-178).
6. `STRIP tag [ns]` removes matching direct children; `*` matches any name and a missing namespace matches the stanza's own namespace (actions.lib.lua:73-94).
7. `INJECT xml` parses an inline XML fragment and appends it to the stanza (actions.lib.lua:96-98).
8. `LOG` writes a log line at the optional `[level]` (default info) with `$<...>` meta interpolation into the text (actions.lib.lua:180-186; mod_firewall.lua:76-135).
9. `EVENT name` fires an event and continues; `JUMP_EVENT name` fires and returns its result; `JUMP_CHAIN name` fires `firewall/chains/<name>` and honors the chain verdict: nil falls through, false means the chain accepted (returns pass_return), anything else returns the verdict (actions.lib.lua:192-212).
10. `MARK_ORIGIN name` stamps `session.firewall_marked_<name>` with the current timestamp; `UNMARK_ORIGIN` clears it (actions.lib.lua:214-220).
11. `MARK_USER name` and `UNMARK_USER name` fire `firewall/marked/user` and `firewall/unmarked/user` for local users only; remote users log a warning (actions.lib.lua:222-246). The events persist marks through `marks.lib.lua`.
12. `ADD_TO list value` inserts a meta-expanded value into a named list (actions.lib.lua:248-253).
13. `UNSUBSCRIBE_SENDER` removes the sender from the recipient's roster, pushes the roster, and sends `unsubscribed` presence (actions.lib.lua:255-260).
14. `REPORT_TO jid [spam|abuse] [text]` forwards the stanza to a reporting address with a `urn:xmpp:reporting:1` `<report>` child; the default reason is abuse (actions.lib.lua:262-278).

## Rust design

Port as the `Action` enum of the `xmpp::firewall` module. Each variant maps to one method on the stanza context: `Bounce(ErrorCondition)`, `Redirect(Jid)`, `Copy(Jid)`, `Reply(String)`, `Forward(Jid)`, `Strip(TagSelector)`, `Inject(Element)`, `Log(LogLevel, MetaText)`, `MarkOrigin/M events`, `AddToList`, `JumpChain(ChainName)`. The error-type table of fact 2 becomes a const map shared with the server's stanza-error builder so firewall bounces and plugin rejections produce identical wire output.

Semantics to keep exact: the bounce suppression for error stanzas and iq results (fact 2), the DROP versus DEFAULT versus PASS verdict values (fact 1), and the JUMP_CHAIN verdict propagation (fact 9).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): actions run only when their rule matched. The clone-heavy actions (REDIRECT, COPY, FORWARD) allocate one stanza clone per firing, which is proportional to abuse traffic, not steady-state load.

## Tests and fixtures

No upstream spec. Port with the engine record's golden fixtures under `firewall/rules/`: one case per action group, asserting the emitted stanza bytes for BOUNCE, REDIRECT, COPY, FORWARD, REPLY, INJECT, and STRIP.

## Open questions

1. `compile_xml` attribute parsing (actions.lib.lua:25) uses a pattern with a backreference class that may mis-parse repeated-quote attributes; `unverified` at the byte level. Resolve by feeding edge-case XML through the port's parser and comparing against Prosody's compiler output with the `prosodyctl mod_firewall -v` command. blocked: edge-case pattern parsing needs the harness fixtures at port time (feed repeated-quote attributes through compile_xml)
