Source: reference/jigasi/src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.md

createSIPJSONAudioMuteRequest / createSIPJSONAudioMuteResponse shapes. The `id` of a
request is a runtime UUID.randomUUID() (empty here; no upstream sample id) and the response
echoes the request's id. status is "OK" on success, "FAILED" otherwise. The wrapper keys
muteRequest/muteResponse are labels of this fixture, not part of the wire format.
