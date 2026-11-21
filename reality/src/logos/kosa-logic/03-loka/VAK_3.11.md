# VAK_3.11 — Continuity and the Failure of the Reflection Analogy

## 1. Sanskrit (Devanāgarī)

```sanskrit
व्रीहिसन्तानसाधर्म्यादविच्छिन्नभवोद्भवः ।
प्रतिबिम्बमसिद्धत्वादसाम्याच्चानिदर्शनम् ॥ ३.११ ॥
```

## 2. Sanskrit (IAST)

```text
vrīhisantānasādharmyād avicchinnabhavodbhavaḥ /
pratibimbam asiddhatvād asāmyāc cānidarśanam // 3.11 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| vrīhi | masculine noun in compound | rice; the generative rice-series |
| santāna | masculine noun in compound | continuity; serial continuum |
| sādharmyāt | ablative singular of sādharmya | because of relevant similarity |
| avicchinna | adjective in compound | uninterrupted; not severed |
| bhava | masculine noun in compound | existence; becoming |
| udbhavaḥ | nominative masculine singular | arising; origination |
| pratibimbam | nominative neuter singular | reflected image |
| asiddhatvāt | ablative singular abstract noun | because of being unestablished |
| asāmyāt | ablative singular | because of dissimilarity |
| anidarśanam | nominative neuter singular | not a probative example |

The two ablatives in the second half state independent defects: reflection is
not established in the manner required, and—even if provisionally granted—it
lacks the relevant similarity.

**Grammar tokens.** Sandhi is opened in verse order, while compounds remain single tokens. `cānidarśanam` is normalized as `ca anidarśanam`. The Sanskrit witness above remains unchanged.

```text
# tokens: vrīhi-santāna-sādharmyāt avicchinna-bhavodbhavaḥ pratibimbam asiddhatvāt asāmyāt ca anidarśanam
```

## 4. Grammar

The first half states uninterrupted arising of existence and gives its reason in an ablative compound: similarity to a rice-continuity. The Bhāṣya identifies the relevant similarity as the appearance of members of a serial continuity elsewhere without a break. It applies the comparison to sentient continuity; the verse does not say that a sentient being is biologically rice.

The second half says the reflected image is not a probative example, giving two ablative reasons: it is unestablished and dissimilar. These are distinct lines of response. The Bhāṣya first disputes that a reflection is established as another independently arisen dharma. It then argues that, even if this were granted, a reflection is dissimilar in its continuity and causes. An opponent had offered it as an example of discontinuous arising.

The feature grammar follows verse order. `CASE=abl` marks the three reason expressions; nominative neuter agreement connects the reflection and the negative example-predicate. `SUPPLIED=prose` records the sentient application and the specific defects supplied by the Bhāṣya. `SEM` combines the stated judgments and their reasons, while the resulting conjunction does not claim to formalize “because” or to prove the analogy.

```nltk-fcfg
% start S
# tokens: vrīhi-santāna-sādharmyāt avicchinna-bhavodbhavaḥ pratibimbam asiddhatvāt asāmyāt ca anidarśanam
S[SEM=<(?positive & ?counterexample)>] -> POSITIVE[SEM=?positive] COUNTEREXAMPLE[SEM=?counterexample]
POSITIVE[SUPPLIED=prose, SEM=<(?similarity(sentient_continuity) & ?arising(sentient_continuity))>] -> SIMILARITY[CASE=abl, SEM=?similarity] ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=?arising]
SIMILARITY[CASE=abl, SEM=<\x.SimilarToRiceContinuity(x)>] -> 'vrīhi-santāna-sādharmyāt'
ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.UninterruptedArising(x)>] -> 'avicchinna-bhavodbhavaḥ'
COUNTEREXAMPLE[SUPPLIED=prose, SEM=<(?unestablished(?image) & ?dissimilar(?image) & ?invalid(?image))>] -> IMAGE[CASE=nom, NUM=sg, GENDER=neut, SEM=?image] UNESTABLISHED[CASE=abl, SEM=?unestablished] DISSIMILAR[CASE=abl, SEM=?dissimilar] AND INVALID[CASE=nom, NUM=sg, GENDER=neut, SEM=?invalid]
IMAGE[CASE=nom, NUM=sg, GENDER=neut, SEM=<reflection>] -> 'pratibimbam'
UNESTABLISHED[CASE=abl, SEM=<\x.UnestablishedIndependentArising(x)>] -> 'asiddhatvāt'
DISSIMILAR[CASE=abl, SEM=<\x.DissimilarAsExample(x)>] -> 'asāmyāt'
AND -> 'ca'
INVALID[CASE=nom, NUM=sg, GENDER=neut, SEM=<\x.NotProbativeExample(x)>] -> 'anidarśanam'
```

```nltk-dep
'avicchinna-bhavodbhavaḥ' -> 'vrīhi-santāna-sādharmyāt' | 'pratibimbam'
'pratibimbam' -> 'asiddhatvāt' | 'asāmyāt' | 'anidarśanam'
'asāmyāt' -> 'ca'
```

**Feature chart checkpoints.** `POSITIVE` spans [0, 2), `COUNTEREXAMPLE` [2, 7), and the root [0, 7). The reflection and its predicate agree in the stated grammar. The dependency block records a proposed analysis and token coverage, not a second semantic derivation. The grammar treats the distinct reasons as predicates; it does not establish either defect by parsing.

## 5. Translation

### Literal Translation
> Because of similarity to the continuity of rice, the arising of existence
> is uninterrupted. A reflected image is not a valid example, because it is
> unestablished and dissimilar.

### Bhāṣya-informed study translation

> Because arising in existence is similar to the continuity of rice, it is
> uninterrupted. A reflection is not an example, because it is unestablished
> and dissimilar.

## 6. Philosophical Translation

> The World System requires an unsevered generative series. A successor
> existence arises as one member of a rice-series conditions another. A
> reflection cannot model the process, because it is
> neither established as an independently generated successor nor related to
> its source as a member of one serial continuum.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| yukti | reasoning | first proof-standard announced in VAK 3.10 and exercised here |
| vrīhi-santāna | continuity of rice | accepted model of generative succession |
| santāna | serial continuity | conditioned succession within one generative series |
| sādharmya | relevant similarity | shared feature supporting the inference |
| santānavartin | belonging to a continuity | Bhāṣya term for dharmas occurring within one series |
| avicchinna | uninterrupted | excludes an absolute break in arising |
| bhavodbhava | arising of existence | production of a subsequent phase of becoming |
| pratibimba | reflected image | opponent's proposed model of discontinuous appearance |
| asiddhatva | unestablishedness | failure to prove a reflection to be a separately arisen dharma |
| asāmya | dissimilarity | absence of the causal and serial likeness required by the inference |
| anidarśana | invalid example | an instance unable to establish the proposed conclusion |
| dharmāntara | distinct dharma | ontological status claimed, but not established, for reflection |
| sāmagrī | causal complex | conjunction through whose efficacy the reflected appearance occurs |
| śaktibheda | differentiation of powers | Bhāṣya caution concerning the diverse capacities of dharmas |
| asantāna | not of the same continuity | defect of reflection relative to its original |

The working Bhāṣya witness has typographical irregularities including
`sādharmvād`. Its argument is recoverable, but the witness is not treated as a
critical edition.

## 8. Logical Determination

**Reading the verse formula.** The sentient continuity is taken to be relevantly similar to the rice-continuity and its arising to be uninterrupted. Reflection's independent arising is unestablished, it is dissimilar as an example, and it is not probative for the opponent's case. The Bhāṣya supplies the sentient application and explains what is unestablished and what makes the cases dissimilar.

```nltk-sem
similarity : \x.SimilarToRiceContinuity(x)
uninterrupted : \x.UninterruptedArising(x)
reflection_defects : UnestablishedIndependentArising(reflection) & DissimilarAsExample(reflection)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SimilarToRiceContinuity(sentient_continuity) & UninterruptedArising(sentient_continuity)) & (UnestablishedIndependentArising(reflection) & DissimilarAsExample(reflection) & NotProbativeExample(reflection))

