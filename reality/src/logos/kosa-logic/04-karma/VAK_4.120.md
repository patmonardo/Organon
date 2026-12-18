# VAK 4.120 — Performed and Accumulated Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
संचेतनसमाप्तिभ्यां निष्कौकृत्यविपक्षतः ।
परिवाराद्विपाकाच्च कर्मोपचितमुच्यते ॥ ४.१२० ॥
```

## 2. Sanskrit (IAST)

```iast
saṃcetanasamāptibhyāṃ niṣkaukṛtyavipakṣataḥ /
parivārād vipākāc ca karmopacitam ucyate // 4.120 //
```

The Bhāṣya counts five conditions: deliberate intention, completion,
absence of remorse and counteraction, accompaniment, and maturation.
Absence of remorse and counteraction forms one combined condition.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `saṃcetana-samāptibhyām` | instrumental dual compound | through deliberate intention and completion |
| `niṣkaukṛtya-vipakṣataḥ` | ablatival compound | through absence of remorse and an opposing factor |
| `parivārāt` | ablative singular | through accompaniment |
| `vipākāt` | ablative singular | through determination toward maturation |
| `ca` | indeclinable conjunction | and |
| `karma` | nominative singular neuter | action |
| `upacitam` | nominative singular neuter past passive participle | accumulated |
| `ucyate` | third-person singular present passive of `√vac` | is called |

The Bhāṣya's fivefold analysis separates the instrumental dual into
`saṃcetanā` and `samāpti`, and treats lack of remorse together with lack
of an opposing factor as one condition.

```text
# tokens: saṃcetana-samāptibhyām niṣkaukṛtya-vipakṣataḥ parivārāt vipākāt ca karma upacitam ucyate
```

## 4. Grammar

The instrumental dual gives two conditions. The form in *-taḥ* contributes one
compound condition, the absence of both remorse and counteraction. Two ablatives
bring the count to five. *Upacitam* is the predicate under examination.

```nltk-fcfg
% start S
# tokens: saṃcetana-samāptibhyām niṣkaukṛtya-vipakṣataḥ parivārāt vipākāt ca karma upacitam ucyate
S[SEM=<(?pair & ?absence & ?lastpair & ?judgment)>] -> PAIR[SEM=?pair, ACCUMULATED=?ref_accumulated] ABSENCE[SEM=?absence, ACCUMULATED=?ref_accumulated] LASTPAIR[SEM=?lastpair, ACCUMULATED=?ref_accumulated] JUDGMENT[SEM=?judgment, ACCUMULATED=?ref_accumulated]
PAIR[SEM=<(Condition(?accumulated,?deliberation) & Condition(?accumulated,?completion))>, ACCUMULATED=?accumulated] -> MEANS[CASE=ins, NUM=dual, SEM=?deliberation, SECOND=?completion]
MEANS[CASE=ins, NUM=dual, SEM=<deliberation>, SECOND=<completion>] -> 'saṃcetana-samāptibhyām'
ABSENCE[SEM=<(Condition(?accumulated,?no_remorse_or_counteraction))>, ACCUMULATED=?accumulated] -> COMBINED[FORM=adverb, SEM=?no_remorse_or_counteraction]
COMBINED[FORM=adverb, SEM=<no_remorse_or_counteraction>] -> 'niṣkaukṛtya-vipakṣataḥ'
LASTPAIR[SEM=<(Condition(?accumulated,?accompaniment) & Condition(?accumulated,?determination))>, ACCUMULATED=?accumulated] -> ATTENDANTS[CASE=abl, NUM=sg, SEM=?accompaniment] RIPENING[CASE=abl, NUM=sg, SEM=?determination] AND[FORM=particle]
ATTENDANTS[CASE=abl, NUM=sg, SEM=<accompaniment>] -> 'parivārāt'
RIPENING[CASE=abl, NUM=sg, SEM=<determination>] -> 'vipākāt'
AND[FORM=particle] -> 'ca'
JUDGMENT[SEM=<(Designation(?action,?accumulated))>, ACCUMULATED=?accumulated] -> ACTION[CASE=nom, NUM=sg, SEM=?action] PREDICATE[CASE=nom, NUM=sg, SEM=?accumulated] CALLED[FORM=passive]
ACTION[CASE=nom, NUM=sg, SEM=<action>] -> 'karma'
PREDICATE[CASE=nom, NUM=sg, SEM=<accumulated>] -> 'upacitam'
CALLED[FORM=passive] -> 'ucyate'
```

```nltk-dep
'saṃcetana-samāptibhyām' -> 'niṣkaukṛtya-vipakṣataḥ' | 'parivārāt' | 'ucyate'
'parivārāt' -> 'vipākāt' | 'ca'
'ucyate' -> 'karma' | 'upacitam'
```

## 5. Translation

### Literal Translation
> An action is called accumulated through deliberate intention, completion,
> absence of remorse and counteraction, accompaniment, and determination
> toward maturation.

### Bhāṣya-informed study translation

> An action is called accumulated through deliberate intention, completion, absence
> of remorse and counteraction, accompaniment, and determination toward maturation.

## 6. Philosophical Translation

> An action is called accumulated through deliberate intention, completion, absence of remorse and counteraction, accompaniment, and determination toward maturation.

## 7. Technical Vocabulary

- **`Kṛta`** — done or performed. Its occurrence does not by itself make
  the action accumulated.
- **`Upacita`** — accumulated; the stronger status distinguished from
  merely having been done.
- **`Saṃcetanā`** — deliberate or considered action. The Bhāṣya contrasts
  it with action done without prior awareness or suddenly.
- **`Samāpti`** — completion. The required number of misconducts or
  action-courses varies in the Bhāṣya's examples.
- **`Niṣkaukṛtya` / `nirvipratisāra`** — absence of remorse.
- **`Pratipakṣa`** — opposing or counteracting factor; its absence is
  paired with absence of remorse as one condition.
- **`Parivāra`** — accompaniment. The Bhāṣya states that unwholesome
  action is accompanied by unwholesome factors and directs that wholesome
  action be treated correspondingly.
- **`Vipākadāna-niyama`** — determination that the action gives
  maturation.
- **`Vipāka`** — maturation, not a generic effect or an automatic reward.

## 8. Logical Determination

Hold the other conditions fixed and vary completion. The first act can be done
while the relevant series is still incomplete. Then vary remorse and counteraction
separately. Either one defeats the combined condition.

```nltk-sem
pair : Condition(accumulated,deliberation) & Condition(accumulated,completion)
absence : Condition(accumulated,no_remorse_or_counteraction)
lastpair : Condition(accumulated,accompaniment) & Condition(accumulated,determination)
judgment : Designation(action,accumulated)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Condition(accumulated,deliberation) & Condition(accumulated,completion)) & (Condition(accumulated,no_remorse_or_counteraction)) & (Condition(accumulated,accompaniment) & Condition(accumulated,determination)) & (Designation(action,accumulated))

