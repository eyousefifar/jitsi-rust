# Source: reference/lib-jitsi-meet/modules/RTC/TPCUtils.spec.ts:211-300 (AV1 camera track default-settings assertions, verbatim values) and StandardVideoQualitySettings.ts SIM_LAYERS scale factors 4/2/1
# Record: analysis/records/lib-jitsi-meet/modules/RTC/TPCUtils.spec.md

Transcribed from the upstream assertions for the AV1 camera-track default table: calculateEncodingsActiveState,
calculateEncodingsBitrates, calculateEncodingsScalabilityMode and calculateEncodingsScaleFactor per requested
height (720/360/180). `null` marks the slots the upstream asserts as undefined. SIM_LAYERS is [4.0, 2.0, 1.0] so
SIM_LAYERS[2]=1.0 (height 720), SIM_LAYERS[1]=2.0 (height 360), SIM_LAYERS[0]=4.0 (height 180) (service/RTC/StandardVideoQualitySettings.ts:18-31).
