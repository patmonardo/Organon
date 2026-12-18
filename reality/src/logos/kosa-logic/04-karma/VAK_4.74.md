# VAK_4.74 — Governed Relation and Semantic Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
अगम्यगमनं काममिथ्याचारश्चतुर्विधः ।
अन्यथासंज्ञिनो वाक्यमर्थाभिज्ञे मृषावचः ॥ ४.७४ ॥
```

## 2. Sanskrit (IAST)

```iast
agamyagamanaṃ kāmamithyācāraścaturvidhaḥ /
anyathāsaṃjñino vākyamarthābhijñe mṛṣāvacaḥ // 4.74 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `a-gamya-gamanam` | nominative neuter singular compound | going where or to whom one should not sexually approach |
| `kāma-mithyā-ācāraḥ` | nominative masculine singular compound | wrong conduct in the sexual domain |
| `catur-vidhaḥ` | nominative masculine singular | fourfold |
| `anyathā-saṃjñinaḥ` | genitive masculine singular | of one whose recognition is otherwise |
| `vākyam` | nominative neuter singular | statement; Meaning-bearing utterance |
| `artha-abhijñe` | locative masculine singular | in relation to one who understands the Meaning |
| `mṛṣā-vacaḥ` | nominative neuter singular compound | false speech |

**`Agamya` is relational**

The privative compound does not describe intrinsic impurity in a person. It
marks an approach rendered impermissible by the relation, bodily mode, place,
or time specified in the Bhāṣya.

**Recognition, statement, and understanding**

The false-speech definition coordinates three terms:

```text
speaker's saṃjñā
speaker's vākya
hearer's arthābhijñā
```

Sound production alone does not satisfy this syntax of completion.

```text
# tokens: a-gamya-gamanam kāma-mithyā-ācāraḥ catur-vidhaḥ anyathā-saṃjñinaḥ vākyam artha-abhijñe mṛṣā-vacaḥ
```

## 4. Grammar

**Sexual misconduct**

```text
agamya-gamanam
    kāma-mithyā-ācāraḥ [bhavati]

saḥ
    catur-vidhaḥ [bhavati]
```

> Going where one should not approach is sexual misconduct; it is fourfold.

The neuter definition is predicated of the masculine course-name. The Bhāṣya
expands `caturvidhaḥ` into four dimensions of impermissibility.

**False speech**

```text
anyathā-saṃjñinaḥ
    vākyam
    artha-abhijñe
        mṛṣā-vacaḥ [bhavati]
```

> The statement of one whose recognition is otherwise, when addressed to one
> who understands its Meaning, is false speech.

The genitive qualifies the speaker through the divergence between inward
recognition and statement. The locative gives the recipient-side condition:
the hearer understands the Meaning asserted.

In the second definition ask whose recognition and to whom the statement is made.
The genitive attaches to the speaker. The locative supplies the hearer. *Anyathā*
marks a difference between recognition and statement.

```nltk-fcfg
% start S
# tokens: a-gamya-gamanam kāma-mithyā-ācāraḥ catur-vidhaḥ anyathā-saṃjñinaḥ vākyam artha-abhijñe mṛṣā-vacaḥ
S[SEM=<(?four & ?speech)>] -> FOUR[SEM=?four] SPEECH[SEM=?speech]
FOUR[SEM=<(Approach(?misconduct,?forbidden) & Count(?misconduct,?four))>] -> APPROACH[CASE=nom, NUM=sg, SEM=?forbidden] COURSE[CASE=nom, NUM=sg, SEM=?misconduct] KINDS[CASE=nom, NUM=sg, SEM=?four]
APPROACH[CASE=nom, NUM=sg, SEM=<forbidden>] -> 'a-gamya-gamanam'
COURSE[CASE=nom, NUM=sg, SEM=<misconduct>] -> 'kāma-mithyā-ācāraḥ'
KINDS[CASE=nom, NUM=sg, SEM=<four>] -> 'catur-vidhaḥ'
SPEECH[SEM=<(FormOf(?false_speech,?statement) & SpeakerCondition(?false_speech,?divergent_recognition) & HearerCondition(?false_speech,?comprehension))>] -> SPEAKER[CASE=gen, NUM=sg, RECOGNITION=?divergent_recognition] STATEMENT[CASE=nom, NUM=sg, SEM=?statement] HEARER[CASE=loc, NUM=sg, CONDITION=?comprehension] FALSEHOOD[CASE=nom, NUM=sg, SEM=?false_speech]
SPEAKER[CASE=gen, NUM=sg, RECOGNITION=<divergent_recognition>] -> 'anyathā-saṃjñinaḥ'
STATEMENT[CASE=nom, NUM=sg, SEM=<statement>] -> 'vākyam'
HEARER[CASE=loc, NUM=sg, CONDITION=<comprehension>] -> 'artha-abhijñe'
FALSEHOOD[CASE=nom, NUM=sg, SEM=<false_speech>] -> 'mṛṣā-vacaḥ'
```

