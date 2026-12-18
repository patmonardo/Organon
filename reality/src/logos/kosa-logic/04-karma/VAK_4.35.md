# VAK_4.35 — The Bases and Times of Three Restraints

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वोभयेभ्यः कामाप्तो वर्तमानेभ्य आप्यते ।
मौलेभ्यः सर्वकालेभ्यो ध्यानानास्रवसंवरौ ॥ ४.३५ ॥
```

## 2. Sanskrit (IAST)

```iast
sarvobhayebhyaḥ kāmāpto vartamānebhya āpyate /
maulebhyaḥ sarvakālebhyo dhyānānāsravasaṃvarau // 4.35 //
```



The compact `sarva-ubhaya` receives two separate decompositions in the
Bhāṣya. Neither “all” nor “both” may be left as a vague universal. The
separate kārikā witness spaces `dhyānānāsrava saṃvarau` as two words; the
running Bhāṣya citation joins them. The difference does not alter the two
restraints being named.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarvobhayebhyaḥ` | ablative plural compound | with respect to all three stages and both relevant divisions |
| `kāmāptaḥ` | nominative masculine singular compound | belonging to the desire realm; prātimokṣa restraint |
| `vartamānebhyaḥ` | ablative plural | from or with respect to present bases |
| `āpyate` | third-person singular present passive from `√āp` | is acquired |
| `maulebhyaḥ` | ablative plural from `maula` | from or with respect to root karmapathas |
| `sarvakālebhyaḥ` | ablative plural compound | from bases belonging to all times |
| `dhyānānāsravasaṃvarau` | nominative masculine dual compound | meditation-born and uncontaminated restraints |


**Word division (verse order).** `sarva-ubhayebhyaḥ kāma-āptaḥ vartamānebhyaḥ āpyate / maulebhyaḥ sarva-kālebhyaḥ dhyāna-anāsrava-saṃvarau //`

**`kāmāpta`**

The Bhāṣya explicitly identifies the Desire Realm restraint here with
prātimokṣa restraint:

```text
kāma-āpta saṃvara
    = prātimokṣa-saṃvara
```

This restraint is acquired through an undertaking in the Desire Realm field
of embodied conduct.

**The range of `sarva`**

`Sarva`, “all,” covers three stages of a karmic course:

```text
maula
    root or principal karmic act

prayoga
    preparation leading to the root act

pṛṣṭha
    aftermath, continuation, or subsequent stage
```

Prātimokṣa restraint extends across all three.

**The two ranges of `ubhaya`**

The Bhāṣya gives two binary divisions:

```text
sattva-ākhya
    designated as sentient

asattva-ākhya
    designated as non-sentient
```

and:

```text
prakṛti-sāvadya
    naturally blameworthy

pratikṣepaṇa-sāvadya
    blameworthy because prohibited
```

Prātimokṣa restraint is acquired with respect to both sides of both
divisions.

**`vartamāna`**

The Bhāṣya specifies present `skandha`, `āyatana`, and `dhātu` bases. Its
reason is `sattvādhiṣṭhānapravṛttatva` (the running witness reads
`sattvādhiṣṭānapravṛttatvāt`): prātimokṣa operates with a living
being as its support or objective basis. Past and future beings are not
presently counted as living beings in that operative sense.

**`maula`**

For the two higher restraints, `maula` means the root karmapathas only. Their
acquisition does not extend to preparation, aftermath, or merely
prohibition-based faults.

**`sarvakāla`**

All times means:

```text
past
present
future
```

Meditation-born and uncontaminated restraints are acquired from bases
belonging to all three times.

```text
# tokens: sarva-ubhayebhyaḥ kāma-āptaḥ vartamānebhyaḥ āpyate maulebhyaḥ sarva-kālebhyaḥ dhyāna-anāsrava-saṃvarau
```

## 4. Grammar

**Desire Realm restraint**

```text
kāma-āptaḥ [saṃvaraḥ]
sarva-ubhayebhyaḥ
vartamānebhyaḥ
āpyate
```

> Desire Realm restraint is acquired, from present bases, with respect to all
> [three stages] and both [classes].

The singular passive `āpyate` agrees with the understood singular `saṃvaraḥ`.
The two ablative expressions distinguish the range included and the temporal
status of its acquisition-bases.

**The two higher restraints**

```text
dhyāna-anāsrava-saṃvarau
maulebhyaḥ
sarva-kālebhyaḥ
[āpyete]
```

> Meditation-born and uncontaminated restraint are acquired with respect to
> root karmapathas, from bases belonging to all times.

