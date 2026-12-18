# VAK_4.40 — Relinquishment by Regression and by Advance

## 1. Sanskrit (Devanāgarī)

```sanskrit
भूमिसंचारहानिभ्यां ध्यानाप्तं त्यज्यते शुभम् ।
तथारूप्याप्तमार्यं तु फलाप्त्युत्तप्तिहानिभिः ॥ ४.४० ॥
```

Both the separate kārikā witness and the running Bhāṣya citation transmit
`phalāptyuttaptihānibhiḥ`. The Bhāṣya explains `uttapti` through
`indriyottāpana`, strengthening of the faculties.

## 2. Sanskrit (IAST)

```iast
bhūmisaṃcārahānibhyāṃ dhyānāptaṃ tyajyate śubham /
tathārūpyāptam āryaṃ tu phalāptyuttaptihānibhiḥ // 4.40 //
```



## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `bhūmisaṃcārahānibhyām` | ablative dual compound | through transition of ground and through falling away |
| `dhyānāptam` | nominative neuter singular compound | acquired through dhyāna |
| `tyajyate` | third-person singular present passive from `√tyaj` | is relinquished or lost |
| `śubham` | nominative neuter singular | wholesome determination |
| `tathā` | indeclinable | likewise; in the same manner |
| `ārūpyāptam` | nominative neuter singular compound | acquired through a formless attainment |
| `āryam` | nominative neuter singular | noble; uncontaminated Path-dharma |
| `phalāpti` | compound member | attainment of a fruit |
| `uttapti` | compound member | strengthening or sharpening |
| `hāni` | compound member | falling away, regression, loss |


**Word division (verse order).** `bhūmi-saṃcāra-hānibhyām dhyāna-āptam tyajyate śubham / tathā ārūpya-āptam āryam tu phala-āpti-uttapti-hānibhiḥ //`

**`bhūmisaṃcāra`**

`Bhūmi` is a determinate ground or level. `Saṃcāra` is transition from one
ground to another, specified by the Bhāṣya as including rebirth upward into
another level.

The former dharma is relinquished because the continuum no longer occupies
the ground from which that dharma was acquired.

**`hāni` and `parihāṇi`**

The Bhāṣya glosses loss as falling away from an attainment. Unlike transition
to another ground, this is regression rather than supersession.

**`dhyānāpta śubha`**

The expression includes all wholesome dharmas acquired through dhyāna, not
only restraint considered in isolation. The discussion is prompted by the
question of dhyāna and uncontaminated restraints but answers through their
larger classes of wholesome dharmas.

**`ārūpyāpta`**

Wholesome dharmas belonging to the formless attainments follow the same rule
as those belonging to the Form Realm: transition of ground or falling away.

**`uttapti`**

The Bhāṣya’s prose is decisive:

```text
indriya-uttāpana
    strengthening, sharpening, or intensifying the faculties
```

Through this development, a Path belonging to weaker faculties is
relinquished.

```text
# tokens: bhūmi-saṃcāra-hānibhyām dhyāna-āptam tyajyate śubham tathā ārūpya-āptam āryam tu phala-āpti-uttapti-hānibhiḥ
```

## 4. Grammar

**Dhyāna-acquired wholesome dharmas**

```text
dhyāna-āptam śubham
bhūmi-saṃcāra-hānibhyām
tyajyate
```

> Wholesome determination acquired through dhyāna is relinquished through
> transition of ground or falling away.

The ablative dual gives exactly two causes. `Dhyānāptam` and `śubham` agree as
neuter singular expressions naming the class collectively.

**Formless-acquired wholesome dharmas**

```text
tathā ārūpya-āptam [śubham tyajyate]
```

> Wholesome determination acquired through the formless attainments is
> relinquished in the same manner.

`Tathā` carries forward the two preceding causes and the verbal construction.

**Noble wholesome dharmas**

```text
āryam tu [śubham tyajyate]
phala-āpti-uttapti-hānibhiḥ
```

> Noble wholesome determination, however, is relinquished through attainment
> of a fruit, strengthening [of the faculties], or falling away.

The instrumental plural gives three causes. `Tu` marks the difference between
the lifecycle of noble Path-dharmas and ground-bound meditative wholesome
dharmas.

The opening instrumental dual names two grounds. *Tathā* extends them to formless attainments. The final plural supplies three grounds for relinquishing noble determinations.

