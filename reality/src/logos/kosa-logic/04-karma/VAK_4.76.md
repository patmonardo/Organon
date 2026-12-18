# VAK_4.76 — Division, Injury, and Afflicted Discourse

## 1. Sanskrit (Devanāgarī)

```sanskrit
पैशुन्यं क्लिष्टचित्तस्य वचनं परभेदने ।
पारुष्यमप्रियं सर्वं क्लिष्टं भिन्नप्रलापिता ॥ ४.७६ ॥
```

## 2. Sanskrit (IAST)

```iast
paiśunyaṃ kliṣṭacittasya vacanaṃ parabhedane /
pāruṣyamapriyaṃ sarvaṃ kliṣṭaṃ bhinna pralāpitā // 4.76 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `paiśunyam` | nominative neuter singular | divisive speech |
| `kliṣṭa-cittasya` | genitive masculine singular compound | of one whose Consciousness is afflicted |
| `vacanam` | nominative neuter singular | utterance; speech |
| `para-bhedane` | locative neuter singular | for the division of others |
| `pāruṣyam` | nominative neuter singular | harsh or injurious speech |
| `apriyam` | nominative neuter singular | disagreeable; unwelcome; painful |
| `sarvam` | nominative neuter singular | all; the whole field |
| `kliṣṭam` | nominative neuter singular | afflicted; ethically contaminated |
| `bhinna-pralāpitā` | nominative feminine singular abstract | the condition of disordered or frivolous afflicted speech |

**Three further verbal courses**

The verse completes the formal definitions of the four verbal unwholesome
courses begun with false speech in VAK 4.74:

```text
mṛṣāvāda             false speech
paiśunya              divisive speech
pāruṣya               harsh speech
saṃbhinnapralāpa      disordered or frivolous afflicted speech
```

The Kārikā's `bhinna-pralāpitā` names the condition corresponding to the more
usual course-name `saṃbhinnapralāpa`.

```text
# tokens: paiśunyam kliṣṭa-cittasya vacanam para-bhedane pāruṣyam apriyam sarvam kliṣṭam bhinna-pralāpitā
```

## 4. Grammar

**Divisive speech**

```text
kliṣṭa-cittasya
    para-bhedane
    vacanam
        paiśunyam [bhavati]
```

> Divisive speech is the utterance of one whose Consciousness is afflicted, directed
> toward dividing others.

The genitive supplies the speaker's afflictive condition; the locative gives
the practical end toward which the utterance is directed.

**Harsh speech**

```text
[kliṣṭa-cittasya vacanam]
    apriyam
        pāruṣyam [bhavati]
```

> Harsh speech is disagreeable speech arising from afflicted Consciousness.

The Bhāṣya carries `kliṣṭacittasya`, `vacanam`, and the previously established
conditions `arthābhijña` and `abhrānti` into this compressed definition.

**Disordered or frivolous afflicted speech**

```text
sarvam kliṣṭam [vacanam]
    bhinna-pralāpitā [bhavati]
