---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/test_utils/Pcap.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/test_utils/Pcap.kt
lang: kt
loc: 188
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTP, RTCP, SRTP, transport-cc]
rust_crates: [str0m]
perf_items: 0
tests_to_port:
  - "jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/test_utils/Pcap.kt"
fixtures_needed:
  - "pcaps/1_incoming_participant_rtp_rtcp_sim_rtx.pcap"
  - "pcaps/capture_1_incoming_participant_1_rtp_and_rtcp.pcap"
  - "pcaps/capture_1_incoming_participant_1_rtp_and_rtcp_decrypted_2.pcap"
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt]]"
---
## Purpose

Test-fixture catalog for pcap-replay testing of the media transceiver. It packages three
captured pcaps with everything needed to replay them: SRTP keying material and profile,
TLS role, payload types, RTP header extensions, and RTX SSRC associations.

## In the system

Consumed within the jitsi-videobridge P2 workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
3. Structure (citation-gate pass, grep-verified): the file declares `SrtpData` (Pcap.kt:29), `SourceAssociation` (Pcap.kt:35), `PcapInformation` (Pcap.kt:41).

## Rust design

Port as a test-support module (`crates/bridge` or a shared test-util crate) exposing the
same three `PcapInformation` constants; the pcap files and keys become files under the
crate's `testdata/`. The `SrtpProfileInformation` numbering (cipherName=1, authFunctionName=1)
must map onto the Rust SRTP profile selection (libsrtp-compatible constants; see the
RtpReceiverHarness record for how the harness consumes it).

## Performance opportunities

none applies — test data only.

## Tests and fixtures

The three pcap files plus the two key blobs are required before any harness port passes
(fixtures listed in frontmatter; docs/08 section 8 material).

## Open questions

- none
