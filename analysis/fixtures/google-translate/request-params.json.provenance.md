Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.md

Parameters the Java SDK `Translate.translate(text, sourceLanguage, targetLanguage,
model)` call sends on the wire. `model=nmt` is the literal TranslateOption.model("nmt");
`source`/`target` are TranslateOption.sourceLanguage/targetLanguage of the runtime
languages (left empty); `q` is the runtime text (left empty). No upstream recorded
request/response pair exists; a live capture is still needed to pin the exact URL
(https://translation.googleapis.com/language/translate/v2) and response envelope.
