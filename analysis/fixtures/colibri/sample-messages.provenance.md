# sample-messages.json

Source: reference/jitsi-videobridge/jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt
Record: analysis/records/jitsi-videobridge/jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.md
Record: analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.md

Each array element is a byte-verbatim JSON literal from BridgeChannelMessageTest.kt (raw strings or trimIndent raw strings; per-message origin listed below). They are spliced into a JSON array without altering any message bytes. The parse surface is the BridgeChannelMessage @JsonSubTypes catalog (colibriClass: ClientHello, ServerHello, EndpointMessage, EndpointStats, LastNChangedEvent, DominantSpeakerEndpointChangeEvent, EndpointConnectivityStatusChangeEvent, ForwardedSources, VideoSourcesMap, AudioSourcesMap, SyntheticSourceSendingChangeEvent, SenderSourceConstraints, AddReceiver, RemoveReceiver, ReceiverVideoConstraints, SourceVideoTypeMessage, ReceiverAudioSubscription, ConnectionStats, VideoTypeMessage).

Per-message origin:
- EndpointMessage: companion ENDPOINT_MESSAGE
- EndpointMessage (forwarded msgPayload face-box): line 168 (round-trip guard)
- VideoConstraints (payload object, no colibriClass): companion VIDEO_CONSTRAINTS
- ReceiverVideoConstraints (all fields): companion RECEIVER_VIDEO_CONSTRAINTS
- ReceiverVideoConstraints (fields missing): companion RECEIVER_VIDEO_CONSTRAINTS_EMPTY
- VideoTypeMessage desktop_high_fps: lines 324-329
- SourceVideoTypeMessage desktop_high_fps: lines 360-366
- VideoSourcesMap: lines 402-408 (trimIndent)
- AudioSourcesMap: lines 447-453 (trimIndent)
- ReceiverAudioSubscription include+exclude: lines 554-561
- ReceiverAudioSubscription defaults: lines 571-575
- ReceiverAudioSubscription legacy mode=All: lines 585-590
- ReceiverAudioSubscription legacy mode=None: lines 599-605
- ReceiverAudioSubscription legacy mode=Include: lines 614-621
- ReceiverAudioSubscription legacy mode=Exclude: lines 630-636
- DominantSpeakerEndpointChangeEvent (wrong field type; parse-rejected): line 121
- DominantSpeakerEndpointChangeEvent (missing field; parse-rejected): line 117
- unknown colibriClass (parse-rejected): line 68

No verbatim literals exist upstream for the remaining classes (ServerHello, ClientHello, EndpointStats, LastNChangedEvent, EndpointConnectivityStatusChangeEvent, ForwardedSources, SyntheticSourceSendingChangeEvent, SenderSourceConstraints, AddReceiver, RemoveReceiver, ConnectionStats): their wire bytes are only produced at runtime by toJson(); see the class field lists in reference/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt.