# THEORY bhashya_serial_contrast
# EXPECT bhashya_serial_contrast T
CoexistsWith(reflection,original) & -SameContinuity(reflection,original) & SuccessorOf(rebirth_phase,death_phase)

# THEORY bhashya_two_causes
# EXPECT bhashya_two_causes T
DependsOn(reflection,original) & DependsOn(reflection,mirror)

# THEORY rejected_reflection_as_same_series_successor
# EXPECT rejected_reflection_as_same_series_successor F
SameContinuity(reflection,original) & CoexistsWith(reflection,original)

# THEORY unestablished_is_not_disproved
# EXPECT unestablished_is_not_disproved T
UnestablishedIndependentArising(reflection) & -EstablishedIndependentArising(reflection)
```

```nltk-valuation
sentient_continuity => sentient_series
reflection => reflected_image
original => original_image
mirror => reflecting_surface
death_phase => death_event
rebirth_phase => rebirth_event
SimilarToRiceContinuity => {sentient_series}
UninterruptedArising => {sentient_series}
UnestablishedIndependentArising => {reflected_image}
DissimilarAsExample => {reflected_image}
NotProbativeExample => {reflected_image}
CoexistsWith => {(reflected_image,original_image)}
SameContinuity => {}
SuccessorOf => {(rebirth_event,death_event)}
DependsOn => {(reflected_image,original_image),(reflected_image,reflecting_surface)}
EstablishedIndependentArising => {}
```

**What the checks say.** The model records the verse's two judgments and selected features of the Bhāṣya's comparison: reflection coexists with its original and depends on the original and mirror, whereas rebirth follows death. `UnestablishedIndependentArising` represents a claim about what has not been established; it does **not** mean that the independent arising has been disproved. The final check records the absence of an establishment claim in this model, not a demonstration of nonexistence.

The rice similarity and uninterrupted arising are stipulated as separate predicates. Their conjunction does not prove that the analogy warrants the conclusion. Likewise, rejecting the reflection example does not alone prove intermediate existence: the Bhāṣya presents both the positive analogy and the response to the counterexample as its reasoning, and concludes that the intermediate phase exists. The model tests this reconstruction; it cannot settle the contested metaphysics.

The Bhāṣya's second refusal is explicitly conditional: **even if** independent reflected arising were established, the reflection would still be dissimilar in the relevant serial and causal respects. The valuation records the dissimilarity, not a formal derivation of that conditional argument. Its optical discussion and damaged final example remain in the paired Bhāṣya study. The proof from authoritative teaching begins in 3.12.

## 9. Interpretive Note

**Translation note.** The application to a sentient continuity and the detailed defects of the
reflection example are Bhāṣya determinations.

VAK 3.11 is a compact specification of generative continuity. The World System
does not permit an unexplained jump between disconnected embodiments. It
executes a lawful successor relation among configurations:

```text
discontinuous apparition
    rejected as unproved

