Source: reference/jitsi-meet/resources/prosody-plugins/mod_reservations.lua (parse_conference_response, lines 395-469)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/mod_reservations.md

Keys, validation rules and accepted types are extracted verbatim from the Lua source
(`name` lowercased match, `id`, `mail_owner`, numeric `duration`, optional numeric
`max_occupants` >= 1, optional boolean/"true" `lobby`, optional string `password`,
`start_time` parsed by datetime.parse). The `<...>` values are placeholders: the
upstream module contains no example payload literals.
