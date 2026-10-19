# GoogCcNetworkController — detailed walkthrough (sidecar)

Sidecar of `[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]`.
Line numbers refer to that file. Writing rules: docs/00.

## Field inventory (693-745)

- Strategy flags: `packetFeedbackOnly` (from `GoogCcConfig.feedbackOnly`), `safeResetOnRouteChange = false`, `safeResetAcknowledgedRate = false`, `useMinAllocatableAsLowerBound = true`, `limitProbesLowerThanThroughputEstimate = true` (693-697).
- Sub-estimators: `probeController` (700), `congestionWindowPushbackController` only when `rateControlSettings.useCongestionWindowPushback()` (701-705), `bandwidthEstimation` (707), `alrDetector` (708), `probeBitrateEstimator` (709), `delayBasedBwe` with min bitrate 5 kbps (710-712), `acknowledgedBitrateEstimator` (713). The last three are `var` because route change rebuilds them.
- `initialConfig` holds the whole `NetworkControllerConfig` until the first process tick (715).
- Rate bounds: `minTargetRate`, `minDataRate`, `maxDataRate` start at zero, `startingRate` nullable (717-720).
- Loss bookkeeping for feedback-only mode: `nextLossUpdate = Instant.MIN`, counters (726-728).
- `feedbackMaxRtts: ArrayDeque<Long>` (730).
- Emitted-state cache: `lastLossBasedTargetRate` (from `config.constraints.startingRate!!`), `lastPushbackTargetRate`, `lastStableTargetRate`, `lastLossBasedState = kDelayBasedEstimate`, `lastEstimatedFractionLoss: UByte? = 0u`, `lastEstimatedRoundTripTime = MAX_DURATION` (732-738).
- Pacing inputs: `pacingFactor` (default `kDefaultPaceMultiplier = 2.5`, 740, 756), `minTotalAllocatedBitrate`, `maxPaddingRate` from `streamBasedConfig` (741-742).
- ALR/window state: `previouslyInAlr`, `currentDataWindow: DataSize?` (744-745).

## onNetworkAvailability (64-66)

Only forwards to `probeController.onNetworkAvailability`; the probe configs ride the update. Note: `AlrDetector` is not reset here.

## onNetworkRouteChange (68-100)

1. With `safeResetOnRouteChange = false` (fact 2 of the record), the bitrate carry-over block (70-86) is skipped entirely in this build. If it were enabled, it would clamp `msg.constraints.startingRate` to the acknowledged bitrate or the current target.
2. Always rebuilds `acknowledgedBitrateEstimator`, `probeBitrateEstimator`, `delayBasedBwe` (88-90).
3. `bandwidthEstimation.onRouteChange()` and `probeController.reset(atTime)` (92-93).
4. Applies `resetConstraints(msg.constraints)` and finishes with `maybeTriggerOnNetworkChanged` (94-99).

## onProcessInterval (102-145)

1. First tick drains `initialConfig`: `resetConstraints`, `getPacingRates`, optional `enablePeriodicAlrProbing`, optional `enableRepeatedInitialProbing`, and `probeController.onMaxTotalAllocatedBitrate` when set (104-122). Then `initialConfig = null` (121).
2. Per tick: pushback controller gets `msg.pacerQueue` bytes when present (123-125); `bandwidthEstimation.updateEstimate(atTime)` (126); ALR start time to `probeController.setAlrStartTimeMs` (127-128); `probeController.process(atTime)` probes appended (130-131).
3. Congestion window: updated only when `rateControlSettings.useCongestionWindow()` and `feedbackMaxRtts` is non-empty (133-137); then either pushed into the pushback controller or emitted as `update.congestionWindow` (138-142).
4. Ends with `maybeTriggerOnNetworkChanged` (143).

## onRemoteBitrateReport (147-159)

REMB path. With `packetFeedbackOnly` it logs an error and returns empty (148-151). Otherwise `bandwidthEstimation.updateReceiverEstimate` (152) and a `REMB_BW` time-series point (154-157). In the bridge the engine never calls this: REMB is dropped upstream (GoogCcTransportCcEngine.kt:111-122).

## onRoundTripTimeUpdate (161-169)

