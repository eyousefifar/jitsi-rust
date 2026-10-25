Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.md

POST body for a final result: the transcription event object with "room_name" added
(JSON_KEY_FINAL_TRANSCRIPT_ROOM_NAME) and event forced to "SPEECH". Interim results are
dropped (not POSTed). The body is posted with Util.postJSON to every configured URL
(comma-separated, trimmed). room_name/text are runtime; empty here.
