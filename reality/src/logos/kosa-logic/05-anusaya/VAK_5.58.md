# VAK_5.58 — Feeling Range and Level

## 1. Sanskrit (Devanāgarī)

```sanskrit
माया शाठ्यमथो म्रक्षो मिद्धं चोभयथा मदः ।
सुखाभ्यां सर्वगोपेक्षा चत्वार्यन्यानि पञ्चभिः ॥ ५.५८ ॥
```

## 2. Sanskrit (IAST)

```text
māyā śāṭhyam atho mrakṣo middhaṃ cobhayathā madaḥ |
sukhābhyāṃ sarvagopekṣā catvāry anyāni pañcabhiḥ || 5.58 ||
```

VAK 5.58 completes the feeling-association analysis. It distinguishes
upakleśas compatible with both mental polarities, the level-sensitive range
of intoxication, the universal compatibility of neutral feeling, and four
pervasive factors compatible with all five feeling-faculties.

**Textual caution.** The working Bhāṣya e-text transmits `athī bhrakṣo` and
`āhlīkyam`; the doctrinally intelligible readings correspond to kārikā
`atho mrakṣo` and to `āhrīkya`. The corrupted prose forms remain untouched in
the research witness and are not silently substituted into the verse.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `māyā` | nominative singular feminine | deception; falsification of outward presentation |
| `śāṭhyam` | nominative singular neuter | crookedness; falsification or concealment of intention |
| `atho` | connective particle | and further, then also |
| `mrakṣaḥ` | nominative singular masculine | concealment of one's fault |
| `middham` | nominative singular neuter | sleepiness as an afflicted factor here |
| `ca` | conjunction | and |
| `ubhayathā` | indeclinable adverb | in both ways: with mental gladness or distress |
| `madaḥ` | nominative singular masculine | intoxication or inflated self-satisfaction |
| `sukhābhyām` | instrumental dual neuter | with the two pleasant feelings |
| `sarvagā` | nominative singular feminine | going with all; universally compatible |
| `upekṣā` | nominative singular feminine | neutral or equanimous feeling-faculty |
| `catvāri anyāni` | nominative plural neuter | the other four specified paryavasthānas |
| `pañcabhiḥ` | instrumental plural | with all five feeling-faculties |

`Sarvagā` agrees with `upekṣā`: equanimity “goes with all.” It does not turn
equanimity into an affliction or assert that every equanimous event is
afflicted.

```text
# tokens: māyā śāṭhyam atho mrakṣaḥ middham ca ubhayathā madaḥ sukhābhyām sarvagā upekṣā catvāri anyāni pañcabhiḥ
```

## 4. Grammar

**Two ways, then two pleasures.** Resolve *cobhayathā* as *ca ubhayathā*.
The adverb closes the first four names and looks back to the two mental
alternatives of 5.57. Carry *madaḥ* across the line break to the
instrumental dual *sukhābhyām*.

Resolve *sarvagopekṣā* into *sarvagā upekṣā*. The feminine singular makes
equanimity the subject. At *catvāry anyāni*, restore *catvāri*. Four is the
number of remaining factors. *Pañcabhiḥ* tells how many Faculties are
available to each.

