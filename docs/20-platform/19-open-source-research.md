# 19 — Open-Source Library and Project Research

| Field | Value |
|---|---|
| Document | 20-platform/19-open-source-research |
| Status | Research |
| Date | 2026-12-09 |
| Applies to | Every module; dependency selection; architecture |

## 1. Purpose

This document records the open-source projects and Rust crates that can accelerate the platform. It separates four cases:

1. **Use directly** — mature, licensed, and fits the interface.
2. **Fork, patch, or extend** — right base, but a gap we must fill.
3. **Study only** — good architecture, wrong language, license, or abstraction.
4. **Avoid** — license conflict, abandoned, or unrelated despite the name.

The goal is not to clone a project. The goal is to use the best parts, learn the architecture, and keep the platform coherent. The execution handoff is in `20-research-handoff.md`.

## 2. Method

Sources checked on 2026-12-09:

- crates.io metadata: version, downloads, repository, last update.
- GitHub repository metadata: stars, license, last push.
- Source files for the claims that matter (API, codec support, SRTP profiles, HLS features).
- Project documentation for architecture and production claims.

Numbers are snapshots. They are not a quality score by themselves.

## 3. Executive verdict

The platform has a strong Rust foundation available:

- **Live distribution:** `moq-dev/moq` is the best fit by a wide margin. It is a layered Rust stack for exactly the design: relay, cache, fan-out, JIT transcode, archive, HLS, WHIP/WHEP, SRT, RTMP, FFI.
- **Meets:** `str0m` is the best sans-IO WebRTC core for a custom SFU. `mediasoup`'s Rust crate is the strongest proven SFU alternative and a benchmark/reference. `crabkit` is the best recent Rust SFU architecture reference (thread-per-core io_uring, zero-copy fan-out).
- **Codecs:** `moq-video` and `moq-transcode` are excellent for H.264/H.265 and GPU transcode. **AV1 encode is a real gap**: `moq-video` explicitly does not wire AV1 encode, and `moq-transcode` output is H.264/H.265. We must add AV1 encode via NVENC AV1 or SVT-AV1.
- **HLS fallback:** `moq-hls` exports HLS/CMAF but does not implement LL-HLS parts. For true LL-HLS, use Xiu's `hls` crate or build the partial-segment layer.
- **SRTP:** neither `str0m` nor `webrtc-srtp` supports all six Jitsi profiles or a replay-off switch. `libsrtp` does: all profiles plus `srtp_policy_set_window_size(0)` to disable replay. Use it behind a trait or patch `str0m`.
- **Rust runtime:** `compio` and `moq-uring` are the active thread-per-core choices. `monoio`, `glommio`, and `tokio-uring` are less active.
- **XMPP:** `xmpp-rs` is active and useful for the focus client. MUC server support is weak; keep the custom server. The `jingle` and `colibri` crates on crates.io are unrelated projects — do not use them for Jitsi.

## 4. Live distribution and relay