The subject is dual. A corresponding dual verb is understood from the first
half.

**Acquisition-basis is not the action restrained**

The Bhāṣya corrects a possible misunderstanding. “From present [bases]” does
not mean that presently occurring karmapathas are prevented at the exact
moment of acquisition. It means:

```text
vartamāna-adhiṣṭhāna
    a presently existing support or objective basis
```

Strictly, only future action can be restrained. A past act is complete, and a
present act is already occurring.

Separate what restraint is acquired from and when an act can be restrained. The second clause distributes the restriction to principal courses across both higher restraints. The time words qualify their bases.

```nltk-fcfg
% start S
# tokens: sarva-ubhayebhyaḥ kāma-āptaḥ vartamānebhyaḥ āpyate maulebhyaḥ sarva-kālebhyaḥ dhyāna-anāsrava-saṃvarau
S[SEM=<(?desire & ?higher)>] -> DESIRE[SEM=?desire] HIGHER[SEM=?higher]
DESIRE[SEM=<(BasisTime(?desire,?present) & Scope(?desire,?all_stages) & Scope(?desire,?both_faults))>] -> RANGE[CASE=abl, NUM=pl, SEM=?all_stages, SECOND=?both_faults] LOWER[CASE=nom, NUM=sg, SEM=?desire] CURRENT[CASE=abl, NUM=pl, SEM=?present] GAIN[FORM=passive]
RANGE[CASE=abl, NUM=pl, SEM=<all_stages>, SECOND=<both_faults>] -> 'sarva-ubhayebhyaḥ'
LOWER[CASE=nom, NUM=sg, SEM=<desire>] -> 'kāma-āptaḥ'
CURRENT[CASE=abl, NUM=pl, SEM=<present>] -> 'vartamānebhyaḥ'
GAIN[FORM=passive] -> 'āpyate'
HIGHER[SEM=<(Scope(?meditative,?principal) & Scope(?pure,?principal) & BasisTime(?meditative,?all_times) & BasisTime(?pure,?all_times))>] -> ROOTS[CASE=abl, NUM=pl, SEM=?principal] TIMES[CASE=abl, NUM=pl, SEM=?all_times] PAIR[CASE=nom, NUM=dual, SEM=?meditative, SECOND=?pure]
ROOTS[CASE=abl, NUM=pl, SEM=<principal>] -> 'maulebhyaḥ'
TIMES[CASE=abl, NUM=pl, SEM=<all_times>] -> 'sarva-kālebhyaḥ'
PAIR[CASE=nom, NUM=dual, SEM=<meditative>, SECOND=<pure>] -> 'dhyāna-anāsrava-saṃvarau'
```

```nltk-dep
'āpyate' -> 'sarva-ubhayebhyaḥ' | 'kāma-āptaḥ' | 'vartamānebhyaḥ' | 'dhyāna-anāsrava-saṃvarau'
'dhyāna-anāsrava-saṃvarau' -> 'maulebhyaḥ' | 'sarva-kālebhyaḥ'
```

## 5. Translation

### Literal Translation
> Desire Realm restraint is acquired, from present bases, with respect to all
> and both. Meditation-born and uncontaminated restraint are acquired with
> respect to root [karmapathas], from bases belonging to all times.

### Bhāṣya-informed study translation

> Desire Realm restraint is acquired from presently existing Bases, Essences,
> and Principles, across all three stages and both kinds; meditation-born and
> uncontaminated restraint are acquired from root acts in all three times.

## 6. Philosophical Translation

> Desire Realm restraint is acquired, from present bases, with respect to all and both. Meditation-born and uncontaminated restraint are acquired with respect to root [karmapathas], from bases belonging to all times.

## 7. Technical Vocabulary

**Three restraints, different fields**

```text
prātimokṣa-saṃvara
    Desire Realm undertaking

dhyāna-saṃvara
    born from meditative attainment

anāsrava-saṃvara
    born from the uncontaminated noble Path
```

The opening question asks whether acquiring one restraint from a given basis
entails acquiring the other two from that same basis. The answer is no.

**`maula`, `prayoga`, and `pṛṣṭha`**

These are phases, not three independent substances:

```text
preparation
    → root karmic act
    → aftermath or continuation
```

Prātimokṣa covers the articulated practical course. The higher restraints in
this analysis are acquired from the root karmapatha alone.

**Sentient and non-sentient bases**

Prātimokṣa may concern a living being directly or a non-sentient object
involved in a prescribed discipline. The Bhāṣya’s `ubhaya` prevents its field
from being reduced to direct injury of sentient beings alone.

