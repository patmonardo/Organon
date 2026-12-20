# VAK_6.16 — Seeing the Four Together

## 1. Sanskrit (Devanāgarī)

```sanskrit
स धर्मस्मृत्युपस्थाने समस्तालम्बने स्थितः ।
अनित्यदुःखतः शून्यानात्मतस्तान् विपश्यति ॥ ६.१६ ॥
```

## 2. Sanskrit (IAST)

```text
sa dharmasmṛtyupasthāne samastālambane sthitaḥ |
anityaduḥkhataḥ śūnyānātmatas tān vipaśyati || 6.16 ||
```

The study adopts *anityaduḥkhataḥ* from
[Gokhale, p. 93, VI.17](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12),
in agreement with the prose *anityato duḥkhataḥ*.
[Pradhan, p. 343, VI.16](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=181)
and the separate local verse have *ānityaduḥkhataḥ*. The
[running transcription](VAK_6.16_bhasya.md#2-continuous-sanskrit)
has *ānatyaduḥkhataḥ*. The prose settles the sense. The initial
vowel of the verse remains a textual question.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *saḥ* | masculine nominative singular of *tad* | that practitioner |
| *dharma-smṛtyupasthāne* | neuter locative singular | in the establishment of recollection concerning dharmas |
| *samasta-ālambane* | neuter locative singular, possessive compound | having the whole as Support |
| *sthitaḥ* | masculine nominative singular, past participle of √*sthā* | established, abiding |
| *anitya-duḥkhataḥ* | paired terms with adverbial *-tas* | as impermanent and as suffering |
| *śūnya-anātmataḥ* | paired terms with adverbial *-tas* | as empty and as devoid of self |
| *tān* | masculine accusative plural of *tad* | those [beginning with body] |
| *vipaśyati* | third singular present active of *vi* + √*paś* | sees distinctly, discerns |

```text
# tokens: saḥ dharma-smṛtyupasthāne samasta-ālambane sthitaḥ anitya-duḥkhataḥ śūnya-anātmataḥ tān vipaśyati
```

## 4. Grammar

**Who stands where?** The opening *sa* is *saḥ* before the
consonant of *dharma*. The participle *sthitaḥ* agrees with
that pronoun. Between them stand two locative singulars.
Expand *samastālambane* as “in that whose Support is the
whole.” The second locative qualifies the first. The prose
reverses their order, *saṃbhinnālambane dharmasmṛtyupasthāne*,
and leaves the relation intact.

**What does this person see?** The finite verb is singular.
Its object *tān* is plural. The prose supplies the missing
noun phrase, *tān kāyādīn sarvān*, “all those beginning with
the body.” The masculine plural agrees with *kāyādīn*.
The preceding *smṛtyupasthānāni* is neuter plural. The
distinction matters because the practitioner has cultivated
the establishments and now discerns their objects.

**How are they seen?** In each pair the verse expresses
*-tas* once. The prose distributes it over both members.
In *śūnya + anātmataḥ* the two short vowels give *ā*.
Before *tān* the final visarga of *-taḥ* appears as *s*.

| Verse | Prose in context | Resolved forms |
|---|---|---|
| *anityaduḥkhataḥ* | *anityato duḥkhataḥ* | *anityataḥ*, *duḥkhataḥ* |
| *śūnyānātmatas* | *śūnyato 'nātmataś ca* | *śūnyataḥ*, *anātmataḥ* |

The feature grammar links the two locatives, checks agreement
between the practitioner and *sthitaḥ*, and gives both pairs
of adverbs the same act of seeing. The pronoun *tān* supplies
a plural object whose members are identified in the commentary.

```nltk-fcfg
% start S
# tokens: saḥ dharma-smṛtyupasthāne samasta-ālambane sthitaḥ anitya-duḥkhataḥ śūnya-anātmataḥ tān vipaśyati
S[SEM=<(?where(?who) & ?see(?act,?who,?them) & ?first(?act) & ?second(?act))>] -> SUBJECT[CASE=nom,NUM=?n,GEN=?g,SEM=?who] POSITION[NUM=?n,GEN=?g,SEM=?where] FIRST[FORM=tas,SEM=?first] SECOND[FORM=tas,SEM=?second] OBJECT[CASE=acc,NUM=pl,GEN=m,SEM=?them] VERB[NUM=?n,PERSON=third,REF=?act,SEM=?see]
POSITION[NUM=?n,GEN=?g,SEM=<\x.(?stand(x,?place) & ?scope(?place))>] -> PRACTICE[CASE=loc,NUM=?i,GEN=?a,SEM=?place] SUPPORT[CASE=loc,NUM=?i,GEN=?a,SEM=?scope] ABIDING[CASE=nom,NUM=?n,GEN=?g,SEM=?stand]
SUBJECT[CASE=nom,NUM=sg,GEN=m,SEM=<student>] -> 'saḥ'
PRACTICE[CASE=loc,NUM=sg,GEN=n,SEM=<dharmaestablishment>] -> 'dharma-smṛtyupasthāne'
SUPPORT[CASE=loc,NUM=sg,GEN=n,SEM=<\x.TakesSupport(x,whole)>] -> 'samasta-ālambane'
ABIDING[CASE=nom,NUM=sg,GEN=m,SEM=<\x y.EstablishedIn(x,y)>] -> 'sthitaḥ'
FIRST[FORM=tas,SEM=<\x.(Aspect(x,impermanence) & Aspect(x,suffering))>] -> 'anitya-duḥkhataḥ'
SECOND[FORM=tas,SEM=<\x.(Aspect(x,emptiness) & Aspect(x,nonself))>] -> 'śūnya-anātmataḥ'
OBJECT[CASE=acc,NUM=pl,GEN=m,SEM=<those>] -> 'tān'
VERB[NUM=sg,PERSON=third,REF=<seeing>,SEM=<\x y z.Discerns(x,y,z)>] -> 'vipaśyati'
```

```nltk-dep
'vipaśyati' -> 'saḥ' | 'sthitaḥ' | 'anitya-duḥkhataḥ' | 'śūnya-anātmataḥ' | 'tān'
'sthitaḥ' -> 'dharma-smṛtyupasthāne'
'dharma-smṛtyupasthāne' -> 'samasta-ālambane'
```

## 5. Translation

### Literal Translation

> Established in the establishment of recollection concerning
> dharmas, with the whole as Support, that practitioner sees
> them distinctly as impermanent, as suffering, as empty and
> as devoid of self.

### Bhāṣya-informed study translation

> Abiding in the establishment of recollection concerning
> dharmas, the practitioner takes body, feeling, Consciousness
> and dharmas together as Support and discerns them under four
> aspects, as impermanent, as suffering, as empty and as devoid
> of self.

## 6. Philosophical Translation

> I have examined the body. I have examined feeling and the
> Consciousness with which I examine. When I take these together
> with the remaining dharmas, I can still distinguish what I
> have gathered. What I now discern is how they appear together
> under each aspect.

This Organon reading follows the movement from *samasta*,
“taken together,” back to *tān*, “them.” The grammatical
plural survives the act of gathering.

## 7. Technical Vocabulary

**Samasta and saṃbhinna — taken together and mixed.**
[6.15](VAK_6.15_bhasya.md#3-continuous-translation) allows
the fourth establishment to take two, three or four headings
together. *Sarvān* in the present gloss selects all four.
The word “mixed” by itself leaves the number open.

**Abhisamasya — having gathered together.** The absolutive
of *abhi-sam* + √*as* describes what the practitioner does
with *tān kāyādīn sarvān*. It gives an active expression to
the relation already contained in *samastālambane*.

**Ākāra — aspect.** The instrumental plural *caturbhir
ākāraiḥ* answers how the practitioner sees. The same four
terms appeared as common characteristics in [6.14](VAK_6.14.md).
Here their adverbial forms determine *paśyati*.

**Vipaśyati — sees distinctly.** In 6.14 *vipaśyanā* named
the aim of cultivation. Here the corresponding finite verb
has a subject, a plural object and four determinations of
how that subject sees.

## 8. Logical Determination

**Four objects and four aspects.** In 6.15 the word
*yathākramam* paired each establishment with a particular
inversion. Here *sarvān* qualifies the objects and *caturbhiḥ*
qualifies the aspects. The practitioner gathers all the
objects and sees them under the four aspects. Pairing body
exclusively with impermanence, feeling with suffering and so
on would import the earlier rule of correspondence into a
different construction.

The grammar leaves *those* unresolved. In the commentary model
*those* and *whole* refer to the same collection. The members
are the four headings. *Dharmas* as the fourth member means
the remaining dharmas, as in 6.14. The establishment concerning
dharmas is where the practitioner abides.

**Test the extent of the Support.** A pair and a triple from
the possibilities in 6.15 serve as comparison cases. All three
collections count as mixed. Only one contains every heading.
The aspect test independently checks which determinations
qualify the seeing.

```nltk-sem
position : (EstablishedIn(student,dharmaestablishment) & TakesSupport(dharmaestablishment,whole))
act : Discerns(seeing,student,those)
first_pair : (Aspect(seeing,impermanence) & Aspect(seeing,suffering))
second_pair : (Aspect(seeing,emptiness) & Aspect(seeing,nonself))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(EstablishedIn(student,dharmaestablishment) & TakesSupport(dharmaestablishment,whole) & Discerns(seeing,student,those) & Aspect(seeing,impermanence) & Aspect(seeing,suffering) & Aspect(seeing,emptiness) & Aspect(seeing,nonself))
# THEORY preparation
# EXPECT preparation T
(Practised(student,establishments) & Gathers(student,those))
# THEORY reference
# EXPECT reference T
((those = whole) & -(those = establishments) & -(those = dharmas))
# THEORY all_four
# EXPECT all_four T
(Member(whole,body) & Member(whole,feeling) & Member(whole,citta) & Member(whole,dharmas) & all x.(Member(whole,x) <-> Heading(x)))
# THEORY mixed_suffices
# EXPECT mixed_suffices F
all x.(Mixed(x) -> all y.(Heading(y) -> Member(x,y)))
# THEORY selection
# EXPECT selection T
(Mixed(whole) & Mixed(pair) & Mixed(triple) & all x.((Mixed(x) & all y.(Heading(y) -> Member(x,y))) -> (x = whole)))
# THEORY four_aspects
# EXPECT four_aspects T
all x.(Aspect(seeing,x) <-> ((x = impermanence) | (x = suffering) | (x = emptiness) | (x = nonself)))
# THEORY heading_is_aspect
# EXPECT heading_is_aspect F
exists x.(Heading(x) & Aspect(seeing,x))
```

```nltk-valuation
student => student
dharmaestablishment => dharmaestablishment
whole => whole
those => whole
seeing => seeing
impermanence => impermanence
suffering => suffering
emptiness => emptiness
nonself => nonself
establishments => establishments
body => body
feeling => feeling
citta => citta
dharmas => dharmas
pair => pair
triple => triple
EstablishedIn => {(student,dharmaestablishment)}
TakesSupport => {(dharmaestablishment,whole)}
Discerns => {(seeing,student,whole)}
Aspect => {(seeing,impermanence),(seeing,suffering),(seeing,emptiness),(seeing,nonself)}
Practised => {(student,establishments)}
Gathers => {(student,whole)}
Heading => {body,feeling,citta,dharmas}
Mixed => {pair,triple,whole}
Member => {(pair,body),(pair,feeling),(triple,body),(triple,feeling),(triple,citta),(whole,body),(whole,feeling),(whole,citta),(whole,dharmas)}
```

The one constant *seeing* represents the act described by the
sentence. The model leaves open how many moments the practice
takes. To ask of which dharmas a mark holds, use the separate
[range tests in 6.14](VAK_6.14.md#8-logical-determination).
Here *Aspect* relates a way of seeing to the act.

## 9. Interpretive Note

Follow the word *dharma* through the three verses. In 6.14
it names the remainder once body, feeling and Consciousness
have been distinguished. In 6.15 the establishment named for
that fourth heading can also take a mixed Support. In 6.16
one stands in that establishment and sees all four together.
The fourth heading has remained one of the four. The practice
named for it has acquired a reach that includes the other three.

## 10. OWL++ Seed

```text
Class: EstablishmentOfRecollection
Class: DharmaEstablishment
    SubClassOf: EstablishmentOfRecollection
Class: CognitiveSupport
Class: CombinedSupport
    SubClassOf: CognitiveSupport
Class: ExaminationField
Class: BodyField
    SubClassOf: ExaminationField
Class: FeelingField
    SubClassOf: ExaminationField
Class: ConsciousnessField
    SubClassOf: ExaminationField
Class: DharmaField
    SubClassOf: ExaminationField
Class: ActOfSeeing
Class: SeeingAspect
Class: ImpermanenceAspect
    SubClassOf: SeeingAspect
Class: SufferingAspect
    SubClassOf: SeeingAspect
Class: EmptinessAspect
    SubClassOf: SeeingAspect
Class: NotSelfAspect
    SubClassOf: SeeingAspect

ObjectProperty: takesSupport
    Domain: EstablishmentOfRecollection
    Range: CognitiveSupport

ObjectProperty: combinesField
    Domain: CombinedSupport
    Range: ExaminationField

ObjectProperty: seesThroughAspect
    Domain: ActOfSeeing
    Range: SeeingAspect

Case: SeeingAllFour
Assertion: DharmaEstablishment takesSupport CombinedSupport
Assertion: ActOfSeeing seesThroughAspect ImpermanenceAspect
Assertion: ActOfSeeing seesThroughAspect SufferingAspect
Assertion: ActOfSeeing seesThroughAspect EmptinessAspect
Assertion: ActOfSeeing seesThroughAspect NotSelfAspect
Assertion: CombinedSupport combinesField BodyField
Assertion: CombinedSupport combinesField FeelingField
Assertion: CombinedSupport combinesField ConsciousnessField
Assertion: CombinedSupport combinesField DharmaField

Constraint: ImpermanenceAspect appliesTo ConditionedDharma
Constraint: SufferingAspect appliesTo WithInfluxDharma
Constraint: EmptinessAspect appliesTo AllDharmas
Constraint: NotSelfAspect appliesTo AllDharmas

View: CombinedFourAspectSeeing
    Preserves: FieldIdentity, CombinedMembership, CognitiveSupport,
               SeeingAspect, ApplicabilityScope, SourceProvenance
```

The seed is a project schema for the combined Support and the aspects of
seeing. It carries forward the scope distinctions from 6.14.
