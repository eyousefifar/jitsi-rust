Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.md

Request body of the Microsoft Translator v3 /translate call. Gson is built with
disableHtmlEscaping(). Content type application/json. The `Text` value is the runtime
source text; left empty here because no upstream sample text exists.
The POST URL is `<endpoint>/translate?api-version=3.0` plus `&from=<primary>` only when
the primary source language code is not `auto`, plus `&to=<primary>`; endpoint default
`https://api.cognitive.microsofttranslator.com`, api-version default `3.0`.
Headers: `Accept: application/json`, `Content-type: application/json`,
`Ocp-Apim-Subscription-Key: <subscription key>`, and
`Ocp-Apim-Subscription-Region: <region>` only when the region property is non-empty.
Primary language code = language.replaceAll("[-_A-Z].*", ""), `auto` when null
(e.g. `en-GB`, `en_GB`, `enGB`, `zh-CN`, `zh-TW` -> `en`/`zh`).