```nltk-dep
'catur-vidhaḥ' -> 'a-gamya-gamanam' | 'kāma-mithyā-ācāraḥ' | 'mṛṣā-vacaḥ'
'mṛṣā-vacaḥ' -> 'vākyam'
'vākyam' -> 'anyathā-saṃjñinaḥ' | 'artha-abhijñe'
```

## 5. Translation

### Literal Translation
> Going where one should not approach is sexual misconduct, and it is
> fourfold. The statement of one whose recognition is otherwise, when the
> hearer understands its Meaning, is false speech.

### Bhāṣya-informed study translation

> Sexual misconduct is fourfold approach to what is not to be approached.
> False speech is the statement of one whose recognition is otherwise,
> directed to one capable of understanding its Meaning.

## 6. Philosophical Translation

> Going where one should not approach is sexual misconduct, and it is fourfold. The statement of one whose recognition is otherwise, when the hearer understands its Meaning, is false speech.

## 7. Technical Vocabulary

**`Agamya` — impermissible to approach**

Relationally or circumstantially prohibited within the Bhāṣya's received
disciplinary classification. It should not be translated as though the person
were intrinsically impure or ontologically forbidden.

**`Kāma-mithyācāra` — sexual misconduct**

Wrongly conducted sexual activity. The defect lies in violation of a
governing condition, not in sexuality as such.

**The Bhāṣya's fourfold classification**

```text
agamya
    impermissible person or relation

anaṅga
    impermissible bodily locus

adeśa
    impermissible place

akāla
    impermissible time
```

The prose illustrates these with kinship, protection and partnership norms;
bodily modes; public and sacred places; pregnancy, nursing, and observance.
These examples are a historical doctrinal witness and remain visibly
attributed to the Bhāṣya.

**`Abhrānti` — non-mistaken object relation**

Carried forward from VAK 4.73. If an actual prohibited partner is mistakenly
taken to be one's permitted partner, the Bhāṣya denies the completed course.
For the converse—approaching one person while taking them to be a prohibited
partner—it reports two views: one finds completion through preparation aimed
at a prohibited partner plus enjoyment of the actual Thing (`vastu`);
another finds preparation only, by analogy with killing. Here `vastu`
names the actual Thing involved; VAK 4.71's `adhiṣṭhāna` classifies the
kind of field on which the course operates.

**`Saṃjñā` — recognition**

The speaker's apprehension of the matter. `Anyathāsaṃjñin` recognizes the
matter otherwise than the statement represents it.

**`Vākya` — statement**

A structured, Meaning-bearing utterance. It may consist of many phonetic units
and is not reducible to a single sound considered in isolation.

**`Arthābhijña` — understanding the Meaning**

The recipient who grasps what the statement asserts. Hearing sounds without
understanding their Meaning does not complete false speech under this rule.

**`Mṛṣāvacas` / `mṛṣāvāda` — false speech**

Speech whose asserted Meaning diverges from the speaker's own recognition and
is successfully understood by the recipient.

**`Varṇa` — phonetic unit**

The Bhāṣya asks which unit of a multi-unit statement bears the principal
course. Earlier units are preparation; the final unit at which the hearer
understands, together with `avijñapti`, constitutes completion.

## 8. Logical Determination

**Four-dimensional sexual classification**

```text
sexual activity
    × person or governing relation
    × bodily locus
    × place
    × time
    × object-recognition
        → determinate practical status
```

The same generic bodily activity is not self-classifying. Its karmic identity
depends upon the complete relational context specified by the received
discipline.

