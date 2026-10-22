---
id: jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt
lang: kt
loc: 110
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["ffmpeg-output/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
---

## Purpose

Table of literal ffmpeg output lines and their classifications: the entire contract of `OutputParser.parse`. The worklist lists no `test_of` for this file, but it is the direct test of `OutputParser` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt:25-27).

## In the system

Acceptance check named by the `OutputParser` source record. Pure function tests: parse one line, assert the classification enum and scope (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt:33-108).

## Behavior notes

1. An encoding stats line (`frame=   95 fps= 31 ...`) classifies `ENCODING`; a warning line (`Past duration 0.622368 too large`) and any unknown line classify `UNKNOWN`, each keeping the original line as `detail` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt:34-59, 101-108).
2. Three lines are session-scope errors: an RTMP input/output error, `av_interleaved_write_frame(): Broken pipe`, and `Exiting normally, received signal 15.` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt:61-92).
3. `Exiting normally, received signal 2.` is the expected-shutdown line and classifies `FINISHED` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt:93-100).

## Rust design

Port as `crates/recorder::capture::ffmpeg::output_parser::tests` as one table over `(line, expected)`. The seven lines below are the fixture content for `ffmpeg-output/`; keep them byte-identical, including inner spacing of the stats line, because the regexes are anchored and space-sensitive.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::capture::ffmpeg::output_parser::tests`. Fixture `ffmpeg-output/` holds exactly these seven lines: `"frame=   95 fps= 31 q=27.0 size=     584kB time=00:00:03.60 bitrate=1329.4kbits/s speed=1.19x"`, `"Past duration 0.622368 too large"`, `"rtmp://a.rtmp.youtube.com/live2/dkafkjlafkjhsadf: Input/output error"`, `"av_interleaved_write_frame(): Broken pipe"`, `"Exiting normally, received signal 15."`, `"Exiting normally, received signal 2."`, `"some unknown ffmpeg status"`.

## Open questions

none
