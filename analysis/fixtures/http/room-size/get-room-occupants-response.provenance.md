Source: reference/jitsi-meet/resources/prosody-plugins/mod_muc_size.lua (lines 161-255)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_size.md

The {"participants":N} body is the exact wire format (string-concatenated in the Lua
source, line 198); the occupant array keys (jid, email, display_name) are verbatim
push keys (lines 236-240). The <...> values are placeholders: upstream has no example
payload literals.