```nltk-fcfg
% start S
# tokens: bhūmi-saṃcāra-hānibhyām dhyāna-āptam tyajyate śubham tathā ārūpya-āptam āryam tu phala-āpti-uttapti-hānibhiḥ
S[SEM=<(?meditation & ?formless & ?noble)>] -> MEDITATION[SEM=?meditation] FORMLESS[SEM=?formless] NOBLE[SEM=?noble]
MEDITATION[SEM=<(LostBy(?meditative,?change) & LostBy(?meditative,?fall))>] -> CAUSES[CASE=ins, NUM=dual, SEM=?change, SECOND=?fall] ACQUIRED[CASE=nom, NUM=sg, SEM=?meditative] LOST[FORM=passive] GOOD[CASE=nom, NUM=sg]
CAUSES[CASE=ins, NUM=dual, SEM=<change>, SECOND=<fall>] -> 'bhūmi-saṃcāra-hānibhyām'
ACQUIRED[CASE=nom, NUM=sg, SEM=<meditative>] -> 'dhyāna-āptam'
LOST[FORM=passive] -> 'tyajyate'
GOOD[CASE=nom, NUM=sg] -> 'śubham'
FORMLESS[SEM=<(LostBy(?formless,change) & LostBy(?formless,fall))>] -> LIKEWISE[FORM=adverb] HIGHER[CASE=nom, NUM=sg, SEM=?formless]
LIKEWISE[FORM=adverb] -> 'tathā'
HIGHER[CASE=nom, NUM=sg, SEM=<formless>] -> 'ārūpya-āptam'
NOBLE[SEM=<(LostBy(?noble,?fruit) & LostBy(?noble,?strengthening) & LostBy(?noble,?fall))>] -> PURE[CASE=nom, NUM=sg, SEM=?noble] TURN[FORM=particle] THREE[CASE=ins, NUM=pl, SEM=?fruit, SECOND=?strengthening, THIRD=?fall]
PURE[CASE=nom, NUM=sg, SEM=<noble>] -> 'āryam'
TURN[FORM=particle] -> 'tu'
THREE[CASE=ins, NUM=pl, SEM=<fruit>, SECOND=<strengthening>, THIRD=<fall>] -> 'phala-āpti-uttapti-hānibhiḥ'
```

```nltk-dep
'tyajyate' -> 'bhūmi-saṃcāra-hānibhyām' | 'dhyāna-āptam' | 'śubham' | 'ārūpya-āptam' | 'āryam'
'ārūpya-āptam' -> 'tathā'
'āryam' -> 'tu' | 'phala-āpti-uttapti-hānibhiḥ'
```

## 5. Translation

### Literal Translation
> Wholesome determination acquired through dhyāna is relinquished through
> transition of ground or falling away; that acquired through the formless
> attainments is relinquished likewise. Noble determination, however, is
> relinquished through attainment of a fruit, strengthening [of the
> faculties], or falling away.

### Bhāṣya-informed study translation

> Wholesome determination acquired through dhyāna is relinquished through
> transition of ground or falling away; that acquired through formless
> attainments likewise. Noble determination, however, is relinquished through
> fruit-attainment, strengthening of the faculties, or falling away.

## 6. Philosophical Translation

> Wholesome determination acquired through dhyāna is relinquished through transition of ground or falling away; that acquired through the formless attainments is relinquished likewise. Noble determination, however, is relinquished through attainment of a fruit, strengthening [of the faculties], or falling away.

## 7. Technical Vocabulary

**Ground-dependent wholesome dharmas**

```text
Form Realm wholesome dharmas
    depend on a dhyāna ground

formless wholesome dharmas
    depend on an ārūpya ground
```

Their possession changes when the continuum moves between grounds or loses
the relevant attainment.

**Transition through rebirth**

The Bhāṣya identifies rebirth upward as one form of `bhūmisaṃcāra`. The
transition is not necessarily a present-session meditative event; it may be a
change in the realm or level of rebirth supporting the wholesome dharmas.

Some dharmas also cease through loss of membership in the relevant class of
beings (`nikāyasabhāgatva`).

**Fruit attainment**

```text
preceding Path
    performs its function
    → fruit attained
    → preceding Path relinquished
```

This is cessation by fulfillment. The result does not refute the Path; it is
the Path’s accomplished end.

**Strengthening the faculties**

