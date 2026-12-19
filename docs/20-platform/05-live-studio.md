# 05 — Live Studio and Guests

| Field | Value |
|---|---|
| Document | 20-platform/05-live-studio |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `live-studio`, RN host app, `bridge`, `live-ingest` |

## 1. Purpose

This document defines how the broadcast is produced. It covers the solo host, the one-to-two guest studio, the program layout, the audio mix, and the handoff to the live ingest.

## 2. Two production models

### 2.1 Client-side production

The host app receives guest media, composes the layout, mixes audio, encodes a single program stream, and publishes it to the ingest.

- Pros: host controls the layout; no server compositor; lowest server cost.
- Cons: the host device does the composition and encode; RN cannot easily composite `react-native-webrtc` frames; host uplink carries the program; no server failover.
- Best for: solo, desktop production app, high-end devices.

### 2.2 Server-side production

Host and guests join a studio room. A server compositor decodes their tracks, composes the layout, mixes audio, encodes the program, and publishes it.

- Pros: works on RN; host only sends camera/mic; consistent quality; server failover; central control.
- Cons: GPU compositor; more server work; latency in the studio loop.
- Best for: RN hosts, guests, professional layouts, reliability.

### 2.3 Decision

- **Solo live:** client-side encode and publish. No compositor needed.
- **Guests on RN:** server-side compositor is the default.
- **Guests on desktop:** client-side production is allowed as an advanced mode.
- **Phase 4:** server compositor ships. Phase 3 is solo only.

The user wants guests later, not at launch. Design the interface now; implement in phase 4.

## 3. Studio room

The studio is a small Jitsi meeting:

- Host plus up to two guests.
- Audio and video, full duplex.
- Screen share optional.
- The host is the moderator.
- The studio is not the broadcast; it is the production room.

Why Jitsi:

- Reuses the meets platform.
- Mature audio processing: echo cancellation, noise suppression, AGC.
- Stock RN SDK works.
- Guests can join from the app or a browser.

Alternative for phase 5: a MoQ room (`@moq/room` / `hang.live` style). It removes WebRTC from the studio and uses one live protocol. It requires a native MoQ client on RN. Keep it as an option.

## 4. Program model

The program is the broadcast output:

```rust
pub struct Program {
    pub layout: Layout,
    pub video: VideoProgram,
    pub audio: AudioMix,
    pub overlays: Vec<Overlay>,
    pub captions: Option<CaptionTrack>,
}

pub enum Layout {
    Solo { host: ParticipantId },
    Interview { host: ParticipantId, guest: ParticipantId, split: Split },
    Panel { host: ParticipantId, guests: Vec<ParticipantId>, grid: Grid },
    ScreenShare { presenter: ParticipantId, inset: Option<ParticipantId> },
}
```

### 4.1 Video composition

- Canvas: 1920x1080 or 1280x720, 30 fps.
- Safe areas for UI overlays.
- Host large; guests in a side rail or lower third.
- Screen share replaces the main area; host/guest in a PiP.
- Scene transitions on a keyframe boundary.
- No per-frame layout changes that break GOP alignment.
- Use a GPU compositor: `wgpu` or platform GPU. Decode guest tracks on the GPU; composite on the GPU; encode the program on the GPU.
- If the compositor cannot keep 30 fps, drop the compositor frame rate before dropping audio.

### 4.2 Audio mix

- Mix host and guests at 48 kHz.
- Per-participant gain, mute, solo.
- A limiter on the master bus.
- Optional ducking for music.
- Optional noise gate per guest.
- Mix to Opus stereo for the live track; AAC for HLS fallback.
- Keep a separate "clean" per-participant audio track for the archive if desired.
- Audio must never drop due to video pressure.

### 4.3 Overlays and captions

- Lower thirds, titles, logos, live badge.
- Captions: ASR or manual; publish as a separate text track.
- Overlays are control-plane state; the compositor applies them at the next frame boundary.

## 5. Program encoder

- Input: composited frames + mixed audio.
- Codec: AV1 target, HEVC/H.264 launch fallback. P3/P4 use H.264/H.265; AV1 encode is a P5 module.
- Resolution: 1080p30 top; optionally 720p30 for low-power hosts.
- Bitrate: 3-6 Mbps mezzanine for 1080p30; 2-3 Mbps for 720p30.
- Keyframe interval: 1-2 s; align with the HLS segment grid.
- Encoder: hardware first; SVT-AV1 software for high-quality server encode.
- Power/thermal gating on client-side production.
- 30 fps cap for AV1.
- Publish via WHIP or native MoQ to the origin.

