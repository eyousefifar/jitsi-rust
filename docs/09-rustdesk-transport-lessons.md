# 09 — RustDesk Transport Lessons

| Field | Value |
|---|---|
| Document | 09-rustdesk-transport-lessons |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | The Rust `bridge` crate; the Nitro client modules; per-file analysis prompts |

## 1. Purpose

RustDesk is a remote-desktop product. It is a different product from ours. But it ships a production Rust video pipeline with strong transport engineering. This document studies it with first-principles thinking. It extracts the lessons that transfer to our SFU bridge and our Nitro client. The per-file analysis loop (document 11, `analysis/GOAL.md`) cites this document when a file record needs a pattern. The clone lives at `reference/rustdesk`.

Study scope note: the controlled side (`src/server/`) serves video; the viewer side (`src/client.rs`, `src/client/io_loop.rs`) consumes it; the relay (`rustdesk-server`, separate repo) pairs raw streams. Local clone contains the main repo; `hbb_common` and `rustdesk-server` are separate repositories.

## 2. Frame path summary

```
capture (libs/scrap: DXGI/X11/Wayland/Android)
  -> RGB to YUV via libyuv (libs/scrap/src/common/convert.rs)
  -> encode: libvpx/libaom software, or hardware via hwcodec
     (libs/scrap/src/common/{vpxcodec,aom,hwcodec,vram,mediacodec}.rs)
  -> protobuf VideoFrame (libs/base/protos/message.proto)
  -> ack-gated send loop (src/server/video_service.rs)
  -> Stream enum: TCP / WebSocket / WebRTC-datachannel (libs/hbb_common/src/stream.rs)
  -> direct punch, KCP-over-UDP (src/kcp_stream.rs), or dumb relay
  -> viewer decode threads (src/client/io_loop.rs)
  -> RGBA pointer or buffer swap into the UI (src/flutter.rs)
```

Control and media share one protobuf `Message` union. The server routes video to a dedicated channel to preserve order (`src/server/connection.rs`).

## 3. Findings that transfer

### 3.1 Codec strategy

| Finding | Evidence | Our use |
|---|---|---|
| Negotiate with an ability bitmap plus a preference enum. Re-evaluate when the viewer set changes. One encoder serves all viewers. | `libs/scrap/src/common/codec.rs` (`Encoder::update`), `message.proto` `SupportedDecoding` | Our bridge can adopt the same shape for any transcode node. Simulcast forwarding stays per-viewer; codec choice is per-conference. |
| Hardware is an overlay on an invariant software baseline. Three hardware failures disable hardware and rebuild software. | `codec.rs`, `src/server/video_service.rs` ("SWITCH") | Nitro client: MediaCodec/VideoToolbox with a failure counter and software fallback. |
| Probe hardware codecs in a forked child process. Cache results by GPU signature. | `libs/scrap/src/common/hwcodec.rs` (`start_check_process`, `get_gpu_signature`) | Nitro module probes MediaCodec/VideoToolbox once at startup and caches by device profile. |
| Keyframes on demand only. GOP is effectively infinite. Loss or overflow triggers a keyframe request. | `hwcodec.rs` (`DEFAULT_GOP = i32::MAX`), `src/client/io_loop.rs` (overflow triggers refresh) | Long GOP + PLI-driven IDR for screenshare tracks. Keep short GOP for camera tracks. |
| AV1 gets a one-time runtime benchmark before it is allowed. | `codec.rs` (1080p encode must beat 90 ms key / 30 ms delta) | Gate AV1 in the client by measured capability, never by marketing name. |

### 3.2 Performance engineering

| Finding | Evidence | Our use |
|---|---|---|
| GPU-resident zero-copy: texture handles cross to the encoder; only the bitstream touches the CPU. | `libs/scrap/src/common/vram.rs` | Client: MediaCodec surface-to-surface mode through Nitro. Bridge: if we ever transcode, VAAPI/NVENC zero-copy. |
| The encoder's YUV layout is the contract. The converter writes planes at declared offsets with 64-byte alignment. No repacking. | `convert.rs`, `hwcodec.rs` (`yuvfmt`) | Same discipline for any capture-to-encode path we build. |
| Bounded decode queue; keyframes bypass the queue; eviction triggers a keyframe request, never silent corruption. | `src/client/io_loop.rs` (`VIDEO_QUEUE_SIZE`, `refresh_video`) | Nitro decode handler: priority lane for keyframes; overflow sends PLI. |
| Consumer-driven render backpressure: swap two buffers; drop the new frame if the old one is unconsumed. | `src/flutter.rs` (`on_rgba_soft_render`) | The exact pattern for a Nitro render module on Android/iOS. |
| Decode-side budget feeds back to the sender (`min_decode_fps * 9/10`). Damped with halving and cooldowns. | `src/client/io_loop.rs` (`fps_control`) | Client decode-fps feedback constrains the SFU's outgoing frame rate for that endpoint. |
| Congestion signal is excess delay against a min-RTT baseline (queue delay), not raw RTT. Reduce FPS first (with floors), bitrate second. | `src/server/video_qos.rs` | Complements transport-cc in the SFU: use it for layer selection heuristics, keep GCC as the transport truth. |
| Ack-gated send: the capture loop waits until each viewer confirms fetch. Bounds in-flight frames and measures pipeline latency. | `src/server/video_service.rs` (`VideoFrameController`) | Idea only. Our SFU is forwarding, not generating; the useful part is per-viewer latency accounting. |

### 3.3 Protocol and relay

| Finding | Evidence | Our use |
|---|---|---|
| Framing header is 1 to 4 bytes with variable-length encoding and a hard preallocation cap (256 KiB) before the payload arrives. | `libs/hbb_common/src/bytes_codec.rs` | DoS hygiene pattern for any custom framing we add. |
| Pre-auth limits are strict: smaller max packet size before authentication; bounded unauthorized connections; constant-time compares. | `src/server/connection.rs` | Port to the bridge's pre-auth state machine and the XMPP server. |
| Relay is a dumb paired byte pump. One handshake, then raw passthrough. Crypto lives at the endpoints. Token-bucket bandwidth governance. | `rustdesk-server/src/relay_server.rs` | Shape for any TCP fallback relay we operate. Our bridge relays RTP with RTCP introspection, so this applies only to non-media fallbacks. |
| Transports race; relay is penalized 2.5 s so direct paths win. | `src/client.rs` (`RELAY_FALLBACK_DELAY_MS`) | Mirrors ICE. Reinforces: prefer direct, keep fallback warm. |
| No QUIC. KCP over UDP with congestion control off by default. | `src/kcp_stream.rs` | Not a recommendation for us. A shared-link conferencing server must keep proper congestion control. We note it and reject it. |

### 3.4 Rejected ideas

1. Disabling congestion control by default. Good for controlled LAN products. Wrong for a public SFU.
2. Raw-frame escape hatches in the media protocol. We have no screenshare-without-codec use case at the SFU.
3. One shared encoder for all viewers. Simulcast forwarding needs per-sender encoders at clients; the SFU never encodes.

## 4. How the analysis loop uses this document

When a file record covers a codec, buffer, queue, relay, or adaptation concern, the record's `Rust design` section must check section 3 for an applicable pattern. The record cites the pattern as `docs/09#3.2` style anchors plus the RustDesk file path.

## Sources

- Local clone: `reference/rustdesk` (master, 2026-10-15).
- Remote research pass: paths under `https://github.com/rustdesk/rustdesk`, `https://github.com/rustdesk/hbb_common`, `https://github.com/rustdesk/rustdesk-server`, `https://github.com/rustdesk-org/hwcodec`.
