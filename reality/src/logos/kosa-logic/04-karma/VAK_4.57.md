# VAK_4.57 — The Locus of Feeling as Karmic Maturation

## 1. Sanskrit (Devanāgarī)

```sanskrit
कुशलस्यावितर्कस्य कर्मणो वेदना मता ।
विपाकश्चैतसिक्येव कायिक्येवाशुभस्य तु ॥ ४.५७ ॥
```

## 2. Sanskrit (IAST)

```iast
kuśalasyāvitarkasya karmaṇo vedanā matā /
vipākaś caitasiky eva kāyiky evāśubhasya tu // 4.57 //
```

Padapāṭha-style separation:

```iast
kuśalasya avitarkasya karmaṇaḥ vedanā matā /
vipākaḥ caitasikī eva kāyikī eva aśubhasya tu //
```

The Bhāṣya fixes the `avitarka` range here as extending from intermediate
dhyāna through the summit of existence.

The running source reads `kukśalasyāvitarkasya` at [233|07]. This study prints
`kuśalasya`, supported by the Kārikā and the Bhāṣya's own explanation; the
witness variant is retained in the Bhāṣya study.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kuśalasya` | genitive neuter singular | of wholesome [karma] |
| `avitarkasya` | genitive neuter singular | without `vitarka`; here beginning with intermediate dhyāna |
| `karmaṇaḥ` | genitive neuter singular | of karma |
| `vedanā` | nominative feminine singular | feeling |
| `matā` | nominative feminine singular past participle | held; regarded |
| `vipākaḥ` | nominative masculine singular | maturation |
| `caitasikī` | nominative feminine singular | mental; belonging to citta |
| `eva` | restrictive particle | exclusively; only |
| `kāyikī` | nominative feminine singular | bodily |
| `aśubhasya` | genitive neuter singular | of unwholesome karma |
| `tu` | contrastive particle | but; whereas |

**`avitarka`**

This is not a general description of quiet thought. It technically marks karma
from `dhyānāntara` through `bhavāgra`, where `vitarka` is absent. Intermediate
dhyāna still has `vicāra` (VAK 8.23); `avitarka` alone does not mean that both
factors are absent.

**`caitasikī vedanā`**

Mental feeling: feeling arising with and belonging to the mental complex. It
does not mean an undifferentiated consciousness-substance.

**`kāyikī vedanā`**

Bodily feeling: feeling associated with bodily sensory support. Here it is the
exclusive painful maturation-feeling directly produced by unwholesome karma.

```text
# tokens: kuśalasya avitarkasya karmaṇaḥ vedanā matā vipākaḥ caitasikī eva kāyikī eva aśubhasya tu
```

## 4. Grammar

**Wholesome karma without `vitarka`**

```text
kuśalasya avitarkasya karmaṇaḥ
vedanā vipākaḥ
caitasikī eva matā
```

> For wholesome karma without `vitarka`, the feeling that
> constitutes maturation is held to be exclusively mental.

`Caitasikī` agrees with `vedanā`; `vipākaḥ` states the relation in which that
feeling is being considered.

**Unwholesome karma**

```text
aśubhasya [karmaṇaḥ] tu
[vedanā vipākaḥ]
kāyikī eva [matā]
```

> For unwholesome karma, however, the maturation-feeling is exclusively bodily.

The genitive, subject, and predicate are carried forward into the contrasting
clause.

Both occurrences of *eva* restrict the kind of feeling that ripens. Restore the
omitted *karmaṇaḥ* with *aśubhasya* and keep *avitarkasya* with the first genitive
alone.

```nltk-fcfg
% start S
# tokens: kuśalasya avitarkasya karmaṇaḥ vedanā matā vipākaḥ caitasikī eva kāyikī eva aśubhasya tu
S[SEM=<(?mental & ?bodily)>] -> MENTAL[SEM=?mental] BODILY[SEM=?bodily]
MENTAL[SEM=<(FeelingResult(?good_without_thought,?mental) & -FeelingResult(?good_without_thought,bodily))>] -> GOOD[CASE=gen, NUM=sg] QUALIFIER[CASE=gen, NUM=sg, SEM=?good_without_thought] ACT[CASE=gen, NUM=sg] FEELING[CASE=nom, NUM=sg] HELD[CASE=nom, NUM=sg] RESULT[CASE=nom, NUM=sg] KIND[CASE=nom, NUM=sg, SEM=?mental] ONLY[FORM=particle]
GOOD[CASE=gen, NUM=sg] -> 'kuśalasya'
QUALIFIER[CASE=gen, NUM=sg, SEM=<good_without_thought>] -> 'avitarkasya'
ACT[CASE=gen, NUM=sg] -> 'karmaṇaḥ'
FEELING[CASE=nom, NUM=sg] -> 'vedanā'
HELD[CASE=nom, NUM=sg] -> 'matā'
RESULT[CASE=nom, NUM=sg] -> 'vipākaḥ'
KIND[CASE=nom, NUM=sg, SEM=<mental>] -> 'caitasikī'
ONLY[FORM=particle] -> 'eva'
BODILY[SEM=<(FeelingResult(?unwholesome,?bodily) & -FeelingResult(?unwholesome,mental))>] -> KIND[CASE=nom, NUM=sg, SEM=?bodily] LIMIT[FORM=particle] BAD[CASE=gen, NUM=sg, SEM=?unwholesome] TURN[FORM=particle]
KIND[CASE=nom, NUM=sg, SEM=<bodily>] -> 'kāyikī'
LIMIT[FORM=particle] -> 'eva'
BAD[CASE=gen, NUM=sg, SEM=<unwholesome>] -> 'aśubhasya'
TURN[FORM=particle] -> 'tu'
```

```nltk-dep
'caitasikī' -> 'kuśalasya' | 'avitarkasya' | 'karmaṇaḥ' | 'vedanā' | 'matā' | 'vipākaḥ' | 'eva' | 'kāyikī'
'kāyikī' -> 'eva' | 'aśubhasya' | 'tu'
```

## 5. Translation

### Literal Translation
> For wholesome karma without vitarka, the feeling held to constitute its
> maturation is exclusively mental; for unwholesome karma, however, it is
> exclusively bodily.

### Bhāṣya-informed study translation

> For wholesome karma without `vitarka`, the feeling held to be its maturation
> is exclusively mental; for unwholesome karma, it is exclusively bodily.
## 6. Philosophical Translation

> For wholesome karma without vitarka, the feeling held to constitute its maturation is exclusively mental; for unwholesome karma, however, it is exclusively bodily.

## 7. Technical Vocabulary

**Wholesome `avitarka` range**

```text
dhyānāntara
    through
