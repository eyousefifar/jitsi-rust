Source: reference/jigasi/src/main/java/org/jitsi/jigasi/TranscriptionGateway.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/TranscriptionGateway.md

Remote transcription selection: GET <remoteTranscriptionConfigUrl>?conferenceFullName=<ctx>
(ASAP-signed with the configured aud/kid/PEM key path when present) expects a JSON
response with a "transcriberType" property (property name verbatim; value is a service
class name, runtime/deployment-specific and left empty). When absent or non-200 the
config property fallback and finally Google are used.
