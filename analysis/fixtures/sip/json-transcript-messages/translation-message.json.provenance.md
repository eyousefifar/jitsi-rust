Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.md

createTranslationJSONObject: event object plus type "translation-result",
language = TranslationResult.getLanguage() (target language, runtime; empty here),
text = translated text under the same "text" key as alternatives
(JSON_KEY_ALTERNATIVE_TEXT), message_id = the transcription result's message UUID.
