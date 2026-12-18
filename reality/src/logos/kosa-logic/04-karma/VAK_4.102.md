# VAK_4.102 — Six Exclusions from Dharma Chakra Division

## 1. Sanskrit (Devanāgarī)

```sanskrit
आदावन्तेऽर्बुदात्पूर्वं युगाच्चोपरते मुनौ ।
सीमायां चाप्यबद्धायां चक्रभेदो न जायते ॥ ४.१०२ ॥
```

## 2. Sanskrit (IAST)

```iast
ādāv ante 'rbudāt pūrvaṃ yugāc coparate munau /
sīmāyāṃ cāpy abaddhāyāṃ cakrabhedo na jāyate // 4.102 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ādau` | locative singular used adverbially | at the beginning of the Dharma Chakra's operation |
| `ante` | locative singular used adverbially | at the end, glossed as the time of the Blessed One's parinirvāṇa |
| `arbudāt` | ablative neuter singular | before the `arbuda`, glossed by the Bhāṣya as defects of discipline and view |
| `pūrvam` | indeclinable adverb | before; governs `arbudāt` and is carried forward to `yugāt` |
| `yugāt` | ablative neuter singular | before the pair, identified by the Bhāṣya as the foremost pair of disciples |
| `ca` | indeclinable particle | and |
| `uparate` | locative singular past participle | when the Sage has passed away |
| `munau` | locative masculine singular | with `uparate`, forming a locative absolute |
| `sīmāyām` | locative feminine singular | while the communal boundary is in that condition |
| `api` | indeclinable particle | also; emphasizes the boundary condition |
| `abaddhāyām` | locative feminine singular past participle | while unbound or not formally established |
| `cakra-bhedaḥ` | nominative masculine singular compound | division of the Dharma Chakra |
| `na` | negative particle | negates the arising |
| `jāyate` | third-person singular present middle | arises, occurs |

```text
# tokens: ādau ante arbudāt pūrvam yugāt ca uparate munau sīmāyām ca api abaddhāyām cakra-bhedaḥ na jāyate
```

## 4. Grammar

The negation at the end governs six settings. Carry *pūrvam* from *arbudāt* to
*yugāt*. Read *uparate munau* together and match the feminine locative
*abaddhāyām* with *sīmāyām*.

```nltk-fcfg
% start S
# tokens: ādau ante arbudāt pūrvam yugāt ca uparate munau sīmāyām ca api abaddhāyām cakra-bhedaḥ na jāyate
S[SEM=<(?ends & ?before & ?absolute & ?boundary & ?negation)>] -> ENDS[SEM=?ends, WHEEL=?ref_wheel] BEFORE[SEM=?before, WHEEL=?ref_wheel] ABSOLUTE[SEM=?absolute, WHEEL=?ref_wheel] BOUNDARY[SEM=?boundary, WHEEL=?ref_wheel] NEGATION[SEM=?negation, WHEEL=?ref_wheel]
ENDS[SEM=<(Excluded(?wheel,?beginning) & Excluded(?wheel,?ending))>, WHEEL=?wheel] -> START[CASE=loc, NUM=sg, SEM=?beginning] END[CASE=loc, NUM=sg, SEM=?ending]
START[CASE=loc, NUM=sg, SEM=<beginning>] -> 'ādau'
END[CASE=loc, NUM=sg, SEM=<ending>] -> 'ante'
BEFORE[SEM=<(ExcludedBefore(?wheel,?defects) & ExcludedBefore(?wheel,?pair))>, WHEEL=?wheel] -> DEFECTS[CASE=abl, NUM=sg, SEM=?defects] EARLIER[FORM=adverb] PAIR[CASE=abl, NUM=sg, SEM=?pair] AND[FORM=particle]
DEFECTS[CASE=abl, NUM=sg, SEM=<defects>] -> 'arbudāt'
EARLIER[FORM=adverb] -> 'pūrvam'
PAIR[CASE=abl, NUM=sg, SEM=<pair>] -> 'yugāt'
AND[FORM=particle] -> 'ca'
ABSOLUTE[SEM=<(Excluded(?wheel,?after_passing))>, WHEEL=?wheel] -> DEPARTED[CASE=loc, NUM=sg, SEM=?after_passing] SAGE[CASE=loc, NUM=sg]
DEPARTED[CASE=loc, NUM=sg, SEM=<after_passing>] -> 'uparate'
SAGE[CASE=loc, NUM=sg] -> 'munau'
BOUNDARY[SEM=<(Excluded(?wheel,?unbound))>, WHEEL=?wheel] -> LIMIT[CASE=loc, NUM=sg] ALSO[FORM=particle] EVEN[FORM=particle] UNBOUND[CASE=loc, NUM=sg, SEM=?unbound]
LIMIT[CASE=loc, NUM=sg] -> 'sīmāyām'
ALSO[FORM=particle] -> 'ca'
EVEN[FORM=particle] -> 'api'
UNBOUND[CASE=loc, NUM=sg, SEM=<unbound>] -> 'abaddhāyām'
NEGATION[SEM=<(-Arises(?wheel,unbound))>, WHEEL=?wheel] -> SUBJECT[CASE=nom, NUM=sg, SEM=?wheel] NEG[FORM=particle] ARISES[FORM=finite]
SUBJECT[CASE=nom, NUM=sg, SEM=<wheel>] -> 'cakra-bhedaḥ'
NEG[FORM=particle] -> 'na'
ARISES[FORM=finite] -> 'jāyate'
```

