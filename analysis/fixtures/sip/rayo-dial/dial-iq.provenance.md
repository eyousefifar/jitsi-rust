Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.lua
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_jigasi_invite.md

Attribute provenance: to = selected brewery occupant JID (runtime); from = focus JID,
default jigasibrewery@internal.auth.<domain>/focus (runtime); id = sha256 of 8 random
bytes, hex; the dial from value is the upstream literal 'fromnumber' (placeholder in
the Lua source; jigasi does not read it - see the record's open question 2); to = the
phoneNo from the request (runtime, empty here). Routed through the brewery room.
