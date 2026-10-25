Source: reference/jitsi-meet/resources/prosody-plugins/token/jwk.lib.lua (PEM-to-JWK conversion: base64url 'n'/'e' of the RSA public key from the DER SubjectPublicKeyInfo) ; reference/jitsi-meet/tests/prosody/fixtures/test-asap-public.pem (copied verbatim as test-asap-public.pem)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/token/jwk.lib.md ; analysis/records/jitsi-meet/resources/prosody-plugins/token/util.lib.md

test-asap-public.jwk.json is the JWK form of the copied upstream test key (test-asap-key,
kid required by mod_auth_token per tests/prosody/helpers/jwt.js lines 16-19, which derives the
public key fetch URL as <asap_key_server>/<sha256hex(kid)>.pem). The JWK was computed directly
from the upstream PEM with the same conversion jwk.lib.lua performs (base64url of the raw
big-endian modulus and exponent); nothing was invented.