| Project / crate | Lang | License | Maturity | Role | Verdict |
|---|---|---|---|---|---|
| `moq-dev/moq` | Rust | Apache-2.0/MIT | 1.6k stars; very active; `moq-net` 319k downloads | Full MoQ stack: relay, cache, cluster, transcode, archive, HLS, WHIP/WHEP, SRT, RTMP, FFI | **Use directly** |
| `moq-relay` | Rust | Apache-2.0/MIT | 108k downloads; active | Core/edge relay, cache, cluster, auth, metrics | **Use / fork** |
| `moq-transcode` | Rust | Apache-2.0/MIT | 2.4k downloads; active | JIT per-rung transcode | **Use / extend for AV1** |
| `moq-archive` | Rust | Apache-2.0/MIT | 0.0.27, 596 downloads | Object-store archive and VOD | **Use, test heavily** |
| `moq-hls` | Rust | Apache-2.0/MIT | 2.7k downloads | HLS/DASH export and import; no LL-HLS parts | **Use for HLS; add LL-HLS** |
| `moq-webrtc` | Rust | Apache-2.0/MIT | 0.22.2, 72 downloads | WHIP/WHEP gateway on `str0m`/`rind` | **Spike; young** |
| `moq-srt` | Rust | Apache-2.0/MIT | 2.6k downloads | Pure Rust SRT gateway, no FFmpeg | **Use** |
| `moq-rtmp` | Rust | Apache-2.0/MIT | 2.9k downloads | Pure Rust RTMP/E-RTMP gateway | **Use for OBS gateway** |
| `moq-rtsp` | Rust | Apache-2.0/MIT | 0.0.3 | RTSP gateway | **Watch** |
| `moq-uring` | Rust | Apache-2.0/MIT | 947 downloads; Linux 6.12+ | Thread-per-core io_uring QUIC/UDP | **Use for edge** |
| `kuic` | Rust | Apache-2.0/MIT | 0.1.1, 736 downloads | Sans-IO QUIC fork of `quinn-proto` | **Use via MoQ** |
| `moq-ffi` / `libmoq` | Rust | Apache-2.0/MIT | 3.8k / 3.3k downloads | UniFFI and C ABI for RN/native | **Use for RN** |
| `Xiu` | Rust | MIT | 0.16, 43k downloads; active | Pure Rust RTMP/RTSP/WHIP/WHEP/SRT/HLS/LL-HLS/CMAF, zero-copy | **Use crates / study** |
| `xsrt` | Rust | MIT | 0.2, new | Pure Rust SRT | **Use or compare to `moq-srt`** |
| `xwebrtc` | Rust | MIT | 0.4, 13k downloads | WHIP/WHEP | **Alternative to `moq-webrtc`** |
| `hls` (Xiu) | Rust | MIT | 0.6, 41k downloads | HLS/LL-HLS/CMAF packing | **Use for LL-HLS fallback** |
| `rtmp` (Xiu) | Rust | MIT | 0.7, 49k downloads | RTMP/Enhanced RTMP | **Alternative to `moq-rtmp`** |
| `mediamtx` | Go | MIT | 20.8k stars; active | RTMP/SRT/WebRTC/RTSP/LL-HLS/MoQ server | **Study / gateway alternative** |
| `SRS` | C++ | MIT | 29k stars | RTMP/HLS/WebRTC | **Study / fallback** |
| `OvenMediaEngine` | C++ | AGPL-3.0 | 3.3k stars | Sub-second LL-HLS/WebRTC | **Avoid for closed server; study** |
| `Janus` | C | GPL-3.0 | 9.2k stars | WebRTC gateway | **Avoid; study** |
| `LiveKit` | Go | Apache-2.0 | 22.6k stars | SFU, egress, HLS, RN SDK | **Study; benchmark** |
| LiveKit Egress | Go | Apache-2.0 | 383 stars | Composite, HLS, RTMP egress | **Study; not primary** |

### 4.1 Verdict

Use `moq-dev/moq` as the live backbone. It is the only stack that matches the product shape end-to-end. Use Xiu's `hls` crate for LL-HLS until `moq-hls` grows partial segments. Keep `mediamtx` as an operational fallback/reference. Do not build the relay from zero.

## 5. Meets SFU and WebRTC

| Project / crate | Lang | License | Maturity | Role | Verdict |
|---|---|---|---|---|---|
| `str0m` | Rust | MIT | 0.26.0; 3.8M downloads; 680 stars; active | Sans-IO WebRTC: ICE, DTLS, SRTP, RTP, BWE, simulcast | **Use for custom SFU** |
| `webrtc-rs` | Rust | Apache-2.0 | 0.21.3; 10.8M downloads; 5.2k stars | Full async WebRTC | **Reference / fallback** |
| `mediasoup` Rust crate | Rust + C++ | ISC | 0.36.0; 686k downloads; active | ORTC SFU: ICE/DTLS/RTP, simulcast, SVC, BWE, data | **Spike as proven SFU** |
| `crabkit` | Rust | Apache-2.0 | v0.1; 4 stars; active | Thread-per-core io_uring LiveKit-compatible SFU | **Study architecture** |
| `LiveKit` | Go | Apache-2.0 | 22.6k stars | Proven SFU, dynacast, egress | **Study** |
| `Pion` | Go | MIT | 17k stars | WebRTC primitives; Telegram group SFU uses it | **Study** |
| `ion-sfu` | Go | Apache-2.0 (verify) | Pion-based SFU | **Study** |
| `Galène` | Go | MIT (verify) | Lightweight SFU | **Study** |
| `Janus` | C | GPL-3.0 | 9.2k stars | Gateway | **Avoid; study** |

### 5.1 Verdict

Two viable paths for the meets SFU:

