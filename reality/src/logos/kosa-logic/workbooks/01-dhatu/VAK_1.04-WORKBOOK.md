# Dhātu 1.04 · Impure and Pure

[Study map](../README.md) · [Distillation](VAK_1.04-DISTILLATION.md) · [Kārikā](../../01-dhatu/VAK_1.04.md#5-translation) · [Bhāṣya](../../01-dhatu/VAK_1.04_bhasya.md#3-continuous-translation)

## Reading note

[1.03 asks which dharmas the disciple must discriminate](../../01-dhatu/VAK_1.03_bhasya.md#L64-L65). Separate the scope of the answer, the reason for the predicate and the objection to that reason.

## Decision

The claims follow the numbered studies. Relations express the reading proposed here. All entries are `review_pending`.

### Entry dhatu-104-division — All dharmas and the first specification

Key points: (KeyPoint)

- k1. The first clause divides all dharmas.
- k2. The second clause specifies one side of the division.

Claims: (Claim)

- c1. id: dhatu-104-division-c1
  - subject: all dharmas
  - predicate: are_divided_into
  - object: Impure and Pure
  - modality: asserted
  - evidence: [VAK_1.04.md:13-14](../../01-dhatu/VAK_1.04.md#L13-L14), [VAK_1.04_bhasya.md:28](../../01-dhatu/VAK_1.04_bhasya.md#L28)

- c2. id: dhatu-104-division-c2
  - subject: the Impure dharmas
  - predicate: are
  - object: the conditioned dharmas other than the Truth of the Path
  - modality: asserted
  - evidence: [VAK_1.04.md:78-80](../../01-dhatu/VAK_1.04.md#L78-L80), [VAK_1.04_bhasya.md:30](../../01-dhatu/VAK_1.04_bhasya.md#L30)

Relations: (Relation)

- r1. type: transitions_from
  - targetEntryId: dhatu-103-need
  - targetWorkbook: [OPENING-WORKBOOK.md](OPENING-WORKBOOK.md)
  - sourceClaimIds: [`dhatu-104-division-c1`]
  - targetClaimIds: [`dhatu-103-need-c2`]
  - note: The disciple’s need for instruction leads to the question of its subject matter.

### Entry dhatu-104-reason — Why call them Impure?

Key points: (KeyPoint)

- k1. The predicate *sāsravāḥ* is followed by the subject *āsravāḥ*.
- k2. The locative *teṣu* refers back to the specified dharmas.

Claims: (Claim)

- c1. id: dhatu-104-reason-c1
  - subject: the āsravas
  - predicate: persist_in
  - object: the conditioned dharmas other than the Truth of the Path
  - modality: stated_reason
  - evidence: [VAK_1.04.md:25-29](../../01-dhatu/VAK_1.04.md#L25-L29), [VAK_1.04_bhasya.md:30](../../01-dhatu/VAK_1.04_bhasya.md#L30)

- c2. id: dhatu-104-reason-c2
  - subject: the Truth of the Path
  - predicate: is
  - object: conditioned and Pure
  - modality: commentary_analysis
  - evidence: [VAK_1.04_bhasya.md:61-71](../../01-dhatu/VAK_1.04_bhasya.md#L61-L71)

Relations: (Relation)

- r1. type: grounds
  - targetEntryId: dhatu-104-division
  - sourceClaimIds: [`dhatu-104-reason-c1`]
  - targetClaimIds: [`dhatu-104-division-c2`]
  - note: The locative identifies those in which the āsravas persist. A claim about the duration of dharmas would supply a different reason.

- r2. type: qualifies
  - targetEntryId: dhatu-104-division
  - sourceClaimIds: [`dhatu-104-reason-c2`]
  - targetClaimIds: [`dhatu-104-division-c2`]
  - note: The exception defeats the inference from conditioned to Impure.

### Entry dhatu-104-objection — The conceded arising and the denied persistence

Key points: (KeyPoint)

- k1. The commentary concedes the proposed examples.
- k2. The explanation of non-persistence is deferred to the Anuśayas.

Claims: (Claim)

- c1. id: dhatu-104-objection-c1
  - subject: āsravas
  - predicate: can_arise_taking_as_alambana
  - object: the Truth of Cessation or the Truth of the Path
  - modality: concession
  - evidence: [VAK_1.04_bhasya.md:19-21](../../01-dhatu/VAK_1.04_bhasya.md#L19-L21), [VAK_1.04_bhasya.md:32](../../01-dhatu/VAK_1.04_bhasya.md#L32)

- c2. id: dhatu-104-objection-c2
  - subject: āsravas
  - predicate: do_not_persist_in
  - object: either of those Truths
  - modality: reply
  - evidence: [VAK_1.04_bhasya.md:32-34](../../01-dhatu/VAK_1.04_bhasya.md#L32-L34), [VAK_1.04_bhasya.md:52-57](../../01-dhatu/VAK_1.04_bhasya.md#L52-L57)

Relations: (Relation)

- r1. type: contrasts
  - targetEntryId: dhatu-104-objection
  - sourceClaimIds: [`dhatu-104-objection-c1`]
  - targetClaimIds: [`dhatu-104-objection-c2`]
  - note: The same Truth can be taken as ālambana without the āsrava persisting in it.

- r2. type: supports
  - targetEntryId: dhatu-104-reason
  - sourceClaimIds: [`dhatu-104-objection-c2`]
  - targetClaimIds: [`dhatu-104-reason-c1`]
  - note: The reply preserves the distinction the proposed substitution would erase. It leaves the mechanism open.

## Review and continuation

The [witness note](../../01-dhatu/VAK_1.04_bhasya.md#L24) marks *na tv anuśerate* as a contextual reconstruction. The [finite model](../../01-dhatu/VAK_1.04.md#L115-L150) rejects three proposed implications. Taking as *ālambana* does not suffice for persistence, conditioning does not suffice for impurity, and purity does not entail being unconditioned.

[1.05 · The Pure side](VAK_1.05-WORKBOOK.md)
