# transport-restart-refusal.json

Source: reference/jitsi-videobridge/doc/rest-colibri2.md (PATCH /colibri/v2/conferences/{meetingId} response example), verbatim.
Record: analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.md (fact 4: a conference-modified that omits <transport> for an endpoint means the restart was declined; a present transport means started or kept; also reference/jicofo .../Colibri2Session.kt restartIce: null transport -> endpointIceRestartFailed).
Record: analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.md

This is the only verbatim upstream artifact whose endpoint carries no transport beside requests that do: the endpoint "79f0273e" appears with a transport in colibri2/json/conference-modified-with-transport.{xml,json}; here it appears with the transport omitted — the wire-visible refusal shape. No verbatim XML IQ for the refusal pair exists upstream; see the paired XML/JSON goldens for the accepted shape.