- **A: `str0m` + custom pipeline** — best long-term control, fully Rust, fits Jitsi projection/rewriting, but SRTP and BWE gaps.
- **B: `mediasoup` Rust crate** — fastest path to a proven SFU with SVC/BWE, but C++ worker and ORTC abstraction. The Jitsi Colibri2 adapter is non-trivial.

Recommendation: run a **two-week spike comparing A and B** on the same 6-participant scenario. Use A for the product if the SRTP gap is solved; keep B as a benchmark and a fallback. Borrow crabkit's runtime design and mediasoup's SVC/BWE algorithms regardless.

## 6. QUIC and io_uring

| Crate | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `quinn` / `quinn-proto` | Apache-2.0 | 483M downloads; 5.3k stars; active | General QUIC | **Use for control/other** |
| `kuic` | Apache-2.0/MIT | 0.1.1; low downloads | Sans-IO QUIC for MoQ | **Use via `moq-net`** |
| `quiche` | BSD-2-Clause | 12.9k stars; active | QUIC/HTTP3 | **Alternative / study** |
| `s2n-quic` | Apache-2.0 | 1.4k stars; active | AWS QUIC | **Alternative** |
| `compio` | MIT | 0.20 beta; 1.9k stars; active | Thread-per-core io_uring/IOCP/polling | **Use for bridge/edge** |
| `moq-uring` | Apache-2.0/MIT | 947 downloads; Linux 6.12+ | Specialized MoQ io_uring worker | **Use for live edge** |
| `io-uring` | Apache-2.0/MIT | 78M downloads; active | Raw io_uring | **Use if needed** |
| `monoio` | Apache-2.0 | 5.1k stars; last push 2024 | Thread-per-core io_uring | **Study; less active** |
| `glommio` | Apache-2.0 | 3.6k stars; last push 2024 | Thread-per-core | **Study; less active** |
| `tokio-uring` | MIT | 4M downloads; last push 2024 | Tokio + io_uring | **Avoid for new code** |

### 6.1 Verdict

Use `moq-uring` for the live edge. Use `compio` for the bridge if we need a thread-per-core runtime beyond `str0m`'s own loop. Keep `quinn` for general QUIC (control, HTTP/3). Do not build the live edge on `tokio`.

## 7. Codecs and transcode

| Crate / project | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `moq-video` | Apache-2.0/MIT | 0.22.2; 9k downloads; active | Native capture/encode/decode; H.264/H.265 encode; AV1 decode | **Use; AV1 encode gap** |
| `moq-transcode` | Apache-2.0/MIT | 0.22.2; active | JIT H.264/H.265 ladder | **Use; AV1 gap** |
| `kodecs-nvenc` | MIT | 0.4.0; active | NVENC/NVDEC bindings, dlopen | **Use; verify AV1** |
| `kodecs-vaapi` | MIT | 0.4.1 | VAAPI encode/decode | **Use** |
| `kodecs-v4l` | MIT | 0.3.0 | V4L2 | **Use** |
| `kodecs-opus` | MIT/Apache | active | Safe Rust Opus | **Use** |
| `SVT-AV1` | Clear BSD | Active, AOMedia | Fast AV1 encoder | **Use via FFI for AV1** |
| `rav1e` | BSD-2-Clause | 4.1k stars; active | Pure Rust AV1 encoder | **Use for VOD/offline; too slow for live** |
| `rav1d` | BSD-2-Clause | 655 stars; active | Pure Rust AV1 decoder | **Use where safe decode matters** |
| `dav1d` / `dav1d-rs` | BSD-2 / MIT | Active | Fast AV1 decode | **Use via FFI** |
| `openh264` | BSD-2-Clause | 2.9M downloads; active | Software H.264 | **Use as fallback** |
| `vvenc` / `vvenc-rs` | Clear BSD | Active | Software HEVC | **Use if hardware absent** |
| `x264` | GPL-2.0 | Old | Software H.264 | **Avoid** |
| `x265` | GPL-2.0 | Old | Software HEVC | **Avoid** |
| `ffmpeg-next` | WTFPL wrapper | 9.8M downloads; active | Broad codecs/muxers | **Use carefully; FFmpeg build license** |
| `gstreamer-rs` | LGPL-2.1 | 14M downloads; active | Pipeline framework | **Use for complex compositor/recording** |
| `libvpx` | BSD-3-Clause | Active | VP8/VP9 | **Use for stock Jitsi compatibility** |
| `opus` | Apache-2.0 | 5M downloads; active | Opus bindings | **Use** |
| `fdk-aac` | Fraunhofer license | 920k downloads | AAC | **Avoid unless license cleared; use platform/FFmpeg AAC** |
| `symphonia` | MPL-2.0 | 3.5k stars; active | Pure Rust demux/decode | **Use for file/analysis** |
| `cpal` | Apache-2.0 | 4k stars | Audio devices | **Use for desktop tools** |
| `rubato` | MIT (verify) | 380 stars | Resampling | **Use** |

