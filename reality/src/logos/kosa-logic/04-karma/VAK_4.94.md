# VAK_4.94 — Non-abandonable Results and Action Constitution

## 1. Sanskrit (Devanāgarī)

```sanskrit
अप्रहेयस्य ते त्वेकं द्वे चत्वारि यथाक्रमम् ।
अयोगविहितं क्लिष्टं विधिभ्रष्टं च केचन ॥ ४.९४ ॥
```

## 2. Sanskrit (IAST)

```iast
apraheyasya te tv ekaṃ dve catvāri yathākramam /
ayogavihitaṃ kliṣṭaṃ vidhibhraṣṭaṃ ca kecana // 4.94 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `apraheyasya` | genitive singular | of action not to be abandoned |
| `te` | nominative masculine plural demonstrative | those same ordered result classes established in 4.93 |
| `tu` | contrastive particle | but; now, in contrast |
| `ekam` | nominative neuter singular | one result |
| `dve` | nominative neuter dual | two results |
| `catvāri` | nominative neuter plural | four results |
| `yathākramam` | indeclinable | respectively, in the established order |
| `ayogavihitam` | nominative neuter singular compound | improperly constituted |
| `kliṣṭam` | nominative neuter singular | afflicted |
| `vidhibhraṣṭam` | nominative neuter singular compound | deviating from prescribed procedure |
| `ca` | coordinating particle | and; also |
| `kecana` | nominative masculine plural pronoun | some teachers; a reported view |

The verse has two movements: it completes the abandonment-status result
matrix, then turns to reported classifications of action as improperly
constituted.

```text
# tokens: apraheyasya te tu ekam dve catvāri yathākramam ayogavihitam kliṣṭam vidhibhraṣṭam ca kecana
```

## 4. Grammar

**Action not to be abandoned**

```text
apraheyasya [karmaṇaḥ]
    te [darśana-heyādayo dharmāḥ]
    ekam dve catvāri [phalāni]
    yathākramam
```

> For action not to be abandoned, those same result classes have respectively
> one, two, and four results.

The order remains: dharmas to be abandoned through seeing, dharmas to be
abandoned through cultivation, and dharmas not to be abandoned.

**Reported action-classification**

```text
ayogavihitam [karma]
    kliṣṭam [iti eke]
    vidhibhraṣṭam ca kecana [manyante]
