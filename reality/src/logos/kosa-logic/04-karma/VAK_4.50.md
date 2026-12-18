# VAK_4.50 — Whether and When Karma Ripens

## 1. Sanskrit (Devanāgarī)

```sanskrit
नियतानियतं तच्च नियतं त्रिविधं पुनः ।
दृष्टधर्मादिवेद्यत्वात् पञ्चधा कर्म केचन ॥ ४.५० ॥
```

## 2. Sanskrit (IAST)

```iast
niyatāniyataṃ tac ca niyataṃ trividhaṃ punaḥ /
dṛṣṭadharmādivedyatvāt pañcadhā karma kecana // 4.50 //
```

Padapāṭha-style separation:

```iast
niyata-aniyatam tat ca niyatam trividham punaḥ /
dṛṣṭa-dharma-ādi-vedyatvāt pañcadhā karma kecana //
```

`Tat` carries forward the three `vedanīya` karmas discussed in VAK 4.47–4.49.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `niyata` | compound member | determinate; fixed as necessarily maturing |
| `aniyatam` | nominative neuter singular | indeterminate; not necessarily to be experienced |
| `tat` | nominative neuter singular pronoun | that [threefold karma] |
| `ca` | conjunction | and; both |
| `niyatam` | nominative neuter singular | determinate karma |
| `trividham` | nominative neuter singular | threefold |
| `punaḥ` | adverb | in turn; again |
| `dṛṣṭadharma` | compound member | the presently visible life; this life |
| `ādi` | compound member | beginning with |
| `vedyatvāt` | ablative singular abstract formation | because of being destined to be experienced |
| `pañcadhā` | adverb | fivefold |
| `karma` | nominative neuter singular | karma |
| `kecana` | nominative masculine plural | certain authorities; some |

**`niyata`**

In the opening fourfold account, the Bhāṣya defines the opposition
through necessity of fruition. `Niyata` karma is necessarily to be
experienced, after which its time is specified.

**`aniyata`**

```text
na avaśya vedanīyam
    not necessarily to be experienced
```

This opening gloss concerns whether fruition must occur. The
attributed fivefold count then also distinguishes the absence of a
fixed time from the certainty of maturation.

**`dṛṣṭadharma`**

“The visible dharma” means the presently existing life in contrast to the
immediately following and more remote lives.

```text
# tokens: niyata-aniyatam tat ca niyatam trividham punaḥ dṛṣṭa-dharma-ādi-vedyatvāt pañcadhā karma kecana
```

## 4. Grammar

**The modal division**

```text
tat [karma]
niyatam aniyatam ca [bhavati]
```

> That karma is both determinate and indeterminate.

The paired compound distributes the previously discussed `vedanīya` karmas
according to whether fruition is necessary.

**The temporal division of determinate karma**

```text
niyatam [karma]
punaḥ trividham
dṛṣṭa-dharma-ādi-vedyatvāt
```

> Determinate karma is in turn threefold because it is to be experienced
> beginning in the present life.

The Bhāṣya expands `ādi` into the present life, the immediately following
rebirth, and a later life.

**The alternative count**

```text
kecana
karma pañcadhā [icchanti]
```

> Some authorities hold karma to be fivefold.

The verb “hold” is understood. The Bhāṣya explains that these authorities
divide indeterminate karma into two.

The first *niyata* belongs to a pair. Its repetition selects one member for
subdivision. *Kecana* introduces a second count of the whole.

```nltk-fcfg
% start S
# tokens: niyata-aniyatam tat ca niyatam trividham punaḥ dṛṣṭa-dharma-ādi-vedyatvāt pañcadhā karma kecana
S[SEM=<(?division & ?times & ?alternative)>] -> DIVISION[SEM=?division, FIXED=?ref_fixed, KARMA=?ref_karma] TIMES[SEM=?times, FIXED=?ref_fixed] ALTERNATIVE[SEM=?alternative, KARMA=?ref_karma]
DIVISION[SEM=<(Branch(?karma,?fixed) & Branch(?karma,?unfixed))>, FIXED=?fixed, KARMA=?karma] -> PAIR[CASE=nom, NUM=sg, SEM=?fixed, SECOND=?unfixed] RESUME[CASE=nom, NUM=sg, SEM=?karma] AND[FORM=particle]
PAIR[CASE=nom, NUM=sg, SEM=<fixed>, SECOND=<unfixed>] -> 'niyata-aniyatam'
RESUME[CASE=nom, NUM=sg, SEM=<karma>] -> 'tat'
AND[FORM=particle] -> 'ca'
TIMES[SEM=<(Count(?fixed,?three) & BeginsWith(?fixed,?present))>, FIXED=?fixed] -> SELECTED[CASE=nom, NUM=sg, SEM=?fixed] KINDS[CASE=nom, NUM=sg, SEM=?three] AGAIN[FORM=adverb] GROUND[CASE=abl, NUM=sg, SEM=?present]
SELECTED[CASE=nom, NUM=sg, SEM=<fixed>] -> 'niyatam'
KINDS[CASE=nom, NUM=sg, SEM=<three>] -> 'trividham'
AGAIN[FORM=adverb] -> 'punaḥ'
GROUND[CASE=abl, NUM=sg, SEM=<present>] -> 'dṛṣṭa-dharma-ādi-vedyatvāt'
ALTERNATIVE[SEM=<(Counts(?others,?karma,?five))>, KARMA=?karma] -> OTHERCOUNT[FORM=adverb, SEM=?five] TOPIC[CASE=nom, NUM=sg, SEM=?karma] SPEAKERS[CASE=nom, NUM=pl, SEM=?others]
OTHERCOUNT[FORM=adverb, SEM=<five>] -> 'pañcadhā'
TOPIC[CASE=nom, NUM=sg, SEM=<karma>] -> 'karma'
SPEAKERS[CASE=nom, NUM=pl, SEM=<others>] -> 'kecana'
```