### 7.1 AV1 encode gap

This is the most important research finding.

- `moq-video`'s encode table supports **H.264 and H.265** only. Its design note says AV1 encode is intentionally left out: no hardware AV1 encoder is wired, and `rav1e` is too slow for real-time.
- `moq-transcode` therefore outputs H.264/H.265 rungs. It can decode AV1 sources.
- Telegram's `tgcalls` uses **SVT-AV1** for AV1 and falls back to H.265/H.264.

Recommendation:

1. **P3/P4:** ship H.264/H.265 via `moq-video`/`moq-transcode`. Do not block on AV1.
2. **P5:** add an `av1` encoder module:
   - **GPU:** NVENC AV1 (RTX 40 / L4 / L40) via `kodecs-nvenc` if it exposes AV1, or direct NVENC SDK bindings.
   - **CPU:** SVT-AV1 via FFI, low-latency preset, 30 fps cap, for high-value broadcasts.
   - **Fallback:** H.265/H.264.
3. **Client AV1 ingest:** only when the device has a hardware AV1 encoder; otherwise HEVC/H.264. Do not use phone CPU AV1.
4. **Measure** bits and encode cost on the reference hardware. AV1 saves egress but costs encode. The crossover depends on audience size.

## 8. HLS, containers, recording

| Crate / project | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `moq-hls` | Apache-2.0/MIT | 2.7k downloads | HLS/DASH export; no LL-HLS parts | **Use for HLS/VOD** |
| `hls` (Xiu) | MIT | 41k downloads; active | HLS + LL-HLS + CMAF, blocking reload, preload hint | **Use for LL-HLS** |
| `m3u8-rs` | MIT | 1.97M downloads; active | Playlist parser | **Use for control/parse** |
| `dash-mpd` | MIT | 465k downloads; active | DASH parser | **Use if DASH needed** |
| `mp4` | MIT | 16.6M downloads; last 2023 | MP4 reader/writer | **Use with tests** |
| `mp4box` | MIT | 13k downloads; active | MP4 tools | **Use for muxing** |
| `mp4parse` | MPL-2.0 | 4.7M downloads; active | MP4 parser | **Use for parsing** |
| `mpeg2ts` | MIT | 289k downloads; active | MPEG-TS | **Use for SRT/RTMP** |
| `matroska` | Apache-2.0 | 364k downloads; active | Matroska | **Use for loss-tolerant recording** |
| `moq-mux` | Apache-2.0/MIT | 181k downloads | FLV/TS/CMAF demux/mux, codec import | **Use** |
| `moq-archive` | Apache-2.0/MIT | 0.0.27; early | Archive/VOD | **Use, test heavily** |
| `LiveKit Egress` | Apache-2.0 | Go | Composite/record/HLS | **Study** |
| `Jibri` | Apache-2.0 | Java/Chrome | Recording/streaming | **Fallback only** |

### 8.1 LL-HLS gap

`moq-hls` produces HLS/CMAF segments but does not implement `EXT-X-PART`, `EXT-X-PRELOAD-HINT`, blocking playlist reload, or delta updates. Xiu's `hls` crate does.

Recommendation:

- Use `moq-hls` for standard HLS and VOD.
- Use Xiu `hls` (or build the partial layer into `moq-hls`) for true LL-HLS fallback.
- If LL-HLS is not required at launch, standard HLS with 1-2 s segments gives 3-8 s latency and is sufficient for compatibility.

## 9. SRTP, ICE, TURN

