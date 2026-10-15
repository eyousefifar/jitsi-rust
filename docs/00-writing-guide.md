# 00 — Writing Guide (ASD-STE100 Adaptation)

| Field | Value |
|---|---|
| Document | 00-writing-guide |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | All documents in `docs/` and all analysis records in `analysis/` |

## 1. Purpose

This document gives the writing rules for the jitsi-rust project. The rules come from ASD-STE100 Simplified Technical English, Issue 9 (January 2025). We adapt them for software research documents. Every author and every analysis agent obeys these rules.

Source of the standard: https://www.asd-ste100.org (Issue 9, free official copy).

## 2. Why we use Simplified Technical English

1. Readers include humans and machines. Short, exact sentences help both.
2. Translations stay cheaper. Analysis agents parse the sentences with fewer errors.
3. Later automation ("think on each file") consumes these documents. Controlled language removes ambiguity that would corrupt automated analysis.

## 3. Sentence rules

| Rule | Requirement |
|---|---|
| R1 | A procedural sentence has a maximum of 20 words. |
| R2 | A descriptive sentence has a maximum of 25 words. |
| R3 | Write in active voice. Name the actor. |
| R4 | Use the simple present tense. Use simple past only for history sections. |
| R5 | Put one instruction or one idea in each sentence. |
| R6 | Keep paragraphs at a maximum of 6 sentences. |
| R7 | Use positive statements. Write "the packet is encrypted". Do not write "the packet is not sent unencrypted". |
| R8 | Do not use ambiguous pronouns. Write "this rule", "this document", "the bridge". Do not write "this" alone. |
| R9 | Do not use "etc." or "and so on". Write the full list or write "and other items that section 4 lists". |
| R10 | Do not use contractions. Write "do not", "cannot", "it is". |
| R11 | One word has one meaning in all documents. Do not use synonyms for the same technical object. |
| R12 | Do not use a slash to mean "and" or "or". Write the two words. |

## 4. Approved words

### 4.1 Rule

Use only the verbs in the table below for operations. You can use technical nouns freely. Technical nouns include: `RTP`, `packet`, `simulcast`, `conference`, `endpoint`, `bridge`, `focus`, `MUC`, `stanza`, `IQ`. A technical name can act as a noun only.

### 4.2 Approved verbs

| Verb | Use |
|---|---|
| port | move a function from one language to another |
| implement | write code that gives a function |
| parse | read structured bytes and build a model |
| serialize | convert a model to structured bytes |
| forward | send a received packet to another endpoint |
| rewrite | change header fields of a packet |
| encrypt / decrypt | protect or unprotect media or data |
| send / receive | move bytes over the network |
| allocate | give a resource (bandwidth, bridge, endpoint ID) |
| terminate | receive and end a protocol layer (do not forward it) |
| validate | check values against rules |
| test / verify | run a check and record the result |
| support | give a feature |
| require | make something mandatory |
| control | manage the state of something |
| discover | find something without prior knowledge |
| configure | set values in a configuration |
| start / stop | change the running state |
| join / leave | enter or exit a conference |

### 4.3 Replace list

| Do not write | Write |
|---|---|
| utilize | use |
| in order to | to |
| it is recommended that | we recommend |
| prior to | before |
| subsequently | then |
| perform a parse of | parse |
| make use of | use |
| a number of | several |
| shall / must (mixed) | must (always "must" for requirements) |
| currently | (delete; state the version instead) |

## 5. Requirement keywords

Documents use RFC 2119 keywords. We keep one word per strength.

| Keyword | Meaning |
|---|---|
| must | absolute requirement |
| must not | absolute prohibition |
| should | strong recommendation; a deviation needs a written reason |
| may | optional |

Mark requirements in text like this: `[R-bridge-001] The bridge must terminate DTLS on the media path.` The ID makes each requirement addressable by the conformance matrix (document 06) and by the analysis system (document 08).

## 6. Document conventions

1. Each document lives at `docs/NN-name.md`. `NN` is a two-digit number.
2. Each document starts with a metadata table: Document, Status, Date, Applies to.
3. Section numbering is decimal: `1`, `1.1`, `1.2`.
4. Code citations use this format: `repo:relative/path:line-range`. Example: `jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt`.
5. Wire elements use backticks. Example: `<conference-modify xmlns='jitsi:colibri2'>`.
6. Inventories use tables, not prose.
7. Each document ends with a Sources section. Each source is a repository path or a URL.
8. Diagrams use ASCII art in fenced code blocks. Keep each diagram under 40 lines.

## 7. Rules for analysis records

The analysis system (document 08) writes records into `analysis/`. Records obey rules R1 to R12. Records also obey these rules:

1. One record per source file.
2. The record names the port decision: `port`, `adapt`, `replace`, `drop`.
3. The record lists protocol touchpoints with element names.
4. The record lists risk as `low`, `medium`, or `high`, with a one-sentence reason.

## 8. Compliance check

Before you publish a document:

1. Check every sentence against R1 to R12.
2. Check every requirement has an ID.
3. Check every citation points to a real path.
4. Mark facts you did not verify from source as `unverified`.

## Sources

- ASD-STE100 Issue 9, https://www.asd-ste100.org/STE_downloads.html
- Project decision record, this session, 2026-10-15: STE100 style, full Rust stack, full parity, Nitro Modules client acceleration.
