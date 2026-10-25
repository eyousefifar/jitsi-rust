# Source: reference/lib-jitsi-meet/modules/sdp/SDP.spec.ts (toJingle/fromJingle/cryptex vectors)
# Record: analysis/records/lib-jitsi-meet/modules/sdp/SDP.spec.md and analysis/records/lib-jitsi-meet/modules/sdp/SDP.md

- to-jingle-input.sdp: the toJingle suite input SDP (used by 'correctly groups ssrcs lines that are not in
  order' and 'put source names as source element attributes'). The expected jingle is asserted attribute-by
  attribute upstream, not as a literal XML document, so no expected-XML file exists for it.
- from-jingle-full.xml / from-jingle-expected.sdp: the full SDP<->jingle pair (verbatim template literals).
- from-jingle-no-sources.xml: bare-description contents edge case.
- cryptex-*.xml: the three fingerprint/cryptex jingle vectors (SDP.spec.ts:1429-1606).