```text
Path of weak faculties
    + faculties strengthened
    → stronger-faculty determination
    → weaker Path relinquished
```

The Bhāṣya speaks of `mṛdvindriyamārga`, the Path belonging to weak faculties.
Its relinquishment is a qualitative upgrade, not regression.

**Falling away from the noble state**

Through `parihāṇi`, a higher Path may be relinquished. The Bhāṣya also names a
fruit or an attainment distinguished by fruit where such regression is
doctrinally possible.

```text
uttara mārga
phala
phalaviśiṣṭa
    → possible objects of loss through regression
```

**Four logical modes under `tyāga`**

```text
ground-transition
    former ground left

falling-away
    attainment deteriorates

fruit-attainment
    Path-function fulfilled

faculty-strengthening
    former capacity-form superseded
```

The shared predicate “relinquished” does not make their internal logic
identical.

## 8. Logical Determination

**Lifecycle matrix**

| Dharma class | Cause | Logical form |
|---|---|---|
| Dhyāna-acquired wholesome | ground-transition | change of supporting level |
| Dhyāna-acquired wholesome | falling-away | regression from attainment |
| Formless-acquired wholesome | same two causes | change or regression |
| Noble wholesome | fruit-attainment | fulfillment |
| Noble wholesome | faculty-strengthening | qualitative supersession |
| Noble wholesome | falling-away | regression |

**Destructive loss and determinate supersession**

```text
parihāṇi
    prior determination lost by regression

phalaprāpti
    prior Path relinquished through fulfilled function

indriyottāpana
    weaker Path relinquished through stronger capacity
```

The result “no longer possessed in the former mode” is common; the process
producing it differs.

**Ground indexed determination**

```text
dharma D belongs to ground G

if G is left or lost
    D is relinquished
```

The dharma is not restraint in abstraction but a wholesome determination
acquired through this ground.

**Path indexed determination**

```text
Path P leads to fruit F

when F is attained
    P ceases as preceding operative Path
```

The Path’s temporal limit is internal to its function.

**The witnessed reading controls the conceptual result**

Both witnesses read `uttapti`, and the prose `indriyottāpana` specifies a
transition from weaker-faculty to stronger-faculty Path. The philosophical
structure follows the witnessed reading and its Bhāṣya explanation.

Reaching a fruit relinquishes the preceding Path. Stronger Faculties displace the Path belonging to weaker Faculties. This gives two examples of loss through advance.

```nltk-sem
meditation : LostBy(meditative,change) & LostBy(meditative,fall)
formless : LostBy(formless,change) & LostBy(formless,fall)
noble : LostBy(noble,fruit) & LostBy(noble,strengthening) & LostBy(noble,fall)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(LostBy(meditative,change) & LostBy(meditative,fall)) & (LostBy(formless,change) & LostBy(formless,fall)) & (LostBy(noble,fruit) & LostBy(noble,strengthening) & LostBy(noble,fall))

# THEORY two_advances
# EXPECT two_advances T
Replaces(fruit,preceding_path) & Replaces(strengthening,weaker_path)

# THEORY every_loss_is_decline
# EXPECT every_loss_is_decline F
all x.(LostBy(noble,x) -> -Advance(x))
```

```nltk-valuation
meditative => meditative_d
change => change_d
fall => fall_d
formless => formless_d
noble => noble_d
fruit => fruit_d
strengthening => strengthening_d
preceding_path => preceding_path_d
weaker_path => weaker_path_d
LostBy => {(meditative_d,change_d), (meditative_d,fall_d), (formless_d,change_d), (formless_d,fall_d), (noble_d,fruit_d), (noble_d,strengthening_d), (noble_d,fall_d)}
Replaces => {(fruit_d,preceding_path_d), (strengthening_d,weaker_path_d)}
Advance => {fruit_d, strengthening_d}
```

## 9. Interpretive Note

**Translation note.** The specific dharmas relinquished under each noble cause are supplied by the
Bhāṣya.

**A form may cease because it succeeds**

VAK 4.40 makes `tyāga` richer than simple destruction:

```text
Path arises
    → performs its function
    → fruit is attained
    → prior Path is relinquished
```

The disappearance of the means at the attained end is not failure. The means
persists in its truth as accomplished result, although it is no longer the
operative stage.

**Qualitative strengthening**

Faculty-strengthening supplies a second developmental negation:

```text
weaker capacity-form
    → transformation of faculties
    → stronger capacity-form
```