| Crate / project | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `str0m` SRTP | MIT | Active | 3 profiles | **Gap** |
| `webrtc-srtp` | Apache-2.0 | 8.2M downloads | 80 + GCM only | **Gap** |
| `libsrtp` | BSD-3-Clause | Mature, Cisco | All six profiles; window size 0 disables replay | **Use via FFI** |
| `srtp` crate | MIT (verify) | 0.7, 2020 | Wraps libsrtp2; AES-CM/NULL, no GCM, no window API | **Extend or bind directly** |
| `turn-server` (`turn-rs`) | MIT | 13k downloads; active | Pure Rust TURN, very fast | **Evaluate; coturn for launch** |
| `coturn` | BSD-3 (verify) | Mature | TURN/STUN | **Keep for launch** |
| `crabkit-turn` | Apache-2.0 | Young | Embedded TURN | **Study** |
| `webrtc-rs/turn` | Apache-2.0 | Active | TURN client/server | **Alternative** |
| `sctp-proto` | Apache-2.0/MIT | 4.6M downloads; active | Sans-IO SCTP | **Use** |

### 9.1 SRTP verdict

`libsrtp` solves the Jitsi parity gap:

- Profiles: `null_null`, `aes128_cm_sha1_80`, `aes128_cm_sha1_32`, `null_sha1_80`, `null_sha1_32`, `aead_aes_128_gcm`, `aead_aes_256_gcm` (plus 192/256 CM).
- `srtp_policy_set_window_size(policy, 0)` disables replay checking (`R-mx-001`).

Use one of:

1. Bind `libsrtp` directly behind `bridge::srtp` and keep `str0m` for ICE/DTLS. This is the lowest-risk path.
2. Extend the `srtp` crate with GCM and window size.
3. Patch `str0m` to use `libsrtp` and expose the profiles.

Do not accept a bridge that cannot decrypt a stock client's profile.

## 10. XMPP and protocol

| Crate / project | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `quick-xml` | MIT | 620M downloads; active | XML tokenizer | **Use** |
| `xmpp-parsers` | MPL-2.0 | 221k downloads; active | Typed XMPP parsers | **Use for focus/client** |
| `tokio-xmpp` | MPL-2.0 | 83k downloads; active | XMPP stream client | **Use for focus** |
| `minidom` | MPL-2.0 | 9.2M downloads | XMPP DOM | **Use sparingly** |
| `sasl` | MPL-2.0 | 156k downloads | SASL | **Use** |
| `jid` | MPL-2.0 | 210k downloads | JID parsing | **Use** |
| `xso` | MPL-2.0 | 89k downloads | Typed XML derive | **Use for custom elements** |
| `hard-xml` | MIT/Apache? | 2.7M downloads | Fast typed XML | **Evaluate** |
| `xmlparser` | MIT | 190M downloads | Low-level parser | **Alternative** |
| `roxmltree` | MIT/Apache | 128M downloads | Read-only DOM | **Use for tools** |
| `jingle` crate | — | 13k downloads | Graphics/rendering, **not XMPP Jingle** | **Avoid** |
| `colibri` crate | — | 27k downloads | Avstack project, **not Jitsi Colibri** | **Avoid** |

### 10.1 Verdict

Use `xmpp-rs` for the focus client and `quick-xml`/`xso` for the custom server. Keep the Jitsi wire models in `proto`. Do not use the `jingle` or `colibri` crates; their names are unrelated.

## 11. Control plane, storage, observability

| Crate | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `axum` | MIT | 660M downloads; active | HTTP API | **Use** |
| `tonic` | MIT | 514M downloads; active | gRPC internal | **Use if needed** |
| `rustls` | Apache-2.0/MIT | 1.2B downloads | TLS | **Use** |
| `jsonwebtoken` | MIT | Active | JWT | **Use** |
| `sqlx` | Apache-2.0 | 212M downloads | Postgres | **Use** |
| `redis` | BSD-3 (verify) | 143M downloads | Redis | **Use** |
| `fred` | Apache-2.0/MIT | 12M downloads; last 2025 | Redis cluster | **Alternative** |
| `nats` | Apache-2.0 | 2.9M downloads | Event bus | **Use or Redis Streams** |
| `object_store` | Apache-2.0 | 122M downloads | S3/GCS/Azure | **Use** |
| `pingora` | Apache-2.0 | 28k stars; active | HTTP/TLS proxy | **Use for HLS edge if self-hosting** |
| `tracing` | MIT | 1.16B downloads | Tracing | **Use** |
| `metrics` | MIT | 141M downloads | Metrics facade | **Use** |
| `opentelemetry` | Apache-2.0 | 363M downloads | OTel | **Use** |
| `prometheus` | Apache-2.0 | 177M downloads | Prometheus | **Use** |

## 12. Testing and FFI

