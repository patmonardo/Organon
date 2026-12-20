# VAK_6.05 — How Seeing Is Prepared: Hearing, Reflection, Cultivation

## 1. Sanskrit (Devanāgarī)

```sanskrit
वृत्तस्थः श्रुतचिन्तावान् भावनायां प्रयुज्यते ।
नामोभयार्थविषयाः श्रुतमय्यादिका धियः ॥ ६.५ ॥
```

## 2. Sanskrit (IAST)

```text
vṛttasthaḥ śrutacintāvān bhāvanāyāṃ prayujyate |
nāmobhayārthaviṣayāḥ śrutamayyādikā dhiyaḥ || 6.5 ||
```

[6.04](VAK_6.04.md#4-grammar) used *dhiyā*, “by thought,” to say how
one excludes other dharmas. Here the same noun returns as *dhiyaḥ*,
the subject of the second half. How are these understandings formed?
The [Bhāṣya](VAK_6.05_bhasya.md#3-continuous-translation) begins one
step earlier. What does the person who wants to see the truths do first?

**Textual note.** Both local Sanskrit files and the main text of
[Pradhan, p. 334](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=177)
read *-viṣayā* before *śruta-*. The study retains *-viṣayāḥ* as printed
by [Gokhale, p. 93, VI.5](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
The three words of the second half agree in the feminine plural.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *vṛtta-sthaḥ* | masculine nominative singular compound | established in conduct |
| *śruta-cintā-vān* | masculine nominative singular possessive in *-vant* | possessed of learning from hearing and of reflection |
| *bhāvanāyām* | feminine locative singular of *bhāvanā* | in cultivation |
| *prayujyate* | third person singular present in *-ya-te*, *pra-√yuj* | applies oneself, engages |
| *nāma-ubhaya-artha-viṣayāḥ* | feminine nominative plural possessive compound | having name, both and Meaning as respective Conditions |
| *śruta-mayī-ādikāḥ* | feminine nominative plural adjective | beginning with the one formed through hearing |
| *dhiyaḥ* | feminine nominative plural of *dhī* | understandings, glossed here as forms of Prajñā |

```text
# tokens: vṛtta-sthaḥ śruta-cintā-vān bhāvanāyām prayujyate nāma-ubhaya-artha-viṣayāḥ śruta-mayī-ādikāḥ dhiyaḥ
```

## 4. Grammar

**Who undertakes cultivation?** The two masculine singulars describe one
practitioner. The ending *-vān* takes *śruta* and *cintā* together.
The locative answers “in what?” Restore *bhāvanāyāṃ prayujyate* to
*bhāvanāyām prayujyate*. The action expressed by the one finite verb
is undertaking cultivation. The Bhāṣya calls this person *draṣṭukāmaḥ*,
“desirous of seeing.” The wish to see the truths gives the action its
direction.

**Where does the subject change?** The Bhāṣya interrupts the verse
with *kiṃ punar āsāṃ prajñānāṃ lakṣaṇam*, “What distinguishes these
forms of Prajñā?” [334|20]. Now read the last word first. *Dhiyaḥ*
is feminine nominative plural. Both long compounds qualify it.
Supply *santi* if a copula is wanted. Carrying the singular
*prayujyate* into this sentence would obscure the change.

| In the verse | Resolve | What the form tells us |
|---|---|---|
| *nāmobhaya-* | *nāma + ubhaya* | *a + u* gives *o*. |
| *-obhayārtha-* | *ubhaya + artha* | *a + a* gives *ā*. The middle member takes in both of its neighbors. |
| *śrutamayyādikā* | *śruta-mayī + ādikāḥ* | Final *ī* becomes *y* before *ā*. The visarga of *-āḥ* drops before *dh*. |

**How do seven words give us two series?** *Ādikāḥ* names a series
by its first member. Before quoting the second half, the prose has
already given its members in order [334|18–19]. Set them opposite the
three members governed by *-viṣaya*. The middle *ubhaya*, “both,”
gives two relations for one understanding.

| Understanding | Expand its predicate | Condition |
|---|---|---|
| *śrutamayī dhīḥ* | *nāma-viṣayā* | name |
| *cintāmayī dhīḥ* | *nāma-artha-viṣayā* | name and Meaning |
| *bhāvanāmayī dhīḥ* | *artha-viṣayā* | Meaning |

The chart keeps each compound as one token. The ordered values of
*śrutamayyādikāḥ* come from this prose expansion. The predicate
distributes four Condition relations across them. The first clause
describes one representative practitioner. It makes no prediction
about everyone who has heard and reflected.

```nltk-fcfg
% start S
# tokens: vṛtta-sthaḥ śruta-cintā-vān bhāvanāyām prayujyate nāma-ubhaya-artha-viṣayāḥ śruta-mayī-ādikāḥ dhiyaḥ
S[SEM=<(?practice & ?series)>] -> PRACTICE[SEM=?practice] SERIES[SEM=?series]
PRACTICE[SEM=<(?stands(?who) & ?has(?who) & ?act(?who,?where))>] -> STANDING[CASE=nom,NUM=?n,GEN=?g,REF=?who,SEM=?stands] POSSESSOR[CASE=nom,NUM=?n,GEN=?g,SEM=?has] CULTIVATION[CASE=loc,NUM=sg,SEM=?where] ENGAGES[NUM=?n,PERSON=third,SEM=?act]
SERIES[SEM=<(?kind(?a) & ?kind(?b) & ?kind(?c) & ?assign(?a,?b,?c))>] -> CONDITIONS[CASE=nom,NUM=?n,GEN=?g,SEM=?assign] BEGINNING[CASE=nom,NUM=?n,GEN=?g,FIRST=?a,MIDDLE=?b,LAST=?c] UNDERSTANDINGS[CASE=nom,NUM=?n,GEN=?g,SEM=?kind]
STANDING[CASE=nom,NUM=sg,GEN=m,REF=<student>,SEM=<\x.Established(x,conduct)>] -> 'vṛtta-sthaḥ'
POSSESSOR[CASE=nom,NUM=sg,GEN=m,SEM=<\x.(Possesses(x,learning) & Possesses(x,reflection))>] -> 'śruta-cintā-vān'
CULTIVATION[CASE=loc,NUM=sg,GEN=f,SEM=<cultivation>] -> 'bhāvanāyām'
ENGAGES[NUM=sg,PERSON=third,SEM=<\x y.Engages(x,y)>] -> 'prayujyate'
CONDITIONS[CASE=nom,NUM=pl,GEN=f,SEM=<\x y z.(Condition(x,name) & Condition(y,name) & Condition(y,meaning) & Condition(z,meaning))>] -> 'nāma-ubhaya-artha-viṣayāḥ'
BEGINNING[CASE=nom,NUM=pl,GEN=f,FIRST=<heard>,MIDDLE=<reflected>,LAST=<cultivated>] -> 'śruta-mayī-ādikāḥ'
UNDERSTANDINGS[CASE=nom,NUM=pl,GEN=f,SEM=<\x.Understanding(x)>] -> 'dhiyaḥ'
```

```nltk-dep
'prayujyate' -> 'vṛtta-sthaḥ' | 'śruta-cintā-vān' | 'bhāvanāyām' | 'dhiyaḥ'
'dhiyaḥ' -> 'nāma-ubhaya-artha-viṣayāḥ' | 'śruta-mayī-ādikāḥ'
```

The dependency tree joins the clause heads for the verse as a whole.
The feature grammar checks the two sets of agreement separately.

## 5. Translation

### Literal Translation

> Established in conduct and possessed of learning and reflection,
> one applies oneself to cultivation. The understandings beginning
> with that formed through hearing have name, both and Meaning as
> their respective Conditions.

### Bhāṣya-informed study translation

> Established in conduct and equipped with learning and reflection,
> the practitioner undertakes cultivation. Prajñā formed through
> hearing has name as its Condition, Prajñā formed through reflection
> has both name and Meaning, and Prajñā formed through cultivation
> has Meaning.

## 6. Philosophical Translation

> I hear words and ask what they mean. I can also begin from the
> Meaning and ask what words will express it. Both movements belong
> to reflection. What has cultivation accomplished when I can proceed
> in the Meaning itself without having to call the words to mind?

In this Organon reading the same person who guards conduct undertakes
the work of understanding. The Path includes the preparation through
which that person becomes capable of Seeing. The verse leaves the
actual attainment of Seeing open.

## 7. Technical Vocabulary

**Vṛtta and śīla.** The verse says *vṛtta-sthaḥ*, “established in
conduct.” The prose gives an action, *śīlaṃ pālayati*, “guards ethical
conduct.” *Ādita eva* places it at the very beginning.

**Śruta and cintā.** *Śruta* is what has been heard and retained.
*Cintā* is reflection upon it. The prose adds *aviparītam*, “without
inversion,” to *cintayitvā*, “having reflected.”

**Dhī and Prajñā.** The verse has *dhiyaḥ*, “understandings.” The
prose identifies the three here as forms of *prajñā*, discriminative
comprehension. The change in vocabulary is local to this question.

**Nāma, vyañjana and artha.** *Nāma* is name. *Vyañjana* is the
wording through which something is expressed. *Artha* is Meaning.
The prose moves from the pair name and Meaning to the practical
question of finding the Meaning of an expression or finding an
expression for a Meaning.

**Viṣaya and ālambana.** The verse distributes Conditions (*viṣaya*).
The Vaibhāṣika explanation describes what each understanding takes as
Support (*ālambana*). The objection tests how much one can infer
from a particular Support.

**Niśritya and nirapekṣā.** *Niśritya* means “having relied upon.”
The later Prajñā arises in reliance on the preceding one.
*Vyañjana-nirapekṣā* says that cultivated Prajñā can operate
independently of wording. What one relies on in coming to understand
and what one still needs in order to proceed are distinct questions.

**Niścaya and the suffix -ja.** *Niścayaḥ* is ascertainment. Carry this
masculine noun forward through *yukti-nidhyāna-jaḥ*, “born of reasoned
examination,” and *samādhi-jaḥ*, “born of samādhi.” The three feminine
forms in *-mayī* still refer to *prajñā*. The shift in gender makes
the repeated sense of ascertainment audible.

## 8. Logical Determination

**Can the middle be distinguished?** Suppose I encounter someone
working with a name. Are they receiving the teaching, or are they
using its wording to draw out its Meaning? Suppose I encounter them
attending to the Meaning. Are they seeking the right formulation, or
can they proceed without one? A single observation of the Support
admits two answers in each case.

Read the repeated *kadācit* in the [Bhāṣya](VAK_6.05_bhasya.md#3-continuous-translation)
[334|22–23]. The instrument of one act becomes what the other seeks.
Supply *ākarṣati*, “draws out,” a second time.

| Instrumental | Accusative | Direction of reflection |
|---|---|---|
| *vyañjanena* | *artham* | Through wording one draws out Meaning. |
| *arthena* | *vyañjanam* | Through Meaning one draws out wording. |

The verse's *ubhaya* gives reflection its full range. The prose's
“sometimes … sometimes” distinguishes two acts within that range.
The objection *cintāmayī prajñā na sidhyati* concerns the proposed
way of identifying the middle. The objection leaves the activity of
reflection in plain view.

**What changes with the causal reading?** Ask how the ascertainment
arose. The closing explanation reads *-maya* in the sense of cause
(*hetau*). Reasoned examination can generate ascertainment while one
works in either direction. That gives reflection a determination of
its own even when it shares a Support with its neighbor.

| Prajñā | What the verse assigns | What gives rise to ascertainment in the closing account |
|---|---|---|
| *śrutamayī* | name | *āpta-vacana-prāmāṇya*, the authority of a trustworthy speaker's words |
| *cintāmayī* | name and Meaning | *yukti-nidhyāna*, examination through reasoning |
| *bhāvanāmayī* | Meaning | *samādhi* |

**What has the swimmer let go of?** The trained swimmer can cross
without holding a float. The explanation of *niśritya* still stands.
Cultivated Prajñā arises relying on reflective Prajñā. What the
swimmer can dispense with illustrates a present independence from
wording. It gives no reason to erase the history of learning.

**Reading the model.** The first theory is derived from the verse.
*Condition* and *Support* record separate readings of the same range.
A pair in *Support* means that the form can take that Support. It says
nothing about simultaneity. *Draws* distinguishes the two directions
of reflection. *Ground* gives the three causes named in the closing
account. The uniqueness checks compare one Support or one ground
across these three forms only. They make no claim about all possible
acts of Knowing.

```nltk-sem
practice : (Established(student,conduct) & (Possesses(student,learning) & Possesses(student,reflection)) & Engages(student,cultivation))
series : (Understanding(heard) & Understanding(reflected) & Understanding(cultivated) & (Condition(heard,name) & Condition(reflected,name) & Condition(reflected,meaning) & Condition(cultivated,meaning)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Established(student,conduct) & (Possesses(student,learning) & Possesses(student,reflection)) & Engages(student,cultivation)) & (Understanding(heard) & Understanding(reflected) & Understanding(cultivated) & (Condition(heard,name) & Condition(reflected,name) & Condition(reflected,meaning) & Condition(cultivated,meaning))))

# THEORY reliance
# EXPECT reliance T
ReliesOn(reflected,heard) & ReliesOn(cultivated,reflected)

# THEORY supports
# EXPECT supports T
Support(heard,name) & -Support(heard,meaning)
Support(reflected,name) & Support(reflected,meaning)
Support(cultivated,meaning) & -Support(cultivated,name)

# THEORY reciprocal
# EXPECT reciprocal T
Draws(reflected,wording,meaning) & Draws(reflected,meaning,wording)

# THEORY name_identifies_hearing
# EXPECT name_identifies_hearing F
all x.(Support(x,name) -> (x = heard))

# THEORY meaning_identifies_cultivation
# EXPECT meaning_identifies_cultivation F
all x.(Support(x,meaning) -> (x = cultivated))

# THEORY one_support_suffices
# EXPECT one_support_suffices F
all x y z.((Support(x,z) & Support(y,z)) -> (x = y))

# THEORY causes
# EXPECT causes T
Ground(heard,authority) & Ground(reflected,reasoning) & Ground(cultivated,samadhi)

# THEORY distinct_grounds
# EXPECT distinct_grounds T
all x y z.((Ground(x,z) & Ground(y,z)) -> (x = y))

# THEORY achieved_independence
# EXPECT achieved_independence T
ReliesOn(cultivated,reflected) & IndependentOf(cultivated,wording) & Support(cultivated,meaning)
```

```nltk-valuation
student => student
conduct => conduct
learning => learning
reflection => reflection
cultivation => cultivation
heard => heard
reflected => reflected
cultivated => cultivated
name => name
wording => wording
meaning => meaning
authority => authority
reasoning => reasoning
samadhi => samadhi
Established => {(student,conduct)}
Possesses => {(student,learning), (student,reflection)}
Engages => {(student,cultivation)}
Understanding => {heard, reflected, cultivated}
Condition => {(heard,name), (reflected,name), (reflected,meaning), (cultivated,meaning)}
ReliesOn => {(reflected,heard), (cultivated,reflected)}
Support => {(heard,name), (reflected,name), (reflected,meaning), (cultivated,meaning)}
Draws => {(reflected,wording,meaning), (reflected,meaning,wording)}
Ground => {(heard,authority), (reflected,reasoning), (cultivated,samadhi)}
IndependentOf => {(cultivated,wording)}
```

## 9. Interpretive Note

**From the two truths to the work of seeing.** In [6.04](VAK_6.04.md#8-logical-determination)
the question was whether a determinate Cognition still arises under
analysis. Here the inquiry turns toward the formation of the power
that performs such an analysis. The closing account makes the genesis
of an understanding part of its determination.

**Organon reading.** In our study of Buddhi as the Hub, the same
Meaning can be available to reflection and to cultivation at distinct
levels of Cognition. If we record only what is before the practitioner,
we lose the distinction between finding the words for a Meaning and
proceeding in that Meaning independently of words. That is a practical
reason to ask what activity the practitioner is exercising and how
that power arose. The verse and prose establish the three forms of
Prajñā. The Hub is our interpretation of their relevance to the Agent.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: DisciplinedConduct
Class: Prajna
Class: SrutamayiPrajna
    SubClassOf: Prajna
Class: CintamayiPrajna
    SubClassOf: Prajna
Class: BhavanamayiPrajna
    SubClassOf: Prajna
Class: CognitiveTarget
Class: Name
    SubClassOf: CognitiveTarget
Class: Meaning
    SubClassOf: CognitiveTarget
Class: NameMeaningComplex
    SubClassOf: CognitiveTarget
Class: GeneticGround
Class: ReliableTeaching
    SubClassOf: GeneticGround
Class: ReasonedExamination
    SubClassOf: GeneticGround
Class: Samadhi
    SubClassOf: GeneticGround

ObjectProperty: establishedIn
    Domain: Practitioner
    Range: DisciplinedConduct

ObjectProperty: hasCondition
    Domain: Prajna
    Range: CognitiveTarget

ObjectProperty: takesSupport
    Domain: Prajna
    Range: CognitiveTarget

ObjectProperty: bornFrom
    Domain: Prajna
    Range: GeneticGround

ObjectProperty: reliesUpon
    Domain: Prajna
    Range: Prajna

ObjectProperty: preparesFor
    Domain: Prajna
    Range: PathOperation

Axiom: SrutamayiPrajna SubClassOf hasCondition some Name
Axiom: CintamayiPrajna SubClassOf hasCondition some NameMeaningComplex
Axiom: BhavanamayiPrajna SubClassOf hasCondition some Meaning

Assertion: SrutamayiPrajna takesSupport Name
Assertion: CintamayiPrajna takesSupport NameMeaningComplex
Assertion: BhavanamayiPrajna takesSupport Meaning

Axiom: SrutamayiPrajna SubClassOf bornFrom some ReliableTeaching
Axiom: CintamayiPrajna SubClassOf bornFrom some ReasonedExamination
Axiom: BhavanamayiPrajna SubClassOf bornFrom some Samadhi

Assertion: CintamayiPrajna reliesUpon SrutamayiPrajna
Assertion: BhavanamayiPrajna reliesUpon CintamayiPrajna
Assertion: BhavanamayiPrajna independentOf VerbalFormulation

Constraint: ClassificationBySupportAlone
    insufficientFor DistinguishingAllThreePrajna

View: ThreePrajnaPathGenesis
    Preserves: PractitionerQualification, PrajnaIdentity,
               ConditionRelation, SupportRelation, GeneticGround, DependenceRelation,
               VerbalSupportStatus, SourceAttribution,
               SourceProvenance
```

This provisional sketch groups the two terms of *ubhaya* under one
label. The executable reading in §8 keeps the two relations separate
so that the objection about a single Support can be tested.
