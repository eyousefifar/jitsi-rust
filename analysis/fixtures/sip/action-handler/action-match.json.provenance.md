Source: reference/jigasi/src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.md

notifyActionServices match payload: createTranscriptionJSONObject of the modified
result (phrase stripped, text after the phrase kept) plus "room_name" added last.
Posted with Util.postJSON to the action URL. Empty text/room_name placeholders.
