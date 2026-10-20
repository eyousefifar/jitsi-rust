---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt
lang: kt
kind: source
loc: 135
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: adapt
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [std]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt]]"
---

## Purpose

Debug sink that appends media packets to a pcap file. Each RTP/RTCP payload is wrapped in synthetic Ethernet/IPv4/UDP headers so standard tools (Wireshark, tcpdump) can read the dump. Disabled in production by default; only `ToggleablePcapWriter` constructs it in the main tree.

## In the system

`ToggleablePcapWriter` is the only main-tree constructor (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt:39-41). One writer per pipeline direction is created by `RtpReceiverImpl` (rx) and `RtpSenderImpl` (tx). `DtlsTest` constructs one optionally for manual inspection (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:48). docs/02-media-plane.md:108 places the pcap tap after decryption/estimation on the receive path, so dumps hold plaintext media.

## Behavior notes

1. Wraps the payload with pcap4j builders: UDP with computed checksum and length, IPv4 with computed length, Ethernet broadcast-to-broadcast with padding (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt:97-123).
2. Fixed fake addresses: local 127.0.0.1:123, remote 192.0.2.0:456; `outbound=true` swaps src and dst so direction is visible in the dump (PcapWriter.kt:61-66, 81-95).
3. `observe(buffer, offset, length)` copies the payload into a fresh array because pcap4j cannot take offset/limit (PcapWriter.kt:74-79).
4. The pcap handle is a "dead" EN10MB handle with snaplen 65536, created lazily; the dumper opens the file lazily on first observe (PcapWriter.kt:49-59).
5. Default file name is `<directory>/<Random().nextLong()>.pcap`; directory comes from config `jmt.debug.pcap.directory`, default `/tmp` (PcapWriter.kt:44, 68; jitsi-media-transform/src/main/resources/reference.conf:220).
6. `close()` closes dumper and handle only if the lazy fields were initialized (PcapWriter.kt:126-134).

## Rust design

Replace pcap4j (a native-libpcap JVM binding with no place in docs/07 section 3) with a hand-written classic-pcap file writer: 24-byte little-endian global header (magic 0xa1b2c3d4, snaplen 65536, linktype 1 for Ethernet), then per packet a 16-byte record header plus 14+20+8 bytes of synthetic Ethernet/IPv4/UDP header and the payload. That is about 80 lines of pure Rust in `std`; no new crate and no FFI. Keep the fake address pair and the direction swap (fact 2) so dumps stay diff-comparable with upstream's. Writes go through a `BufWriter<File>` owned by the debug tap. Checksums are omitted: pcap readers do not verify them, and pcap4j's computed values are not observable behavior. This changes no wire behavior; it is debug tooling only.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this code runs per packet only when an operator enables the debug tap (default off, reference.conf:209). When enabled it costs one allocation plus one copy plus one write syscall per packet (PcapWriter.kt:78-79, 123), which is acceptable for a debug feature; production path is a null check. No section 2-4 technique applies: none applies, because the code is off the hot path by configuration.

## Tests and fixtures

No upstream unit test asserts pcap output; `tests_to_port` is empty for that reason. The Rust port adds one golden test: feed two known payloads (one inbound, one outbound) through `observe`, then parse the file back with the same writer's parser or a pinned byte vector and assert headers, direction swap, and payload equality.

## Open questions

- Whether operators rely on the pcap4j-computed UDP checksum in existing tooling is unknown. Resolve by keeping the synthetic-header byte layout but re-adding a checksum only if a consumer complains. Currently unverified.
