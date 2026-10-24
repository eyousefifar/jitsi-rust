Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_kick_participant.lua (request format documented in header comment lines 26-32 and handle_kick_participant lines 141-200)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_kick_participant.md

PUT /kick-participant?room=<room-name>[&prefix=<subdomain>] with Content-Type: application/json and
Authorization: Bearer <system-token>. Exactly one of participantId (matches the occupant nick/resource)
or number (matches a SIP jigasi participant whose display name starts with the number) must be provided.
Responses: 200 participant kicked; 400 missing/invalid params; 403 token problems; 404 room or participant not found.
The participantId value above is the upstream placeholder form from the header comment.