```nltk-dep
'niyata-aniyatam' -> 'tat' | 'ca' | 'trividham' | 'pañcadhā'
'trividham' -> 'niyatam' | 'punaḥ' | 'dṛṣṭa-dharma-ādi-vedyatvāt'
'pañcadhā' -> 'karma' | 'kecana'
```

## 5. Translation

### Literal Translation
> That karma is determinate or indeterminate. Determinate karma is again
> threefold because it is to be experienced beginning in the present life.
> Some authorities hold karma to be fivefold.

### Bhāṣya-informed study translation

> Karma is determinate or indeterminate. Determinate karma is again threefold,
> beginning with what is to be experienced in the present life. Some authorities
> count karma as fivefold.
## 6. Philosophical Translation

> That karma is determinate or indeterminate. Determinate karma is again threefold because it is to be experienced beginning in the present life. Some authorities hold karma to be fivefold.

## 7. Technical Vocabulary

**The two-stage determination**

```text
first question
    must this karma mature?

second question
    if it must mature, when?
```

Necessity and temporal placement are logically distinct.

**`dṛṣṭadharmavedanīya`**

Karma produced and matured in the same present life.

**`upapadyavedanīya`**

Karma whose maturation occurs in the second life—the immediately following
rebirth.

**`aparaparyāyavedanīya`**

Karma whose maturation occurs after the next rebirth, in a later life.

**The standard fourfold classification**

```text
1. present-life maturation
2. next-life maturation
3. later-life maturation
4. indeterminate maturation
```

**The alternative fivefold classification**

Some authorities divide the class without a fixed time:

```text
without a fixed time of experience
    + maturation determinate

without a fixed time of experience
    + maturation indeterminate
```

The scholastic relation between these two determinations is retained rather
than reduced to ordinary uncertainty.

**Near-fruiting and remote-fruiting karma**

Against the proposal that present-life karma might still mature in another
life, the Vaibhāṣikas distinguish karma with a near fruit from karma with a
remote fruit. Their analogy is botanical: different seeds characteristically
fruit after different intervals.

## 8. Logical Determination

**The opening fourfold account**

```text
KARMA(K)
    → FRUITION_MODALITY(K)
        necessary
        or not necessary
```

For necessary fruition:

```text
NECESSARY_FRUITION(K)
    → TEMPORAL_INDEX(K)
        present life
        next life
        later life
```

**The attributed fivefold account**

Here timing and fruition are separately tested: absence of a fixed
life of maturation does not by itself decide whether maturation
will occur. The fourfold opening gloss `nāvaśyavedanīyam` does not
exhaust the attributed fifth class.

**Do not collapse the two indeterminacies**

```text
avyākṛta
    ethical indeterminacy

aniyata
    non-necessity of karmic fruition
```

The same English word “indeterminate” marks different axes and must remain
typed by its context.

**Causal efficacy without necessary fruition**

```text
karma is causally formed
    does not entail
its fruit must become actual
```

This is the modal contribution of `aniyata` in the opening
fourfold account; the fivefold alternative introduces an
untimed but maturation-determinate case.

**Temporal range belongs to causal differentiation**

```text
near-fruiting cause
    → temporally near result

remote-fruiting cause
    → temporally remote result
```

The Vaibhāṣika analogy treats temporal range as belonging to the kind of
causal formation, not as a merely accidental postponement.

The extra division concerns karma with no fixed time. The alternative permits
assured maturation even when the time remains open.

```nltk-sem
division : Branch(karma,fixed) & Branch(karma,unfixed)
times : Count(fixed,three) & BeginsWith(fixed,present)
alternative : Counts(others,karma,five)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Branch(karma,fixed) & Branch(karma,unfixed)) & (Count(fixed,three) & BeginsWith(fixed,present)) & (Counts(others,karma,five))

# THEORY extra_case
# EXPECT extra_case T
exists x.(OpenTime(x) & MustRipen(x))

# THEORY nothing_assured
# EXPECT nothing_assured F
all x.(OpenTime(x) -> -MustRipen(x))
```

