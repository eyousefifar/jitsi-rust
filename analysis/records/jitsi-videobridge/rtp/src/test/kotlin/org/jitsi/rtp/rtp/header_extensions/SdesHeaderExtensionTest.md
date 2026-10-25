---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtensionTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtensionTest.kt
lang: kt
loc: 154
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP, RTCP SDES mid header extension]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt]]"
---
## Purpose

Pins the RTP SDES text extension (mid/msid carrier) get/set at the size boundaries: 1-char, 16-byte maximum for a one-byte-header element, and a non-ASCII payload (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtension.kt]]).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `SdesHeaderExtensionTest` (SdesHeaderExtensionTest.kt:24).
2. Structure (citation-gate pass, grep-verified): see `rtpHeaderWithEmptyExtension` (SdesHeaderExtensionTest.kt:27), `dummyRtpPayload` (SdesHeaderExtensionTest.kt:36).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtp/ext/sdes.rs` test module). Decide the Rust text type deliberately: lossy Latin-1 decode mirrors upstream; document the emoji case as the tolerance contract.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
