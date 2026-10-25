Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.lua
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.md

POST /invite-jigasi body; requires Content-type application/json and a non-empty
decodable payload with non-empty "conference" and "phoneNo"; anything else is 400.
Authorization: Bearer <system token> required (verified via token/util.lib.lua ASAP key
server; the token value is never in-tree). The conference/phoneNo values are runtime.
