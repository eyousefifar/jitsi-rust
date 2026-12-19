# 07 — Live Transcode and the Rendition Ladder

| Field | Value |
|---|---|
| Document | 20-platform/07-live-transcode |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `live-transcode`, `codec`, `live-origin` |

## 1. Purpose

This document defines how one source stream becomes a ladder of renditions for a 1M audience. It covers codec choice, just-in-time encoding, GPU pipelines, group alignment, audio, and quality control.

## 2. Goals

- One source decode per broadcast.
- JIT encoding per requested rung.
- AV1 first, HEVC second, H.264 fallback.
- Current envelope: `moq-video`/`moq-transcode` produce H.264/H.265. AV1 encode is a P5 module (NVENC AV1 or SVT-AV1). P3/P4 ship H.264/H.265.
- GPU-resident where hardware exists.
- Group boundaries aligned across all rungs.
- Audio always available and cheap.
- No unused encoding.

## 3. Ladder

### 3.1 Podcast ladder

| Rung | Codec | Resolution | FPS | Bitrate |
|---|---|---|---|---|
| top | AV1 | 1080p | 30 | 3.0-5.0 Mbps |
| high | AV1 | 720p | 30 | 1.5-2.5 Mbps |
| mid | AV1 | 480p | 30 | 0.6-1.0 Mbps |
| low | AV1 | 360p | 30 | 0.25-0.45 Mbps |
| fallback | H.264 | 720p | 30 | 1.8-2.8 Mbps |
| fallback | H.264 | 480p | 30 | 0.7-1.2 Mbps |
| audio | Opus | — | — | 64-128 kbps |
| audio | AAC | — | — | 64-128 kbps (HLS) |

Phase note: the AV1 rungs are the P5 target. P3/P4 publish H.264/H.265 rungs. The AV1 rung is advertised only when an AV1 encoder is active.

Rules:

- The top rung may be the source if codec and resolution match.
- Only render rungs below the source resolution.
- Do not upscale.
- A rung is offered to a viewer only if the viewer's codec and resolution support it.
- The player selects the rung; the server does not choose per viewer except for initial selection.

### 3.2 Screen share ladder

Screen content is different:

- Higher resolution matters more than frame rate.
- Text needs sharp edges; use a higher bitrate at 1080p/1440p.
- Long GOP is acceptable; keyframe on scene change.
- AV1 is strong for screen content.
- Provide a 1080p30 and a 720p30 rung, plus audio.

## 4. JIT encoding

Adopt the `moq-transcode` model:

- Subscribe to a rung and the transcoder decodes the source live, resizes, and re-encodes group for group.
- Every active rung shares one source subscription and one decoder.
- A rung stops when its last subscriber leaves.
- A `FETCH` of a group transcodes only that group.
- Output group sequence numbers mirror the source, so player switches land cleanly.
- Nothing is encoded until requested.

Benefits:

- No encode cost for rungs nobody watches.
- Decode cost scales with sources, not ladder depth.
- CDN-style JIT scaling across transcoder workers.

## 5. GPU pipeline

```
source (AV1/HEVC/H.264)
  → hardware decode (NVDEC / VideoToolbox / Media Foundation / VAAPI / MediaCodec)
  → GPU resize
  → GPU composite (optional)
  → hardware encode (NVENC / VideoToolbox / Media Foundation / VAAPI / MediaCodec)
  → MoQ publish
```

Rules:

- Stay on the GPU. No CPU readback in the steady state.
- One decode per source, shared by all rungs.
- One encode session per rung.
- Use a GPU frame pool; do not allocate per frame.
- Prefer NVENC AV1 on NVIDIA, VideoToolbox HEVC/H.264 on Apple, Media Foundation on Windows, VAAPI on Linux.
- `moq-video` today wires NVENC/VAAPI/VideoToolbox/Media Foundation for H.264/H.265. AV1 encode needs a new encoder module: NVENC AV1 via `kodecs-nvenc`/NVENC SDK, or SVT-AV1 via FFI.
- Software fallback: SVT-AV1 for AV1, VVenC for HEVC (Clear BSD), OpenH264 for H.264. Avoid x264/x265 (GPL).
- Do not use software encoding at 1M scale except as a fallback.

## 6. Codec policy at transcode

| Viewer capability | Offer |
|---|---|
| AV1 hardware decode | AV1 rungs |
| HEVC hardware decode, no AV1 | HEVC rungs from the AV1 source (transcode) or HEVC source |
| H.264 only | H.264 rungs |
| Audio only | Opus/AAC |

Rules:

- The source codec determines the decode path. If the source is AV1 and the viewer needs H.264, transcode.
- If the source is H.264 and the viewer can do AV1, do not up-transcode to AV1 unless the bitrate savings justify the cost. Usually do not.
- Prefer the source codec for the top rung.
- Keep at least one H.264 rung for compatibility.
- Keep the ladder group-aligned across codecs.

