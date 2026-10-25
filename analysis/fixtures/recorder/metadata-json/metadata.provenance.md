Source: reference/jibri/src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt
        (RecordingMetadata data class, lines 85-101; metadata.json written at lines 251-260 into
        <recordings-directory>/<sessionId>/metadata.json), reference/jibri/src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt
        (callUrl = "$baseUrl/$callName" or with urlParams "$baseUrl/$callName#p1&p2"),
        reference/jibri/src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt
        (line 186: getParticipants() returns listOf(mapOf("a" to "b")); line 198: asserts
        <recordingsDir>/<sessionId>/metadata.json exists)
Record: analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.md

Shape extracted verbatim: top-level keys "meeting_url" (JsonProperty on RecordingMetadata.meetingUrl,
built from CallParams.callUrlInfo.callUrl with the ExternalAPIPageTest literals
https://meet.example.com + testroom) and "participants" (the window._jibriParticipants values;
the FileRecordingJibriServiceTest stub value {"a": "b"} is quoted verbatim). Any
additionalMetadata map is flattened at the top level (JsonAnyGetter, lines 94-101); the
participants entries are the lib-jitsi-meet identity objects seeded by
injectParticipantTrackerScript (see recorder/appcallpage-probes/tracker-scripts.txt). Written
only when media was recorded, otherwise the session directory is deleted.
