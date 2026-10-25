Source: reference/jitsi-videobridge/jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt:3-33 (audioPacketBytes: a real encoded Opus RTP packet) and reference/lib-jitsi-meet/modules/red/red.spec.ts:108-118 (RED output capture)
Record: analysis/records/lib-jitsi-meet/modules/red/red.md
Files:
- opus-frame.bin = the 65-byte encoded Opus RTP payload of audioPacketBytes (upstream test literal; packet header stripped)
- red-output.bin = RED-encoded frame with two redundant blocks plus primary (PT 111), captured from red.spec.ts expectations
The record's fixture spec is "one encoded Opus frame plus a RED output capture".
