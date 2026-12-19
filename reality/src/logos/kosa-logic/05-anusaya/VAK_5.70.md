# VAK_5.70 — Consolidation and Change of Parijñā Possession

## 1. Sanskrit (Devanāgarī)

```sanskrit
तासां संकलनं धातुवैराग्यफललाभतः ।
एकां द्वे पञ्च षट् कश्चिज्जहात्याप्नोति पञ्च न ॥ ५.७० ॥
```

## 2. Sanskrit (IAST)

```text
tāsāṃ saṃkalanaṃ dhātu-vairāgya-phala-lābhataḥ |
ekāṃ dve pañca ṣaṭ kaścij jahāty āpnoti pañca na || 5.70 ||
```

VAK 5.70 answers the question deferred by 5.69: why are several previously
possessed parijñās later established as only one? It then closes the parijñā
discussion and the Anuśayanirdeśa by specifying the possible relinquishment
and acquisition counts.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tāsām` | genitive plural feminine | of those parijñās |
| `saṃkalanam` | nominative singular neuter | consolidation, establishment together as one |
| `dhātu-vairāgya-phala-lābhataḥ` | ablative compound | through dispassion toward a realm and attainment of a fruit |
| `ekām` | accusative singular feminine | one parijñā |
| `dve` | accusative dual feminine | two parijñās |
| `pañca` | accusative plural | five parijñās |
| `ṣaṭ` | accusative plural | six parijñās |
| `kaścit` | nominative singular masculine | some practitioner, a certain person |
| `jahāti` | third-person singular present of `√hā` | relinquishes |
| `āpnoti` | third-person singular present of `ā-√āp` | obtains or acquires |
| `pañca na` | numeral with negation | but not five |

The second half is elliptical. The Bhāṣya fixes the permitted counts:
relinquishment of one, two, five, or six; acquisition of one, two, or six,
never five.

```text
# tokens: tāsām saṃkalanam dhātu-vairāgya-phala-lābhataḥ ekām dve pañca ṣaṭ kaścit jahāti āpnoti pañca na
```

## 4. Grammar

**Whose consolidation?** The genitive *tāsām* takes up the *parijñās* of
5.69. Resolve the long expression ending in *-taḥ* into the two grounds
expanded in the prose. Both are present at the transitions under discussion.

Restore *kaścit jahāti āpnoti*. One subject serves two verbs. Read the four
accusatives with *jahāti*, “relinquishes.” Repeat them with *āpnoti*,
“acquires,” then apply the final *pañca na* to the second list alone.
Compare *ekām* here with instrumental *ekayā* in 5.69.

```nltk-fcfg
% start S
# tokens: tāsām saṃkalanam dhātu-vairāgya-phala-lābhataḥ ekām dve pañca ṣaṭ kaścit jahāti āpnoti pañca na
S[SEM=<(?s0 & ?s1 & ?s2)>] -> UNION[SEM=?s0] LOSS[SEM=?s1] GAIN[SEM=?s2]
UNION[SEM=<(Requires(?consolidation,dispassion) & Requires(?consolidation,fruit))>] -> OFTHEM[CASE=gen,NUM=pl,GEN=f] CONSOLIDATION[CASE=nom,NUM=sg,GEN=n,SEM=?consolidation] CONDITIONS[FORM=ablative]
LOSS[SEM=<(Relinquishes(?one) & Relinquishes(?two) & Relinquishes(?five) & Relinquishes(?six))>] -> ONE[CASE=acc,NUM=sg,GEN=f,SEM=?one] TWO[CASE=acc,NUM=du,GEN=f,SEM=?two] FIVE[CASE=acc,NUM=pl,SEM=?five] SIX[CASE=acc,NUM=pl,SEM=?six] SOMEONE[CASE=nom,NUM=sg] RELINQUISHES[FORM=present,NUM=sg]
GAIN[SEM=<(Acquires(one) & Acquires(two) & Acquires(six) & -Acquires(?five))>] -> ACQUIRES[FORM=present,NUM=sg] FIVE[CASE=acc,NUM=pl,SEM=?five] NEG
OFTHEM[CASE=gen,NUM=pl,GEN=f] -> 'tāsām'
CONSOLIDATION[CASE=nom,NUM=sg,GEN=n,SEM=<consolidation>] -> 'saṃkalanam'
CONDITIONS[FORM=ablative] -> 'dhātu-vairāgya-phala-lābhataḥ'
ONE[CASE=acc,NUM=sg,GEN=f,SEM=<one>] -> 'ekām'
TWO[CASE=acc,NUM=du,GEN=f,SEM=<two>] -> 'dve'
FIVE[CASE=acc,NUM=pl,SEM=<five>] -> 'pañca'
SIX[CASE=acc,NUM=pl,SEM=<six>] -> 'ṣaṭ'
SOMEONE[CASE=nom,NUM=sg] -> 'kaścit'
RELINQUISHES[FORM=present,NUM=sg] -> 'jahāti'
ACQUIRES[FORM=present,NUM=sg] -> 'āpnoti'
NEG -> 'na'
```

```nltk-dep
'saṃkalanam' -> 'jahāti' | 'āpnoti' | 'tāsām' | 'dhātu-vairāgya-phala-lābhataḥ'
'jahāti' -> 'ekām' | 'dve' | 'pañca' | 'ṣaṭ' | 'kaścit'
'āpnoti' -> 'pañca' | 'na'
```

## 5. Translation

### Literal Translation

> Their consolidation comes through dispassion toward a Realm and attainment
> of a fruit. Someone relinquishes one, two, five or six. One acquires [the
> same numbers] except five.

### Bhāṣya-informed study translation

> When dispassion toward a Realm and attainment of a fruit coincide, the
> abandonments are gathered under one designation. One can relinquish one,
> two, five or six *parijñās*. One can acquire one, two or six. No one
> acquires five at once.

## 6. Philosophical Translation

> A completed Path-state is not represented by indefinitely adding every
> earlier designation. When an entire realm loses its binding force and a
> fruit is attained, previously distinguished abandonments are established as
> one comprehensive parijñā. The historical destructions, acquisitions of
> disconnection, technical completion-designations, and presently possessed
> set must therefore remain distinct. A numerical decrease can express a new
> classification of achieved scope rather than a return of the original
> affliction.

The source defines consolidation as establishment as one; it does not here
warrant a stronger claim about ontological fusion or the fate of every earlier
acquisition.
Relinquishing a parijñā in this accounting does not itself mean that the
affliction destroyed by the earlier Path is thereby destroyed a second time
or that every prior liberative effect is simply reversed.

## 7. Technical Vocabulary

**`Saṃkalana` — consolidation**

The Bhāṣya's exact gloss is `ekatvena vyavasthāpana`, establishment as one.
All relevant abandonments are gathered and one parijñā is designated. This is
securely a technical classification of completed abandonments; deeper claims
about fusion of dharmas are not made here.

**`Dhātu-vairāgya` — dispassion from a realm**

One trigger of consolidation. It concerns freedom from the binding range of
an entire realm, not merely temporary absence of one local affliction.

**`Phala-lābha` / `phala-prāpti` — attainment of a fruit**

The second trigger. At the relevant states, realm-dispassion and fruit-
attainment occur together, licensing establishment of the abandonments as one
parijñā.

**`Jahāti` — relinquishes**

Loss of a parijñā from the currently possessed technical set. Its meaning is
stage-sensitive and must not be equated without qualification with reversal
of the original affliction-destruction.

**`Āpnoti` / `labhate` — acquires**

Entry of a parijñā into the current possession-set. The acquisition counts
are one, two, or six; five is excluded.

**One relinquished**

One who falls from arhatship or from Desire Realm dispassion relinquishes one
parijñā.

**Two relinquished**

A non-returner free from passion for form who falls from Desire Realm
dispassion relinquishes two.

**Five relinquished**

A `vītarāgapūrvī`, one previously free from passion, relinquishes five at
`mārga-anvayajñāna` upon acquisition of the lower-part-fetter abandonment
parijñā.

**Six relinquished**

An `ānupūrvika`, one proceeding in regular sequence, relinquishes six upon
attainment of Desire Realm dispassion.

**The acquisition cases**

One acquires a parijñā not previously possessed; two are acquired by one who
falls solely from Formless Realm dispassion; six are acquired by one who
falls from the fruit of non-returning. No transition produces five as a newly
acquired possession-set.

## 8. Logical Determination

**How can I have five if I never acquire five at once?** The five of 5.69
accumulated at successive moments. At Anvaya-Knowing concerning the Path
someone already free of desire relinquishes those five and gains the single
completion for the lower fetters. Someone proceeding in sequence
relinquishes six on attaining dispassion toward desire.

The same new designation can therefore follow different earlier counts.
Relinquishing the five in the first case accompanies a further attainment. A
fall can also change the count. To distinguish the two, record what was
held, what was relinquished and what was acquired on that occasion.

```nltk-sem
union : (Requires(consolidation,dispassion) & Requires(consolidation,fruit))
loss : (Relinquishes(one) & Relinquishes(two) & Relinquishes(five) & Relinquishes(six))
gain : (Acquires(one) & Acquires(two) & Acquires(six) & -Acquires(five))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Requires(consolidation,dispassion) & Requires(consolidation,fruit)) & (Relinquishes(one) & Relinquishes(two) & Relinquishes(five) & Relinquishes(six)) & (Acquires(one) & Acquires(two) & Acquires(six) & -Acquires(five)))