```

> One view calls afflicted action improperly constituted; some also include
> action that deviates from prescribed procedure.

The Bhāṣya distinguishes the explanations offered by different teachers;
they should not be collapsed into one unqualified definition.

*Te* resumes the targets in IV.93 and *yathākramam* fixes their order. End the
count there. The second half begins a dispute about the extension of improper
conduct.

```nltk-fcfg
% start S
# tokens: apraheyasya te tu ekam dve catvāri yathākramam ayogavihitam kliṣṭam vidhibhraṣṭam ca kecana
S[SEM=<(?lastrow & ?improper & ?extension)>] -> LASTROW[SEM=?lastrow] IMPROPER[SEM=?improper, IMPROPER=?ref_improper] EXTENSION[SEM=?extension, IMPROPER=?ref_improper]
LASTROW[SEM=<(Count(?retained,?seeing,?one) & Count(?retained,?cultivation,?two) & Count(?retained,?retained,?four))>] -> SOURCE[CASE=gen, NUM=sg, SEM=?retained] RESUME[CASE=nom, NUM=pl, SEM=?seeing, SECOND=?cultivation, THIRD=?retained] TURN[FORM=particle] FIRST[CASE=nom, NUM=sg, SEM=?one] SECOND[CASE=nom, NUM=dual, SEM=?two] THIRD[CASE=nom, NUM=pl, SEM=?four] ORDER[FORM=adverb]
SOURCE[CASE=gen, NUM=sg, SEM=<retained>] -> 'apraheyasya'
RESUME[CASE=nom, NUM=pl, SEM=<seeing>, SECOND=<cultivation>, THIRD=<retained>] -> 'te'
TURN[FORM=particle] -> 'tu'
FIRST[CASE=nom, NUM=sg, SEM=<one>] -> 'ekam'
SECOND[CASE=nom, NUM=dual, SEM=<two>] -> 'dve'
THIRD[CASE=nom, NUM=pl, SEM=<four>] -> 'catvāri'
ORDER[FORM=adverb] -> 'yathākramam'
IMPROPER[SEM=<(Criterion(first,?improper,?affliction))>, IMPROPER=?improper] -> STATUS[CASE=nom, NUM=sg, SEM=?improper] AFFLICTED[CASE=nom, NUM=sg, SEM=?affliction]
STATUS[CASE=nom, NUM=sg, SEM=<improper>] -> 'ayogavihitam'
AFFLICTED[CASE=nom, NUM=sg, SEM=<affliction>] -> 'kliṣṭam'
EXTENSION[SEM=<(Criterion(?others,?improper,affliction) & Criterion(?others,?improper,?deviation))>, IMPROPER=?improper] -> DEVIATION[CASE=nom, NUM=sg, SEM=?deviation] ADDITION[FORM=particle] TEACHERS[CASE=nom, NUM=pl, SEM=?others]
DEVIATION[CASE=nom, NUM=sg, SEM=<deviation>] -> 'vidhibhraṣṭam'
ADDITION[FORM=particle] -> 'ca'
TEACHERS[CASE=nom, NUM=pl, SEM=<others>] -> 'kecana'
```

```nltk-dep
'yathākramam' -> 'apraheyasya' | 'te' | 'tu' | 'ekam' | 'dve' | 'catvāri' | 'ayogavihitam' | 'kecana'
'ayogavihitam' -> 'kliṣṭam'
'kecana' -> 'vidhibhraṣṭam' | 'ca'
```

## 5. Translation

### Literal Translation
> For action not to be abandoned, those same result classes have respectively
> one, two, and four results. Improperly constituted action is afflicted;
> some also [include] action that has deviated from prescribed procedure.

### Bhāṣya-informed study translation

> For action not to be abandoned, the three result classes have one, two, and
> four results, respectively. Some call afflicted action improperly constituted;
> others also include action that deviates from prescribed procedure.

## 6. Philosophical Translation

> For action not to be abandoned, those same result classes have respectively one, two, and four results. Improperly constituted action is afflicted; some also include action that has deviated from prescribed procedure.

## 7. Technical Vocabulary

- **Not to be abandoned** (*apraheya*) — the third class in the abandonment
  matrix; it does not mean causally inactive.
- **Respectively** (*yathākramam*) — preserves the established order of the
  three result-dharma classes.
- **Abbreviated recitation** (*peyāla*) — the Bhāṣya's account of compressed
  repeated material whose omitted members are understood from the stated
  order.
- **Improperly constituted** (*ayogavihita*) — the action classification
  discussed through reported accounts of afflicted origin and procedural
  deviation.
- **Properly constituted** (*yogavihita*) and **neither properly nor
  improperly constituted** — the other classes in the Bhāṣya's threefold
  classification.
- **Afflicted** (*kliṣṭa*) — a predicate distinguished from the separate
  question of procedural conformity.
- **Deviating from prescribed procedure** (*vidhibhraṣṭa*) — departure from
  the manner of conduct specified in the Bhāṣya's examples.

## 8. Logical Determination

Let `M`, `C`, `D`, `P`, and `A` name maturation, corresponding,
disconnection, activity-produced, and dominant results respectively.

The cells list result types available across each status class. The
restrictions on an individual action from 4.87–4.89 still apply.

**Final abandonment-status row**

| Action status ↓ / Result status → | Seeing-abandonable | Cultivation-abandonable | Not to be abandoned |
|---|---|---|---|
| not to be abandoned | `A` | `P, A` | `C, D, P, A` |

**Completed 4.93–4.94 matrix**

| Action status ↓ / Result status → | Seeing-abandonable | Cultivation-abandonable | Not to be abandoned |
|---|---|---|---|
| seeing-abandonable | `C, P, A` | `M, C, P, A` | `A` |
| cultivation-abandonable | `P, A` | `M, C, P, A` | `D, P, A` |
| not to be abandoned | `A` | `P, A` | `C, D, P, A` |

The counts are `3, 4, 1`; `2, 4, 3`; and `1, 2, 4`. The second half of the
verse opens a different classification and does not add another row to this
matrix.

The final four include disconnection and exclude maturation. Then test the force
of *ca*. The second position adds deviation from prescribed procedure to the first
criterion.

```nltk-sem
lastrow : Count(retained,seeing,one) & Count(retained,cultivation,two) & Count(retained,retained,four)
improper : Criterion(first,improper,affliction)
extension : Criterion(others,improper,affliction) & Criterion(others,improper,deviation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(retained,seeing,one) & Count(retained,cultivation,two) & Count(retained,retained,four)) & (Criterion(first,improper,affliction)) & (Criterion(others,improper,affliction) & Criterion(others,improper,deviation))