```nltk-valuation
karma => karma_d
fixed => fixed_d
unfixed => unfixed_d
three => three_d
present => present_d
others => others_d
five => five_d
first => first_d
four => four_d
assured => assured_d
uncertain => uncertain_d
Branch => {(karma_d,fixed_d), (karma_d,unfixed_d)}
Count => {(fixed_d,three_d)}
BeginsWith => {(fixed_d,present_d)}
Counts => {(others_d,karma_d,five_d), (first_d,karma_d,four_d)}
OpenTime => {assured_d, uncertain_d}
MustRipen => {assured_d}
```

## 9. Interpretive Note

**Translation note.** The definition of indeterminate karma, expansion of the three
temporal forms, standard fourfold count, and explanation of the alternative fifth
class are supplied by the Bhāṣya. The three determinate temporal forms are result in
this life, the next birth, and a later occasion; together with indeterminate karma
they form the standard four. The alternative fifth class divides indeterminate karma
according to whether maturation is determinate. The Bhāṣya also preserves a disputed
account of temporal naming and the Vaibhāṣika response.

**Kriyā and karma separate more sharply**

The visible performance of an action does not disclose the complete temporal
and modal form of its karma:

```text
kriyā
    presently performed activity

karma
    acquired causal determination
    with a possible necessity and temporal range of fruition
```

The distinction does not sever karma from action; it explains why the causal
determination cannot be read directly from the momentary appearance of the
performance.

**Necessity is determinate, not fatalistic**

The text itself distinguishes karma whose fruition is necessary from karma
whose fruition is not. Consequently, “karma” does not mean that every formed
cause must inevitably produce a corresponding experience.

**Temporal indexing applies the continuity theory**

Present, next, and later lives require a causal continuum capable of retaining
differentiated temporal efficacy without a permanent bearer. The verse does
not solve that entire problem here, but its classification presupposes the
continuity architecture established elsewhere in the Kośa.

**Position of the controversy**

Some authorities loosen the connection between the name “present-life karma”
and actual present-life maturation. The Vaibhāṣikas reject this and defend
real temporal types through the seed analogy. Both positions remain attributed
in the report.

This is the Organon contact. The modal gloss, fourfold and fivefold counts,
controversy, and seed analogy belong to the Bhāṣya.

**Former Philosophical Translation.**
> Karmic causality includes distinct modal and temporal determinations. First
> one asks whether the causal formation must attain fruition at all. Only if
> fruition is necessary does one then determine its temporal index: this life,
> the next life, or a more remote life. Causal efficacy therefore does not by
> itself entail necessary actualization, while necessary actualization does not
> by itself specify when the result must appear.

The temporality of karma belongs to its differentiated causal form rather than
being an external delay imposed upon an otherwise identical cause.

## 10. OWL++ Seed

```text
Class: Karma
Class: DeterminateKarma
Class: IndeterminateKarma
Class: PresentLifeKarma
Class: NextLifeKarma
Class: LaterLifeKarma
Class: NecessaryFruition
Class: NonNecessaryFruition
Class: Maturation
Class: PresentLife
Class: NextLife
Class: LaterLife
Class: NearFruitingCause
Class: RemoteFruitingCause
Class: FourfoldClassification
Class: FivefoldClassification
Class: SomeAuthorities

ObjectProperty: hasFruitionModality
ObjectProperty: necessarilyMatures
ObjectProperty: mayFailToMature
ObjectProperty: maturesIn
ObjectProperty: hasTemporalRange
ObjectProperty: recognizedByClassification

DeterminateKarma SubClassOf Karma
IndeterminateKarma SubClassOf Karma
PresentLifeKarma SubClassOf DeterminateKarma
NextLifeKarma SubClassOf DeterminateKarma
LaterLifeKarma SubClassOf DeterminateKarma

Rule: DeterminateKarmaHasNecessaryFruition
    DeterminateKarma(?k)
    -> hasFruitionModality(?k, NecessaryFruition)

Rule: IndeterminateKarmaHasNonNecessaryFruition
    IndeterminateKarma(?k)
    -> hasFruitionModality(?k, NonNecessaryFruition)

Rule: PresentLifeKarmaMaturesPresently
    PresentLifeKarma(?k)
    -> maturesIn(?k, PresentLife)

Rule: NextLifeKarmaMaturesNext
    NextLifeKarma(?k)
    -> maturesIn(?k, NextLife)

Rule: LaterLifeKarmaMaturesLater
    LaterLifeKarma(?k)
    -> maturesIn(?k, LaterLife)

Constraint: ModalityPrecedesTemporalIndex
    temporal maturation class applies to DeterminateKarma
    after necessary fruition is established

Constraint: AniyataIsNotMerelyUnknownTime
    IndeterminateKarma
    means fruition is not necessary
    not merely that maturation time is unknown

Constraint: EthicalAndModalIndeterminacyRemainDistinct
    avyākṛta ethical status
    is not identical with aniyata fruition modality

Constraint: AlternativeCountRemainsAttributed
    FivefoldClassification
    belongs to SomeAuthorities
```

The seed separates the necessity of fruition from the temporal index assigned
when fruition is determinate.