**Natural and prescribed fault**

The distinction from VAK 4.34 becomes a scope-marker here:

```text
prātimokṣa
    natural faults
    + prohibition-based faults

dhyāna and uncontaminated restraint
    root karmapathas
    not merely prescribed faults
```

**`sattvādhiṣṭhānapravṛtta`**

Prātimokṣa operates on the basis of living beings. This explains its
restriction to present objective bases. The point is not that its ethical
consequences last for only one moment, but that its relation is instituted
within a presently existing field of living supports.

**`vartamānādhiṣṭhāna`**

This term resolves the final objection:

```text
present basis of acquisition
    ≠ presently occurring prohibited action
```

The vow arises with respect to present supports while determining future
non-performance.

## 8. Logical Determination

**Scope matrix**

| Restraint | Temporal bases | Act stages | Fault classes |
|---|---|---|---|
| Prātimokṣa | present | root, preparation, aftermath | natural and prohibition-based |
| Meditation-born | past, present, future | root karmapatha | root fault, not merely prescribed fault |
| Uncontaminated | past, present, future | root karmapatha | root fault, not merely prescribed fault |

This table shows why “higher” cannot mean “strict superset.”

**The four-cornered analysis**

The Bhāṣya makes the crossing scopes exact:

```text
1. prātimokṣa only
    present preparation or aftermath
    and prohibition-based faults

2. higher restraints only
    past or future root karmapathas

3. both
    present root karmapathas

4. neither
    past or future preparation and aftermath
```

The fourth corner concerns the acquisition relation under analysis. It does
not claim that past and future preparatory acts are unreal or doctrinally
meaningless.

**Crossing universals**

```text
prātimokṣa
    narrower in temporal basis
    broader in stage and fault-type

higher restraints
    broader in temporal basis
    narrower in stage and fault-type
```

There is no single quantity called “scope” along which the restraints can be
ranked without remainder.

**Basis and prohibitive direction**

```text
acquired from present supports
    does not mean
past or present action is prevented

restraint strictly governs
    future non-performance
```

The distinction prevents acquisition, objective basis, and temporal efficacy
from being collapsed.

The four cases compare the lower and higher restraints on the same basis. Preparation represents the nonprincipal phases. The closing correction restricts prevention to future conduct.

```nltk-sem
desire : BasisTime(desire,present) & Scope(desire,all_stages) & Scope(desire,both_faults)
higher : Scope(meditative,principal) & Scope(pure,principal) & BasisTime(meditative,all_times) & BasisTime(pure,all_times)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(BasisTime(desire,present) & Scope(desire,all_stages) & Scope(desire,both_faults)) & (Scope(meditative,principal) & Scope(pure,principal) & BasisTime(meditative,all_times) & BasisTime(pure,all_times))

# THEORY four_corners
# EXPECT four_corners T
Lower(present_preparation) & -Higher(present_preparation) & Higher(past_main) & -Lower(past_main) & Lower(present_main) & Higher(present_main) & Case(past_preparation) & -Lower(past_preparation) & -Higher(past_preparation)

# THEORY confuse_times
# EXPECT confuse_times F
BasisTime(desire,present) & Preventable(present)
```

```nltk-valuation
desire => desire_d
present => present_d
all_stages => all_stages_d
both_faults => both_faults_d
meditative => meditative_d
principal => principal_d
pure => pure_d
all_times => all_times_d
present_preparation => present_preparation_d
present_main => present_main_d
past_main => past_main_d
past_preparation => past_preparation_d
future => future_d
BasisTime => {(desire_d,present_d), (meditative_d,all_times_d), (pure_d,all_times_d)}
Scope => {(desire_d,all_stages_d), (desire_d,both_faults_d), (meditative_d,principal_d), (pure_d,principal_d)}
Lower => {present_preparation_d, present_main_d}
Higher => {past_main_d, present_main_d}
Case => {past_preparation_d}
Preventable => {future_d}
```

## 9. Interpretive Note

**Translation note.** The three stages, the two binary divisions, and the `skandha`–`āyatana`–
`dhātu` account of temporal bases are determinations supplied by the Bhāṣya.

**Universality is multidimensional**

VAK 4.35 is a strong correction to a habitual picture of spiritual ascent:

```text
ordinary
    < meditative
    < uncontaminated
```

That ordering may hold with respect to origin or liberating status, but it
does not determine every feature. Prātimokṣa includes preparatory,
fundamental, and subsequent phases that the two higher restraints do not
include in this acquisition analysis.

The appropriate structure is a matrix, not a ladder.