# THEORY previous
# EXPECT previous T
Change(prior,five,one) & Change(gradual,six,one)

# THEORY at_once
# EXPECT at_once F
all x.(Possesses(x) -> Acquires(x))

# THEORY symmetric
# EXPECT symmetric F
all x.(Relinquishes(x) -> Acquires(x))
```

```nltk-valuation
consolidation => consolidation
dispassion => dispassion
five => five
fruit => fruit
gradual => gradual
one => one
prior => prior
six => six
two => two
Requires => {(consolidation,dispassion), (consolidation,fruit)}
Relinquishes => {one, two, five, six}
Acquires => {one, two, six}
Possesses => {five}
Change => {(prior,five,one), (gradual,six,one)}
```

## 9. Interpretive Note

**Answer to VAK 5.69.** Non-returner and arhat are established with one
parijñā because realm-dispassion and fruit-attainment gather the relevant
abandonments and designate them as one.

**Consolidation is an accounting relation.** The prose defines the operation
as establishment as one. It does not say that earlier afflictions return or
that distinct dharmas fuse into a new substance.

**Exact transition cases.** The Bhāṣya specifies who relinquishes one, two,
five, or six and who acquires one, two, or six. These are typed Path-person
and fall/attainment transitions, not arbitrary arithmetic operations.

**Why five is one-way.** Five occurs during the serial accumulation of the
Path of Seeing and can be relinquished when a wider completion is acquired.
No later transition generates it as a newly acquired possession-set. The
asymmetry belongs to the Path-order.

**Chapter closure.** The Bhāṣya explicitly concludes both the parijñā topic
and the fifth Kośa section, the Exposition of the Latent Afflictions. The
chapter ends by specifying how freedom from affliction is destroyed once,
acquired as disconnection, qualified as complete, presently counted, and
consolidated.

**Organon interpretation.** A later system must separate event history from
current canonical state:

```text
PathTransition
    triggeredBy {RealmDispassion, FruitAttainment, Fall}
    relinquishes CurrentParijñāPossession
    acquires CurrentParijñāPossession
    consolidates AbandonmentCompletion
    supportedBy SourceSpan
