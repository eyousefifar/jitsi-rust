Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_census.lua (header JSON format lines 9-21; handle_get_room_census lines 52-98: room_name/participants/created_time plus the leaked flag; empty-list handling forces [] at line 95)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_census.md

GET /room-census response shape (unauthenticated endpoint, internal use only).
Verbatim shape from the module: room_census array of {room_name: room jid,
participants: occupant count minus focus, created_time: room.created_timestamp,
leaked: true when every participant has no live full session}.