```nltk-dep
'ādau' -> 'ante' | 'pūrvam' | 'uparate' | 'abaddhāyām' | 'jāyate'
'pūrvam' -> 'arbudāt' | 'yugāt' | 'ca'
'uparate' -> 'munau'
'abaddhāyām' -> 'sīmāyām' | 'ca' | 'api'
'jāyate' -> 'cakra-bhedaḥ' | 'na'
```

## 5. Translation

### Literal Translation
> At the beginning, at the end, before the excrescence, before the pair,
> when the Sage has passed away, and while the boundary is unbound, division
> of the wheel does not arise.

### Bhāṣya-informed study translation

> Division of the Dharma Chakra does not arise when the Wheel has just begun
> to turn, at the Teacher's parinirvāṇa, before defects of discipline and view
> appear, before the foremost pair of disciples appears, after the Sage has
> passed away, or before a common boundary is established.

## 6. Philosophical Translation

> At the beginning, at the end, before the excrescence, before the pair, when the Sage has passed away, and while the boundary is unbound, division of the wheel does not arise.

## 7. Technical Vocabulary

- **`Cakrabheda`** — division of the Dharma Chakra, the specific collective
  rupture discussed in the preceding verses.
- **`Ekarasa`** — “one in tenor” or “of one flavor”; the Bhāṣya's
  description of the Saṅgha at the beginning and end.
- **`Arbuda`** — literally an excrescence; the Bhāṣya identifies
  `śīlārbuda` and `dṛṣṭyarbuda`, defects of discipline and view.
- **`Yuga` / `śrāvakāgrayuga`** — the pair of foremost disciples. The
  Bhāṣya connects their presence with the possibility of reconciliation,
  while the precise force of `bhinnanyāyaparivāsāt` remains uncertain.
- **`Uparate munau`** — after the Sage has passed away; the Bhāṣya says
  the relevant rival is then absent.
- **`Sīmā`** — the common communal boundary within which two parties can
  stand as one divided Saṅgha.
- **`Karmādhīnatvāt`** — “because it depends on action.” This is the
  Bhāṣya's final qualification: the listed background conditions do not
  by themselves produce division.

## 8. Logical Determination

The closing question in the commentary reverses one condition. Does establishing a
common boundary bring about division? Compare two communities with a boundary,
only one of which divides.

