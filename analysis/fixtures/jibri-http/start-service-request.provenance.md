Source: reference/jibri/src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt (StartServiceParams),
        reference/jibri/src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt (CallParams/CallUrlInfo),
        reference/jibri/src/main/kotlin/org/jitsi/jibri/config/Config.kt (XmppCredentials),
        reference/jibri/src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt (SipClientParams),
        reference/jibri/src/main/kotlin/org/jitsi/jibri/RecordingSinkType.kt
Record: analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.md

Field names are the Kotlin val names serialized by Jackson. Values are verbatim literals
from the cited tests: sessionId "session_id" and call domain/credentials from
jibri/src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt (baseUrl, callXmppDomain,
xmppCallUsername, xmppCallPassword, port 5222), SIP address from
SipGatewayJibriServiceTest.kt ("sipAddress@sip.8x8.vc"). null fields are omitted on the
wire (Jackson NON_NULL); they are shown here to pin the schema.
