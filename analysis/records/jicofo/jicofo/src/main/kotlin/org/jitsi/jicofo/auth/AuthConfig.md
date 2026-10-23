---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt
lang: kt
loc: 92
kind: source
priority: 1
target: focus
subsystem: control.auth
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["login-url family"]
rust_crates: [serde, config]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ExternalJWTAuthority.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt]]"
---
## Purpose

Configuration for the authentication service (docs/07 config layer). It decides whether authentication is enabled and which authority type to build: XMPP domain or external JWT.

## In the system

Consumed once at startup by `JicofoServices.createAuthenticationAuthority`, which switches on `AuthConfig.config.type` and constructs the matching authority or disables the service (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:185-201). `authConfig` there is the same singleton (`AuthConfig.config`, AuthConfig.kt:71-73). No other readers.

## Behavior notes

1. `enabled` is true when the legacy `org.jitsi.jicofo.auth.URL` property holds any value, checked in both legacy and new config sources; otherwise the new key `jicofo.authentication.enabled` decides (AuthConfig.kt:27-33).
2. `loginUrl` reads the legacy property and strips the `XMPP:` or `EXT_JWT:` type prefix; the new key is `jicofo.authentication.login-url` and needs no stripping (lines 35-40, 88-92).
3. `authenticationLifetime` reads legacy `org.jitsi.jicofo.auth.AUTH_LIFETIME` as milliseconds, or new `jicofo.authentication.authentication-lifetime` (lines 42-47).
4. `enableAutoLogin` is the inverse of legacy `DISABLE_AUTOLOGIN`, or new `jicofo.authentication.enable-auto-login` (lines 49-52).
5. `type` is `NONE` while disabled; otherwise derived from the legacy URL prefix (`XMPP:` -> XMPP, `EXT_JWT:` -> JWT) or new `jicofo.authentication.type` (lines 54-66).
6. Fallback order matters: every property tries the legacy key first, then the new key. The metaconfig layer fails fast on ambiguous duplicate definitions (upstream `config { }` semantics; unverified detail of jicoco, resolve when porting config loading).

## Rust design

A plain `AuthConfig` struct deserialized in the focus config module: `enabled: bool`, `login_url: Option<String>`, `authentication_lifetime: Duration`, `enable_auto_login: bool`, `auth_type: AuthType` with `enum AuthType { Xmpp, Jwt, None }`. Load with `serde` from the single TOML/env config (docs/07 section 3), then normalize: `enabled = enabled || login_url.is_some()`, and derive `auth_type` from the login-url prefix when the explicit type is absent. Port `strip_type` (lines 88-92) verbatim; the constructor in `JicofoServices` passes the stripped string as the XMPP domain.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Read once at startup. Upstream's lazy `by config` delegates cache after first access (lines 27-66); the Rust port reads config once with no equivalent cost. |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/auth/AuthConfigTest.kt`. It covers: legacy URL present implies enabled and typed; `XMPP:` and `EXT_JWT:` prefix stripping; explicit new-style keys; disabled default. No fixtures needed; config-only.

## Open questions

none
