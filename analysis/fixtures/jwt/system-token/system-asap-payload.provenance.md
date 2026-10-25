Source: reference/jitsi-meet/tests/prosody/helpers/jwt.js (mintSystemToken lines 130-145: sub 'system.localhost', room '*', kid 'test-system-asap-key'; SYSTEM_ASAP_KID line 28)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_end_meeting.md ; analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_kick_participant.md ; analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.md

System token payload used by the HTTP API modules (mod_muc_end_meeting POST /end-meeting,
mod_muc_kick_participant PUT /kick-participant). Signed RS256 with the dedicated system key pair
whose public keys are served from prosody_password_public_key_repo_url (test: /test-observer/system-asap-keys/).
Not bound to a room: room '*' means no room claim / room ownership check; the calling service
decides which room to act on. Login tokens (test-asap-key) are rejected by the system key server
and system tokens are rejected by the login key server (asap_key_server).
iat/exp are the helper's now/now+3600 shape with a representative unix timestamp.
