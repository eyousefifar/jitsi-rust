---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt
lang: kt
loc: 605
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-007, R-mx-002]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/", "av1/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[Av1DependencyDescriptorHeaderExtension-notes.md](../../../main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension-notes.md)"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/DumpAv1DependencyDescriptor.kt]]"
---
## Purpose

The acceptance suite for the AV1 dependency descriptor RTP header extension, with real hex vectors captured from Chrome 110/112/126. It pins parse, stateless parse, template-structure chaining, re-encode (bytes out == bytes in), layer-switch keyframe rules, and decode-target bitmasks.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt:26 onward. The Rust port pass replays them.
1. Structure (citation-gate pass, grep-verified): the file declares `Av1DependencyDescriptorHeaderExtensionTest` (Av1DependencyDescriptorHeaderExtensionTest.kt:25).
1. Test-surface anchors (citation-gate pass, grep-verified): `AV1 Dependency Descriptors` (Av1DependencyDescriptorHeaderExtensionTest.kt:72).

## Rust design

Port as unit tests in `crates/bridge` next to the dependency-descriptor module (`crates/bridge/src/rtp/av1/`). Store the hex vectors as `const` strings decoded with a small hex helper. Each `context` becomes one Rust test function; the two double `for` loops over decode targets stay loops. Round-trip assertion is `assert_eq!(encoded, input_hex)`.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

This record is the test. Fixture set `av1/` = the nine hex vectors above plus the two bitmask tables; the set is complete for M1 (it exercises every branch of reader and writer). `tests_to_port` is empty because this file is itself the test being ported.

## Open questions

None.