| Crate | License | Role | Verdict |
|---|---|---|---|
| `nextest` | MIT/Apache | Test runner | **Use** |
| `proptest` | MIT/Apache | Property tests | **Use** |
| `arbitrary` + `cargo-fuzz` | MIT/Apache | Fuzzing | **Use** |
| `loom` | MIT | Concurrency model | **Use** |
| `miri` | MIT/Apache | UB detection | **Use** |
| `divan` | MIT/Apache | Benchmarks | **Use** |
| `criterion` | MIT/Apache | Benchmarks | **Use** |
| `iai-callgrind` | MIT | Instruction-count benchmarks | **Use** |
| `insta` | Apache-2.0 | Snapshot tests | **Use** |
| `rstest` | MIT/Apache | Fixtures | **Use** |
| `uniffi` | MPL-2.0 | Kotlin/Swift bindings | **Use via `moq-ffi`** |
| `cxx` | MIT/Apache | C++ FFI | **Use** |
| `bindgen` | BSD-3 | C bindings | **Use** |
| `libmoq` C ABI | Apache-2.0/MIT | RN/native | **Use for Nitro** |

## 13. RN and media clients

| Project | License | Maturity | Role | Verdict |
|---|---|---|---|---|
| `react-native-webrtc` | MIT | M155; active | Meets media; RN host | **Use** |
| `moq-ffi` | Apache-2.0/MIT | 3.8k downloads | Kotlin/Swift MoQ bindings | **Use via Nitro** |
| `libmoq` C ABI | Apache-2.0/MIT | 3.3k downloads | C ABI for Nitro | **Use** |
| `react-native-nitro-modules` | MIT | Active | Native module framework | **Use** |
| `react-native-video` | MIT | Active | LL-HLS playback | **Use** |
| `LiveKit Rust SDK` | Apache-2.0 | 524 stars | Reference for Rust client API | **Study** |

## 14. Use, patch, study, avoid

### Use directly

- `moq-net`, `hang`, `moq-relay`, `moq-srt`, `moq-rtmp`, `moq-ffi`
- `str0m`, `sctp-proto`
- `quinn`, `compio`, `moq-uring`
- `moq-video`, `moq-transcode` (H.264/H.265), `kodecs-*`
- `libsrtp` (via FFI), `coturn` (launch)
- `quick-xml`, `xmpp-rs` client crates
- `axum`, `sqlx`, `redis`, `object_store`, `tracing`, `metrics`, `opentelemetry`
- `nextest`, `proptest`, `cargo-fuzz`, `loom`, `divan`

### Fork, patch, or extend

- `moq-transcode` / `moq-video`: AV1 encode.
- `moq-hls`: LL-HLS partial segments, or use Xiu `hls`.
- `str0m` or SRTP layer: `libsrtp` profiles and replay-off.
- `moq-archive`: harden for production.
- `moq-webrtc`: WHIP/WHEP maturity.
- `lib-jitsi-meet` / RN SDK: Nitro adapter seam.

### Study only

- `mediasoup` (SVC/BWE design, ORTC API)
- `crabkit` (thread-per-core, zero-copy fan-out, per-shard UDP)
- `LiveKit` (dynacast, egress, adaptive stream)
- `Xiu` (zero-copy microkernel, LL-HLS, SRT/RTMP)
- `SRS`, `mediamtx`, `OvenMediaEngine`, `Janus`
- `tgcalls` (AV1/SVT-AV1, power gating, fallback)
- `Pion` (Telegram group SFU)

### Avoid

- `jingle` and `colibri` crates (unrelated).
- `x264`, `x265` (GPL) in a proprietary server.
- `OvenMediaEngine` (AGPL) and `Janus` (GPL) as linked dependencies.
- `tokio-uring`, `monoio`, `glommio` for new hot-path code (less active).
- `fdk-aac` unless the license is cleared.
- `Telegram tgcalls` code (LGPL-3) — study the ideas, do not copy code.

## 15. Gaps and required work

| Gap | Impact | Action |
|---|---|---|
| AV1 encode absent in `moq-video`/`moq-transcode` | Blocks AV1-first ladder | Add NVENC AV1 / SVT-AV1 module |
| LL-HLS parts absent in `moq-hls` | Fallback is HLS, not LL-HLS | Use Xiu `hls` or extend `moq-hls` |
| SRTP profiles/replay gap in `str0m` | Blocks Jitsi parity | Use `libsrtp` or patch |
| `moq-archive` 0.0.27 | Production risk | Test, fallback to HLS recording |
| `moq-webrtc` young | WHIP risk | Spike; `xwebrtc` alternative |
| MoQ ecosystem young | Protocol risk | Dual-stack with HLS |
| `mediasoup` is C++ worker | Not pure Rust | Spike as fallback/reference |
| RN lib-jitsi-meet fork | Integration risk | Budget for a fork/patch |
| Cost at 1M | Economic risk | AV1, audio-only, ABR, CDN contracts |