**The catuṣkoṭika as exact discrimination**

The four corners are not skeptical alternatives. Together they exhaust the
crossing relation between temporal basis and act-stage:

```text
ordinary only
higher only
both
neither
```

The method prevents one genuine overlap—present root karmapathas—from being
mistaken for complete identity between the systems.

**The present institutes a future determination**

Prātimokṣa arises through a present relation to living beings, yet its
prohibitive force is prospective:

```text
present practical field
    → acquisition of restraint
    → future action held under determination
```

This is not retroactive control over vanished action. Nor is it a mysterious
substance projected into the future. The present undertaking institutes a
standing practical relation whose content concerns what the bearer will not
do.

**Restraint as a typed determination**

A restraint must therefore be understood through several coordinated fields:

```text
origin
realm
objective basis
temporal basis
act-stage
fault-class
direction of prohibition
```

Calling all three simply “restraint” states their genus but not their complete
determination. The differences are functional Aspects of distinct modes of
acquisition.

This is the Organon contact. The full decompositions, temporal doctrine, and
four corners remain Bhāṣya determinations rather than additions to the verse.

**Former Philosophical Translation.**
> The three restraints do not form a scalar hierarchy in which each higher
> form simply contains everything below it. Prātimokṣa is temporally grounded
> in present embodied relations yet ranges broadly across preparation, root
> action, aftermath, and both natural and prescribed faults. Meditation-born
> and uncontaminated restraint penetrate the root karmic course across all
> three times, but do not possess the same breadth across stages and
> prohibition-types. Each restraint has a universality determined by its own
> mode of acquisition.

The temporal reach of the higher restraints must not be confused with the
possibility of preventing completed action. Their acquisition concerns bases
in all three times; restraint as prohibition bears upon future action.

## 10. OWL++ Seed

```text
Class: Restraint
Class: PratimoksaRestraint
Class: DhyanaRestraint
Class: UncontaminatedRestraint
Class: AcquisitionBasis
Class: PresentBasis
Class: PastBasis
Class: FutureBasis
Class: RootKarmapatha
Class: PreparatoryStage
Class: AftermathStage
Class: SentientBasis
Class: NonSentientBasis
Class: NaturallyBlameworthyAct
Class: ProhibitionBlameworthyAct
Class: FutureAction

ObjectProperty: acquiredFrom
ObjectProperty: acquiredWithRespectTo
ObjectProperty: hasTemporalBasis
ObjectProperty: hasActStageScope
ObjectProperty: hasFaultClassScope
ObjectProperty: restrains

PratimoksaRestraint SubClassOf Restraint
DhyanaRestraint SubClassOf Restraint
UncontaminatedRestraint SubClassOf Restraint
PresentBasis SubClassOf AcquisitionBasis
PastBasis SubClassOf AcquisitionBasis
FutureBasis SubClassOf AcquisitionBasis

Rule: PratimoksaScope
    PratimoksaRestraint(?r)
    -> hasTemporalBasis(?r, PresentBasis)
    and hasActStageScope(?r, RootKarmapatha)
    and hasActStageScope(?r, PreparatoryStage)
    and hasActStageScope(?r, AftermathStage)
    and hasFaultClassScope(?r, NaturallyBlameworthyAct)
    and hasFaultClassScope(?r, ProhibitionBlameworthyAct)

Rule: DhyanaScope
    DhyanaRestraint(?r)
    -> hasTemporalBasis(?r, PastBasis)
    and hasTemporalBasis(?r, PresentBasis)
    and hasTemporalBasis(?r, FutureBasis)
    and hasActStageScope(?r, RootKarmapatha)

Rule: UncontaminatedScope
    UncontaminatedRestraint(?r)
    -> hasTemporalBasis(?r, PastBasis)
    and hasTemporalBasis(?r, PresentBasis)
    and hasTemporalBasis(?r, FutureBasis)
    and hasActStageScope(?r, RootKarmapatha)

Constraint: PresentBasisIsNotPresentAction
    acquisition from PresentBasis
    does not entail
    restraint of an action already occurring

Constraint: ProhibitionIsProspective
    restraint strictly concerns FutureAction

Constraint: HigherIsNotStrictSuperset
    DhyanaRestraint and UncontaminatedRestraint
    do not include every act-stage or fault-class
    included by PratimoksaRestraint

Constraint: FourCorners
    present non-root or prescribed fault = Pratimoksa only
    past or future root = higher restraints only
    present root = both
    past or future non-root = neither
```

The seed encodes the crossing scopes and keeps acquisition-basis distinct from
the future action to which restraint properly applies.
