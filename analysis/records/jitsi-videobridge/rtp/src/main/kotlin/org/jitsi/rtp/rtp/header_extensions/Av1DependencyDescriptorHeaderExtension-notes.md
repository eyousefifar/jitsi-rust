# Av1DependencyDescriptorHeaderExtension-notes

Sidecar for `Av1DependencyDescriptorHeaderExtension.md` (same directory). Bit-level reference for the port. Every fact cites the upstream file (shortened below as DD.kt for `rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt`).

## 1. Descriptor bitstream (read order)

| Field | Size (bits) | Present when | Read at | Written at |
|---|---|---|---|---|
| start_of_frame | 1 | always | DD.kt:623 | DD.kt:178 |
| end_of_frame | 1 | always | DD.kt:624 | DD.kt:179 |
| template_id | 6 | always | DD.kt:625 | DD.kt:180 |
| frame_number | 16 | always | DD.kt:626 | DD.kt:181 |
| template_structure_present | 1 | length > 3 | DD.kt:630 | DD.kt:196 |
| active_decode_targets_present | 1 | length > 3 | DD.kt:631 | DD.kt:197 |
| custom_dtis_flag | 1 | length > 3 | DD.kt:632 | DD.kt:198 |
| custom_fdiffs_flag | 1 | length > 3 | DD.kt:633 | DD.kt:199 |
| custom_chains_flag | 1 | length > 3 | DD.kt:634 | DD.kt:200 |

Length == 3 (24 bits) means no optional fields. `parse` on such a packet requires an external structure (DD.kt:600-605). `write` with no optional fields requires the target buffer to be exactly 3 bytes (DD.kt:171-174).

## 2. Template dependency structure bitstream

Read in `readTemplateDependencyStructure` (DD.kt:682-711), written in `Av1TemplateDependencyStructure.write` (DD.kt:373-384).

| Field | Size | Notes |
|---|---|---|
| template_id_offset | 6 | mutably rewritten by projection (Av1DDFrameProjection.kt:163) |
| dt_count_minus_1 | 5 | decode target count = value + 1 (DD.kt:687-688) |
| template layers | 2 per template + terminator | codes: 0 same ids, 1 temporalId+1, 2 spatialId+1 and temporalId=0, 3 end (DD.kt:386-416 write, 721-744 read). Writer throws `IllegalStateException` on any other transition (DD.kt:405-411). |
| template DTIs | 2 x templates x dt_count | `DTI` enum 0..3: NOT_PRESENT, DISCARDABLE, SWITCH, REQUIRED (DD.kt:913-930) |
| template FDiffs | per template: follow-bit + 4-bit fdiff-1 while follow | fixed 4-bit form only (DD.kt:426-434 write, 758-770 read) |
| chain count | ns(dt_count + 1) | ns() non-symmetric integer (BitReader.kt:101-115; width helper nsBits DD.kt:526-538) |
| chain protections | ns(chain_count) x dt_count | only when chain_count != 0 (DD.kt:781-794) |
| template chain deltas | 4 x templates x chain_count | only when chain_count != 0 |
| resolutions_present | 1 | DD.kt:696 |
| render resolutions | (16 w-1 + 16 h-1) x (maxSpatialId+1) | only when present (DD.kt:819-825) |

Struct-level validation at construction: uniform chain counts, temporalId <= maxTemporalId, render-resolution count == maxSpatialId+1, spatialId <= maxSpatialId (DD.kt:322-335).

## 3. Frame-level optional fields

- custom DTIs: 2 bits per decode target, count = structure.decodeTargetCount (DD.kt:754-756, 227-231).
- custom FDiffs: loop of 2-bit size selector s; s == 0 ends; else (4*s)-bit value + 1 (DD.kt:772-779 read, 233-240 write). `bitsForFdiff` maps value ranges 0x10/0x100/0x1000 to 4/8/12 bits and throws above 0x1000 (DD.kt:291-296).
- custom chains: 8 bits per chain, count = structure.chainCount (DD.kt:796-798, 242-246).

## 4. activeDecodeTargets default rule

Reader: if the flag is clear but a template structure was carried in this packet, mask = all decode targets (DD.kt:647-649). Writer: omit the field when mask == (1 << decodeTargetCount) - 1, evaluated against the carried structure (DD.kt:186-190, 110-117). Both sides must agree or the port breaks re-encode symmetry; the upstream tests cover it.

## 5. Template index math

`templateIndex = (templateId + 64 - templateIdOffset) mod 64`; out-of-range throws "Invalid template ID ... Missed a keyframe?" (DD.kt:72-91). Template id delta and apply helpers with the same mod-64 wrap live in Av1DDPacket.kt:222-231 (`getTemplateIdDelta`, `applyTemplateIdDelta`).

## 6. Semantic helpers the bridge depends on

- `hasInterPictureDependency`: any fdiff > spatialId (DD.kt:872-876). Used to exclude keyframe templates from layer-rate counting (Av1DDPacket.kt:174-181) and inside `canSwitchWithoutKeyframe`.
- `canSwitchWithoutKeyframe(fromDt, toDt)`: exists a template with inter-picture dependency, DTI[fromDt] != NOT_PRESENT, DTI[toDt] == SWITCH (DD.kt:460-467).
- `getDtBitmaskForDt(dt)`: all-ones minus targets that ever appear in a template where DTI[dt] == NOT_PRESENT (DD.kt:469-482).
- `dtisPresent`: indexes of non-NOT_PRESENT DTIs (DD.kt:878-880); used as a packet's layer ids (Av1DDPacket.kt:105-107).

## 7. Port pitfalls

1. Two FDiff encodings (template vs frame level, section 2 vs 3). Keep them separate in Rust types.
2. `ns()` is value-bounded, not bit-bounded; its width depends on n. Port `BitReader.ns`/`BitWriter.writeNs` exactly and test the asymmetric ranges.
3. The structure's lists are shared by `clone` (DD.kt:362-371) while `templateIdOffset` is mutable; in Rust do not model a shared mutable scalar inside an immutable shared object. Store the projected offset on the descriptor.
4. `DTI.fromInt` throws on values 0..3 only — a corrupted 2-bit field cannot produce an invalid DTI; the error path is unreachable on wire data. Keep a `#[inline]` from_u8 with a debug assertion.
5. Writer pads with zeros to the byte boundary and asserts the buffer is not longer than needed (DD.kt:248-250, 155-157).