**The object-recognition dispute remains open**

```text
actual prohibited basis
    + recognized as permitted
        → no completed course

actual different basis
    + recognized as prohibited
        → view one: completed course
        → view two: preparation only
```

The Bhāṣya reports rather than resolves the second disagreement; the official
study therefore preserves both positions.

**Constitutive conditions of false speech**

```text
speaker recognizes P
    + speaker asserts Q
    + P and Q diverge
    + hearer understands Q
        = completed mṛṣāvāda
```

This distinguishes three cases:

```text
speaker mistakenly believes Q and states Q
    = error, not false speech by this definition

speaker recognizes P and states contrary Q
but hearer does not understand Q
    = not completed false speech;
      classified as disordered speech by the Bhāṣya

speaker recognizes P and states contrary Q
and hearer understands Q
    = completed false speech
```

**The temporal structure of a statement**

```text
earlier phonetic units
    = prayoga

final Meaning-completing unit
    + avijñapti
    = maula karmapatha
```

Semantic production and semantic completion are distinct moments.

Carry the no-error condition of IV.73 into the case of a person who
mistakes another’s spouse for their own. The reverse dispute remains open.

For each utterance compare what the speaker recognizes with what the speaker says.
Then ask whether the hearer understood that very content. The model follows the
actual-understanding case. The Bhāṣya calls the missed utterance disordered
speech. It leaves open the timing of capacity versus actual understanding.

```nltk-sem
four : Approach(misconduct,forbidden) & Count(misconduct,four)
speech : FormOf(false_speech,statement) & SpeakerCondition(false_speech,divergent_recognition) & HearerCondition(false_speech,comprehension)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Approach(misconduct,forbidden) & Count(misconduct,four)) & (FormOf(false_speech,statement) & SpeakerCondition(false_speech,divergent_recognition) & HearerCondition(false_speech,comprehension))

# THEORY inherited_recognition
# EXPECT inherited_recognition T
Requires(misconduct,unmistaken) & -Completes(mistaken_identity,misconduct)

# THEORY divergence
# EXPECT divergence T
all x.(Diverges(x) <-> exists y z.(Recognizes(x,y) & Says(x,z) & -(y = z)))

# THEORY completion
# EXPECT completion T
all x.(Completes(x,false_speech) <-> (Diverges(x) & exists y.(Says(x,y) & Understands(x,y))))

# THEORY missed_meaning
# EXPECT missed_meaning T
Diverges(missed) & -Understands(missed,seen) & Classified(missed,disordered)

# THEORY sincere_error
# EXPECT sincere_error F
Understands(error,seen) & Completes(error,false_speech)

# THEORY speaker_alone
# EXPECT speaker_alone F
all x.(Diverges(x) -> Completes(x,false_speech))
```

```nltk-valuation
misconduct => misconduct_d
unmistaken => unmistaken_d
mistaken_identity => mistaken_identity_d
Requires => {(misconduct_d,unmistaken_d)}
forbidden => forbidden_d
four => four_d
false_speech => false_speech_d
statement => statement_d
divergent_recognition => divergent_recognition_d
comprehension => comprehension_d
received => received_d
unseen => unseen_d
missed => missed_d
error => error_d
seen => seen_d
disordered => disordered_d
Approach => {(misconduct_d,forbidden_d)}
Count => {(misconduct_d,four_d)}
FormOf => {(false_speech_d,statement_d)}
SpeakerCondition => {(false_speech_d,divergent_recognition_d)}
HearerCondition => {(false_speech_d,comprehension_d)}
Recognizes => {(received_d,unseen_d), (missed_d,unseen_d), (error_d,seen_d)}
Says => {(received_d,seen_d), (missed_d,seen_d), (error_d,seen_d)}
Understands => {(received_d,seen_d), (error_d,seen_d)}
Diverges => {received_d, missed_d}
Completes => {(received_d,false_speech_d)}
Classified => {(missed_d,disordered_d)}
```

## 9. Interpretive Note

**Translation note.** The four dimensions, their historically specific cases,
the disputed object-recognition analysis, and the treatment of failed
comprehension belong to the Bhāṣya. The Bhāṣya classifies sexual misconduct by
the person or relation, bodily locus, place, or time, and carries forward the
non-mistake condition. It reports disagreement about cases in which intended
and actual partners do not coincide. False speech is completed when a speaker
asserts a Meaning contrary to their own recognition and the recipient
understands that Meaning. If understanding does not occur, the speech is
classified instead as disordered speech; whether actual understanding or only
capacity is required remains disputed in the commentary.

