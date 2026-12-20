# VAK_6.17 — Heat, the Sixteen Aspects and the Summits

## 1. Sanskrit (Devanāgarī)

```sanskrit
तत ऊष्मगतोत्पत्तिस्तच्चतुःसत्यगोचरम् ।
षोडशाकारमूष्मभ्यो मूर्धानस्तेऽपि तादृशाः ॥ ६.१७ ॥
```

## 2. Sanskrit (IAST)

```text
tata ūṣmagatotpattis tac catuḥsatyagocaram |
ṣoḍaśākāram ūṣmabhyo mūrdhānas te ’pi tādṛśāḥ || 6.17 ||
```

*From that* refers back to the practice of [6.16](VAK_6.16.md).
*Those too are such* looks back only as far as the two
determinations just made of Heat. Reading the two references
correctly gives both the origin of the practice called Heat
and the precise respect in which the Summits resemble it.

The study follows the long *ū* of the separate verse
(`vakobhau.txt`, lines 1038–1039) and [Pradhan, pp. 343–344](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=181).
[Gokhale, p. 93, VI.18](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
has *uṣmagata-* in the first line. The [paired commentary](VAK_6.17_bhasya.md#2-continuous-sanskrit)
records a sentence supplied from Pradhan between the last two lemmas.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *tataḥ* | pronominal adverb in *-tas* | from that, from the preceding cultivation |
| *ūṣmagata-utpattiḥ* | feminine nominative singular, head *utpatti* | the arising of Heat |
| *tat* | neuter nominative singular | that Heat |
| *catuḥ-satya-gocaram* | neuter nominative singular, possessive compound | having the Four Truths as its range |
| *ṣoḍaśa-ākāram* | neuter nominative singular, possessive compound | having sixteen aspects |
| *ūṣmabhyaḥ* | ablative plural of *ūṣman* | from the Heats |
| *mūrdhānaḥ* | masculine nominative plural of *mūrdhan* | the Summits |
| *te* | masculine nominative plural of *tad* | those Summits |
| *api* | additive particle | too |
| *tādṛśāḥ* | masculine nominative plural of *tādṛśa* | of that same description |

```text
# tokens: tataḥ ūṣmagata-utpattiḥ tat catuḥ-satya-gocaram ṣoḍaśa-ākāram ūṣmabhyaḥ mūrdhānaḥ te api tādṛśāḥ
```

## 4. Grammar

**Two different references in *tataḥ* and *tat*.** In
*tata ūṣmagatotpattiḥ* the final visarga of *tataḥ* disappears
before *ū*. Within the compound *ūṣmagata + utpatti* gives
*ūṣmagatotpatti*. The feminine head names an arising.
The next pronoun is neuter. The gloss makes the shift explicit
with *tad ūṣmagatam*. The two neuter predicates describe what
has arisen. The second crosses the half-verse boundary.

**Read the consonants across the word divisions.** Before
*tat*, *utpattiḥ* gives *utpattis*. Before *c*, *tat* gives
*tac*. Hence the continuous *-otpattis tac catuḥ-*. In
*ṣoḍaśa + ākāram* the two vowels coalesce into long *ā*.

**The plural transition.** *Ūṣmabhyaḥ* becomes *ūṣmabhyo*
before *m*. Its ablative sense is confirmed by the printed
prose *ūṣmabhyo mūrdhāna utpadyante*. The plural “Heats”
is intelligible in light of the successive degrees of Heat.
The verse leaves “arise” to be supplied from *utpattiḥ*.
In *mūrdhānas te ’pi*, resolve *mūrdhānaḥ te api*.

**What does *tādṛśāḥ* carry forward?** *Te* resumes
*mūrdhānaḥ*. The prose answers *tādṛśāḥ* with *yādṛśāḥ*
and repeats two predicates in the masculine plural. The grammar
below applies the same description to Heat and to the Summits.
The ablative still gives a directed relation between them.

```nltk-fcfg
% start S
# tokens: tataḥ ūṣmagata-utpattiḥ tat catuḥ-satya-gocaram ṣoḍaśa-ākāram ūṣmabhyaḥ mūrdhānaḥ te api tādṛśāḥ
S[SEM=<(?origin & ?profile(?heat) & ?next & ?same(?profile,?peaks))>] -> ARISING[REF=?heat,SEM=?origin] DESCRIPTION[REF=?heat,SEM=?profile] TRANSITION[SOURCE=?heat,REF=?peaks,NUM=?n,GEN=?g,SEM=?next] RESUMPTION[REF=?peaks,NUM=?n,GEN=?g,SEM=?same]
ARISING[REF=?h,SEM=<?rise(?h,?from)>] -> FROM[SEM=?from] ORIGIN[CASE=nom,NUM=sg,GEN=f,REF=?h,SEM=?rise]
DESCRIPTION[REF=?h,SEM=<\x.(?range(x) & ?aspects(x))>] -> THAT[CASE=nom,NUM=?n,GEN=?g,REF=?h] RANGE[CASE=nom,NUM=?n,GEN=?g,SEM=?range] ASPECTS[CASE=nom,NUM=?n,GEN=?g,SEM=?aspects]
TRANSITION[SOURCE=?h,REF=?p,NUM=?n,GEN=?g,SEM=<ArisesFrom(?p,?h)>] -> HEATS[CASE=abl,NUM=pl,REF=?h] PEAKS[CASE=nom,NUM=?n,GEN=?g,REF=?p]
RESUMPTION[REF=?p,NUM=?n,GEN=?g,SEM=?same] -> THEY[CASE=nom,NUM=?n,GEN=?g,REF=?p] ALSO SUCH[CASE=nom,NUM=?n,GEN=?g,SEM=?same]
FROM[SEM=<cultivated>] -> 'tataḥ'
ORIGIN[CASE=nom,NUM=sg,GEN=f,REF=<heat>,SEM=<\x y.ArisesFrom(x,y)>] -> 'ūṣmagata-utpattiḥ'
THAT[CASE=nom,NUM=sg,GEN=n,REF=<heat>] -> 'tat'
RANGE[CASE=nom,NUM=sg,GEN=n,SEM=<\x.Range(x,truths)>] -> 'catuḥ-satya-gocaram'
ASPECTS[CASE=nom,NUM=sg,GEN=n,SEM=<\x.AspectCount(x,sixteen)>] -> 'ṣoḍaśa-ākāram'
HEATS[CASE=abl,NUM=pl,REF=<heat>] -> 'ūṣmabhyaḥ'
PEAKS[CASE=nom,NUM=pl,GEN=m,REF=<summits>] -> 'mūrdhānaḥ'
THEY[CASE=nom,NUM=pl,GEN=m,REF=<summits>] -> 'te'
ALSO -> 'api'
SUCH[CASE=nom,NUM=pl,GEN=m,SEM=<\P x.P(x)>] -> 'tādṛśāḥ'
```

```nltk-dep
'ūṣmagata-utpattiḥ' -> 'tataḥ' | 'tat' | 'mūrdhānaḥ'
'tat' -> 'catuḥ-satya-gocaram' | 'ṣoḍaśa-ākāram'
'mūrdhānaḥ' -> 'ūṣmabhyaḥ' | 'te'
'te' -> 'api' | 'tādṛśāḥ'
```

## 5. Translation

### Literal Translation

> From that, the arising of Heat. It has the Four Truths as
> its range and has sixteen aspects. From the Heats [arise]
> the Summits. They too are of that description.

### Bhāṣya-informed study translation

> From the establishment of recollection concerning dharmas,
> cultivated in this way, there gradually arises a wholesome
> root called Heat. It takes the Four Truths as Support and
> has sixteen aspects. From Heat arise the Summits. They too
> take the Four Truths as Support and have sixteen aspects.

## 6. Philosophical Translation

> I have learned to see what is impermanent, what is suffering,
> what is empty and what is devoid of self. Now I must also
> discern how suffering arises, what its cessation means and
> what leads to that cessation. Even when the same Truths
> remain before me, my capacity to stand there can change.

This Organon reading takes its cue from the final alternatives
of falling away and passing beyond. The commentary gives no
guarantee that reaching the Summits secures the next step.

## 7. Technical Vocabulary

**Ūṣmagata — Heat.** The analogy has three terms. Heat
announces a fire. The fire is the Noble Path. Its fuel is
the afflictions. *Pūrvarūpa* locates Heat as a foretoken
of the work of the Path.

**Gocara and ālambana — range and Support.** The verse
names the range of Heat. The gloss makes the relation to
the Four Truths explicit with *catuḥsatyālambanam*. These
are two formulations concerning the same four Truths.

**Ākāra — aspect.** In [6.16](VAK_6.16.md) four adverbs
specified how one sees the combined Support. Here those very
adverbs form the first group of four. The commentary supplies
three more groups and reserves their detailed differentiation
for later. Compare [7.13](../07-jnana/VAK_7.13_bhasya.md).

**Mūrdhānaḥ — Summits.** The superlative image has a stated
limit, *cala-kuśalamūla*, the wholesome roots still liable to
change. The name indicates the highest point within that class.

## 8. Logical Determination

**What is counted?** The first accusative, *duḥkham*, names
what is seen. The adverb *duḥkhataḥ* names one way it is seen.
Each of the four lines has this distinction between object and
aspect. The prose supplies *paśyati* in the first line and
repeats *caturbhiḥ* in all four.

| Truth examined | Four aspects in prose order, with sandhi resolved |
|---|---|
| *duḥkham* — suffering | *anityataḥ* as impermanent, *duḥkhataḥ* as suffering, *śūnyataḥ* as empty, *anātmataḥ* as devoid of self |
| *samudayam* — origin | *hetutaḥ* as cause, *samudayataḥ* as arising, *prabhavataḥ* as production, *pratyayataḥ* as Condition |
| *nirodham* — cessation | *nirodhataḥ* as cessation, *śāntataḥ* as peaceful, *praṇītataḥ* as excellent, *niḥsaraṇataḥ* as escape |
| *mārgam* — Path | *mārgataḥ* as Path, *nyāyataḥ* as right method, *pratipattitaḥ* as practice, *nairyāṇikataḥ* as leading out |

The model uses *AspectOf* with the Truth first. The four
row tests specify exactly which aspects belong to each Truth.
The grammar derives the count and range for both stages.
The prose identifies the shared Support, then differentiates
the two stages by degree of development. The three degrees
of Heat come from the printed supplement in the paired study.

```nltk-sem
origin : ArisesFrom(heat,cultivated)
heat_description : (Range(heat,truths) & AspectCount(heat,sixteen))
transition : ArisesFrom(summits,heat)
summit_description : (Range(summits,truths) & AspectCount(summits,sixteen))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ArisesFrom(heat,cultivated) & Range(heat,truths) & AspectCount(heat,sixteen) & ArisesFrom(summits,heat) & Range(summits,truths) & AspectCount(summits,sixteen))
# THEORY fire
# EXPECT fire T
(Foretells(heat,pathfire) & Burns(pathfire,afflictions))
# THEORY support
# EXPECT support T
(TakesSupport(heat,truths) & TakesSupport(summits,truths))
# THEORY suffering
# EXPECT suffering T
all x.(AspectOf(duhkha,x) <-> ((x = impermanence) | (x = suffering) | (x = emptiness) | (x = nonself)))
# THEORY origin
# EXPECT origin T
all x.(AspectOf(samudaya,x) <-> ((x = cause) | (x = arising) | (x = production) | (x = condition)))
# THEORY cessation
# EXPECT cessation T
all x.(AspectOf(nirodha,x) <-> ((x = cessation) | (x = peace) | (x = excellence) | (x = escape)))
# THEORY path
# EXPECT path T
all x.(AspectOf(marga,x) <-> ((x = path) | (x = rightmethod) | (x = practice) | (x = leadingout)))
# THEORY degrees
# EXPECT degrees T
(Develops(heat,weak,medium) & Develops(heat,medium,strong))
# THEORY development
# EXPECT development T
(MoreDeveloped(summits,heat) & -(summits = heat))
# THEORY alternatives
# EXPECT alternatives T
(PossibleFrom(summits,falling) & PossibleFrom(summits,passing))
# THEORY irreversible
# EXPECT irreversible F
-PossibleFrom(summits,falling)
```

```nltk-valuation
heat => heat
cultivated => cultivated
truths => truths
sixteen => sixteen
summits => summits
pathfire => pathfire
afflictions => afflictions
duhkha => duhkha
samudaya => samudaya
nirodha => nirodha
marga => marga
impermanence => impermanence
suffering => suffering
emptiness => emptiness
nonself => nonself
cause => cause
arising => arising
production => production
condition => condition
cessation => cessation
peace => peace
excellence => excellence
escape => escape
path => path
rightmethod => rightmethod
practice => practice
leadingout => leadingout
weak => weak
medium => medium
strong => strong
falling => falling
passing => passing
ArisesFrom => {(heat,cultivated),(summits,heat)}
Range => {(heat,truths),(summits,truths)}
AspectCount => {(heat,sixteen),(summits,sixteen)}
Foretells => {(heat,pathfire)}
Burns => {(pathfire,afflictions)}
TakesSupport => {(heat,truths),(summits,truths)}
AspectOf => {(duhkha,impermanence),(duhkha,suffering),(duhkha,emptiness),(duhkha,nonself),(samudaya,cause),(samudaya,arising),(samudaya,production),(samudaya,condition),(nirodha,cessation),(nirodha,peace),(nirodha,excellence),(nirodha,escape),(marga,path),(marga,rightmethod),(marga,practice),(marga,leadingout)}
Develops => {(heat,weak,medium),(heat,medium,strong)}
MoreDeveloped => {(summits,heat)}
PossibleFrom => {(summits,falling),(summits,passing)}
```

The sixteen entries represent the enumeration given here.
The question of how the aspects differ in substance belongs
to the later discussion in Jñāna. The two alternatives at
the Summits are possibilities. Neither is asserted to have
occurred to this practitioner.

## 9. Interpretive Note

In 6.16 the practitioner gathered body, feeling, Consciousness
and dharmas and discerned them under four aspects. Here the
first object is suffering itself. The other three Truths open
three further inquiries. What gives rise to suffering? What is
its cessation? What leads out? The sixteen arise by following
each inquiry in its own terms. The first four remain recognizable
inside the larger examination.

## 10. OWL++ Seed

```text
Class: PreparatoryWholesomeRoot
Class: Heat
    SubClassOf: PreparatoryWholesomeRoot
Class: Summit
    SubClassOf: PreparatoryWholesomeRoot
Class: CognitiveField
Class: FourTruthField
    SubClassOf: CognitiveField
Class: CognitiveSupport
Class: FourTruthSupport
    SubClassOf: CognitiveSupport
Class: AspectStructure
Class: SixteenAspectStructure
    SubClassOf: AspectStructure
Class: NoblePathFire
Class: AfflictiveFuel

ObjectProperty: arisesFrom
    Domain: PreparatoryWholesomeRoot

ObjectProperty: hasCognitiveField
    Domain: PreparatoryWholesomeRoot
    Range: CognitiveField

ObjectProperty: takesSupport
    Domain: PreparatoryWholesomeRoot
    Range: CognitiveSupport

ObjectProperty: hasAspectStructure
    Domain: PreparatoryWholesomeRoot
    Range: AspectStructure

ObjectProperty: moreDevelopedThan
    Domain: PreparatoryWholesomeRoot
    Range: PreparatoryWholesomeRoot

Assertion: Heat foretells NoblePathFire
Assertion: NoblePathFire burns AfflictiveFuel
Assertion: Heat arisesFrom CultivatedDharmaEstablishment
Assertion: Heat hasCognitiveField FourTruthField
Assertion: Heat takesSupport FourTruthSupport
Assertion: Heat hasAspectStructure SixteenAspectStructure
Assertion: Summit arisesFrom Heat
Assertion: Summit hasCognitiveField FourTruthField
Assertion: Summit takesSupport FourTruthSupport
Assertion: Summit hasAspectStructure SixteenAspectStructure
Assertion: Summit moreDevelopedThan Heat

Constraint: Summit mayFallAway
Constraint: Summit mayPassBeyond

View: HeatAndSummit
    Preserves: Genesis, TruthField, CognitiveSupport,
               AspectStructure, Development, Reversibility,
               SourceProvenance
```

Heat and the Summits share their Support and aspects. The Summits mark a further degree of development.
