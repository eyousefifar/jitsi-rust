Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.md

Config org.jitsi.jigasi.transcription.vosk.websocket_url. When the value parses as a
JSON object it routes per source language (default fallback language "en" when the
participant source language is null; a missing key logs an error and drops frames).
The `en` key and the default URL "ws://localhost:2700" are upstream literals; other
language keys are deployment values not present upstream.