santāna
    serial causal mediation
```

This is Transcendental Technē in the project's sense. The subtle transition
process hidden from ordinary Agents is now constrained by a testable formal
requirement: a later station must be generated within a continuity, not merely
displayed as though in a mirror.

The contrast also clarifies the difference between representation and
generation. A reflection can present the look of a source elsewhere while
remaining dependent upon a simultaneous source and another support. A new
embodied Cognition-station, by contrast, must be the successor produced by
the operative continuity after the former station has ended.

```text
reflection
    simultaneous presentation through a supporting complex

rebirth
    diachronic production of a successor configuration
```

Rudra's work is therefore not cosmetic image-manipulation. In our project
language, withdrawal and renewed embodiment concern the generative law of the
continuity itself. Yet the Kārikā supplies no free Rudra-operator: its explicit
principles are `santāna`, uninterrupted arising, and the rational rejection of
an inadequate causal model.

The dinner joke now acquires its exact limit. The steak's decomposition shows
that no configuration secures its own persistence; but mere corruption does
not explain the successor-series. VAK 3.11 adds the stronger determination:
transformation must be articulated through lawful continuity among successive
dharmas.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_11 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:exercises organon:Yukti ;
    vak:establishes loka:UninterruptedBhavaArising ;
    vak:rejects loka:ReflectionCountermodel .

loka:RiceContinuity a organon:GenerativeSeries ;
    organon:exemplifies organon:SerialCausalSuccession .

loka:SentientContinuity a organon:Santana ;
    organon:sharesRelevantStructureWith loka:RiceContinuity ;
    organon:hasTransitionPhase loka:IntermediateExistence .

loka:ReflectionCountermodel a organon:RejectedExample ;
    organon:hasDefect organon:UnestablishedIndependentArising,
        organon:DifferentContinuity,
        organon:CoexistenceWithSource,
        organon:DifferentCausalStructure ;
    organon:cannotEstablish loka:DiscontinuousRebirth .

loka:UninterruptedBhavaArising a organon:TransitionConstraint ;
    organon:requires organon:SerialCausalSuccession ;
    organon:excludes loka:DiscontinuousApparition .
```
