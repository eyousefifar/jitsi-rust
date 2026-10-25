# rest-create-request.json

Source: reference/jitsi-videobridge/doc/rest-colibri2.md (POST /colibri/v2/conferences/ request example), verbatim.
Record: analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.md (fact 4: POST parses the body with Colibri2JSONDeserializer.deserializeConferenceModify).
Accepted verbatim as a REST create body: it is a valid ConferenceModify JSON object (same schema as colibri2/json/all-fields.json).