**Verbal karma is semantic action**

False speech cannot be reconstructed from acoustic output alone. Its complete
form relates:

```text
inward recognition
    → divergent statement
    → recipient comprehension
```

The falsehood lies in what the speaker makes another understand in relation to
what the speaker recognizes. The hearer is therefore not an incidental
external observer but a constitutive pole of the completed speech-act.

**Meaning emerges through the statement**

A multi-unit statement becomes practically effective only when its parts form
an intelligible whole for the recipient. The Bhāṣya's distinction between
preparatory `varṇa` and the completion-bearing final unit prevents the
name-complex of VAK 4.71 from collapsing into isolated words or sounds.

**Historical norms and systematic form**

The specific sexual prohibitions belong to the Bhāṣya's received social and
disciplinary world. Their systematic contribution is the four-dimensional
determination of conduct through relation, embodiment, place, and time. The
study records the witness accurately without silently converting every
historical example into a contemporary norm.

This is the project's interpretive synthesis. The fourfold classification, examples,
object-recognition dispute, comprehension rule, and phonetic completion point
belong to the Bhāṣya; the formulation as relational and semantic Practical
Form is the project synthesis.

**Former Philosophical Translation.**
> Bodily and verbal acts receive their practical determination only within the
> relations they realize. Sexual activity is classified through the governing
> interpersonal, bodily, spatial, and temporal conditions of its performance.
> False speech is a semantic act in which the speaker asserts for another a
> Meaning divergent from the speaker's own recognition. Its
> completion therefore lies not in sound alone but in successfully constituted
> understanding.

The two definitions converge:

```text
bodily action
    becomes determinate within a governed relational field

verbal action
    becomes determinate within a completed semantic relation
```

## 10. OWL++ Seed

```text
Class: BodilyUnwholesomeKarmicCourse
Class: VerbalUnwholesomeKarmicCourse
Class: SexualMisconduct
Class: FalseSpeech
Class: SexualRelationConstraint
Class: BodilyLocusConstraint
Class: PlaceConstraint
Class: TimeConstraint
Class: NonMistakenObjectRelation
Class: SpeakerRecognition
Class: AssertedMeaning
Class: RecipientUnderstanding
Class: PhoneticUnit
Class: MeaningCompletingUnit

ObjectProperty: violatesConstraint
ObjectProperty: recognizes
ObjectProperty: asserts
ObjectProperty: divergesFrom
ObjectProperty: understoodBy
ObjectProperty: precedes
ObjectProperty: completesMeaningFor

SexualMisconduct SubClassOf BodilyUnwholesomeKarmicCourse
FalseSpeech SubClassOf VerbalUnwholesomeKarmicCourse

Rule: FourfoldSexualMisconduct
    SexualActivity(?a)
    and (
        violatesConstraint(?a, SexualRelationConstraint)
        or violatesConstraint(?a, BodilyLocusConstraint)
        or violatesConstraint(?a, PlaceConstraint)
        or violatesConstraint(?a, TimeConstraint)
    )
    -> SexualMisconduct(?a)

Rule: ConstitutiveConditionsOfFalseSpeech
    SpeakerRecognition(?p)
    and AssertedMeaning(?q)
    and divergesFrom(?q, ?p)
    and understoodBy(?q, ?hearer)
    -> FalseSpeech(?statement)

Rule: MeaningCompletingUnitBearsPrincipalCourse
    MeaningCompletingUnit(?unit)
    and completesMeaningFor(?unit, ?hearer)
    -> PrincipalPhase(?unit)

Constraint: FactualErrorIsNotByItselfFalseSpeech
    sincerely asserting a mistaken recognition
    does not by itself imply
    FalseSpeech

Constraint: FailedComprehensionDoesNotCompleteFalseSpeech
    absence of RecipientUnderstanding
    blocks principal completion as FalseSpeech

Constraint: ReportedObjectRecognitionDisputeRemainsOpen
    converse mistaken-object case
    has two attributed doctrinal analyses
```
