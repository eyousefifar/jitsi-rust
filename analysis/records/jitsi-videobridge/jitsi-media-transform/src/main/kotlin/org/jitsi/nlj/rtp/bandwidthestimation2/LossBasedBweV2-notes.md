# LossBasedBweV2 — detailed notes

Sidecar for [LossBasedBweV2.md](LossBasedBweV2.md). Source: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt (1169 loc). All citations are to that file unless marked.

## 1. Config defaults (loss_based_bwe_v2 field-trial parity)

From `Config` (LossBasedBweV2.kt:452-493):

| Field | Default | Line |
|---|---|---|
| enabled | true | 453 |
| bandwidthRampupUpperBoundFactor | 1.5 | 454 |
| bandwidthRampupUpperBoundFactorInHold | 1.2 | 455 |
| bandwidthRampupHoldThreshold | 1.3 | 456 |
| rampupAccelerationMaxFactor | 0.0 | 457 |
| rampupAccelerationMaxoutTime | 60 s | 458 |
| candidateFactors | [1.02, 1.0, 0.95] | 459 |
| higherBandwidthBiasFactor | 0.0002 | 460 |
| higherLogBandwidthBiasFactor | 0.02 | 461 |
| inherentLossLowerBound | 1.0e-3 | 462 |
| lossThresholdOfHighBandwidthPreference | 0.2 | 463 |
| bandwidthPreferenceSmoothingFactor | 0.002 | 464 |
| inherentLossUpperBoundBandwidthBalance | 100 kbps | 465 |
| inherentLossUpperBoundOffset | 0.05 | 466 |
| initialInherentLossEstimate | 0.01 | 467 |
| newtonIterations | 1 | 468 |
| newtonStepSize | 0.75 | 469 |
| appendAcknowledgedRateCandidate | true | 470 |
| appendDelayBasedEstimateCandidate | true | 471 |
| appendUpperBoundCandidateInAlr | false | 472 |
| observationDurationLowerBound | 250 ms | 473 |
| observationWindowSize | 15 | 474 |
| sendingRateSmoothingFactor | 0.0 | 475 |
| instantUpperBoundTemporalWeightFactor | 0.9 | 476 |
| instantUpperBoundBandwidthBalance | 100 kbps | 477 |
| instantUpperBoundLossOffset | 0.05 | 478 |
| temporalWeightFactor | 0.9 | 479 |
| bandwidthBackoffLowerBoundFactor | 1.0 | 480 |
| maxIncreaseFactor | 1.3 | 481 |
| delayedIncreaseWindow | 300 ms | 482 |
| notIncreaseIfInherentLossLessThanAverageLoss | true | 483 |
| notUseAckedRateInAlr | true | 484 |
| useInStartPhase | true | 485 |
| minNumObservations | 3 | 486 |
| lowerBoundByAckedRateFactor | 1.0 | 487 |
| holdDurationFactor | 2.0 | 488 |
| useByteLossRate | true | 489 |
| paddingDuration | 2 s | 490 |
| boundBestCandidate | true | 491 |
| medianSendingRateFactor | 2.0 | 492 |

File-level constants: `kInitHoldDuration = 300.ms`, `kMaxHoldDuration = 60.secs` (63-64). `kCongestionControllerMinBitrate = 5000.bps` comes from BweDefines.kt:31.

## 2. updateBandwidthEstimate walkthrough (198-406)

1. Store `delayBasedEstimate`; bail when disabled or `packetResults` empty (199-208).
2. `pushBackObservation` (facts 3-5 of the record); bail when no observation was committed (210-212).
3. First-time initialization: seed `currentBestEstimate.lossLimitedBandwidth` from the delay-based estimate; emit it with state `kDelayBasedEstimate` (214-224).
4. Candidate search with Newton + objective (facts 8-10) (226-236). Track `lastTimeEstimateReduced` when the winner is below the current best (238-240).
5. Not-increase guard (fact 11, 244-249).
6. Loss-limited-only section (251-294): delayed-increase window cap; ramp-up cap by acked bitrate with hold-aware factor; 1 bps nudge out of `kDecreasing`.
7. Bounded estimate and `boundBestCandidate` handling (fact 12, 296-326).
8. HOLD enforcement before state update (328-342): emitted estimate is `min(holdRate, bounded)` while the hold timestamp is in the future and the bound is below the delay-based estimate; hold rate is floored by the instant lower bound.
9. State transition (344-389) per record fact 13; padding burst timestamp refreshed when the bound rises above the last padding rate (352-358).
10. End-of-update: refresh `bandwidthLimitInCurrentWindow` and `recoveringAfterLossTimestamp` when outside the delayed-increase window (392-405).

## 3. Derivatives and objective (866-1008)

- Derivative terms scale sizes to kilobytes (`.kiloBytes`) in byte mode (885-901) and raw packet counts otherwise (902-918). Keep the scaling in the port; it changes the Newton step magnitude.
- Second-derivative guard: any value >= 0 is replaced by -1.0e6 with `logger.error` (921-927).
- High-bandwidth bias = `adjustBiasFactor(avgLoss, 0.0002) * kbps + adjustBiasFactor(avgLoss, 0.02) * ln(1 + kbps)`; `adjustBiasFactor` divides `(0.2 - lossRate)` by `(0.002 + |0.2 - lossRate|)` (949-964).
- The objective adds `temporalWeight * bias * sizeInKiloBytes` (byte mode) or `* numPackets` (993-1004).

## 4. Loss averaging detail (699-795)

- Temporal weights for averaging are the *instant-upper-bound* weights (`0.9^age`), indexed by `(numObservations - 1) - observation.id` (720-724, 755-757).
- Byte mode: track min/max loss-rate observations only when `numObservations > 3` (765-777); the "sudden bulk send" escape compares `getMedianSendingRate() * 2.0` against the sending rate of the max-loss observation (779-786); the window-of-2 degenerate case returns unfiltered ratio (788-791).

## 5. Rust test-transfer notes

- `setBandwidthEstimate` (431-442) exists for unit tests only; keep a `#[cfg(test)]` setter.
- The observation ring is written at `id % windowSize` and read via `isInitialized()` (`id != -1`, 678); a Rust ring can use `id: i64` with `-1` sentinel preserved to keep test parity, or `Option` if golden tests are regenerated.
- `Instant.MAX` / `Instant.MIN` sentinels (`lastSendTimeMostRecentObservation`, `lastTimeEstimateReduced`, `recoveringAfterLossTimestamp`) rely on jitsi-utils `isFinite`; a Rust port needs equivalent `Instant` helpers or `Option<Instant>`. Golden tests will catch mismatches (upstream test file: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2Test.kt).