# THEORY final_cell
# EXPECT final_cell T
Disconnection(retained,retained) & -Maturation(retained,retained)

# THEORY agreement
# EXPECT agreement F
all x.(Criterion(others,improper,x) -> Criterion(first,improper,x))
```

```nltk-valuation
first => first_d
improper => improper_d
affliction => affliction_d
others => others_d
deviation => deviation_d
retained => retained_d
seeing => seeing_d
one => one_d
cultivation => cultivation_d
two => two_d
four => four_d
Criterion => {(first_d,improper_d,affliction_d), (others_d,improper_d,affliction_d), (others_d,improper_d,deviation_d)}
Count => {(retained_d,seeing_d,one_d), (retained_d,cultivation_d,two_d), (retained_d,retained_d,four_d)}
Dominant => {(retained_d,seeing_d), (retained_d,cultivation_d), (retained_d,retained_d)}
Activity => {(retained_d,cultivation_d), (retained_d,retained_d)}
Corresponding => {(retained_d,retained_d)}
Disconnection => {(retained_d,retained_d)}
Maturation => {}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Action not to be abandoned has, in order, one, two, and four results when related to dharmas to be abandoned through seeing, to be abandoned through cultivation, and not to be abandoned: the dominant result; the activity-produced and dominant results; and the corresponding, disconnection, activity-produced, and dominant results. The Bhāṣya explains that the repeated “respectively” preserves the order through its abbreviated middle statement. The inquiry then distinguishes action properly constituted, improperly constituted, and neither. One view classifies afflicted action as improperly constituted because it arises from non-methodical attention; another also includes action that departs from the appropriate procedure. Other teachers classify wholesome action, and action not deviating from procedure, as properly constituted; action outside the properly and improperly constituted classes is neither.

The completed matrix does not make “not to be abandoned” synonymous with
absence of causal operation: its self-status cell retains four result
relations. The subsequent discussion changes the question from result
membership to the constitution of action. The Bhāṣya reports differing
accounts and preserves their attributions; afflicted origin and procedural
deviation remain distinguishable criteria rather than an imposed,
universalized rule.

**Former Philosophical Translation.**
> The final action-status row preserves causal efficacy while excluding
> maturation: action not to be abandoned can still stand in corresponding,
> disconnection, activity-produced, and dominant relations to dharmas not to
> be abandoned. The discussion then shifts from which results an action can
> have to how action is constituted. The Bhāṣya preserves distinct accounts
> of improper constitution—arising from non-methodical attention and
> deviation from appropriate procedure—rather than silently reducing them
> to a single criterion.

## 10. OWL++ Seed

```text
Class: Action
Class: ResultDharma
Class: ResultRelationType
Class: SeeingAbandonable
Class: CultivationAbandonable
Class: NonAbandonable

Rule: NonAbandonableToSeeingAbandonable
  classAvailableResultTypes = {DominantResult}
Rule: NonAbandonableToCultivationAbandonable
  classAvailableResultTypes = {ActivityProducedResult, DominantResult}
Rule: NonAbandonableToNonAbandonable
  classAvailableResultTypes = {CorrespondingResult, DisconnectionResult,
                          ActivityProducedResult, DominantResult}

Class: ActionConstitutionStatus
Class: ProperlyConstitutedAction
  SubClassOf: Action
Class: ImproperlyConstitutedAction
  SubClassOf: Action
Class: NeitherConstitutionClassAction
  SubClassOf: Action
Class: AfflictedAction
  SubClassOf: Action
Class: ProcedurallyDeviantAction
  SubClassOf: Action

Rule: ReportedNonMethodicalAttentionAccount
  afflictedAction arisesFrom nonMethodicalAttention
  → mayBeClassifiedAs ImproperlyConstitutedAction
Rule: ReportedProceduralDeviationAccount
  action deviatesFrom appropriateProcedure
  → mayBeClassifiedAs ImproperlyConstitutedAction
Rule: ReportedWholesomeActionAccount
  wholesomeAction and doesNotDeviateFrom appropriateProcedure
  → mayBeClassifiedAs ProperlyConstitutedAction

Constraint: PreserveReportedViewAttribution
Constraint: DoNotCollapseAfflictedOriginAndProceduralDeviation
Constraint: IndividualActionResultTypesMustAlsoSatisfyPriorActionRules
```
