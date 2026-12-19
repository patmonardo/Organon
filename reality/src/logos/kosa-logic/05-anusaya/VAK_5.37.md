# VAK_5.37 — Views among Influxes, Floods, and Yokes

## 1. Sanskrit (Devanāgarī)

```sanskrit
तथौघयोगा दृष्टीनां पृथग्भावस्तु पाटवात् ।
नास्रवेष्वसहायानां न किलास्यानुकूलता ॥ ५.३७ ॥
```

## 2. Sanskrit (IAST)

```text
tathaughayogā dṛṣṭīnāṃ pṛthagbhāvas tu pāṭavāt |
nāsraveṣv asahāyānāṃ na kilāsyānukūlatā || 5.37 ||
```

VAK 5.37 extends the influx classification of VAK 5.35–5.36 to floods and
yokes, but changes the partition by separating views according to their
distinctive sharpness.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tathā` | indeclinable adverb | likewise, in the same manner |
| `ogha-yogāḥ` | nominative plural masculine compound | the floods and yokes |
| `dṛṣṭīnām` | genitive plural feminine | of the views |
| `pṛthak-bhāvaḥ` | nominative singular masculine | separate status or classification |
| `tu` | adversative particle | but, however |
| `pāṭavāt` | ablative singular neuter | because of sharpness or acuteness |
| `āsraveṣu` | locative plural masculine | among the influxes |
| `asahāyānām` | genitive plural | of those without assistance; when alone |
| `na kila` | negation with reportative particle | it is said that there is not |
| `āsya-anukūlatā` | nominative singular feminine | suitability for the operation of making settle or remain |

The transmitted continuous form `kilāsyānukūlatā` is interpreted through the
Bhāṣya's `āsyānukūlāḥ` and its promised derivation `āsayantītyāsravāṇāṃ`.
The second half therefore depends upon the Bhāṣya for both segmentation and
the exact force of the elliptical construction.

```text
# tokens: tathā ogha-yogāḥ dṛṣṭīnām pṛthak-bhāvaḥ tu pāṭavāt na āsraveṣu asahāyānām na kila āsya-anukūlatā
```

## 4. Grammar

Begin with *tathā*, “in the same way.” The Bhāṣya supplies the comparison
with the influxes. Then *tu* marks the one change. *Dṛṣṭīnām* is genitive.
It tells us whose separate standing is at issue. *Pāṭavāt*, an ablative,
tells us why the views receive it.

There are two negatives in the second line. After *na āsraveṣu* supply
*pṛthagbhāvaḥ*. Views have no separate place among influxes. *Asahāyānām*
reaches back to *dṛṣṭīnām*, “of views acting alone.” The second *na* denies
their suitability for making beings stay. *Kila* marks this as an
explanation the speaker has received.

```nltk-fcfg
% start S
# tokens: tathā ogha-yogāḥ dṛṣṭīnām pṛthak-bhāvaḥ tu pāṭavāt na āsraveṣu asahāyānām na kila āsya-anukūlatā
S[SEM=<(?a & ?b)>] -> CHANGE[NUM=?n,SEM=?a] LIMIT[NUM=?n,SEM=?b]
CHANGE[NUM=?n,SEM=<(?p & Reason(?v,?r))>] -> LIKE PAIR[CASE=nom,SEM=?p] VIEWS[CASE=gen,NUM=?n,SEM=?v] STATUS[CASE=nom] BUT SHARP[CASE=abl,SEM=?r]
LIMIT[NUM=?n,SEM=<(-Separate(?i,views) & ReportedUnsuitable(?a,?s))>] -> NEG INFLUX[CASE=loc,SEM=?i] ALONE[CASE=gen,NUM=?n,SEM=?a] NEG REPORT SETTLE[CASE=nom,SEM=?s]
LIKE -> 'tathā'
PAIR[CASE=nom,NUM=pl,SEM=<(Separate(flood,views) & Separate(yoke,views))>] -> 'ogha-yogāḥ'
VIEWS[CASE=gen,NUM=pl,SEM=<views>] -> 'dṛṣṭīnām'
STATUS[CASE=nom,NUM=sg] -> 'pṛthak-bhāvaḥ'
BUT -> 'tu'
SHARP[CASE=abl,NUM=sg,SEM=<sharpness>] -> 'pāṭavāt'
NEG -> 'na'
INFLUX[CASE=loc,NUM=pl,SEM=<influx>] -> 'āsraveṣu'
ALONE[CASE=gen,NUM=pl,SEM=<unaided>] -> 'asahāyānām'
REPORT -> 'kila'
SETTLE[CASE=nom,NUM=sg,SEM=<remaining>] -> 'āsya-anukūlatā'
```

```nltk-dep
'ogha-yogāḥ' -> 'tathā'
'pṛthak-bhāvaḥ' -> 'ogha-yogāḥ' | 'dṛṣṭīnām' | 'tu' | 'pāṭavāt' | 'āsraveṣu'
'āsraveṣu' -> 'na' | 'āsya-anukūlatā'
'āsya-anukūlatā' -> 'asahāyānām' | 'na' | 'kila'
```

## 5. Translation

### Literal Translation

> Likewise the floods and yokes. Views stand apart because of their sharpness.
> [They do] not [stand apart] among influxes. Unaided, they are said to be
> unsuited to making [beings] stay.

### Bhāṣya-informed study translation

> The floods and yokes follow the division of the influxes with one change.
> The sharpness of views gives them a separate place among floods and yokes.
> Among influxes they have no separate place, for views alone, we are told,
> are ill suited to making beings stay.

## 6. Philosophical Translation

> One afflictive field admits different partitions. Because views are sharp,
> the Bhāṣya counts them separately among floods and yokes. Because views
> alone are said to be unsuited to the settling associated with an āsrava,
> it counts them there in mixture. This is a difference in classification,
> not a change in the views themselves. The fuller derivation of āsrava is
> deferred by the Bhāṣya.

The verse does not introduce new dharmas. It repartitions the members of the
earlier āsrava classification under the flood and yoke names.

## 7. Technical Vocabulary

**`Ogha` — flood**

A fourfold classification of afflictions into desire-, existence-, view-, and
ignorance-floods. This unit gives their membership and counts; it does not
explain the name's functional force.

**`Yoga` — yoke or bond**

A fourfold classification with the same membership and counts as the floods.
This unit does not explain the name's functional force.

**`Dṛṣṭi` — view**

The thirty-six afflictive views distributed across the three domains. Their
stated sharpness warrants a separate class among floods and yokes, but not
among āsravas.

**`Pāṭava` / `paṭutva` — sharpness or acuteness**

The property cited for both classificatory consequences: separate counting
among floods and yokes, and the reported unsuitability of unaided views to
settling as an independent āsrava class.

**`Asahāya` / `kevala` — unaided or alone**

Views isolated from accompanying afflictions. The term limits the denial:
views are not excluded from influxes, but denied independent influx-status.

**`Āsya-anukūlatā` — suitability to making settle or remain**

The criterion invoked for independent āsrava status. The Bhāṣya invokes
`āsayanti`, “they cause to settle or remain,” but says the derivation will
be explained later. The rendering remains provisional.

**`Miśrīkṛtya sthāpita` — established in mixture**

The Bhāṣya's description of how views are placed within the āsrava
classification: in mixture rather than as a separate class.

**Fourfold numerical partition**

```text
kāmaugha / kāmayoga          29
bhavaugha / bhavayoga        28
dṛṣṭyogha / dṛṣṭiyoga        36
avidyaugha / avidyāyoga      15
```

The desire group comprises fifteen instances of attachment, hostility, and
conceit, four doubts, and ten paryavasthānas. The existence group comprises
twenty instances of attachment and conceit and eight doubts.

## 8. Logical Determination

Where were the views before they had a heading of their own? Twelve were
among the 41 factors of the influx of desire. The other 24 were among the 52
of the influx of existence. Take them out of both groups. The remainders are
29 and 28. The 36 views are now a third flood. Ignorance keeps its 15.
Repeat the same division for the yokes.

Why does sharpness count twice? A view can carry one away or bind one by its
own force. The reported explanation of influx asks something different. Can
a view by itself make one stay? The answer given is no. It still belongs
among the influxes in combination with other factors.

The derivation is provisional. [5.40](VAK_5.40_bhasya.md#4-argument-and-doctrinal-determination)
will ask whether the flow of the continuum toward Conditions explains
the name better.

This is why the first negative has such a narrow scope. Denying the views a
heading of their own leaves all 36 in the count.

```nltk-sem
change : (Separate(flood,views) & Separate(yoke,views) & Reason(views,sharpness))
limit : (-Separate(influx,views) & ReportedUnsuitable(unaided,remaining))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Separate(flood,views) & Separate(yoke,views) & Reason(views,sharpness) & -Separate(influx,views) & ReportedUnsuitable(unaided,remaining))

