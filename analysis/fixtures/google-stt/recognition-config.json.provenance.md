Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.md

RecognitionConfig field mapping (protobuf; shown as JSON for the port).
- encoding: request AudioFormat encoding "LINEAR" maps to LINEAR16; anything else throws.
- sampleRateHertz: runtime value from the TranscriptionRequest audio format (null here).
- languageCode: request locale toLanguageTag(), validated against supported-language-tags.json;
  the value shown is jigasi's default transcription tag.
- model: config org.jitsi.jigasi.transcription.google_model, default "latest_long".
- maxAlternatives: MAXIMUM_DESIRED_ALTERNATIVES = 0 (server returns at most one).
- speechContexts: phrases from ActionServicesHandler (no-op when none configured).
StreamingRecognitionConfig adds interimResults = true (RETRIEVE_INTERIM_RESULTS).
Stream chaining: sessions terminate after STREAMING_SESSION_TIMEOUT_MS = 2000 ms idle and
after a 60000 ms (INTERVAL_LENGTH_MS) cost interval; interim results are only forwarded
when result stability > 0.8, and unchanged stable transcripts are dropped (latestTranscript dedupe).