Ignored when `packetFeedbackOnly` or `msg.smoothed` (162-164). Asserts non-zero RTT, then `delayBasedBwe.onRttUpdate` and `bandwidthEstimation.updateRtt` (165-168).

## onSentPacket (171-191)

1. `alrDetector.onBytesSent(size, sendTime)`; `acknowledgedBitrateEstimator.setAlr(inAlr)` (172-173).
2. First packet ever: initialize `bandwidthEstimation.updatePropagationRtt(sendTime, Duration.ZERO)` so RTT estimation can start before feedback arrives (175-180).
3. `bandwidthEstimation.onSentPacket` (181).
4. With a pushback controller: `updateOutstandingData`, then `maybeTriggerOnNetworkChanged` under the sent time; otherwise a plain empty update (183-190).

## onStreamsConfig (193-229)

1. `requestsAlrProbing` toggles periodic ALR probing (195-197).
2. `maxTotalAllocatedBitrate` becomes probe-controller input (198-201).
3. `pacingFactor`, `minTotalAllocatedBitrate`, `maxPaddingRate` each mark `pacingChanged` only on value change (203-223). A new `minTotalAllocatedBitrate` additionally re-clamps constraints and pushes min bitrates into `delayBasedBwe` and `bandwidthEstimation` under `useMinAllocatableAsLowerBound` (214-218).
4. `pacingChanged` emits fresh `PacerConfig` (225-227).

## resetConstraints / clampConstraints (238-274)

1. `clampConstraints`: `minDataRate = max(minTargetRate, 5 kbps)`; raised to `minTotalAllocatedBitrate` when `useMinAllocatableAsLowerBound`; `maxDataRate < minDataRate` and `startingRate < minDataRate` are warned and raised (242-253). The TODO at 239-241 notes the intended 10 kbps floor was never applied.
2. `resetConstraints` writes the bounds into `bandwidthEstimation.setBitrates`, `delayBasedBwe.setStartBitrate`/`setMinBitrate`, and returns `probeController.setBitrates` probe configs (256-274).

## onTransportLossReport (276-283)

Empty in `packetFeedbackOnly` mode (277-279). Otherwise derives `totalPacketsDelta = received + lost` and pushes `updatePacketsLost` (280-282).

## updateCongestionWindowSize (285-298)

`minFeedbackMaxRtt = feedbackMaxRtts.min()`; window `= lastLossBasedTargetRate * (rtt + queueMs)`; floor `2 * 1500` bytes; when a window already exists the new one is the average of computed and previous (285-298).

## onTransportPacketsFeedback (300-453)

1. Empty `packetFeedbacks` returns immediately (301-305).
2. Pushback controller gets `dataInFlight` when present (306-308).
3. RTT pass over `receivedWithSendInfo()`: `maxRecvTime`, per-packet `feedbackRtt = feedbackTime - sendTime`, `propagationRtt = feedbackRtt - (maxRecvTime - receiveTime)`; tracks `maxFeedbackRtt`, `minPropagationRtt` (309-323).
4. Finite `maxFeedbackRtt` enters the 32-slot window (evict oldest beyond `kMaxFeedbackRttWindow`) and pushes `minPropagationRtt` into `bandwidthEstimation.updatePropagationRtt` (325-333).
5. `packetFeedbackOnly` branch: mean over the RTT window into `delayBasedBwe.onRttUpdate`; min feedback RTT into `bandwidthEstimation.updateRtt`; loss counters flushed every `kLossUpdateInterval = 1000.ms` (334-368, 747-749).
6. ALR edge: leaving ALR (`previouslyInAlr && alrStartTime == null`) stamps `acknowledgedBitrateEstimator.setAlrEndedTime` and `probeController.setAlrEndedTimeMs`; `previouslyInAlr` updates (369-376).
7. `acknowledgedBitrateEstimator.incomingPacketFeedbackVector(sortedByReceiveTime())` then `bitrate()` into `bandwidthEstimation.setAcknowledgedRate` (377-379).
8. Probe pass: every feedback whose `pacingInfo.probeClusterId != kNotAProbe` goes to `probeBitrateEstimator.handleProbeAndEstimateBitrate`; then `fetchAndResetLastEstimatedBitrate` (380-388). Network-estimator hooks are skipped by comment (386, 390).
9. Clamp: with `limitProbesLowerThanThroughputEstimate`, raise `probeBitrate` to `min(delayBasedBwe.lastEstimate(), acknowledgedBitrate * 0.85)` so probes cannot force a drop below current throughput (`kProbeDropThroughputFraction = 0.85`, 392-402, 758-762).
10. `delayBasedBwe.incomingPacketFeedbackVector(report, acknowledgedBitrate, probeBitrate, inAlr)` (404-412). On `result.updated`: a probe result first does `bandwidthEstimation.setSendBitrate` (which resets the delay-based estimate), then `updateDelayBasedEstimate` — the ordering comment is explicit (414-421).
11. `bandwidthEstimation.updateLossBasedEstimator(report, delayDetectorState, probeBitrate, inAlr)` (422-427).
12. `result.updated` triggers `maybeTriggerOnNetworkChanged` (428-431). `result.recoveredFromOveruse` triggers `probeController.setAlrStartTimeMs` plus `requestProbe` probes (433-439).
13. Congestion window as in onProcessInterval, gated additionally on finite `maxFeedbackRtt` (441-450).