```

This models the source's state-accounting without back-projecting
“sublation” or another external category into the Bhāṣya.

## 10. OWL++ Seed

```text
Class: Parijna
Class: ParijnaPossession
Class: AbandonmentCompletion
Class: PathTransition
Class: RealmDispassion
Class: FruitAttainment
Class: FallFromAttainment
Class: PractitionerType

ObjectProperty: currentlyPossesses
    Domain: PractitionerState
    Range: ParijnaPossession

ObjectProperty: triggeredBy
    Domain: PathTransition
    Range: PathCondition

ObjectProperty: relinquishesPossession
    Domain: PathTransition
    Range: ParijnaPossession

ObjectProperty: acquiresPossession
    Domain: PathTransition
    Range: ParijnaPossession

ObjectProperty: consolidatesCompletion
    Domain: PathTransition
    Range: AbandonmentCompletion

DataProperty: relinquishmentCount
    Domain: PathTransition
    Range: {1, 2, 5, 6}

DataProperty: acquisitionCount
    Domain: PathTransition
    Range: {1, 2, 6}

Rule: HasRealmDispassion(?person, ?realm)
      AND AttainsCorrespondingFruit(?person, ?fruit)
    -> EstablishRelevantAbandonmentsAsOneParijna(?person, ?realm)

Constraint: PathTransition(?t)
    requires relinquishmentCount(?t) in {1, 2, 5, 6}

Constraint: PathTransition(?t)
    requires acquisitionCount(?t) in {1, 2, 6}

Constraint: PathTransition(?t)
    prohibits acquisitionCount(?t, 5)

Constraint: RelinquishesPossession(?t, ?p)
    doesNotEntail ReversesOriginalAfflictionDestruction(?t, ?p)

View: ParijnaConsolidationTransitionMap
    Preserves: PractitionerType, PriorPossessionSet, TransitionTrigger,
               RelinquishmentCount, AcquisitionCount,
               ConsolidatedCompletion, SourceProvenance
```

The seed closes the chapter by preserving the exact invariant and variable:
completed abandonment is distinct from the changing technical configuration
in which parijñās are presently possessed and counted.
