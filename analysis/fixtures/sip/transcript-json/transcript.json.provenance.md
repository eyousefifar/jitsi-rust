Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/Transcript.md

Full LocalJsonTranscriptHandler transcript document (header keys, events array,
participant objects). START/END never appear inside "events": they become start_time and
end_time; WILL_END is a transient event (Transcript.willEnd does not store it) and only
feeds the status extension. Event values are the enum toString() names: JOIN, LEAVE,
RAISE_HAND, SPEECH. Empty text values are neutral placeholders; no upstream sample
transcript text exists (no transcription test in the jigasi tree).