```

> All afflicted speech is the condition of disordered or frivolous speech.

The Bhāṣya defines the course broadly here as all afflicted utterance. An
alternative residual definition begins in VAK 4.77.

Carry the afflicted speaker into the definition of harsh speech. The Bhāṣya also
restores understanding and correct address in the first two clauses. The
quantifier *sarvam* gives the last clause its breadth.

```nltk-fcfg
% start S
# tokens: paiśunyam kliṣṭa-cittasya vacanam para-bhedane pāruṣyam apriyam sarvam kliṣṭam bhinna-pralāpitā
S[SEM=<(?division & ?harsh & ?broad)>] -> DIVISION[SEM=?division, AFFLICTION=?ref_affliction] HARSH[SEM=?harsh, AFFLICTION=?ref_affliction] BROAD[SEM=?broad]
DIVISION[SEM=<(Requires(?divisive,?affliction) & AimsAt(?divisive,?estrangement))>, AFFLICTION=?affliction] -> DIVISIVE[CASE=nom, NUM=sg, SEM=?divisive] SPEAKER[CASE=gen, NUM=sg, SEM=?affliction] UTTERANCE[CASE=nom, NUM=sg] END[CASE=loc, NUM=sg, SEM=?estrangement]
DIVISIVE[CASE=nom, NUM=sg, SEM=<divisive>] -> 'paiśunyam'
SPEAKER[CASE=gen, NUM=sg, SEM=<affliction>] -> 'kliṣṭa-cittasya'
UTTERANCE[CASE=nom, NUM=sg] -> 'vacanam'
END[CASE=loc, NUM=sg, SEM=<estrangement>] -> 'para-bhedane'
HARSH[SEM=<(Requires(?harsh,?affliction) & Requires(?harsh,?disagreeable))>, AFFLICTION=?affliction] -> HARSHNESS[CASE=nom, NUM=sg, SEM=?harsh] QUALITY[CASE=nom, NUM=sg, SEM=?disagreeable]
HARSHNESS[CASE=nom, NUM=sg, SEM=<harsh>] -> 'pāruṣyam'
QUALITY[CASE=nom, NUM=sg, SEM=<disagreeable>] -> 'apriyam'
BROAD[SEM=<(all x.(AfflictedSpeech(x) -> Disordered(x)))>] -> ALL[CASE=nom, NUM=sg] AFFLICTED[CASE=nom, NUM=sg] DISORDER[CASE=nom, NUM=sg]
ALL[CASE=nom, NUM=sg] -> 'sarvam'
AFFLICTED[CASE=nom, NUM=sg] -> 'kliṣṭam'
DISORDER[CASE=nom, NUM=sg] -> 'bhinna-pralāpitā'
```

```nltk-dep
'paiśunyam' -> 'kliṣṭa-cittasya' | 'vacanam' | 'para-bhedane' | 'pāruṣyam' | 'bhinna-pralāpitā'
'pāruṣyam' -> 'apriyam'
'bhinna-pralāpitā' -> 'sarvam' | 'kliṣṭam'
```

## 5. Translation

### Literal Translation
> Divisive speech is the utterance of one whose Consciousness is afflicted,
> directed toward dividing others. Harsh speech is disagreeable speech.
> Every afflicted [statement] is the condition of disordered discourse.

### Bhāṣya-informed study translation

> Divisive speech is the utterance of one whose Consciousness is afflicted,
> directed toward dividing others. Harsh speech is disagreeable speech. All
> afflicted speech is disordered discourse.

## 6. Philosophical Translation

> Divisive speech is the utterance of one whose Consciousness is afflicted, directed toward dividing others. Harsh speech is disagreeable speech. All afflicted speech is disordered discourse.

## 7. Technical Vocabulary

**`Paiśunya` — divisive speech**

Speech practically directed toward breaking a relation among others. The
Bhāṣya adds `aprīti`, estrangement or lack of affection, as the effect it aims
to produce.

**`Kliṣṭacitta` — afflicted Consciousness**

Consciousness operating under an unwholesome root or afflictive determination. The
term marks the ethical generation of speech; it should not be converted into
a diagnosis of an enduring psychological substance.

**`Parabhedana` — division of others**

Producing rupture within an existing interpersonal relation. Merely conveying
unfavorable information is not the complete definition; the speech is ordered
toward division.

**`Arthābhijña` and `abhrānti` carried forward**

The Bhāṣya states that the hearer must understand the Meaning and that there
must be no mistake concerning the intended person. These completion-conditions
from false speech govern both divisive and harsh speech here. The earlier
question of actual understanding versus capacity to understand remains open.

**`Pāruṣya` — harsh speech**

Afflicted `apriya-vacana`: disagreeable, painful, or injurious address reaching
the person intended. Recipient dislike alone is too broad; the Bhāṣya combines
the disagreeable character with afflicted generation, comprehension, and
correct targeting.

**`Saṃbhinnapralāpa` — disordered or frivolous afflicted speech**

A deliberately cautious translation. Here the category is defined by
afflicted speech broadly; examples and the alternative residual account begin
in the succeeding discussion.

## 8. Logical Determination

**Completion-conditions carried through verbal action**

```text
afflicted generation
    + Meaning-bearing utterance
    + recipient comprehension
    + non-mistaken recipient relation
    + determinate practical function
        = completed verbal course
```

The exact practical function differentiates the courses.

**Four verbal course types**

```text
FALSE SPEECH
    speaker-recognition ↔ asserted Meaning
    corrupted through deliberate divergence

DIVISIVE SPEECH
    person ↔ person relation
    targeted for rupture

HARSH SPEECH
    speaker ↔ intended recipient relation
    realized as afflicted painful address

DISORDERED / FRIVOLOUS AFFLICTED SPEECH
    all afflicted utterance under the broad definition
```

**Broad definition of `saṃbhinnapralāpa`**

```text
all afflicted utterance
    → saṃbhinnapralāpa