## 7. Quality control

- Use constant-quality or capped-VBR encoding, not blunt CBR.
- Target VMAF/SSIM at the rung; measure with representative podcast content.
- Use per-title analysis for long-running broadcasts: scene complexity, motion, text.
- Cap bitrate spikes.
- Use a 1-2 s GOP for live; align keyframes.
- Use B-frames only if latency allows; for low latency, disable B-frames or use low-delay P.
- Use lookahead only where latency budget allows.
- For AV1, use SVT-AV1 low-latency presets; cap at 30 fps on battery-sensitive paths.
- For HEVC/H.264, use hardware low-latency presets.

## 8. Audio transcode

- Source: Opus from WHIP/MoQ, AAC from RTMP/SRT.
- Normalize to 48 kHz stereo.
- Loudness normalization: -16 LUFS for podcasts, -14 LUFS for general.
- Optional compression/limiting.
- Encode Opus for MoQ and AAC for HLS.
- Do not transcode audio if the source and target match.
- One audio decode per source; share across outputs.
- Audio must be available even when video rungs are not.

## 9. Transcode scheduling

- A scheduler maps broadcasts to transcode workers.
- Each worker has a GPU and a CPU budget.
- A broadcast is pinned to one worker for its lifetime unless it fails.
- The scheduler accounts for source codec, resolution, rung count, and GPU model.
- JIT rungs are started on demand; the scheduler reserves capacity.
- A cold rung starts at the next keyframe; the player waits or uses a lower rung.
- Pre-warm the top rung at broadcast start.

## 10. Failure handling

| Failure | Behavior |
|---|---|
| GPU OOM | Drop the highest rung; keep lower rungs and audio. |
| Encoder crash | Restart the rung from the last keyframe; viewers switch to a lower rung. |
| Decoder crash | Restart the source decode; all rungs resync at the next keyframe. |
| Worker dies | Reschedule the broadcast to another worker; viewers see a short gap. |
| Source stalls | Keep the last frame? No. Publish a slate or freeze; mark the gap. |
| Codec unsupported | Fall back to H.264; never leave viewers with no stream. |

## 11. Module layout

```
crates/live-transcode/
  src/
    lib.rs
    ladder.rs
    schedule.rs
    decode.rs
    encode.rs
    resize.rs
    audio.rs
    group.rs
    quality.rs
    stats.rs
crates/codec/
  src/
    av1.rs
    hevc.rs
    h264.rs
    opus.rs
    aac.rs
    probe.rs
    surface.rs
```

Dependencies:

- `moq-video` for capture/encode/decode where it fits (H.264/H.265 today; AV1 decode).
- `moq-transcode` as a reference or dependency for JIT behavior (H.264/H.265 output).
- AV1 encode: NVENC AV1 (`kodecs-nvenc` or NVENC SDK) or SVT-AV1 via isolated FFI. `rav1e` only for offline/VOD.
- AV1 decode: `dav1d`/`rav1d` or NVDEC.
- H.264 software: OpenH264. HEVC software: VVenC, not x265.
- `wgpu` for GPU compositing and resize.
- `moq-net`/`hang` for publish.

## 12. Performance rules

- One decode per source.
- One encode per active rung.
- GPU-resident frames.
- No per-frame allocation.
- No CPU copy between decode and encode.
- Batch group writes.
- Backpressure on the slowest rung, not the fastest.
- Drop enhancement rungs before dropping the base rung.
- Audio has priority over video.

## 13. Tests

- Ladder correctness: every rung has the same content and group boundaries.
- Codec matrix: AV1/HEVC/H.264 source and output combinations.
- GPU path: NVDEC/NVENC, VideoToolbox, Media Foundation.
- JIT: no encoding without subscribers; stop on last unsubscribe.
- Quality: VMAF/SSIM on a podcast clip.
- Failure: GPU OOM, encoder crash, worker kill.
- Load: 10 broadcasts per GPU; measure.

## 14. Acceptance gates

- P3/P4: one source produces H.264/H.265 1080p/720p/480p/360p and H.264 720p/480p.
- P5: the same ladder adds AV1 1080p/720p/480p/360p.
- Group boundaries align across rungs.
- A viewer can switch rungs without corruption.
- JIT stops encoding when no viewer subscribes.
- GPU utilization and frame latency meet the budget.
- Audio is present in every rung.
- A GPU failure falls back without ending the broadcast.

## 15. Open decisions

1. Is AV1 the top rung at launch?
2. Is HEVC required for Apple clients, or is H.264 enough?
3. Is 1080p30 enough, or is 1440p/4K required?
4. Is per-title analysis required at launch?
5. Is software AV1 encoding allowed for high-value broadcasts?
6. What GPU vendor is the reference deployment?