bhavāgra
    → avitarka wholesome karma
```

Its maturation-feeling is mental only.

**Why bodily feeling is excluded**

```text
bodily feeling
    → necessarily belongs to savitarka-savicāra structure

avitarka karma
    → lacks that structure

therefore
    bodily feeling cannot be its maturation
```

**Why mental pain is excluded from unwholesome maturation**

```text
mental painful feeling
    = daurmanasya

daurmanasya
    ≠ vipāka

therefore
    direct painful maturation of unwholesome karma is bodily
```

**Accompaniment and direct maturation**

```text
mental distress occurring alongside bodily pain
    does not entail
mental distress is the vipāka produced by that karma
```

This is a possible experiential relation, not an additional claim made by
the Bhāṣya. The stated exclusion is that `daurmanasya` is not `vipāka`.

**`vedanā-pradhāna vipāka`**

The Bhāṣya introduces the inquiry by saying maturation is considered
principally through feeling. As VAK 4.47 already established, this does not
make feeling the whole maturation-complex.

## 8. Logical Determination

**New karmic axis: result-locus**

```text
VAK 4.46
    maturation-domain

VAK 4.47
    feeling-quality

VAK 4.50
    maturation necessity and time

VAK 4.57
    locus of maturation-feeling
```

**Typed causal restrictions**

```text
WHOLESOME(K)
    + AVITARKA(K)
    → MENTAL_FEELING_LOCUS(VIPAKA(K))
    → not BODILY_FEELING_LOCUS(VIPAKA(K))
```

```text
UNWHOLESOME(K)
    → BODILY_PAIN_LOCUS(VIPAKA(K))
```

**Shared quality does not erase causal difference**

```text
bodily pain
mental distress
    may both be painful

but

only bodily pain
    functions here as direct vipāka of unwholesome karma
```

**Citta-caitta application**

`Caitasikī` marks a feeling belonging to the differentiated mental complex.
The verse applies the citta-caitta architecture to the locus of karmic result;
it does not reduce that architecture to a generic Subject called
“consciousness.”

The first case starts at the intermediate absorption. The exclusion concerns the
feeling counted as maturation. IV.58 opens a separate question about disturbances
of mind.

```nltk-sem
mental : FeelingResult(good_without_thought,mental) & -FeelingResult(good_without_thought,bodily)
bodily : FeelingResult(unwholesome,bodily) & -FeelingResult(unwholesome,mental)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FeelingResult(good_without_thought,mental) & -FeelingResult(good_without_thought,bodily)) & (FeelingResult(unwholesome,bodily) & -FeelingResult(unwholesome,mental))