The former Path is not externally expelled. The continuum has become
inadequately described by its earlier weak-faculty determination.

**Regression remains real**

The same verse refuses a romantic dialectic in which every negation is
progress. `Hāni` names actual falling away:

```text
higher Path or attainment possessed
    → supporting capacity fails
    → possession lost
```

Developmental supersession and regression must remain separately typed.

**The ground gives the mode of cessation**

Prātimokṣa, meditative, and noble restraints end differently because their
grounds differ:

```text
undertaken disciplinary status
    → institutional, bodily, causal, and temporal losses

meditative ground
    → transition or falling away

noble Path-stage
    → fruit, faculty-strengthening, or falling away
```

This is not an external taxonomy. The cause of cessation expresses the kind
of determination that was acquired.

This is the Organon contact. The two meditative causes, three noble causes,
and the explanation of `uttapti` belong explicitly to the Bhāṣya.

**Former Philosophical Translation.**
> A determination may cease because its sustaining ground has been left, its
> attainment has collapsed, its function has successfully produced its fruit,
> or its subjective capacity has been strengthened beyond the form appropriate
> to weaker faculties. Relinquishment therefore names both regression and
> development. In the developmental cases the earlier Path is not simply
> erased: it ceases as the presently possessed operative form because its work
> is fulfilled or a stronger form now determines the continuum.

This distinction must not be used to redescribe every loss as progress.
`Parihāṇi` remains genuine falling away.

## 10. OWL++ Seed

```text
Class: WholesomeDharma
Class: DhyanaAcquiredWholesome
Class: FormlessAcquiredWholesome
Class: NobleWholesomeDharma
Class: DhyanaGround
Class: FormlessGround
Class: NoblePath
Class: PrecedingPath
Class: HigherPath
Class: PathOfWeakFaculties
Class: Fruit
Class: FruitDistinguishedAttainment
Class: GroundTransition
Class: FallingAway
Class: FruitAttainment
Class: FacultyStrengthening
Class: Relinquishment

ObjectProperty: acquiredThrough
ObjectProperty: dependsOn
ObjectProperty: relinquishedThrough
ObjectProperty: fulfillsFunctionIn
ObjectProperty: supersededBy
ObjectProperty: loses

DhyanaAcquiredWholesome SubClassOf WholesomeDharma
FormlessAcquiredWholesome SubClassOf WholesomeDharma
NobleWholesomeDharma SubClassOf WholesomeDharma
GroundTransition SubClassOf Relinquishment
FallingAway SubClassOf Relinquishment
FruitAttainment SubClassOf Relinquishment
FacultyStrengthening SubClassOf Relinquishment

Rule: DhyanaGroundTransition
    DhyanaAcquiredWholesome(?d)
    and DhyanaGround(?g)
    and dependsOn(?d, ?g)
    and GroundTransition(?t)
    -> relinquishedThrough(?d, ?t)

Rule: FormlessGroundTransition
    FormlessAcquiredWholesome(?d)
    and FormlessGround(?g)
    and dependsOn(?d, ?g)
    and GroundTransition(?t)
    -> relinquishedThrough(?d, ?t)

Rule: PriorPathFulfilledInFruit
    PrecedingPath(?p)
    and Fruit(?f)
    and FruitAttainment(?a)
    -> fulfillsFunctionIn(?p, ?f)
    and relinquishedThrough(?p, ?a)

Rule: WeakFacultyPathSuperseded
    PathOfWeakFaculties(?p)
    and FacultyStrengthening(?s)
    and HigherPath(?h)
    -> supersededBy(?p, ?h)
    and relinquishedThrough(?p, ?s)

Rule: RegressionLoss
    HigherPath(?p)
    and FallingAway(?f)
    -> relinquishedThrough(?p, ?f)

Constraint: UttaptiExplained
    witnessed final compound has uttapti
    Bhāṣya explains it through indriyottapana
    as FacultyStrengthening

Constraint: RelinquishmentModesRemainDistinct
    GroundTransition
    FallingAway
    FruitAttainment
    FacultyStrengthening
    have different logical grounds

Constraint: FulfillmentIsNotRegression
    FruitAttainment and FacultyStrengthening
    must not be classified as FallingAway
```

The seed preserves the textual correction and distinguishes loss by regression
from relinquishment through fulfillment or qualitative strengthening.
