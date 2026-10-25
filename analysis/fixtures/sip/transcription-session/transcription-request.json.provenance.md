Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.md

TranscriptionRequest fields: audio byte[] (null here; runtime), AudioFormat with
encoding "LINEAR" (the string the services switch on) and a runtime sample rate, and
durationInMs computed via format.computeDuration(audio.length) (-1 when the format is
absent). locale is a java.util.Locale expected to carry language and region; "en-US" is
jigasi's default tag used as the placeholder. The file is the field-shape contract, not
a captured wire message (requests are in-process objects upstream).
