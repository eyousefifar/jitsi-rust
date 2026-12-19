# 11 — Recording and Replay

| Field | Value |
|---|---|
| Document | 20-platform/11-recording-replay |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `recorder`, `live-archive`, `live-hls`, storage |

## 1. Purpose

This document defines how meetings and live broadcasts are recorded and replayed. It covers the live archive, the meeting recorder, the compositor, the storage layout, and the playback paths.

## 2. Two recording systems

| System | Source | Output | Use |
|---|---|---|---|
| Live archive | MoQ broadcast | Object-store groups + HLS/VOD | Live replay, DVR |
| Meeting recorder | Jitsi bridge RTP tap | Per-track fragments + program | Meeting recording |

They share storage, playback, and auth, but they are separate pipelines.

## 3. Live archive

Use `moq-archive`:

- One `Producer` per broadcast.
- Record every track under a key prefix.
- Store objects keyed by group, frame, timestamp.
- A lost group becomes a gap, not a stall.
- A restarted producer resumes each track.
- Optional DVR window prunes old objects.
- `Consumer` serves the archive as an ordinary broadcast.
- `moq-hls` exports the archived broadcast as HLS for VOD. It does not provide LL-HLS parts; see doc 19 for the Xiu `hls` option.
- `moq-archive` is early (0.0.27). Harden it with tests and keep an HLS-recording fallback.

Layout:

```
s3://recordings/live/{broadcast-id}/{publisher-identity}/
  catalog
  video-1080p-av1/
    group=000001/...
  audio-opus/
    group=000001/...
```

Rules:

- Write asynchronously; do not backpressure live.
- Use multipart uploads for large groups.
- Keep the catalog with the archive.
- Mark gaps.
- Finalize the archive when the broadcast ends.
- Publish the VOD manifest within 30 s of the end.
- Retention policy per plan; default 30 days.

## 4. Meeting recorder

### 4.1 Tap

- The bridge taps plaintext RTP after SRTP decrypt.
- One tap per selected source.
- Bounded SPSC ring; drop on overflow.
- Metadata: endpoint, source, SSRC, timestamp, keyframe, audio level.

### 4.2 Recording modes

| Mode | Output | Cost |
|---|---|---|
| Per-track | One fragmented MP4/Matroska per participant | Low |
| Audio mix | One mixed audio track | Low |
| Program | Composited video + mixed audio | GPU |
| Both | Per-track + program | GPU + storage |

Recommendation:

- Default to per-track + audio mix. It is cheap, flexible, and survives participant layout changes.
- Offer program MP4 as an option for users who want a single file.
- Use the compositor for program output.

### 4.3 Container

- Fragmented MP4 (CMAF) for broad playback.
- Matroska for loss-tolerant intermediate storage.
- Opus/AAC audio; H.264/HEVC/AV1 video.
- Store a manifest with track metadata, layout timeline, and gaps.

### 4.4 Program compositor

- Reuse the live studio compositor.
- Input: recorded or live participant tracks.
- Output: 1080p30 program.
- Layout timeline: host/guest positions, screen share, overlays.
- Audio mix with limiter.
- GPU decode → composite → encode.
- Scene changes on keyframes.

## 5. Playback

### 5.1 Live VOD

- `moq-archive` Consumer + `moq-hls` export.
- HLS VOD manifest with byte-range or segment URLs.
- MoQ archive playback for native clients.
- Signed URLs and token auth.
- Seek, thumbnails, and chapters.

### 5.2 Meeting replay

- Per-track playback: a player composes tracks according to the layout timeline.
- Program playback: a single MP4/HLS.
- Chat replay: messages with timestamps.
- Transcript/captions replay.

### 5.3 DVR

- During live, the relay cache holds a short window.
- The archive holds the full stream.
- A DVR seek reads from the archive or a longer relay cache.
- Define the DVR window per product (e.g., 5 min, 1 hour, full).

## 6. Storage

| Data | Store | Format |
|---|---|---|
| Live archive groups | S3-compatible | MoQ objects / hang |
| HLS VOD | S3 + CDN | CMAF/fMP4 |
| Meeting tracks | S3 | fMP4/Matroska |
| Meeting program | S3 | fMP4 |
| Manifests | Postgres + S3 | JSON |
| Thumbnails | S3 + CDN | WebP/JPEG |
| Chat history | Postgres | rows |
| Transcripts | Postgres + S3 | JSON/VTT |

Rules:

- Use object storage for media; never store media in Postgres.
- Use lifecycle policies.
- Encrypt at rest.
- Use signed URLs.
- Keep checksums.

## 7. Retention and deletion

- Per-user and per-broadcast policy.
- Soft delete, then hard delete after a grace period.
- Delete all derived artifacts: HLS, thumbnails, transcripts, chat.
- Audit deletion.
- The user said no legal requirements; still implement deletion for hygiene.

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Archive writer dies | Restart from the last group; mark the gap. |
| Object store unavailable | Buffer briefly; drop with a gap if needed; alert. |
| Recorder dies | Restart; recording has a gap; meeting continues. |
| Compositor dies | Fall back to per-track recording. |
| Storage full | Stop recording; alert; do not stop the meeting. |
| Playback fails | Serve HLS fallback; retry. |

## 9. Module layout

```
crates/recorder/
  src/
    lib.rs
    tap.rs
    track.rs
    mux.rs
    audio_mix.rs
    compositor.rs
    manifest.rs
    upload.rs
crates/live-archive/
  src/
    lib.rs
    producer.rs
    consumer.rs
    store.rs
    prune.rs
```

## 10. Tests

- Record a 6-participant meeting; replay per-track and program.
- Record a 1-hour live broadcast; replay via HLS and MoQ.
- Kill the recorder mid-meeting; verify gap and recovery.
- Kill the object store; verify live continues.
- Seek and DVR.
- Chat/transcript replay.
- Retention deletion.
- Storage cost report.

## 11. Acceptance gates

- Meeting recording starts in < 5 s p95.
- Live archive is available for replay in < 30 s after end.
- No meeting media is lost at 1% network loss.
- HLS VOD plays on stock players.
- A recorder failure does not affect the meeting.
- Deletion removes all derived artifacts.

## 12. Open decisions

1. Per-track, program, or both as the default?
2. Is DVR required at launch?
3. What is the retention default?
4. Is the meeting compositor the same as the live studio compositor?
5. Is Matroska allowed as an intermediate format?
6. Are transcripts required at launch?