The mezzanine should be higher quality than the top viewer rung, so the ladder can derive clean lower rungs. Do not send a low-bitrate mezzanine and upscale.

## 6. Studio control API

```
POST /v1/live/{id}/studio/start
POST /v1/live/{id}/studio/guest-invite
POST /v1/live/{id}/studio/layout
POST /v1/live/{id}/studio/scene
POST /v1/live/{id}/studio/audio/{participant}/gain
POST /v1/live/{id}/studio/overlay
POST /v1/live/{id}/studio/end
```

Events:

```
studio.participant.joined
studio.participant.left
studio.layout.changed
studio.scene.changed
studio.audio.level
studio.program.started
studio.program.degraded
```

The control API is authenticated. The host has the `studio` role. Guests have a short-lived invite token.

## 7. Compositor architecture

```
Studio room (Jitsi SFU)
  → per-participant decoded frames (GPU)
  → scene graph
  → compositor (wgpu)
  → program encoder (AV1/HEVC/H.264)
  → audio mixer (Opus/AAC)
  → live ingest publisher
```

Components:

- `studio-room`: joins the Jitsi conference and subscribes to host/guest tracks.
- `decoder`: hardware decode per participant; one decoder per track.
- `scene`: layout and overlays; immutable snapshot per frame.
- `compositor`: GPU render target; double-buffered.
- `encoder`: program encode; keyframe on scene change.
- `mixer`: audio mix; limiter; per-participant gain.
- `publisher`: WHIP or MoQ ingest.

Performance rules:

- One decode per participant; no re-decode for the program and the archive.
- GPU-resident path: decode → composite → encode; no CPU copies.
- Backpressure: if the compositor is slow, drop video frames, keep audio.
- Scene changes only on keyframes.
- One program encoder per broadcast.

## 8. RN host flow

1. Host creates a live broadcast.
2. App starts a studio meeting and joins as host.
3. Host invites guests; they join the studio.
4. App shows the program preview from the compositor (a low-latency MoQ/WebRTC preview).
5. Host selects layout, scene, overlays, and audio.
6. App starts the broadcast: the compositor publishes the program.
7. Host sees viewer count, chat, and reactions.
8. Host ends the broadcast; the archive is finalized.

For solo:

1. Host creates a live broadcast.
2. App starts the camera/mic, encodes the program locally, publishes via WHIP/MoQ.
3. The app shows a local preview and the viewer count.
4. Host ends; archive finalizes.

RN constraints:

- Camera/mic handling is native.
- `react-native-webrtc` provides capture and encode; native MoQ ingest can use `moq-video`.
- Backgrounding: mobile OS may suspend the camera. The host should keep the app foreground; a background audio-only mode is a later feature.
- Thermal: monitor and downgrade resolution/fps before the OS throttles.

## 9. Failure handling

| Failure | Behavior |
|---|---|
| Guest disconnects | Layout switches to host-only; a "guest reconnecting" overlay; auto-rejoin. |
| Studio SFU fails | Program freezes; host app shows an error; reconnect; keep the broadcast alive with a slate if possible. |
| Compositor fails | Restart from the last keyframe; fall back to host-only layout. |
| Program encoder fails | Fall back AV1 → HEVC → H.264; if all fail, end the broadcast with an error. |
| Host uplink drops | Reconnect with a new ingest identity; viewers see a short gap; archive marks the gap. |
| Audio mixer fails | Fall back to host-only audio; never mute the whole broadcast silently. |

## 10. Tests

- Solo: RN host publishes; 10k viewers receive; archive replays.
- Guests: host + 2 guests; layout switches; audio mix; 100k viewers.
- Scene change: keyframe alignment; no visible corruption.
- Audio: no clipping; per-participant mute/solo.
- Failure: kill a guest, kill the compositor, drop host uplink.
- Thermal: simulate low-power mode and verify codec fallback.

## 11. Acceptance gates

- Solo live works end-to-end on RN.
- Host + 2 guests works with server compositing.
- Audio mix is clean and synchronized with video.
- Layout changes do not break decoders.
- Program encode falls back on encoder failure.
- Archive of the program is playable.

## 12. Open decisions

1. Is the studio a Jitsi meeting or a MoQ room?
2. Is client-side production required on desktop?
3. Is 1080p30 the top program resolution?
4. Are captions required at launch?
5. Are overlays required at launch?
6. Is a program preview required for the host?
7. Is background audio-only mode required?