# THEORY parallel
# EXPECT parallel T
all x.(Separate(flood,x) <-> Separate(yoke,x))

# THEORY absent
# EXPECT absent F
all x.(-Separate(influx,x) -> -Member(influx,x))

# THEORY included
# EXPECT included T
Member(influx,views) & -Separate(influx,views)

# THEORY two_sources
# EXPECT two_sources T
FromGroup(views,desire) & FromGroup(views,existence)

# THEORY ignorance
# EXPECT ignorance T
Separate(influx,ignorance) & Separate(flood,ignorance)

# THEORY same
# EXPECT same F
all x.(Separate(influx,x) <-> Separate(flood,x))
```

```nltk-valuation
desire => desire
existence => existence
flood => flood
ignorance => ignorance
influx => influx
remaining => remaining
sharpness => sharpness
unaided => unaided
views => views
yoke => yoke
Separate => {(influx,desire), (influx,existence), (influx,ignorance), (flood,desire), (flood,existence), (flood,views), (flood,ignorance), (yoke,desire), (yoke,existence), (yoke,views), (yoke,ignorance)}
Reason => {(views,sharpness)}
ReportedUnsuitable => {(unaided,remaining)}
Member => {(influx,views), (influx,desire), (influx,existence), (influx,ignorance)}
FromGroup => {(views,desire), (views,existence)}
Size => {(desire,count_29), (existence,count_28), (views,count_36), (ignorance,count_15)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya identifies the desire and existence
āsravas with the corresponding floods and yokes, subject to the explicit
exception for views. It then establishes the thirty-six views as their own
flood and yoke. In the āsrava taxonomy, those same views are counted in
mixture because unaided views are said to be unsuited to settling.

**One ground, different placements.** `Pāṭava` has different stated
consequences in these classifications:

```text
sharpness in flood and yoke counting
    → separate view class

sharpness of unaided views under the reported āsrava criterion
    → placement in mixture
```

The same view is not changed into another entity when the taxonomy changes;
its classificatory relation changes. This is an Organon determination drawn
from the Bhāṣya's stated reasons.

**From doctrinal view to practical architecture.** VAK 5.37 supplies a
distinct counting relation for views across the three classes. The passage
does not establish that a view independently seizes or fastens a continuum;
those possible functions require their own source argument.

**Organon interpretation.** A relation-sensitive Dataset must therefore
preserve factor identity while permitting multiple typed Views:

```text
one AfflictiveFactor record
    → membership in an Āsrava View
    → membership in an Ogha View
    → membership in a Yoga View

each membership
    → retains its source count and stated rationale
```

The system should preserve the factor's identity and its separate
classification records. The flood and yoke names remain distinct even though
the memberships and counts given here coincide.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: View
    SubClassOf: AfflictiveFactor
Class: FunctionalClassification
Class: Influx
    SubClassOf: FunctionalClassification
Class: Flood
    SubClassOf: FunctionalClassification
Class: Yoke
    SubClassOf: FunctionalClassification
Class: ClassificationRationale

ObjectProperty: classifiedAs
    Domain: AfflictiveFactor
    Range: FunctionalClassification

ObjectProperty: hasClassificationRationale
    Domain: FunctionalClassification
    Range: ClassificationRationale

ObjectProperty: accompaniedBy
    Domain: AfflictiveFactor
    Range: AfflictiveFactor

DataProperty: hasSharpness
    Domain: AfflictiveFactor

Rule: View(?x)
    AND HighSharpness(?x)
    -> independentlyClassifiedAs(?x, ViewFlood)
    AND independentlyClassifiedAs(?x, ViewYoke)

Rule: View(?x)
    AND HighSharpness(?x)
    AND Unaccompanied(?x)
    -> notIndependentlyClassifiedAs(?x, ViewĀsrava)

Assertion: Views are classified in mixture within domain āsravas.
Constraint: notIndependentlyClassifiedAs(?x, ViewĀsrava)
    doesNotEntail NOT classifiedAs(?x, DomainĀsrava)

View: FloodClassification
    Reason: ViewSharpness
    Preserves: FactorIdentity, Domain, Count, Provenance

View: YokeClassification
    Reason: ViewSharpness
    Preserves: FactorIdentity, Domain, Count, Provenance

View: InfluxClassification
    Reason: ReportedUnsuitabilityOfUnaidedViewsToSettling
    Preserves: FactorIdentity, MixedMembership, Provenance
```

This is a project-level sketch, not executable OWL. It distinguishes
membership from independent counting and records the reportative status of
the āsrava reason. The same sharp view is separate under one classification
and placed in mixture under another.