## getNetworkState (455-476)

Builds a `TargetTransferRate` with network estimate (loss fraction /255, RTT, BWE period), target rate, stable rate from link capacity, plus `PacerConfig` and window. The `useCongestionWindowDropFrameOnly()` branch at 464-468 is dead: line 470 assigns `targetRate = lastPushbackTargetRate` unconditionally. Record fact 14.

## maybeTriggerOnNetworkChanged (478-550)

1. Reads `fractionLoss`, `roundTripTime`, `lossBasedTargetRate`, `lossBasedState` from `bandwidthEstimation`; pushback target starts equal to the loss-based target (479-483).
2. With a pushback controller: `updateTargetBitrate(lossBasedTargetRate)`, floor at `bandwidthEstimation.getMinBitrate()`; `cwndReduceRatio` computed only under drop-frame-only (488-496).
3. `stableTargetRate = min(linkCapacity, pushbackTargetRate)` (497-498).
4. Change detection over the six `last*` fields (500-506); on change: cache them, `alrDetector.setEstimatedBitrate`, build `TargetTransferRate` (target under drop-frame-only uses loss-based target with `cwndReduceRatio`, otherwise pushback), `probeController.setEstimatedBitrate` with the mapped `BandwidthLimitedCause`, and fresh `PacerConfig` (507-548).
5. `getBandwidthLimitedCause` (766-795): over/under-using delay detector maps to `kDelayBasedLimitedDelayIncreased`; RTT above limit maps to `kRttBasedBackOffHighRtt`; loss states map to `kLossLimitedBwe` (decreasing, padding) or `kLossLimitedBweIncreasing` (increasing); default `kDelayBasedLimited`.

## getPacingRates (552-568)

Pacing rate ignores pushback on purpose (comment 553-554): `max(minTotalAllocatedBitrate, lastLossBasedTargetRate) * pacingFactor`. Padding: `maxPaddingRate`, raised to the loss-based target only in `kIncreaseUsingPadding`, capped by `lastPushbackTargetRate`. Window is 1 s (562-566).

## Statistics (570-691)

`StatisticsSnapshot` fields mirror WebRTC `goog_cc_printer` plus Jitsi additions (`dataWindow`, `pushbackTarget`, `inAlr`); `toJson` and `addToTimeSeriesPoint` emit snake_case keys (617-660). `getStatistics` pulls trendline internals through `delayBasedBwe.delayDetector as TrendlineEstimator` — a hard cast, safe because `DelayBasedBwe` always constructs a `TrendlineEstimator` (663-691; DelayBasedBwe.kt:46).

## CongestionWindowConfig (799-817)

Stripped from WebRTC `rate_control_settings`: `queueSizeMs = 350`, `minBitrateBps = 30000`, `dropFrameOnly = true`. `useCongestionWindow()` = queue size set; `useCongestionWindowPushback()` = queue size and min bitrate both set; additional window time defaults to 350 ms.
