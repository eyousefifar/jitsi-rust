Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.md

POST body, built with Gson disableHtmlEscaping(). Keys and the literal values
"format":"text" and "api_key":"" are verbatim from the source. `q` is the runtime text;
`source`/`target` are getPrimaryLanguageCode(lang) = lang.replaceAll("[-_A-Z].*", ""),
`auto` when the language is null (e.g. `en-GB`, `en_GB`, `enGB`, `zh-CN` -> `en`/`zh`).
POST target: config org.jitsi.jigasi.transcription.libreTranslate.api_url, default
"http://libretranslate:5000/translate". Headers: Accept and Content-type application/json.
Non-200 or IOException returns "".