```nltk-fcfg
% start S
# tokens: māyā śāṭhyam atho mrakṣaḥ middham ca ubhayathā madaḥ sukhābhyām sarvagā upekṣā catvāri anyāni pañcabhiḥ
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> EITHER[SEM=?s0] PLEASANT[SEM=?s1] NEUTRAL[SEM=?s2] REST[SEM=?s3]
EITHER[SEM=<(EitherTone(deceit) & EitherTone(crookedness) & EitherTone(concealment) & EitherTone(sleepiness))>] -> DECEIT[CASE=nom,NUM=sg] CROOKEDNESS[CASE=nom,NUM=sg] FURTHER CONCEALMENT[CASE=nom,NUM=sg] SLEEPINESS[CASE=nom,NUM=sg] AND BOTHWAYS
PLEASANT[SEM=<TwoPleasant(?intoxication)>] -> INTOXICATION[CASE=nom,NUM=sg,SEM=?intoxication] PLEASURES[CASE=ins,NUM=du]
NEUTRAL[SEM=<UniversalRange(?equanimity)>] -> PERVASIVE[CASE=nom,NUM=sg,GEN=f] EQUANIMITY[CASE=nom,NUM=sg,GEN=f,SEM=?equanimity]
REST[SEM=<(AllFive(shamelessness) & AllFive(unconcern) & AllFive(torpor) & AllFive(excitation))>] -> FOUR[CASE=nom,NUM=pl,GEN=n] OTHERS[CASE=nom,NUM=pl,GEN=n] FIVE[CASE=ins,NUM=pl]
DECEIT[CASE=nom,NUM=sg] -> 'māyā'
CROOKEDNESS[CASE=nom,NUM=sg] -> 'śāṭhyam'
FURTHER -> 'atho'
CONCEALMENT[CASE=nom,NUM=sg] -> 'mrakṣaḥ'
SLEEPINESS[CASE=nom,NUM=sg] -> 'middham'
AND -> 'ca'
BOTHWAYS -> 'ubhayathā'
INTOXICATION[CASE=nom,NUM=sg,SEM=<intoxication>] -> 'madaḥ'
PLEASURES[CASE=ins,NUM=du] -> 'sukhābhyām'
PERVASIVE[CASE=nom,NUM=sg,GEN=f] -> 'sarvagā'
EQUANIMITY[CASE=nom,NUM=sg,GEN=f,SEM=<equanimity>] -> 'upekṣā'
FOUR[CASE=nom,NUM=pl,GEN=n] -> 'catvāri'
OTHERS[CASE=nom,NUM=pl,GEN=n] -> 'anyāni'
FIVE[CASE=ins,NUM=pl] -> 'pañcabhiḥ'
```

```nltk-dep
'ubhayathā' -> 'sukhābhyām' | 'sarvagā' | 'pañcabhiḥ' | 'māyā' | 'śāṭhyam' | 'atho' | 'mrakṣaḥ' | 'middham' | 'ca'
'sukhābhyām' -> 'madaḥ'
'sarvagā' -> 'upekṣā'
'pañcabhiḥ' -> 'catvāri' | 'anyāni'
```

## 5. Translation

### Literal Translation

> Deceit, crookedness, concealment, and sleepiness are [associated] in both
> ways. Intoxication is [associated] with the two pleasant [feelings].
> Equanimity goes with all. The other four are [associated] with all five.

### Bhāṣya-informed study translation

> Deceit, crookedness, concealment and sleepiness can go with either
> gladness or distress. Intoxication goes with gladness below the third
> dhyāna, pleasure in the third and equanimity above it. Equanimity has
> universal range. The remaining four envelopments can accompany any of the
> five Feeling Faculties.

## 6. Philosophical Translation

> Deceit, crookedness, concealment, and sleepiness retain their afflicted
> function under either gladness or distress; opposite appearances do not
> alter what the factor does. Intoxication likewise has no context-free
> feeling: its affective manifestation changes with the meditative level.
> Neutral feeling excludes no anuśaya merely by being neutral, while four
> specified secondary afflictions can occur with all five feelings. Feeling
> is therefore neither the identity nor the ethical verdict of an affliction,
> but one domain-conditioned determination of its occurrence.

This closes the feeling matrix as a relational constraint system rather than
a collection of isolated glosses.

## 7. Technical Vocabulary

**`Ubhayathā` — in both ways**

The Bhāṣya specifies mental gladness and mental distress. One may deceive,
conceal, or sleep while glad or while distressed; the affective polarity
varies while the upakleśa's function remains identifiable.

**`Māyā` — deception**

The construction of a false outward presentation. Its diagnostic identity is
its falsifying operation, not whether the deceiver presently feels pleased or
distressed.

**`Śāṭhya` — crookedness**

Distortion or concealment of inward intention. It must remain distinct from
māyā even though both share the same twofold feeling range.

