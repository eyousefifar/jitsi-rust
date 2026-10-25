Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/Transcript.java + TranscriptEvent.java + SpeechEvent.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.md

The event sequence the record pins: start -> joins -> speech -> will-end -> end (plus
leave/raise-hand variants). Timestamps 0..6 are increasing placeholders pinning the sort
order (TranscriptEvent natural order, earliest to latest); real values are epoch millis
(Instant.toEpochMilli()). START/END carry no participant (upstream constructor without
participant; participant null); JOIN/LEAVE/RAISE_HAND/SPEECH carry the participant block.
The interim-proof the record asks for: interim results are never stored as speech events
(Transcript.notify drops isInterim results). The SPEECH line above is final for that
reason. Event names are TranscriptEventType enum toString() values.
