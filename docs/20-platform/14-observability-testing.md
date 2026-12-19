# 14 — Observability and Testing

| Field | Value |
|---|---|
| Document | 20-platform/14-observability-testing |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | All modules |

## 1. Purpose

This document defines how the platform is measured and tested. It covers metrics, traces, logs, load tests, chaos tests, fuzzing, conformance, and SLO dashboards.

## 2. Observability principles

1. Per-core counters on the hot path; no shared atomics per packet.
2. Sampling for traces; never trace every packet.
3. Structured logs; no per-packet logs.
4. Every SLO has a metric.
5. Every failure has a signal.
6. Dashboards are code.
7. Alerts are actionable; no noisy alerts.

## 3. Metrics

### 3.1 Meets

- Active conferences, endpoints, endpoints per conference.
- Join/leave rate, join latency.
- RTP packets/bytes in/out per endpoint.
- SRTP errors, replay drops, decrypt failures.
- Packet loss, jitter, RTT, BWE estimate.
- Forwarded packets, dropped packets, queue depth.
- Keyframe requests, PLI/FIR rate, keyframe latency.
- Allocation changes, LastN, constraints.
- CPU, memory, threads, buffers.
- Recording tap drops, lag.

### 3.2 Live

- Broadcasts live, viewers per broadcast, viewers per edge.
- Ingest bitrate, fps, codec, keyframe interval.
- Transcode rungs active, GPU utilization, encode latency.
- Relay upstream/downstream bytes, dedup ratio, cache hit ratio.
- QUIC connections, handshakes, migrations, errors.
- Delivery delay, rebuffer ratio, join time.
- HLS segment latency, 404/500 rates.
- Archive write rate, lag, errors.
- Chat messages/s, delivery latency, rate limits.
- Token failures, auth errors.

### 3.3 Control

- API request rate, latency p50/p95/p99, error rate.
- DB/Redis latency, connection pool.
- Event bus lag.
- Quota rejections.

## 4. Tracing

- OpenTelemetry across control and media control paths.
- Trace context propagates through XMPP/Colibri2/Jingle (Jitsi already carries `traceparent`).
- Sampling: 1-10% for normal, 100% for errors.
- Spans: ingest, transcode, publish, relay, subscribe, play.
- Do not span per packet.

## 5. Logs

- JSON structured logs.
- Levels: error, warn, info, debug, trace.
- Include broadcast/conference/endpoint IDs.
- Rate-limit repeated errors.
- No secrets, tokens, or media payloads.
- Keep an audit log for control actions.

## 6. Dashboards

- Meets: conferences, join latency, p99 forwarding, BWE, SRTP errors.
- Live: viewers, edge load, delivery delay, rebuffer, dedup, transcode GPU.
- Cost: egress bytes, cost per viewer-hour, transcode cost.
- Control: API latency, errors, DB/Redis.
- Chat: connections, messages/s, delivery latency.

## 7. Alerts

| Alert | Condition | Action |
|---|---|---|
| Meet join failure | > 1% for 5 min | Page |
| Bridge p99 latency | > 20 ms for 10 min | Page |
| Live viewer drop | > 10% in 1 min | Page |
| Edge error rate | > 1% for 5 min | Page |
| Transcode GPU | > 90% for 10 min | Page |
| Archive lag | > 60 s | Warn |
| Chat delivery | p95 > 1 s for 5 min | Warn |
| Token failures | > 5% for 5 min | Warn |
| Cost anomaly | > 2x budget/hour | Page |

## 8. Test strategy

### 8.1 Unit

- Pure functions, parsers, rewriters, allocators, state machines.
- Fixtures from `analysis/fixtures/`.
- Property tests for protocol invariants.

### 8.2 Conformance

- Jitsi wire fixtures: XMPP, Jingle, Colibri2, colibri WS.
- RTP/RTCP codec vectors: VP8, VP9, AV1, Opus, RED, RTX.
- SRTP golden vectors and profile matrix.
- HLS/MoQ catalog and segment fixtures.

### 8.3 Integration

- Stock web client + RN client for meets.
- RN host + RN viewer for live.
- MoQ viewer + LL-HLS viewer for the same broadcast.
- Recording and replay.

### 8.4 Load

- Meets: 100 endpoints per bridge; 250 subscribers per room.
- Live: 10k, 100k, 1M simulated viewers.
- Chat: 10k messages/s.
- Control: 10k requests/s.
- Transcode: 10 broadcasts per GPU.

### 8.5 Chaos

- Kill ingest, transcode, core relay, edge relay, control, chat, archive.
- Network loss, delay, reorder, duplication.
- Clock skew, disk full, GPU OOM.
- Token expiry, auth outage.
- Rolling upgrade and drain.

### 8.6 Fuzzing

- XML parser.
- RTP/RTCP parsers.
- MoQ object parser.
- HLS playlist parser.
- Auth token parser.
- Control API JSON.

### 8.7 Soak

- 24-hour meeting.
- 24-hour live broadcast with viewer churn.
- Memory leak detection.
- File descriptor leak detection.
- GPU memory leak detection.

## 9. Test harnesses

- **Meet bot**: a headless client that joins, sends synthetic audio/video, measures.
- **Live publisher**: synthetic MoQ/WHIP publisher with known frames.
- **Viewer simulator**: N MoQ/LL-HLS viewers with configurable churn and network.
- **Network emulator**: `tc netem` or `str0m-netem`/custom.
- **Fake clock**: deterministic tests.
- **Fault injector**: drops, delays, corrupts at defined points.

## 10. Benchmarks

- `divan`/`criterion` for microbench.
- `perf`/`flamegraph` for CPU.
- `dhat`/`heaptrack` for allocation.
- `iai-callgrind` for instruction counts.
- `loom` for concurrency.
- `miri` for unsafe.
- Report p50/p95/p99/p999, CPU, memory, allocations.

## 11. CI/CD

```
fmt → clippy → unit → conformance → integration → bench smoke → deny/audit
```

Nightly:

```
fuzz 30 min → chaos 30 min → 1k viewer load → 10k viewer load
```

Weekly:

```
100k viewer load → soak 24h → cost report
```

## 12. Acceptance gates

- Every SLO has a dashboard and an alert.
- Every module has unit + integration + load tests.
- Every parser has a fuzz target.
- Every media path has an allocation benchmark.
- A chaos test kills every role without data loss beyond the documented gap.
- A 1M-viewer simulation passes at 10% scale with linear extrapolation.

## 13. Open decisions

1. Prometheus vs OpenTelemetry metrics as the source of truth.
2. Grafana vs custom dashboards.
3. Which load generator to standardize on.
4. How much fuzzing runs per PR vs nightly.
5. Whether to use a managed observability backend.