**`Mrakṣa` — concealment**

Concealment of one's own fault, especially against disclosure or correction.

**`Middha` — sleepiness**

Sleepiness classified here as a derivative afflictive factor. The verse concerns
its possible feeling-conjunctions, not sleepiness without qualification in every
context.

**`Mada` — intoxication**

Inflated satisfaction based on one's qualities, vitality, status,
possessions, or attainments. The Bhāṣya makes its feeling-conjunction depend
on meditative level:

```text
below third dhyāna   → saumanasya
third dhyāna         → sukha
above third dhyāna   → upekṣā
```

**`Sarvagā upekṣā` — equanimity compatible with all**

A universal compatibility rule for the anuśayas in this analysis. It asserts
the absence of a prohibition, analogous to the absence of a prohibition for
ignorance. It does not say that every occurrence of neutral feeling contains
affliction.

**The four others**

```text
āhrīkya       shamelessness
anapatrāpya   lack of moral concern
styāna        torpor
auddhatya     excitation or restlessness
```

The first pair are great unwholesome factors (`akuśala-mahābhūmika`); the
second pair are great afflictive factors (`kleśa-mahābhūmika`). The Bhāṣya
uses those statuses to ground their compatibility with all five feelings.

## 8. Logical Determination

**Follow intoxication through three levels.** Below the third dhyāna the pleasant Faculty is gladness. In the third it is pleasure. Above the third the commentary gives equanimity. The distinction between the two pleasures matters here. In the third dhyāna agreeable mental Feeling counts as the [Pleasure-Faculty](../02-indriya/VAK_2.07_bhasya.md#6-agreeable-mental-feeling-in-the-third-dhyāna).

**Count the sixteen.** Seven were assigned in 5.57. Add the four that admit
either mental tone, intoxication, and the four with all five possibilities.
The general statement about equanimity adds no seventeenth factor.

```nltk-sem
either : (EitherTone(deceit) & EitherTone(crookedness) & EitherTone(concealment) & EitherTone(sleepiness))
pleasant : TwoPleasant(intoxication)
neutral : UniversalRange(equanimity)
rest : (AllFive(shamelessness) & AllFive(unconcern) & AllFive(torpor) & AllFive(excitation))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((EitherTone(deceit) & EitherTone(crookedness) & EitherTone(concealment) & EitherTone(sleepiness)) & TwoPleasant(intoxication) & UniversalRange(equanimity) & (AllFive(shamelessness) & AllFive(unconcern) & AllFive(torpor) & AllFive(excitation)))

# THEORY distribution
# EXPECT distribution T
At(intoxication,third,pleasure) & Mental(third,pleasure) & At(intoxication,above,equanimity)

# THEORY flat
# EXPECT flat F
At(intoxication,third,gladness) | At(intoxication,above,pleasure)
```

```nltk-valuation
above => above
concealment => concealment
crookedness => crookedness
deceit => deceit
equanimity => equanimity
excitation => excitation
gladness => gladness
intoxication => intoxication
pleasure => pleasure
shamelessness => shamelessness
sleepiness => sleepiness
third => third
torpor => torpor
unconcern => unconcern
EitherTone => {deceit, crookedness, concealment, sleepiness}
TwoPleasant => {intoxication}
UniversalRange => {equanimity}
AllFive => {shamelessness, unconcern, torpor, excitation}
At => {(intoxication,below,gladness), (intoxication,third,pleasure), (intoxication,above,equanimity)}
Mental => {(third,pleasure)}
```

## 9. Interpretive Note

**Opposite feelings, invariant function.** The first four cases demonstrate
that how a state feels does not by itself disclose what relation it performs.
Deception can be glad or distressed while remaining deception.

**Mada is the decisive domain test.** The kārikā's compact `sukhābhyām` is
unfolded by the prose through the meditative hierarchy, including equanimity
above the third dhyāna. A flat lookup table would lose this Bhāṣya-controlled
determination.

**Neutrality supplies no automatic verdict.** The prose explains universal
compatibility by saying neutral feeling is nowhere prohibited, just as
ignorance is nowhere prohibited. This does not convert every occurrence
of ordinary neutral feeling into affliction.

**Classification grounds relational range.** The final four do not receive
fivefold range from a modern psychological conjecture. Their great
unwholesome or great afflictive status is the explicit doctrinal ground.

**Transition.** With VAK 5.58 the kleśa/upakleśa association with feeling-
faculties is complete. VAK 5.59 begins the distinct topic of the five
hindrances and the rationale for counting two pairs as single hindrances.

**Organon interpretation.** The minimal project-level representation is a
qualified relation:

```text
FeelingCompatibilityAssertion
    concernsDharma
    permitsFeeling
    atBhūmi
    underCognitiveBasis
    groundedBy Classification
    supportedBy SourceSpan
```

This representation preserves the source's mediations and is not attributed
to the Abhidharma as its own formal vocabulary.

## 10. OWL++ Seed

```text
Class: Upaklesa
Class: Anusaya
Class: FeelingFaculty
Class: Bhumi
Class: FeelingCompatibilityAssertion
Class: MahabhumikaStatus
Class: AkusalaMahabhumika
    SubClassOf: MahabhumikaStatus
Class: KlesaMahabhumika
    SubClassOf: MahabhumikaStatus

Individual: Maya
Individual: Sathya
Individual: Mraksa
Individual: Middha
Individual: Mada
Individual: Ahrikya
Individual: Anapatrapya
Individual: Styana
Individual: Auddhatya

ObjectProperty: concernsDharma
    Domain: FeelingCompatibilityAssertion
    Range: Upaklesa

ObjectProperty: permitsFeeling
    Domain: FeelingCompatibilityAssertion
    Range: FeelingFaculty

ObjectProperty: atBhumi
    Domain: FeelingCompatibilityAssertion
    Range: Bhumi

ObjectProperty: hasMahabhumikaStatus
    Domain: Upaklesa
    Range: MahabhumikaStatus

Rule: DualMentalFeelingGroup(?x)
    -> MayConjoinWith(?x, Saumanasya)
       AND MayConjoinWith(?x, Daurmanasya)

Rule: Mada(?x) AND OccursBelowThirdDhyana(?x)
    -> MayConjoinWith(?x, Saumanasya)

Rule: Mada(?x) AND OccursInThirdDhyana(?x)
    -> MayConjoinWith(?x, Sukha)

Rule: Mada(?x) AND OccursAboveThirdDhyana(?x)
    -> MayConjoinWith(?x, Upeksa)

Rule: Anusaya(?x)
    -> MayConjoinWith(?x, Upeksa)

Assertion: Ahrikya hasMahabhumikaStatus AkusalaMahabhumika
Assertion: Anapatrapya hasMahabhumikaStatus AkusalaMahabhumika
Assertion: Styana hasMahabhumikaStatus KlesaMahabhumika
Assertion: Auddhatya hasMahabhumikaStatus KlesaMahabhumika

Rule: FiveFeelingRangeFactor(?x)
    -> MayConjoinWith(?x, Sukha)
       AND MayConjoinWith(?x, Duhkha)
       AND MayConjoinWith(?x, Saumanasya)
       AND MayConjoinWith(?x, Daurmanasya)
       AND MayConjoinWith(?x, Upeksa)

Constraint: MayConjoinWith(?x, Upeksa)
    doesNotEntail EveryUpeksaEventContains(?x)

Constraint: SameFeelingRange(?x, ?y)
    doesNotEntail SameAfflictiveFunction(?x, ?y)

View: CompletedAfflictionFeelingMatrix
    Preserves: FactorIdentity, FeelingFaculty, Bhumi, CognitiveBasis,
               MahabhumikaStatus, DoctrinalGround, SourceProvenance
```

The seed closes the matrix while preserving its decisive dependency: feeling-
compatibility is a typed, level-sensitive relation rather than an intrinsic
one-word property.