# THEORY bodily_conditions
# EXPECT bodily_conditions T
Requires(bodily,vitarka) & Requires(bodily,vicara)

# THEORY shared_result
# EXPECT shared_result F
exists x.(FeelingResult(unwholesome,x) & FeelingResult(good_without_thought,x))
```

```nltk-valuation
good_without_thought => good_without_thought_d
mental => mental_d
unwholesome => unwholesome_d
bodily => bodily_d
vitarka => vitarka_d
vicara => vicara_d
FeelingResult => {(good_without_thought_d,mental_d), (unwholesome_d,bodily_d)}
Requires => {(bodily_d,vitarka_d), (bodily_d,vicara_d)}
```

## 9. Interpretive Note

**Translation note.** The exact meditative range and both exclusion arguments are
supplied by the Bhāṣya. The Bhāṣya places `avitarka` from intermediate dhyāna
through the summit of existence. Bodily feeling necessarily involves `vitarka` and
`vicāra`; mental painful feeling is `daurmanasya`, which is not itself maturation.
These are the two explanations for the stated exclusivity.

**Karma determines the admissible mode of actuality**

Ground is not complete until it determines where and how its result can arise:

```text
karmic Ground
    → result quality
    → result domain
    → result time
    → result locus
```

VAK 4.57 supplies the final distinction locally between bodily and mental
feeling.

**Mental and bodily are functional loci**

The verse does not posit two substances. It distinguishes two modes within the
psychophysical continuum, each governed by determinate causal constraints.

**Direct result versus reaction to result**

Mental distress could arise in response to bodily pain, but this passage does
not discuss that sequence. Its stated claim is that distress cannot serve as
the maturation of unwholesome karma. The distinction between a possible
reaction and direct maturation is useful for Kriyā/Karma analysis.

**Dharmapāda contact**

Karma as Ground does not merely ensure that “something happens.” It carries a
typed specification of the actuality it grounds. The result is determined
through quality, field, time, and locus.

This is the Organon contact. The range of `avitarka`, bodily-feeling condition,
and exclusion of `daurmanasya` from vipāka belong to the Bhāṣya.

**Former Philosophical Translation.**
> A karmic result is determined not only by its affective quality but by the
> locus in which that quality can become actual. The structure of higher
> wholesome karma excludes bodily feeling as its maturation; the structure of
> unwholesome maturation excludes mental distress from serving as its direct
> fruit. Cause, result-quality, and result-locus form a typed relation in which
> no shared predicate licenses arbitrary substitution among its terms.

Mental distress may accompany bodily suffering without thereby becoming the
direct karmic maturation specified here.

## 10. OWL++ Seed

```text
Class: Karma
Class: WholesomeKarma
Class: UnwholesomeKarma
Class: AvitarkaKarma
Class: Maturation
Class: Feeling
Class: MentalFeeling
Class: BodilyFeeling
Class: PleasantFeeling
Class: PainfulFeeling
Class: MentalDistress
Class: VitarkaVicaraMode
Class: IntermediateDhyana
Class: SummitOfExistence

ObjectProperty: hasMode
ObjectProperty: producesMaturation
ObjectProperty: characterizedByFeeling
ObjectProperty: hasFeelingLocus
ObjectProperty: accompaniedBy

WholesomeKarma SubClassOf Karma
UnwholesomeKarma SubClassOf Karma
AvitarkaKarma SubClassOf WholesomeKarma
MentalFeeling SubClassOf Feeling
BodilyFeeling SubClassOf Feeling
MentalDistress SubClassOf MentalFeeling
PainfulFeeling SubClassOf Feeling

Rule: AvitarkaWholesomeKarmaHasMentalFeelingMaturation
    AvitarkaKarma(?k)
    and producesMaturation(?k, ?r)
    -> hasFeelingLocus(?r, MentalFeeling)

Rule: UnwholesomeKarmaHasBodilyFeelingMaturation
    UnwholesomeKarma(?k)
    and producesMaturation(?k, ?r)
    -> hasFeelingLocus(?r, BodilyFeeling)

Constraint: BodilyFeelingRequiresDiscursiveMode
    BodilyFeeling
    requires VitarkaVicaraMode

Constraint: MentalDistressIsNotVipaka
    MentalDistress
    is not direct Maturation

Constraint: AccompanimentIsNotDirectMaturation
    accompaniedBy(?r, MentalDistress)
    does not entail producesMaturation(?k, MentalDistress)

Constraint: CaitasikiIsNotConsciousnessSubstance
    MentalFeeling
    belongs to differentiated mental function
    and does not denote an undifferentiated Subject
```

The seed represents bodily and mental feeling as typed result-loci rather than
interchangeable expressions of one affective predicate.
