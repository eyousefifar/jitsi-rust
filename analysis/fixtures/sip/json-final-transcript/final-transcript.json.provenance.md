Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.md

Final transcript document (JSONFormatter.finish / addTranscriptDescription). Golden per
the record: empty room URL -> and empty room name -> so the "room_name" and "room_url"
keys are OMITTED (upstream puts them only when non-empty). start_time/end_time are
Instant.toString() (empty placeholders shown at epoch). Events are the sorted union of
speech/join/leave/raise-hand events; timestamps 0..3 are increasing placeholders pinning
the earliest-to-latest sort (Collections.sort of TranscriptEvent); input event order may
be arbitrary. Only final (non-interim) results become stored speech events.
