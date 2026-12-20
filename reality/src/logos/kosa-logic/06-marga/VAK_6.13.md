# VAK_6.13 — The Breaths Classified

## 1. Sanskrit (Devanāgarī)

```sanskrit
आनापानौ यतः कायः सत्त्वाख्यावनुपात्तकौ ।
नैःष्यन्दिकौ नाधरेण लक्ष्येते मनसा च तौ ॥ ६.१३ ॥
```

## 2. Sanskrit (IAST)

```text
ānāpānau yataḥ kāyaḥ sattvākhyāv anupāttakau |
naiḥṣyandikau nādhareṇa lakṣyete manasā ca tau || 6.13 ||
```

In [6.12](VAK_6.12.md) the subject was the practice, feminine
singular. Here the two breaths themselves govern the agreement.
The first question concerns their ground. The last concerns
the ground of the Mind that discerns them.

The numbering follows [Pradhan, pp. 340–341](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=180).
[Gokhale, p. 93](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
counts the preceding mnemonic separately and numbers this stanza VI.14.
See the [running readings](VAK_6.13_bhasya.md#5-translation-and-interpretation).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *āna-apānau* | masculine nominative dual, coordinative compound | inhalation and exhalation |
| *yataḥ* | relative adverb in *-tas* | from whatever [ground] |
| *kāyaḥ* | masculine nominative singular | the body |
| *sattvākhyau* | masculine nominative dual, *sattva + ākhya* | reckoned as belonging to a sentient being |
| *anupāttakau* | masculine nominative dual, *an-upātta-ka* | unappropriated |
| *naiḥṣyandikau* | masculine nominative dual, derivative of *niṣyanda* | born of homogeneous outflow |
| *na* | negative particle | excludes discernment by the specified Mind |
| *adhareṇa* | neuter instrumental singular of *adhara* | of a lower [ground] |
| *lakṣyete* | present passive third dual of √*lakṣ* | are discerned |
| *manasā* | neuter instrumental singular of *manas* | by Mind |
| *ca* | connective | and |
| *tau* | masculine nominative dual of *tad* | those two |

```text
# tokens: ānāpānau yataḥ kāyaḥ sattvākhyau anupāttakau naiḥṣyandikau na adhareṇa lakṣyete manasā ca tau
```

## 4. Grammar

**The missing correlative.** *Āna + apāna* gives *ānāpāna*.
Between this dual and the three dual predicates stands one
singular, *kāyaḥ*. Read *yataḥ kāyaḥ [tataḥ ānāpānau]*.
The prose supplies the comparison in full, *yadbhūmiko hi
kāyaḥ tadbhūmikāv etau*. The change from singular *-kaḥ*
to dual *-kau* tells us precisely what carries over from
the body to the breaths. They share its ground.

**Three judgments about the same pair.** Before *anupāttakau*,
the final *au* of *sattvākhyau* becomes *āv*. The Bhāṣya
separates the two words and gives each its own gloss. Being
counted with a sentient being leaves the question of appropriation
open. The third predicate asks how the breaths arise.

**The two instrumentals.** Resolve *nādhareṇa* as *na adhareṇa*.
Across the intervening verb, *adhareṇa* agrees with *manasā*.
In prose order, *tau ca adhareṇa manasā na lakṣyete*. The
passive agrees with *tau*, which resumes *ānāpānau*. The
restriction leaves the preceding causal judgment intact.

The feature grammar carries the referent of the pair to *tau*.
The dependency tree uses the finite verb as head of the final
clause so the separated instrumental terms can both attach to it.
Their agreement is checked in the feature rule.

```nltk-fcfg
% start S
# tokens: ānāpānau yataḥ kāyaḥ sattvākhyau anupāttakau naiḥṣyandikau na adhareṇa lakṣyete manasā ca tau
S[SEM=<(?ground(?pair) & ?sent(?pair) & ?un(?pair) & ?flow(?pair) & ?access)>] -> PAIR[CASE=nom,NUM=?n,GEN=?g,SEM=?pair] RELATIVE[SEM=?ground] COUNTED[CASE=nom,NUM=?n,GEN=?g,SEM=?sent] STATUS[CASE=nom,NUM=?n,GEN=?g,SEM=?un] ORIGIN[CASE=nom,NUM=?n,GEN=?g,SEM=?flow] ACCESS[NUM=?n,GEN=?g,REF=?pair,SEM=?access]
RELATIVE[SEM=<\x.?same(x,?body)>] -> SOURCE[SEM=?same] BODY[CASE=nom,NUM=sg,SEM=?body]
ACCESS[NUM=?n,GEN=?g,REF=?pair,SEM=<?neg(?see(?mind,?pair))>] -> NEG[SEM=?neg] LOWER[CASE=ins,NUM=?i,GEN=?a,SEM=?mind] VERB[NUM=?n,VOICE=pass,SEM=?see] MIND[CASE=ins,NUM=?i,GEN=?a] AND RESUME[CASE=nom,NUM=?n,GEN=?g,REF=?pair]
PAIR[CASE=nom,NUM=du,GEN=m,SEM=<breaths>] -> 'ānāpānau'
SOURCE[SEM=<\x y.SameGround(x,y)>] -> 'yataḥ'
BODY[CASE=nom,NUM=sg,GEN=m,SEM=<body>] -> 'kāyaḥ'
COUNTED[CASE=nom,NUM=du,GEN=m,SEM=<\x.SentientSeries(x)>] -> 'sattvākhyau'
STATUS[CASE=nom,NUM=du,GEN=m,SEM=<\x.-Appropriated(x)>] -> 'anupāttakau'
ORIGIN[CASE=nom,NUM=du,GEN=m,SEM=<\x.Outflow(x)>] -> 'naiḥṣyandikau'
NEG[SEM=<\P.-P>] -> 'na'
LOWER[CASE=ins,NUM=sg,GEN=n,SEM=<lower>] -> 'adhareṇa'
VERB[NUM=du,VOICE=pass,SEM=<\x y.Discerns(x,y)>] -> 'lakṣyete'
MIND[CASE=ins,NUM=sg,GEN=n] -> 'manasā'
AND -> 'ca'
RESUME[CASE=nom,NUM=du,GEN=m,REF=<breaths>] -> 'tau'
```

```nltk-dep
'ānāpānau' -> 'kāyaḥ' | 'sattvākhyau' | 'anupāttakau' | 'naiḥṣyandikau' | 'lakṣyete'
'kāyaḥ' -> 'yataḥ'
'lakṣyete' -> 'na' | 'adhareṇa' | 'manasā' | 'ca' | 'tau'
```

## 5. Translation

### Literal Translation

> Inhalation and exhalation are from the same [ground] as the body,
> reckoned with a sentient being, unappropriated, born of homogeneous
> outflow. And those two are not discerned by a Mind of lower [ground].

### Bhāṣya-informed study translation

> Inhalation and exhalation belong to the body's own ground because
> they are part of the body. They count as belonging to a sentient
> being yet remain unappropriated. They are born of homogeneous outflow.
> Consciousness on their own ground or a higher ground can discern
> them. Mind on a lower ground cannot.

## 6. Philosophical Translation

> I can ask what must be present for me to breathe. I can also
> ask from what ground I can discern this breathing. Consciousness
> enters both inquiries. In the first it conditions the activity.
> In the second the activity itself comes before Consciousness.

This Organon reading follows the two uses of *citta* in the prose.
The shift of question lets us return to the discernment of
Consciousness and its factors in 6.12.

## 7. Technical Vocabulary

**Bhūmi — ground.** The body fixes the ground to which the
breaths belong. The range of grounds from which they can be
discerned extends above that ground. The five grounds of the
practice in 6.12 answer a third question.

**Sattvākhya and anupātta.** The first places the breaths in
the sentient continuum. The second turns on their separability
from the faculties. Compare [1.34](../01-dhatu/VAK_1.34.md)
on appropriation and the distinction between being appropriated
and taking a Support.

**Naiḥṣyandika — born of homogeneous outflow.** The commentary
tests increase and maturation separately. The first test compares
breath with bodily growth. The second asks what can resume after
interruption. See [the causal vocabulary](../essays/technical-expressions-vol-i.md).

## 8. Logical Determination

**What follows from being part of the body?** The Bhāṣya
infers a shared ground. It then gives a different test for
appropriation. In this finite example the body and the breaths
both belong to the sentient series. Only the body represents
appropriated Form. This gives a counterexample to inferring
appropriation from membership alone.

**When do the breaths occur?** The prose joins two conditions
with *ca*. A body with passages must coincide with the presence
of Consciousness of a ground admitting respiration. The four
cases below illustrate that conjunction. *Open* and *Present*
are predicates of occasions. The two cases with just one
condition are constructed controls. The model makes no claim
about which particular condition fails in every excluded state.

**Who can discern them?** *Discerns* represents eligibility,
with *lower*, *own* and *higher* standing for Minds classified
relative to the breaths. The verse excludes the lower. The
positive alternatives come from the commentary. The pair is
treated as one referent throughout.

```nltk-sem
ground : SameGround(breaths,body)
status : (SentientSeries(breaths) & -Appropriated(breaths))
origin : Outflow(breaths)
restriction : -Discerns(lower,breaths)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SameGround(breaths,body) & SentientSeries(breaths) & -Appropriated(breaths) & Outflow(breaths) & -Discerns(lower,breaths))
# THEORY part
# EXPECT part T
(PartOf(breaths,body) & all x.(PartOf(x,body) -> SameGround(x,body)))
# THEORY faculties
# EXPECT faculties T
(Separable(breaths) & all x.(Separable(x) -> -Appropriated(x)))
# THEORY membership_suffices
# EXPECT membership_suffices F
all x.(SentientSeries(x) -> Appropriated(x))
# THEORY occurrence
# EXPECT occurrence T
all x.(Occasion(x) -> (Breathing(x) <-> (Open(x) & Present(x))))
# THEORY body_suffices
# EXPECT body_suffices F
all x.(Open(x) -> Breathing(x))
# THEORY citta_suffices
# EXPECT citta_suffices F
all x.(Present(x) -> Breathing(x))
# THEORY direction
# EXPECT direction T
(Enters(birth) & Enters(emergence) & Leaves(death) & Leaves(entry) & all x.(Enters(x) -> -Leaves(x)))
# THEORY growth
# EXPECT growth T
(Grows(body) & -Grows(breaths) & -Reinforced(breaths))
# THEORY resumption
# EXPECT resumption T
(Resumes(breaths) & all x.(Maturation(x) -> -Resumes(x)))
# THEORY access
# EXPECT access T
(Discerns(own,breaths) & Discerns(higher,breaths))
```

```nltk-valuation
breaths => breaths
body => body
lower => lower
own => own
higher => higher
birth => birth
emergence => emergence
death => death
entry => entry
PartOf => {(breaths,body)}
SameGround => {(breaths,body)}
SentientSeries => {body,breaths}
Appropriated => {body}
Separable => {breaths}
Outflow => {breaths}
Occasion => {both,bodyonly,mindonly,neither}
Open => {both,bodyonly}
Present => {both,mindonly}
Breathing => {both}
Enters => {birth,emergence}
Leaves => {death,entry}
Grows => {body}
Reinforced => {growthform}
Resumes => {breaths}
Maturation => {maturedform}
Discerns => {(own,breaths),(higher,breaths)}
```

Here *entry* and *emergence* refer to the fourth Dhyāna.
*growthform* and *maturedform* stand for comparison cases of
Form. The two negative causal tests check the exclusions given
in the prose. The verse supplies the positive classification
as homogeneous outflow.

## 9. Interpretive Note

In 6.12 *upalakṣayati* leads from the winds to the five Bases,
including Consciousness. Here *lakṣyete* puts the breaths in
the nominative dual and *cittena* in the gloss answers to
*manasā*. Consciousness, itself discernible in the earlier
analysis, now appears as that by which the breaths are
discerned. The comparison of grounds gives this reversal
a precise limit.

## 10. OWL++ Seed

```text
Class: BreathProcess
Class: Inhalation
    SubClassOf: BreathProcess
Class: Exhalation
    SubClassOf: BreathProcess
Class: Body
Class: SentientContinuum
Class: Faculty
Class: AppropriationStatus
Class: UnappropriatedStatus
    SubClassOf: AppropriationStatus
Class: CausalType
Class: HomogeneousFlowProduct
    SubClassOf: CausalType
Class: AccumulationProduct
    SubClassOf: CausalType
Class: MaturationProduct
    SubClassOf: CausalType
Class: BodyCittaConfiguration
Class: CognitiveLevel
Class: BreathTransition
Class: BreathBeginning
    SubClassOf: BreathTransition
Class: BreathCessation
    SubClassOf: BreathTransition

ObjectProperty: partOf
    Domain: BreathProcess
    Range: Body

ObjectProperty: belongsToLevel
    Domain: BreathProcess
    Range: MeditativeLevel

ObjectProperty: countedWithin
    Domain: BreathProcess
    Range: SentientContinuum

ObjectProperty: hasAppropriationStatus
    Domain: BreathProcess
    Range: AppropriationStatus

ObjectProperty: separableFrom
    Domain: BreathProcess
    Range: Faculty

ObjectProperty: hasCausalType
    Domain: BreathProcess
    Range: CausalType

ObjectProperty: dependsUpon
    Domain: BreathProcess
    Range: BodyCittaConfiguration

ObjectProperty: apprehensibleBy
    Domain: BreathProcess
    Range: CognitiveLevel

ObjectProperty: beginsAt
    Domain: BreathProcess
    Range: StateTransition

ObjectProperty: ceasesAt
    Domain: BreathProcess
    Range: StateTransition

Assertion: BreathProcess hasAppropriationStatus UnappropriatedStatus
Assertion: BreathProcess hasCausalType HomogeneousFlowProduct
Assertion: BreathProcess countedWithin SentientContinuum
Assertion: BreathProcess beginsAt Birth
Assertion: BreathProcess beginsAt EmergenceFromFourthDhyana
Assertion: BreathProcess ceasesAt Death
Assertion: BreathProcess ceasesAt EntryIntoFourthDhyana

Constraint: BreathProcess
    notOccursIn FormlessDomain,
                KalalaState,
                NonCognitiveAttainment,
                FourthDhyana

Constraint: BreathProcess
    excludesCausalType AccumulationProduct,
                       MaturationProduct

Rule: belongsToLevel(?body, ?level)
      AND partOf(?breath, ?body)
    -> belongsToLevel(?breath, ?level)

Rule: lowerThan(?cognitionLevel, ?breathLevel)
    -> cannotApprehend(?cognitionLevel, ?breathLevel)

View: DeterminateBreathObject
    Preserves: ProcessIdentity, PhaseIdentity,
               BodyLevel, ContinuumStatus,
               AppropriationStatus, CausalType,
               BodyCittaCondition, BeginningTransition,
               CessationTransition, CognitiveAccessLevel,
               SourceAttribution, SourceProvenance
```

The seed preserves the breath's conditioned relations without collapsing
continuum-membership into appropriation or causal continuity into substance.
