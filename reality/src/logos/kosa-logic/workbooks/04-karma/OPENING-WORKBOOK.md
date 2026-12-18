# Karma 4.01–4.02a · The grounds of the division

[Study map](README.md) · [Distillation](OPENING-DISTILLATION.md) · [4.01 Kārikā](../../04-karma/VAK_4.01.md) · [4.01 Bhāṣya](../../04-karma/VAK_4.01_bhasya.md) · [4.02 Kārikā](../../04-karma/VAK_4.02.md) · [4.02 Bhāṣya](../../04-karma/VAK_4.02_bhasya.md)

## Scope and reading

All claims and relations are `review_pending`. The selection follows
`kosabhasya.txt` [192|03] through [192|22], ending with the explanation
of *te tu vijñaptyavijñaptī*. The links below locate the paired studies.
Each warrant is a short string from its cited passage. The predicate and
the division into claims are editorial choices.

The [4.01 OWL++ seed](../../04-karma/VAK_4.01.md#10-owl-seed) already separates
being mental action from generating bodily and verbal action. The graph here
adds the voices, grounds of classification and the reach of the next dual.
A link between concepts never asserts that a particular act occurred.

### Entry karma-401-world — What is born from karma?

Key points: (KeyPoint)

- k1. The verse attributes differentiation to karma. The commentary supplies the two worlds and the possessors of the karma.
- k2. Excluding a single deliberate maker leaves open the efficacy of the intentions of beings.

Claims: (Claim)

- c1. id: karma-401-world-c1
  - subject: Differentiation of the world
  - predicate: is_born_from
  - object: Karma
  - modality: literal_translation
  - voice: Kārikā
  - evidence: [VAK_4.01.md:92-94](../../04-karma/VAK_4.01.md#L92-L94)
  - warrant: The differentiation of the world is born from karma.

- c2. id: karma-401-world-c2
  - subject: Differentiation of the world
  - predicate: concerns
  - object: Beings and their receptacle-world
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:74-77](../../04-karma/VAK_4.01_bhasya.md#L74-L77)
  - warrant: world of beings and the receptacle-world

Relations: (Relation)

- r1. type: refines
  - targetEntryId: karma-401-world
  - sourceClaimIds: [`karma-401-world-c2`]
  - targetClaimIds: [`karma-401-world-c1`]
  - note: The Bhāṣya also specifies whose karma, that of beings. Its reply about mixed action includes an uncertain reading at [192|07–08]. We draw no further causal links from that clause.

### Entry karma-401-action — How do two become three?

Key points: (KeyPoint)

- k1. The cited sūtra distinguishes volition and action after having willed. The Bhāṣya identifies the second with what volition produces.
- k2. The singular *tajjam* and dual *vākkāyakarmaṇī* require care. The [closing gloss](../../04-karma/VAK_4.01_bhasya.md#L100-L103) identifies both products.

Claims: (Claim)

- c1. id: karma-401-action-c1
  - subject: Karma
  - predicate: includes
  - object: Cetanā
  - modality: citation
  - voice: Sūtra cited in the Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:86-90](../../04-karma/VAK_4.01_bhasya.md#L86-L90)
  - warrant: volition as karma

- c2. id: karma-401-action-c2
  - subject: Karma
  - predicate: includes
  - object: Action after willing
  - modality: citation
  - voice: Sūtra cited in the Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:86-90](../../04-karma/VAK_4.01_bhasya.md#L86-L90)
  - warrant: karma after having willed

- c3. id: karma-401-action-c3
  - subject: Cetanā
  - predicate: is
  - object: Mental action
  - modality: literal_translation
  - voice: Kārikā
  - evidence: [VAK_4.01.md:92-94](../../04-karma/VAK_4.01.md#L92-L94)
  - warrant: Volition is mental action

- c4. id: karma-401-action-c4
  - subject: Cetanā
  - predicate: produces
  - object: Verbal action
  - modality: study_translation
  - voice: Kārikā read with the Bhāṣya
  - evidence: [VAK_4.01.md:98-100](../../04-karma/VAK_4.01.md#L98-L100)
  - warrant: bodily and verbal action are born from it

- c5. id: karma-401-action-c5
  - subject: Cetanā
  - predicate: produces
  - object: Bodily action
  - modality: study_translation
  - voice: Kārikā read with the Bhāṣya
  - evidence: [VAK_4.01.md:98-100](../../04-karma/VAK_4.01.md#L98-L100)
  - warrant: bodily and verbal action are born from it

- c6. id: karma-401-action-c6
  - subject: Action after willing
  - predicate: takes_form
  - object: Bodily action
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:100-103](../../04-karma/VAK_4.01_bhasya.md#L100-L103)
  - warrant: action after having willed, is to be understood as bodily and verbal action

- c7. id: karma-401-action-c7
  - subject: Action after willing
  - predicate: takes_form
  - object: Verbal action
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:100-103](../../04-karma/VAK_4.01_bhasya.md#L100-L103)
  - warrant: action after having willed, is to be understood as bodily and verbal action

Relations: (Relation)

- r1. type: refines
  - targetEntryId: indriya-224-universal
  - targetWorkbook: [VAK_2.24-WORKBOOK.md](../02-indriya/VAK_2.24-WORKBOOK.md)
  - sourceClaimIds: [`karma-401-action-c3`]
  - targetClaimIds: [`indriya-224-universal-c2`]
  - note: Identify volition as mental action before asking which further actions it produces. Keep the wish to perform distinct.

- r2. type: contrasts
  - targetEntryId: loka-341-projection-and-production
  - targetWorkbook: [VAK_3.41-WORKBOOK.md](../03-loka/VAK_3.41-WORKBOOK.md)
  - sourceClaimIds: [`karma-401-action-c4`, `karma-401-action-c5`]
  - targetClaimIds: [`loka-341-projection-and-production-c2`]
  - note: In 3.41 mental volition projects renewed becoming. Here the question concerns the actions born from it. Do not substitute one object of inquiry for the other.

### Entry karma-401-grounds — What gives each action its name?

Key points: (KeyPoint)

- k1. [192|12–16] lists bodily, verbal and mental action, then Basis, intrinsic nature and origination. The word *yathākramam* preserves the correspondence in that order.
- k2. The alternatives in the [Bhāṣya](../../04-karma/VAK_4.01_bhasya.md#L92-L98) test a single criterion applied throughout. The consequences would be bodily alone, verbal alone or mental alone. They are objections to that procedure.

Claims: (Claim)

- c1. id: karma-401-grounds-c1
  - subject: Bodily action
  - predicate: classified_by
  - object: Basis
  - modality: commentary
  - voice: Vaibhāṣikas reported in the Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:86-98](../../04-karma/VAK_4.01_bhasya.md#L86-L98)
  - warrant: the three are classified, respectively, by these three grounds

- c2. id: karma-401-grounds-c2
  - subject: Verbal action
  - predicate: classified_by
  - object: Intrinsic nature
  - modality: commentary
  - voice: Vaibhāṣikas reported in the Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:86-98](../../04-karma/VAK_4.01_bhasya.md#L86-L98)
  - warrant: the three are classified, respectively, by these three grounds

- c3. id: karma-401-grounds-c3
  - subject: Mental action
  - predicate: classified_by
  - object: Origination
  - modality: commentary
  - voice: Vaibhāṣikas reported in the Bhāṣya
  - evidence: [VAK_4.01_bhasya.md:86-98](../../04-karma/VAK_4.01_bhasya.md#L86-L98)
  - warrant: the three are classified, respectively, by these three grounds

Relations: (Relation)

- r1. type: refines
  - targetEntryId: karma-401-action
  - sourceClaimIds: [`karma-401-grounds-c1`, `karma-401-grounds-c2`, `karma-401-grounds-c3`]
  - targetClaimIds: [`karma-401-action-c3`, `karma-401-action-c4`, `karma-401-action-c5`]
  - note: This is an attributed answer about naming. A ground for naming an action cannot replace its producing condition.

### Entry karma-402-modes — Which actions does the dual resume?

Key points: (KeyPoint)

- k1. The [dual *te*](../../04-karma/VAK_4.02.md#L17-L21) resumes bodily and verbal action. Its antecedent is the pair just identified in the closing gloss of 4.01.
- k2. In [192|22] the commentary supplies [*pratyekaṃ*](../../04-karma/VAK_4.02_bhasya.md#L22-L24). Distribute both modes to each action. No claim about mental action having or lacking these modes follows here.

Claims: (Claim)

- c1. id: karma-402-modes-c1
  - subject: Bodily action
  - predicate: has_mode
  - object: Manifestation
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.02_bhasya.md:78-80](../../04-karma/VAK_4.02_bhasya.md#L78-L80)
  - warrant: each to be understood as having the natures of manifestation and non-disclosing continuity

- c2. id: karma-402-modes-c2
  - subject: Bodily action
  - predicate: has_mode
  - object: Non-disclosing continuity
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.02_bhasya.md:78-80](../../04-karma/VAK_4.02_bhasya.md#L78-L80)
  - warrant: each to be understood as having the natures of manifestation and non-disclosing continuity

- c3. id: karma-402-modes-c3
  - subject: Verbal action
  - predicate: has_mode
  - object: Manifestation
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.02_bhasya.md:78-80](../../04-karma/VAK_4.02_bhasya.md#L78-L80)
  - warrant: each to be understood as having the natures of manifestation and non-disclosing continuity

- c4. id: karma-402-modes-c4
  - subject: Verbal action
  - predicate: has_mode
  - object: Non-disclosing continuity
  - modality: commentary
  - voice: Bhāṣya
  - evidence: [VAK_4.02_bhasya.md:78-80](../../04-karma/VAK_4.02_bhasya.md#L78-L80)
  - warrant: each to be understood as having the natures of manifestation and non-disclosing continuity

Relations: (Relation)

- r1. type: refines
  - targetEntryId: karma-401-action
  - sourceClaimIds: [`karma-402-modes-c1`, `karma-402-modes-c2`, `karma-402-modes-c3`, `karma-402-modes-c4`]
  - targetClaimIds: [`karma-401-action-c6`, `karma-401-action-c7`]
  - note: The two members have been identified before the two predicates are distributed.

## Review question

What would license a third product of volition? Compare *cetanā mānasaṃ
karma* with *tajjaṃ* in the [Sanskrit](../../04-karma/VAK_4.01.md#L13-L14).
The [Grammar](../../04-karma/VAK_4.01.md#4-grammar) shares one referent
across the clauses. The [finite model](../../04-karma/VAK_4.01.md#8-logical-determination)
tests the distinction with `third_product`. Can the later account of
planning and operative volition in [4.03](../../04-karma/VAK_4.03_bhasya.md#L281-L289)
change our account of bodily action without changing the predication in 4.01?
