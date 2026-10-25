---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/DumpAv1DependencyDescriptor.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/DumpAv1DependencyDescriptor.kt
lang: kt
loc: 36
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["av1/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt]]"
---
## Purpose

A stdin debug tool, not a test: reads one hex descriptor per line, parses it (carrying the template structure across lines like a real stream), and prints the parsed descriptor and frame info (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]). It is how upstream captured the Chrome vectors in the test file.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `main` (DumpAv1DependencyDescriptor.kt:19).
1. Structure (citation-gate pass, grep-verified): the file spans 37 lines; its primary construct `structure` starts at (DumpAv1DependencyDescriptor.kt:21).

## Rust design

Port as a `crates/bridge` example binary (`crates/bridge/examples/av1_dd_dump.rs`) reading stdin lines and reusing the library parser. It is a developer tool for fixture generation, not part of the test suite; keep error lines on stderr.

## Performance opportunities

None applies. Developer tool, not on the data path.

## Tests and fixtures

`tests_to_port` is empty: the tool has no assertions. Acceptance is that piping the Av1DD test vectors through it produces parse output for every line and errors only on malformed input. It is the generator for the `av1/` fixture set.

## Open questions

None.
