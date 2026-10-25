Source: reference/jitsi-videobridge/jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt (copied verbatim byte-for-byte from the Kotlin literals)
Record: analysis/records/jitsi-videobridge/jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.md
Also cited by: analysis/records/jitsi-videobridge/jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.md
Profile (SrtpProfileInformation): cipherKeyLength=16, cipherSaltLength=14, cipherName=1 (AES-CM), authFunctionName=1 (HMAC-SHA1), authKeyLength=20, rtcpAuthTagLength=10, rtpAuthTagLength=10
TLS role: TlsRole.CLIENT
Files: keying_material.bin (60B master key+salt), enc_rtp.bin/dec_rtp.bin (incoming SRTP -> expected RTP), enc_rtcp.bin/dec_rtcp.bin (incoming compound SRTCP -> expected RTCP), plain_rtp_out.bin/enc_rtp_out.bin (outgoing RTP -> expected SRTP), plain_rtcp_out.bin/enc_rtcp_out.bin (outgoing RTCP -> expected SRTCP)
Hex twins with provenance headers live in ../rtp/srtp/.
