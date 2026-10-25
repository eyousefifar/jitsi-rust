Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.lua
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.md

The two 404 bodies, verbatim json.encode output of the Lua literals: missing brewery
room ("Brewery room was not found") and no eligible occupant ("Jigasi not found").
Occupant selection: skip the focus resource, skip occupants whose stats set
supports_sip=false, skip occupants with no colibri stats element (warning), pick the
lowest stress_level. IQ id is sha256 of 8 random bytes (hex).
