# Colibri2 create then expire, run inside the Ubuntu guest

The byte round-trip of the two IQ fixtures already exists. This slice adds the meeting transition those flags describe, and runs the test in the guest.

`ubuntu-24.04` is already running. SSH `agent@localhost` port 22220, key `/home/sixpath/VMs/keys/vm_agent_key`, `IdentitiesOnly=yes`. The guest has no rustc. Do not start Windows or macOS. Do not stop ubuntu.

## Code

In `jitsi-protocol`, add a meeting table. Applying a parsed `conference-modify`:

- `create="true"` and not `expire="true"` inserts `meeting-id`.
- `expire="true"` removes `meeting-id`.
- Anything else does not create a meeting.

One value starts empty. Apply `analysis/fixtures/colibri2/conference-modify-create.xml`, then `conference-modify-expire.xml`. Both files are the same `meeting-id` (`88ff288c-5eeb-4ea9-bc2f-93ea38c43b78`). After create the meeting is present. After expire it is absent.

Keep the existing byte round-trip test. Add `tests/colibri2_meeting.rs` that:

- still checks both fixtures parse and serialize to the single IQ line,
- applies them in order to one table,
- prints exactly `MEETING_AFTER_CREATE=present` and `MEETING_AFTER_EXPIRE=absent`,
- fails if either line would be wrong.

Do not copy Java. Do not edit `reference/` or `analysis/`.

## Guest run

`scripts/vm-colibri2.sh` syncs the repo to the guest without `reference/` and without `target/`, installs rustup there only if `cargo` is missing, and runs:

```bash
cargo test -p jitsi-protocol --test colibri2_iq --test colibri2_meeting -- --nocapture
```

Exit 0 only when both tests passed and both MEETING lines appeared. If ubuntu is not the only running quickemu VM, exit 1. No skip-with-exit-0.

## Forbidden

A second VM. `sudo` on the host. `git push`. Editing `reference/`.

## Done

Commit the table, the test, and the script. Message: `vm: create then expire the colibri2 meeting`. Do not push. Run the script once before you commit.