```nltk-sem
ends : Excluded(wheel,beginning) & Excluded(wheel,ending)
before : ExcludedBefore(wheel,defects) & ExcludedBefore(wheel,pair)
absolute : Excluded(wheel,after_passing)
boundary : Excluded(wheel,unbound)
negation : -Arises(wheel,unbound)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Excluded(wheel,beginning) & Excluded(wheel,ending)) & (ExcludedBefore(wheel,defects) & ExcludedBefore(wheel,pair)) & (Excluded(wheel,after_passing)) & (Excluded(wheel,unbound)) & (-Arises(wheel,unbound))

# THEORY necessary
# EXPECT necessary T
all x.(Arises(wheel,x) -> Bound(x))

# THEORY sufficient
# EXPECT sufficient F
all x.(Bound(x) -> Arises(wheel,x))
```

```nltk-valuation
wheel => wheel_d
beginning => beginning_d
ending => ending_d
defects => defects_d
pair => pair_d
after_passing => after_passing_d
unbound => unbound_d
split => split_d
united => united_d
Excluded => {(wheel_d,beginning_d), (wheel_d,ending_d), (wheel_d,after_passing_d), (wheel_d,unbound_d)}
ExcludedBefore => {(wheel_d,defects_d), (wheel_d,pair_d)}
Arises => {(wheel_d,split_d)}
Bound => {split_d, united_d}
```

## 9. Interpretive Note

**Translation note.** The commentary explains that the beginning and the time of the
Blessed One's parinirvāṇa are times when the Saṅgha is `ekarasa`, one in tenor.
It separately excludes the time after the Sage has passed away because no
rival remains. The two `arbuda` are defects of discipline and view, and the
pair is the foremost pair of disciples. Division also cannot arise before a
common boundary is established.
Its concluding qualification is that actual division depends on action. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Division of the Dharma Chakra does not arise at the beginning or end, before defects of discipline and view have arisen, before the foremost pair of disciples has appeared, after the Sage has passed away, or while the communal boundary remains unbound.

The passage distinguishes conditions that make this division unavailable
from the action on which its actual occurrence depends. It is therefore a
useful causal-pipeline example: historical phase, internal condition,
agents, and common boundary constrain the possible event, but do not
mechanically produce it.

The Bhāṣya names action-dependence with `karmādhīnatvāt`; it does not name
*cetanā* or specify the volitional structure of that action. The rendering
therefore preserves “action-dependent” without filling in an unstated
volition theory.

The source unit is `[262|10]–[262|19]`. It stops before the new question
about why killing parents and related actions count as actions of
immediate result at `[262|20]`. The difficult phrase concerning the
foremost pair is retained as uncertain.

**Former Philosophical Translation.**
> The Dharma Chakra's division is excluded where its historical or
> institutional conditions are absent: before internal defects have
> appeared, before the agents associated with reconciliation are present,
> after the Teacher has passed away, and before one common boundary can
> hold the two parties. Even when those conditions are available, division
> is not automatic; its occurrence remains action-dependent.

## 10. OWL++ Seed

```text
Class: DharmaChakraDivision
Class: DisciplineDefect
Class: ViewDefect
Class: ForemostDisciplePair
Class: LivingTeacher
Class: BoundSīmā
Class: DivisiveAction

Rule: ExcludedCakrabheda
  when = AnyOf(
    BeginningOfDharmaChakra,
    BlessedOnesParinirvāṇa,
    BeforeDisciplineOrViewDefect,
    BeforeForemostDisciplePair,
    AfterSageHasPassedAway,
    BeforeSīmāIsBound
  )
  result = CakrabhedaDoesNotArise

Rule: ActionDependentOccurrence
  backgroundConditions = ConditionsForPossibleCakrabheda
  actualOccurrence = DependsOn(DivisiveAction)

Constraint: BoundSīmāAloneDoesNotEntailCakrabheda
```