# THEORY five_conditions
# EXPECT five_conditions T
all x.(Accumulated(x) <-> (Done(x) & Deliberate(x) & Complete(x) & (-Remorse(x) & -Countered(x)) & Accompanied(x) & Determinate(x)))

# THEORY incomplete_series
# EXPECT incomplete_series T
Done(early) & -Complete(early) & -Accumulated(early)

# THEORY separate_defeaters
# EXPECT separate_defeaters T
Remorse(regretted) & -Accumulated(regretted) & Countered(opposed) & -Accumulated(opposed)

# THEORY done_suffices
# EXPECT done_suffices F
all x.(Done(x) -> Accumulated(x))
```

```nltk-valuation
accumulated => accumulated_d
deliberation => deliberation_d
completion => completion_d
no_remorse_or_counteraction => no_remorse_or_counteraction_d
accompaniment => accompaniment_d
determination => determination_d
action => action_d
early => early_d
full => full_d
regretted => regretted_d
opposed => opposed_d
Condition => {(accumulated_d,deliberation_d), (accumulated_d,completion_d), (accumulated_d,no_remorse_or_counteraction_d), (accumulated_d,accompaniment_d), (accumulated_d,determination_d)}
Designation => {(action_d,accumulated_d)}
Done => {early_d, full_d, regretted_d, opposed_d}
Deliberate => {early_d, full_d, regretted_d, opposed_d}
Complete => {full_d, regretted_d, opposed_d}
Remorse => {regretted_d}
Countered => {opposed_d}
Accompanied => {early_d, full_d, regretted_d, opposed_d}
Determinate => {early_d, full_d, regretted_d, opposed_d}
Accumulated => {full_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya gives five causes for calling an action
accumulated. It explains deliberate action as action done after
consideration, rather than without prior awareness or suddenly. Its
completion examples concern the number of misconducts or action-courses
through which someone reaches a lower destination: before that course is
complete, the action is done but not accumulated. The action must also be
without remorse and an opposing factor, have accompaniment of its own
ethical kind, and be determinate in giving maturation. The Bhāṣya extends
the analysis to wholesome action.

VAK 4.119 asks how the mildness or intensity of six factors determines
action-weight. VAK 4.120 asks when an action that has occurred is also
accumulated. These are different questions: an action can be done without
crossing the completion or causal-determination threshold stated here.

The contrast also sharpens the role of volition. In 4.119, `cetanā` is
the factor by which the action-course is completed; here `saṃcetanā`
describes doing an action deliberately, after consideration. Neither use
makes volition identical with the whole action. The verse names deliberate
action as one condition among five, with completion, opposition,
accompaniment, and maturation separately articulated.

The source span is `[271|19]–[272|03]`. The witness reads `saṃcenataḥ`
in the first explanatory question, normalized as `saṃcetanataḥ`; its
`samāpattitaḥ` is regularized as `samāptitaḥ` in light of the verse and
explanation; and its compressed `vipākadāna niyataṃ` is parsed here as
`vipākadāne niyatam`. The next topic opens at `[272|04]`.

**Former Philosophical Translation.**
> A performed action and an accumulated action are not identical
> determinations. Deliberate intention matters, but is not enough by
> itself: the required course must be complete, the action must remain
> without remorse or opposition, its accompaniment must be congruent, and
> maturation must be fixed. The analysis makes causal persistence
> intelligible without treating karma as a stored substance or reducing
> the event to its initial volition.

## 10. OWL++ Seed

```text
Class: PerformedAction
Class: AccumulatedAction
Class: DeliberateIntention
Class: Completion
Class: AbsenceOfRemorseAndCounteraction
Class: CongruentAccompaniment
Class: DeterminateMaturation

Rule: AccumulationConditions
  AccumulatedAction -> DeliberateIntention
  AccumulatedAction -> Completion
  AccumulatedAction -> AbsenceOfRemorseAndCounteraction
  AccumulatedAction -> CongruentAccompaniment
  AccumulatedAction -> DeterminateMaturation

Relation: PerformedAction -> doesNotByItselfEntail -> AccumulatedAction
```
