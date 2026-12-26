# Substance Part B (TopicMap) Workbook (V1)

Part: `B. THE RELATION OF CAUSALITY`
Status: active
Authority: original source text only

> **Inference study** · Organon · `review_pending`
>
> **How does a causal series bend back upon itself?**
>
> Action modifies what acts back on the initial cause. Reaction changes the status of the starting point in the series.
>
> **Test in experience** — Track a reply that changes the speaker’s next utterance. Where does the first speaker become affected?
>
> [Ground](relation-causality.txt#L4-L29) · [Development](relation-causality.txt#L747-L779) · [Chapter](../SUBSTANCE-WORKBOOK.md)

## Authority + format lock (must persist)

- Contract reference: `../absolute/WORKBOOK-CONTRACT-V1.md`
- This workbook markdown is the authoritative Knowledge Graph artifact for this part.
- Any generated Cypher/DB projection is derivative and non-authoritative.
- Future edits must preserve this exact heading order and entry schema unless a migration is explicitly recorded in `Decision:` and applied repo-wide to all affected workbooks.

## Clean-room rules

- Use only `relation-causality.txt` as authority for Part B.
- Every accepted claim must have line-anchored evidence.
- If uncertain, mark `review_pending` and capture an open question.
- Span boundaries must follow complete sentence groups (no mid-sentence start/end).

## TopicMap terminology contract

- Workbook = serialized artifact of one TopicMap.
- TopicMap = graph container (topics + typed relations) within the broader Knowledge Graph.
- Entry (Topic) = one topic node with id, title, key points, claims, and relations.
- Scope / section / span = textual referents for source inclusion boundaries.
- Chunk = informal analysis term only; do not use as a formal schema field.

## Working template

### Entry (Topic) <id> — <title>

- span: `<lineStart-lineEnd>`
- summary: one sentence
- keyPoints: (KeyPoint) 3-8 non-redundant points
- claims: (Claim) minimum 3, with evidence
- relations: (Relation) typed only (`supports|contrasts|negates|sublates|presupposes|refines|transitions_to`), using labeled bullets (`r1`, `r2`, ...)

## Session: 2026-02-20 (initial full Part B pass)

Scope:

- file: `relation-causality.txt`
- active range: lines `1-end` (`B. THE RELATION OF CAUSALITY`)

Decision:

- Complete Part B in one first-order claim projection pass.
- Enforce minimum three claims per entry with line-anchored evidence.
- Keep relation schema compatible with V1.1 overlay (`sourceClaimIds`, `sourceKeyPointIds`, `targetClaimIds`, `logicalOperator`, `analysisMode`).

## Decomposition status

- completed: `abrel-cau-001` for lines `1-147` (`a. Formal causality`)
- completed: `abrel-cau-002` for lines `148-564` (`b. The determinate relation of causality`)
- completed: `abrel-cau-003` for lines `565-780` (`c. Action and reaction`)

### Entry abrel-cau-001 — Formal causality: cause/effect identity and extinction of form-difference

Span:

- sourceFile: `relation-causality.txt`
- lineStart: 1
- lineEnd: 147

Summary:

Formal causality presents cause and effect as one substantial content, where cause is actual only in effect and the distinction extinguishes itself into an indifferent immediacy.

Key points: (KeyPoint)

- k1. Substance as self-referring power posits effect; cause is substance-for-itself.
- k2. In formal causality, absolute actuosity posits accident as effect while returning to itself.
- k3. Cause has actuality only in its effect; effect is necessary manifestation of cause.
- k4. Cause/effect are mutually entailing determinations with no extra content on either side.
- k5. Their form-distinction sublates itself; causality extinguishes into indifferent immediacy.

Claims: (Claim)

- c1. id: abrel-cau-001-c1
  - subject: substance_as_power
  - predicate: is
  - object: self_referring_determining_that_posits_effect_and_is_cause
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - [4-12] What substance posits is effect. Substance existing for itself is cause.

- c2. id: abrel-cau-001-c2
  - subject: formal_causal_actuosity
  - predicate: posits
  - object: effect_as_positedness_in_which_cause_manifests_whole_substance
  - modality: asserted
  - confidence: 0.95
  - evidence:
    - [52-67] The effect manifests the cause as the whole substance.

- c3. id: abrel-cau-001-c3
  - subject: cause
  - predicate: is_truly_actual_only_in
  - object: effect_as_its_necessary_manifestation
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - [101-106] "cause is truly actual... only in its effect... effect is therefore necessary..."

- c4. id: abrel-cau-001-c4
  - subject: cause_effect_pair
  - predicate: contains
  - object: no_extra_content_on_either_side
  - modality: asserted
  - confidence: 0.96
  - evidence:
    - [116-119] Each contains only what is also in the other.

- c5. id: abrel-cau-001-c5
  - subject: formal_causality
  - predicate: extinguishes_into
  - object: immediacy_indifferent_to_cause_effect_relation
  - modality: asserted
  - confidence: 0.94
  - evidence:
    - [136-147] The distinction of form disappears. The remaining immediacy is indifferent to the causal relation.

Relations: (Relation)

- r1. type: transitions_to
  - targetEntryId: abrel-cau-002
  - note: extinction of formal distinction leads to determinate causality with explicit content/form separation.
  - sourceClaimIds: [abrel-cau-001-c5]
  - sourceKeyPointIds: [k5]
  - targetClaimIds: [abrel-cau-002-c1]
  - logicalOperator: sequential_transition
  - analysisMode: first_order_claim_projection

- r2. type: supports
  - targetEntryId: abrel-sub-003
  - note: develops Part A's transition from substantiality into causality.
  - sourceClaimIds: [abrel-cau-001-c1]
  - sourceKeyPointIds: [k1]
  - targetClaimIds: [abrel-sub-003-c5]
  - logicalOperator: implicative_support
  - analysisMode: first_order_claim_projection

Review outcome:

- review_pending
- notes: line anchors verified against numbered source.

### Entry abrel-cau-002 — Determinate causality: finite content, external form, and bad infinity

Span:

- sourceFile: `relation-causality.txt`
- lineStart: 148
- lineEnd: 564

Summary:

In determinate causality, content/form are externally related, yielding tautological explanations, finite substrate determination, and the infinite regress/progression of causes and effects.

Key points: (KeyPoint)

- k1. Cause/effect identity now appears as content indifferent to form, making causality contingent and finite.
- k2. Determinate causal explanation is analytic/tautological when same content reappears as cause and effect.
- k3. Causal language is frequently misapplied in organic/spiritual domains where the recipient transfigures the cause.
- k4. Finite substrate externalizes causality, producing regress from cause to cause and progression effect to effect.
- k5. Determinate causality yields a presupposed substrate where cause/effect are both one and other, preparing reciprocal conditioning.

Claims: (Claim)

- c1. id: abrel-cau-002-c1
  - subject: determinate_causality
  - predicate: is
  - object: finite_relation_with_content_form_externality
  - modality: asserted
  - confidence: 0.95
  - evidence:
    - [151-170] Content is indifferent to the differences of form. Causality appears contingent.

- c2. id: abrel-cau-002-c2
  - subject: causal_explanation_in_this_mode
  - predicate: is
  - object: analytic_tautological_repetition_of_same_content
  - modality: asserted
  - confidence: 0.96
  - evidence:
    - [183-198] One fact appears twice under different determinations of form.

- c3. id: abrel-cau-002-c3
  - subject: application_of_cause_effect_to_life_and_spirit
  - predicate: is
  - object: inadmissible_when_taken_as_undisturbed_external_causation
  - modality: asserted
  - confidence: 0.94
  - evidence:
    - [282-292] A living thing transforms what acts upon it and interrupts its operation as cause.
    - [339-342] "external is not the cause within spirit..."

- c4. id: abrel-cau-002-c4
  - subject: finite_causality
  - predicate: generates
  - object: infinite_regress_from_cause_to_cause_and_progression_effect_to_effect
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - [443-451] "infinite regress from cause to cause..."
    - [480-486] "endless progression from effect to effect... one and the same..."

- c5. id: abrel-cau-002-c5
  - subject: movement_of_determinate_causality
  - predicate: results_in
  - object: causality_that_presupposes_or_conditions_itself
  - modality: asserted
  - confidence: 0.96
  - evidence:
    - [553-564] "becoming-other is... own positing... Causality thus pre-supposes itself or conditions itself."

Relations: (Relation)

- r1. type: refines
  - targetEntryId: abrel-cau-001
  - note: unfolds formal identity into finite determinate causal structure with explicit externality.
  - sourceClaimIds: [abrel-cau-002-c1, abrel-cau-002-c2]
  - sourceKeyPointIds: [k1, k2]
  - targetClaimIds: [abrel-cau-001-c4, abrel-cau-001-c5]
  - logicalOperator: implicative_support
  - analysisMode: first_order_claim_projection

- r2. type: transitions_to
  - targetEntryId: abrel-cau-003
  - note: self-conditioning causality transitions to action/reaction with active/passive substances.
  - sourceClaimIds: [abrel-cau-002-c5]
  - sourceKeyPointIds: [k5]
  - targetClaimIds: [abrel-cau-003-c1]
  - logicalOperator: sequential_transition
  - analysisMode: first_order_claim_projection

Review outcome:

- review_pending
- notes: long middle section consolidated by structural theses rather than anecdotal examples.

### Entry abrel-cau-003 — Action and reaction: reciprocal causality as self-returning activity

Span:

- sourceFile: `relation-causality.txt`
- lineStart: 565
- lineEnd: 780

Summary:

Action/reaction posits active and passive substances as reciprocally conditioning; violence reveals passive truth, reaction sublates one-sided causality, and activity bends into infinite reciprocal self-return.

Key points: (KeyPoint)

- k1. Causality now presupposes active/passive substances as moments of one substantial activity.
- k2. Efficient cause acts on itself as other by acting on passive substance.
- k3. Passive substance both suffers determination and reacts by rejoining itself as cause.
- k4. Violence is appearance of power that manifests truth of passive positedness.
- k5. Reaction on cause bends bad infinity into infinite reciprocal action.

Claims: (Claim)

- c1. id: abrel-cau-003-c1
  - subject: causality_in_action_reaction
  - predicate: is
  - object: presupposing_activity_of_active_and_passive_substances
  - modality: asserted
  - confidence: 0.96
  - evidence:
    - [568-584] Causality presupposes an other which appears as passive substance.
    - [600-607] Causality itself is substance and presupposes a passive substrate.

- c2. id: abrel-cau-003-c2
  - subject: efficient_cause
  - predicate: acts_as
  - object: activity_upon_itself_as_other_in_passive_substance
  - modality: asserted
  - confidence: 0.95
  - evidence:
    - [609-613] The cause acts on itself as on an other.

- c3. id: abrel-cau-003-c3
  - subject: passive_substance
  - predicate: is
  - object: both_preserved_and_reactive_cause_through_self_rejoining
  - modality: asserted
  - confidence: 0.95
  - evidence:
    - [690-713] In receiving its own determination the passive substance itself becomes a cause.
    - [715-731] In reaction the received effect is also the substance’s own effect.

- c4. id: abrel-cau-003-c4
  - subject: violence
  - predicate: is
  - object: appearance_of_power_that_posits_passive_substance_in_its_truth
  - modality: asserted
  - confidence: 0.94
  - evidence:
    - [652-660] Violence is the external appearance of power.
    - [681-688] Violence exposes the posited character of what previously appeared immediate.

- c5. id: abrel-cau-003-c5
  - subject: conditioned_causality
  - predicate: culminates_in
  - object: infinite_reciprocal_action_returning_to_itself
  - modality: asserted
  - confidence: 0.97
  - evidence:
    - [762-767] In conditioned causality the cause refers to itself in its effect.
    - [774-780] "activity... is bent around and becomes an action that returns to itself, an infinite reciprocal action."

Relations: (Relation)

- r1. type: sublates
  - targetEntryId: abrel-cau-002
  - note: overcomes external regress/progression by reciprocal self-returning activity.
  - sourceClaimIds: [abrel-cau-003-c5]
  - sourceKeyPointIds: [k5]
  - targetClaimIds: [abrel-cau-002-c4, abrel-cau-002-c5]
  - logicalOperator: sublative_transition
  - analysisMode: first_order_claim_projection

- r2. type: transitions_to
  - targetEntryId: abrel-rec-001
  - note: infinite reciprocal action hands off to explicit reciprocity chapter determination.
  - sourceClaimIds: [abrel-cau-003-c5]
  - sourceKeyPointIds: [k5]
  - targetClaimIds: [abrel-rec-001-c1, abrel-rec-001-c5]
  - logicalOperator: sequential_transition
  - analysisMode: first_order_claim_projection

- r3. type: refines
  - targetEntryId: abrel-cau-001
  - note: realizes formal cause/effect identity as reciprocal conditioning of active/passive substantiality.
  - sourceClaimIds: [abrel-cau-003-c1, abrel-cau-003-c3]
  - sourceKeyPointIds: [k1, k3]
  - targetClaimIds: [abrel-cau-001-c3, abrel-cau-001-c5]
  - logicalOperator: implicative_support
  - analysisMode: first_order_claim_projection

Review outcome:

- review_pending
- notes: Part C handoff claim targets are now resolved.
