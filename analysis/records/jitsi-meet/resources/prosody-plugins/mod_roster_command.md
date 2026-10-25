---
id: jitsi-meet:resources/prosody-plugins/mod_roster_command.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_roster_command.lua
lang: lua
loc: 174
kind: source
priority: 1
target: xmpp
subsystem: xmpp.provisioning.roster
status: done
decision: port
risk: low
requirements: [R-fc-002]
touchpoints: ["XMPP roster subscription state (RFC 6121)"]
rust_crates: [clap]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links: []
---
## Purpose

A `prosodyctl` command plugin, not a runtime module. It provisions roster subscriptions from the command line: one-way and mutual subscribe and unsubscribe, contact removal, and rename. The deployment note says Ansible uses `prosodyctl mod_roster_command subscribe focus.<domain> focus@auth.<domain>` so the focus component and the focus user see each other's presence; it is only needed for Prosody versions before 13 (jitsi-meet:resources/prosody-plugins/mod_roster_command.lua:12-19).

## In the system

The file refuses to load inside Prosody; it runs only as a `module.command` entry point (jitsi-meet:resources/prosody-plugins/mod_roster_command.lua:22-25, 145-174). It works directly on Prosody's `usermanager`, `rostermanager`, and `storagemanager` cores (34-36). The presence subscription it provisions feeds the focus presence contract of R-fc-002 (jicofo's MUC client with roster tracking). The local patch adds bare-host JID support: a contact or user with no node part skips the user-side roster writes (54-56, 67-69).

## Behavior notes

1. `subscribe` marks the subscription pending-out in the user's roster, then, when the contact host exists on this server, marks it pending-in and approved in the contact's roster and records the inbound approval in the user's roster: a complete one-way subscription without any network traffic (jitsi-meet:resources/prosody-plugins/mod_roster_command.lua:42-71).
2. Unconfigured hosts abort with a warning; hosts whose user provider is `null` get storage and user manager initialization first (45-52, 58-61).
3. `subscribe_both` and `unsubscribe_both` apply the single-direction operation in both directions (75-78, 105-108).
4. `unsubscribe` cancels the user's side and, when the contact host exists, cancels the contact's side (81-102).
5. `rename` loads the user's roster, sets the contact's display name, replaces all groups with one group, and saves (111-135).
6. `remove` runs `unsubscribe_both` and deletes the roster entry outright (137-143).
7. The CLI dispatch accepts `(un)subscribe(_both)`, `remove`, and `rename` with positional JID arguments; unknown commands exit 1 (145-174).

## Rust design

Port as provisioning subcommands of the `xmpp` crate admin CLI (R-fc-002 support): `roster subscribe|subscribe-both|unsubscribe|unsubscribe-both|remove|rename <jid> <contact> [nick] [group]`, writing through the same roster storage the server uses. The roster write logic belongs to the storage layer; this record only fixes the provisioning semantics of facts 1 and 4, in particular that approval is recorded locally with no stanza exchange. Bare-host JID handling of the local patch becomes `Option<UserPart>` on the roster key.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the tool runs once per provisioning step, outside any request path.

## Tests and fixtures

No upstream test exists (unverified; the community module ships none), so `tests_to_port` stays empty. A unit test at the storage layer suffices: subscribe produces the pending-out, pending-in, and approved roster states of fact 1, and unsubscribe clears both sides.

## Open questions

1. Whether the Prosody 13+ replacement for this tool changes the deployment contract we must keep. Resolve from the Prosody 13 release notes when the provisioning port is planned. blocked: Prosody 13 replacement contract — resolve from the Prosody 13 release notes at provisioning-port planning