## 16. Recommended dependency manifest

```toml
# Live
moq-net = "0.22"
hang = "0.22"
moq-relay = "0.22"
moq-transcode = "0.22"
moq-archive = "0.0.27"
moq-hls = "0.22"
moq-srt = "0.22"
moq-rtmp = "0.22"
moq-webrtc = "0.22"
moq-ffi = "0.22"
moq-uring = "0.22"
kuic = "0.1"

# Meets
str0m = "0.26"
sctp-proto = "0.11"
libsrtp = { git = "https://github.com/cisco/libsrtp" }  # or a maintained binding
srtp2-sys = "3"                                          # extend for GCM/window

# Runtime
compio = "0.20"
quinn = "0.11"

# Codecs
moq-video = "0.22"
kodecs-nvenc = "0.4"
kodecs-vaapi = "0.4"
kodecs-v4l = "0.3"
kodecs-opus = "*"
openh264 = "0.9"
dav1d = "0.12"
rav1e = "0.8"
# SVT-AV1 via FFI (no current maintained crate)

# Protocol
quick-xml = "0.42"
xmpp-parsers = "0.23"
tokio-xmpp = "6"
sasl = "0.5"
jid = "0.12"
xso = "0.4"

# Control/storage
axum = "0.8"
sqlx = "0.9"
redis = "2"
object_store = "0.14"
nats = "0.26"
pingora = "0.9"

# Observability/testing
tracing = "0.1"
metrics = "0.25"
opentelemetry = "0.33"
proptest = "1"
loom = "0.7"
divan = "0.1"
```

Pin exact versions in the workspace. Run `cargo deny`. Forking or vendoring needs an ADR.

## 17. License notes

- Apache-2.0/MIT: safe for the server; keep NOTICE.
- BSD-2/3 and ISC: safe; keep notices.
- MPL-2.0 (`xmpp-rs`, `uniffi`, `mp4parse`): file-level copyleft; using unmodified crates is fine; modifications to MPL files must be published.
- LGPL-3.0 (`tgcalls`): study only; linking has obligations.
- GPL-3.0 (`Janus`, `x264`, `x265`): avoid in the proprietary server.
- AGPL-3.0 (`OvenMediaEngine`): avoid linking; study architecture.
- FFmpeg: build LGPL (no `--enable-gpl`) and audit the codec list.
- OpenH264: BSD source; Cisco binary patent grant does not automatically apply to source builds. Verify before shipping.
- AAC/HEVC: patent/licensing questions; the user said no legal focus, but deployment may require review later.

## 18. Sources

- crates.io and GitHub metadata, checked 2026-12-09.
- `moq-dev/moq` README, `moq-relay`, `moq-transcode`, `moq-archive`, `moq-hls`, `moq-srt`, `moq-rtmp`, `moq-ffi`, `moq-uring` docs.
- `moq-video` README and `DESIGN-native-codecs.md` (AV1 encode gap).
- `moq-hls` source (no LL-HLS parts).
- `str0m` `crypto/srtp.rs` and `session.rs` (three profiles, duplicate drop).
- `webrtc-rs/srtp` `protection_profile.rs` (80/GCM only).
- `libsrtp` `include/srtp.h` (profiles, `window_size` 0).
- `mediasoup` Rust crate and README (ISC, SVC, BWE).
- `crabkit` README (thread-per-core, io_uring, zero-copy, benchmarks).
- `Xiu` README (pure Rust, WHIP/WHEP, SRT, RTMP, HLS/LL-HLS, CMAF).
- `LiveKit`/`LiveKit Egress`, `Pion`, `SRS`, `mediamtx`, `OvenMediaEngine`, `Janus` project docs.
- `tgcalls` README/CLAUDE.md (AV1/SVT-AV1, 30 fps, fallback, power gating; LGPL-3).
- `react-native-webrtc` M155 (simulcast).
- `Cloudflare` MoQ relay network, `moq.dev` docs (relay cluster, auth, cache, 330+ cities).
