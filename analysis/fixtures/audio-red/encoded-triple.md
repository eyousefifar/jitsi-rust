Source: reference/lib-jitsi-meet/modules/red/red.spec.ts:108-118 ("adds redundancy on the first, second and third packet", third output)
Record: analysis/records/lib-jitsi-meet/modules/red/red.spec.md
Composition: 2 redundant blocks (ef 1e 00 01 = F1,PT111,ts-off 1920,len 1; ef 0f 00 02 = F1,PT111,ts-off 960,len 2) + primary header 6f (PT111) + payloads de / ad be / ef ff ff
The record's "one encoded triple": primary plus two redundant blocks, PT 111.
