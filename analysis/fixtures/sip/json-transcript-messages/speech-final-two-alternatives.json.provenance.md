Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.md

Single-result MUC message (createTranscriptionJSONObject): the "event" object plus
type "transcription-result" (JSON_VALUE_TYPE_TRANSCRIPTION_RESULT, added last).
Two alternatives per the record's golden requirement. All key names are the upstream
constants (JSON_KEY_*): event, timestamp (epoch millis number), participant, transcript,
language, is_interim, message_id (UUID string), stability, confidence. The empty text
values are neutral placeholders (no upstream sample transcript text exists); confidence
1.0 is TranscriptionAlternative.DEFAULT_CONFIDENCE; stability 0.0 is the sentinel default
of TranscriptionResult; timestamp 0 and the nil message_id are ordering/id placeholders.
