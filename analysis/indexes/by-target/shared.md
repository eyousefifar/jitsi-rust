# Target: shared

10 record(s), dependency order (linked-as-dependency first).

- [x] `docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua` — xmpp.deployment.mainreplace/mediumlinks 37
- [x] `docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua` — xmpp.deployment.globalreplace/lowlinks 10
- [x] `docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua` — xmpp.auth.ldapreplace/lowlinks 2
- [x] `docker-jitsi-meet:web/rootfs/defaults/settings-config.js` — client.config.defaultsadapt/lowlinks 3
- [x] `docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua` — xmpp.auth.ldapreplace/lowlinks 1
- [x] `docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua` — xmpp.deployment.breweryreplace/lowlinks 5
- [x] `docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua` — xmpp.deployment.visitorsreplace/mediumlinks 15
- [x] `docker-jitsi-meet:web/rootfs/defaults/system-config.js` — deployment.webreference/lowlinks 3
- [x] `docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_http_health.lua` — xmpp.ops.healthport/lowlinks 1
- [x] `docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_muc_moderation.lua` — xmpp.muc.moderationport/mediumlinks 2
