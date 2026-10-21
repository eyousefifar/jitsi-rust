# IceTransport — ICE restart machine, deep dive

Sidecar for [IceTransport.md](IceTransport.md). Source: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt. All line cites refer to that file unless another path is given. Config keys live in jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt:79-104.

## Why a second agent, not a restart in place

The peer requests a restart with colibri2 `<transport ice-restart="true"/>` (handled at jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:326, surfaced through Endpoint.kt:820). Upstream answers with a brand-new ice4j `Agent` whose local ufrag/password are freshly rotated, per RFC 8445 section 9: checks from different restart generations must be distinguishable by credentials alone (IceTransport.kt:418-426). The established Agent keeps its selected pair and keeps sending media until the new Agent connects — make-before-break (IceTransport.kt:427-430). This is the behavior the str0m port must reproduce, whatever its internal API.

## Bundle lifecycle states

An `AgentBundle` is (generation, agent, stream, component) plus listeners (IceTransport.kt:284-327). A transport holds up to three at once, all guarded by `restartLock`:

- `currentBundle` — the one media flows on; the one whose credentials `describe()` reports when no restart is pending (IceTransport.kt:189-201, 836-851).
- `pendingBundle` — a restart that has not connected yet. Created by `requestIceRestart`, becomes `current` in `cutOver`, or is discarded by `abandonPendingRestart` / supersede / `stop` (IceTransport.kt:196-201, 517, 637-638, 711, 799-800).
- `retiringBundle` — the pre-restart agent kept alive for `videobridge.ice.restart.transition-window` after cutover, so the peer's old-generation checks (coming from its old address) are still answered (IceTransport.kt:203-210, 620-626, 672-690).

## requestIceRestart decision table

From IceTransport.kt:447-542:

| Condition | Result | Metric |
|---|---|---|
| transport stopped | UNAVAILABLE | ice_restarts_rejected (448-451) |
| `videobridge.ice.restart.enabled=false` | UNAVAILABLE | ice_restarts_rejected (453-459) |
| `videobridge.ice.restart.timeout` not positive | UNAVAILABLE (the agent would be freed before the peer could answer) | ice_restarts_rejected (460-469) |
| current agent not COMPLETED | KEEP_EXISTING (nothing to preserve; initial negotiation still running) | ice_restarts_not_established (470-479) |
| pending restart exists, checks not started | STARTED again, same bundle (clients fire duplicate network-change events; rolling a new generation would discard progress the peer may already be checking against) | — (483-493) |
| new agent creation fails (port bind, usually) | UNAVAILABLE (escalate: the old path is probably dead too) | ice_restarts_agent_creation_failed (495-505) |
| otherwise | STARTED, generation = previous + 1 | ice_restarts_started (497, 516-525) |

A newer request supersedes a pending one that had started checks: the old pending bundle is freed off-thread, its timeout task cancelled (IceTransport.kt:507-514).

`ice-generation` bookkeeping: generations start at 1; the initial bundle carries `GENERATION_UNSPECIFIED` so nothing is stamped on the wire until a restart happens; clients reject a restart transport with generation < 1 (IceTransport.kt:226-239).

## The pending agent's checklist

The new Agent does answer incoming checks immediately (ice4j's connectivity-check server starts at component creation), but its own checks cannot start until the peer's new credentials arrive: as the controlling side, our checks' USERNAME and MESSAGE-INTEGRITY need the peer's new password (IceTransport.kt:418-426, 544-550).

`startConnectivityEstablishment` routes by tag (IceTransport.kt:338-357):

- Tagged with `ice-generation` + pending exists → `applyRemoteCredentialsToPendingRestart`.
- Untagged → always the established agent, even mid-restart. An untagged update is a trickle or a stale message; applying it to the pending agent would hand it the peer's old password, whose checks the peer rejects.

`applyRemoteCredentialsToPendingRestart` (IceTransport.kt:551-614):

1. Generation mismatch → ignored; this is the normal outcome of a superseded restart and is not a rejection (556-564).
2. Missing ufrag or password → ignored (566-574).
3. Under `restartLock`: re-check the bundle is still pending, then claim the round with `checksStarted.compareAndSet(false, true)` before applying anything. Claiming first means a repeated update can never overwrite the credentials of an agent whose checks already run — ice4j reads them live to sign and validate (582-600).
4. Add any signalled candidates (normally none; the bridge learns the peer peer-reflexively), then start connectivity establishment (605-613).

The peer's trickled candidates never reach the pending bundle, and a tagged update's candidates never reach the established one. Upstream states this is harmless: the bridge signals no candidates the peer must answer, and discovers peer addresses from incoming checks (IceTransport.kt:344-350).

## Cutover, transition window, abandonment

`cutOver` (IceTransport.kt:628-699): under the lock — verify still pending, swap `currentBundle`, clear pending, cancel the timeout task, free any still-retiring bundle from an earlier cutover (superseded twice over), keep the old bundle as `retiringBundle` if the window is positive. Off-lock — log elapsed time, increment `ice_succeeded`-style `ice_restarts_succeeded`, and schedule the free task on the shared scheduler; the actual `free()` runs on the IO pool because `Agent.free()` joins threads (IceTransport.kt:684-686). With unique ports, a reader task starts for the new agent's socket; ice4j's push API only works with the single-port harvester (IceTransport.kt:661-665).

Routing during the window: ice4j's single-port harvester looks the remote address up in its socket map first and only parses the ufrag for unknown addresses. So old-generation checks from the old address land on the old agent and are answered, not dropped (IceTransport.kt:620-626).

Consequence when the peer's address does NOT change (IceTransport.kt:431-438): checks are delivered to the old agent's socket, which drops them (wrong local ufrag), and the new agent — with no signalled remote candidates — never learns the address peer-reflexively. The restart times out and is abandoned. Upstream documents this as the expected outcome, not a bug.

`abandonPendingRestart` (IceTransport.kt:701-724): fires from the timeout task or from a FAILED state change. Clears pending, cancels the timeout, logs elapsed time, increments `ice_restarts_failed`, frees the bundle off-thread (the state-change path runs on the agent's own notification thread). The transport itself never fails from a failed restart.

`iceStateChanged` ignores events from bundles that are neither current nor pending — a retiring or superseded agent must not fail the transport (IceTransport.kt:913-930).

## Port notes for str0m

- The generation counter, the three-slot lifecycle, and the decision table are pure logic: port them verbatim behind `bridge::transport` (R-ar-010).
- The two ice4j behaviors that do NOT map to any str0m built-in and must be built at the socket layer: (a) source-address demux across two concurrent agents (R-mx-008), (b) answering old-generation checks during the transition window. Both live in the single-port UDP reader, not in the agent.
- The duplicate-request and claim-before-apply rules (CAS on `checksStarted`) are race protections; a single-task ownership model in Rust makes them structurally unreachable but the observable ordering they defend must be covered by ported tests.