```

The alternative residual definition is introduced in VAK 4.77, outside the
present source unit.

Use an afflicted insult addressed to its intended hearer and understood. The broad
reading allows both predicates of this one utterance. IV.77 reports a narrower
reading.

```nltk-sem
division : Requires(divisive,affliction) & AimsAt(divisive,estrangement)
harsh : Requires(harsh,affliction) & Requires(harsh,disagreeable)
broad : all x.(AfflictedSpeech(x) -> Disordered(x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Requires(divisive,affliction) & AimsAt(divisive,estrangement)) & (Requires(harsh,affliction) & Requires(harsh,disagreeable)) & (all x.(AfflictedSpeech(x) -> Disordered(x)))

# THEORY inherited_conditions
# EXPECT inherited_conditions T
all x.((Harsh(x) | Divisive(x)) -> (AfflictedSpeech(x) & Understood(x) & Intended(x)))

# THEORY overlap
# EXPECT overlap T
Understood(insult) & Intended(insult) & Harsh(insult) & Disordered(insult)

# THEORY exclusive
# EXPECT exclusive F
all x.(Harsh(x) -> -Disordered(x))
```

```nltk-valuation
divisive => divisive_d
affliction => affliction_d
estrangement => estrangement_d
harsh => harsh_d
disagreeable => disagreeable_d
insult => insult_d
Requires => {(divisive_d,affliction_d), (harsh_d,affliction_d), (harsh_d,disagreeable_d)}
AimsAt => {(divisive_d,estrangement_d)}
rumor => rumor_d
AfflictedSpeech => {insult_d, rumor_d}
Understood => {insult_d, rumor_d}
Intended => {insult_d, rumor_d}
Harsh => {insult_d}
Divisive => {rumor_d}
Disordered => {insult_d, rumor_d}
```

## 9. Interpretive Note

**Translation note.** The aimed estrangement, inherited comprehension and non-
mistake conditions, the definition of the fourth course as all afflicted
speech are supplied by the Bhāṣya. The Bhāṣya specifies that divisive speech
aims to produce estrangement and carries forward the conditions that the
recipient understand the Meaning and that the intended person not be mistaken.
Those conditions also govern harsh speech, which is afflicted, disagreeable
address understood by the person actually intended. Here the fourth course is
defined broadly as all afflicted utterance; the alternative residual
definition begins in VAK 4.77.

**Speech acts upon relations**

The verbal courses cannot be classified through propositional truth alone.
Speech can make another understand falsely, transform affection into
estrangement, address another painfully, or sustain an afflicted practical
orientation even while remaining intelligible.

```text
rooted intention
    → Meaning-bearing manifestation
    → recipient comprehension
    → relational or practical effect
    → karmic determination
```

**Meaningful speech can still be disordered**

The fourth course concerns the ethical order of discourse, not merely its
syntax or semantic intelligibility. Because the verse defines it as all
afflicted utterance, semantic coherence alone does not exclude a statement
from `saṃbhinnapralāpa`.

**Avoiding a modern mechanical equivalence**

Context-free verbosity, irrelevant continuation, or semantic drift may offer
modern analogies for disordered discourse, but the ancient category must not
be identified with technical output defects. The source definition here is
ethical and broad: all afflicted speech falls within the fourth course.

This is the project's interpretive synthesis. The definitions, inherited
completion-conditions, and broad fourth-course classification belong to the
Bhāṣya; the four-relations model of verbal Practical Form is the project
synthesis.

**Former Philosophical Translation.**
> Speech becomes karmically determinate through the practical relation it
> realizes. It may corrupt the speaker's relation to Meaning through
> falsehood, rupture relations among others through division, reach an
> intended person as afflicted painful address, or fall under the broad
> fourth course simply as afflicted utterance. Semantic coherence alone does
> not establish the ethical status of discourse.

The four verbal course types are related but not reducible to one another;
the broad fourth course may overlap the first three.

## 10. OWL++ Seed

```text
Class: VerbalUnwholesomeKarmicCourse
Class: FalseSpeech
Class: DivisiveSpeech
Class: HarshSpeech
Class: DisorderedAfflictedSpeech
Class: AfflictedConsciousness
Class: AfflictedSpeech
Class: RecipientUnderstanding
Class: NonMistakenRecipientRelation
Class: RelationalRupture
Class: PainfulAddress

ObjectProperty: generatedFrom
ObjectProperty: understoodBy
ObjectProperty: correctlyTargets
ObjectProperty: aimsAt
ObjectProperty: produces

FalseSpeech SubClassOf VerbalUnwholesomeKarmicCourse
DivisiveSpeech SubClassOf VerbalUnwholesomeKarmicCourse
HarshSpeech SubClassOf VerbalUnwholesomeKarmicCourse
DisorderedAfflictedSpeech SubClassOf VerbalUnwholesomeKarmicCourse

Rule: ConstitutiveConditionsOfDivisiveSpeech
    AfflictedConsciousness(?c)
    and generatedFrom(?utterance, ?c)
    and understoodBy(?utterance, ?recipient)
    and correctlyTargets(?utterance, ?relation)
    and aimsAt(?utterance, RelationalRupture)
    -> DivisiveSpeech(?utterance)

Rule: ConstitutiveConditionsOfHarshSpeech
    AfflictedConsciousness(?c)
    and generatedFrom(?utterance, ?c)
    and understoodBy(?utterance, ?recipient)
    and correctlyTargets(?utterance, ?recipient)
    and produces(?utterance, PainfulAddress)
    -> HarshSpeech(?utterance)

Rule: BroadDisorderedSpeechDefinition
    AfflictedSpeech(?utterance)
    -> DisorderedAfflictedSpeech(?utterance)

Constraint: SemanticCoherenceDoesNotGuaranteeWholesomeSpeech
    intelligible or grammatically coherent expression
    does not by itself exclude
    DisorderedAfflictedSpeech

```
