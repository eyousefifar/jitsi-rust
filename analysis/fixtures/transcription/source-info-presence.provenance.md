Source: reference/jigasi/src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java
Record: analysis/records/jigasi/src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.md

Mute flush trigger: a presence extension SourceInfo (element name and namespace
verbatim from getExtensionElement("SourceInfo", "jabber:client")) whose text is JSON;
any key ending in "a0" whose value has muted:true flushes that participant's audio
buffer. The minimal key "a0" and muted:true are the suffix/flag named by the record;
real keys carry the participant identifier before the a0 suffix.
