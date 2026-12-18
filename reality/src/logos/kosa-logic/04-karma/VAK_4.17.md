# VAK_4.17 — Bearers and Mind-Following Restraint

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रातिमोक्षान्विता अष्टौ ध्यानजेन तदन्वितः ।
अनास्रवेणार्यसत्त्वाः अन्त्यौ चित्तानुवर्तिनौ ॥ ४.१७ ॥
```

The opening is transmitted in separated form, `प्रातिमोक्षान्विता अष्टौ`. In
continuous sandhi it may be displayed as `प्रातिमोक्षान्विताष्टौ`. The
separation makes the underlying nominative plural `अन्विताः` easier to see.

## 2. Sanskrit (IAST)

```iast
prātimokṣānvitā aṣṭau dhyānajena tadanvitaḥ /
anāsraveṇāryasattvāḥ antyau cittānuvartinau // 4.17 //
```

Padapāṭha-style restoration:

```iast
prātimokṣa-anvitāḥ aṣṭau dhyāna-jena tad-anvitaḥ /
anāsraveṇa ārya-sattvāḥ antyau citta-anuvartinau //
```

The Bhāṣya resolves the compressed second quarter: one who is endowed with
`dhyāna` is necessarily endowed with the restraint born from or in `dhyāna`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `prātimokṣānvitāḥ` | nominative masculine plural of `prātimokṣa-anvita` | endowed with prātimokṣa restraint |
| `aṣṭau` | nominative masculine plural numeral | the eight disciplinary classes |
| `dhyānajena` | instrumental singular of `dhyāna-ja` | with the restraint born from or in dhyāna |
| `tadanvitaḥ` | nominative masculine singular, `tad-anvita` | one endowed with that, namely dhyāna |
| `anāsraveṇa` | instrumental singular of `anāsrava` | with Pure restraint |
| `āryasattvāḥ` | nominative masculine plural | noble beings |
| `antyau` | nominative masculine dual | the latter two |
| `cittānuvartinau` | nominative masculine dual | following Consciousness |

**`anvita` and `samanvāgata`**

`anvita`, “connected with” or “endowed with,” is unfolded in the Bhāṣya by
`samanvāgata`. The relation does not identify the restraint with its bearer.
It states that the restraint-dharma belongs to or is present in that
continuum.

**`dhyānaja`**

The Bhāṣya explicitly gives two expansions:

```text
dhyānāt jāta
    born from dhyāna

dhyāne jāta
    born in dhyāna
```

The compound therefore should not be forced into only one causal nuance.

**`cittānuvartin`**

```text
citta + anuvartin
    following Consciousness
    accompanying Consciousness
    continuing in conformity with Consciousness
```

Here `citta` is rendered “Consciousness.” The predicate is technical: the
restraint occurs and ceases in dependence upon the corresponding
Consciousness.

```text
# tokens: prātimokṣa-anvitāḥ aṣṭau dhyāna-jena tad-anvitaḥ anāsraveṇa ārya-sattvāḥ antyau citta-anuvartinau
```

## 4. Grammar

The verse consists of three bearer–restraint constructions followed by a
dual predication.

**First construction**

```text
prātimokṣa-anvitāḥ aṣṭau
```

`Aṣṭau` is the subject and `prātimokṣānvitāḥ` its plural predicate:

> The eight are endowed with prātimokṣa restraint.

The eight are the eight disciplinary classes distinguished in VAK 4.14.

**Second construction**

```text
dhyāna-jena tad-anvitaḥ
```

The syntax is elliptical. Taken alone, `tad-anvitaḥ` could leave the reference
of `tad` unclear. The Bhāṣya supplies the governing relation:

```text
yaḥ dhyānena samanvāgataḥ
saḥ avaśyaṃ dhyānasaṃvareṇa [samanvāgataḥ]
```

> Whoever is endowed with dhyāna is necessarily endowed with dhyāna
> restraint.

Thus `tad-anvitaḥ` designates the one endowed with that—dhyāna—and
`dhyānajena` supplies the restraint with which that person is necessarily
endowed.

**Third construction**

```text
anāsraveṇa ārya-sattvāḥ [anvitāḥ]
```

The predicate of possession is carried forward elliptically:

> Noble beings are endowed with Pure restraint.

**Final dual predication**

```text
antyau citta-anuvartinau
```

Both words are nominative dual. `Antyau`, “the latter two,” refers to:

1. meditation-born restraint;
2. Pure restraint.

They—not prātimokṣa restraint—are predicated as following Consciousness.

Three possession clauses precede *antyau*. This dual selects the last two restraints, distinct from the eight classes named in the first clause.

```nltk-fcfg
% start S
# tokens: prātimokṣa-anvitāḥ aṣṭau dhyāna-jena tad-anvitaḥ anāsraveṇa ārya-sattvāḥ antyau citta-anuvartinau
S[SEM=<(?classes & ?meditation & ?noble & ?follow)>] -> CLASSES[SEM=?classes] MEDITATION[SEM=?meditation] NOBLE[SEM=?noble] FOLLOW[SEM=?follow]
CLASSES[SEM=<(Possess(?eight_classes,?discipline))>] -> ENDOWED[CASE=nom, NUM=pl, SEM=?discipline] EIGHT[CASE=nom, NUM=pl, SEM=?eight_classes]
ENDOWED[CASE=nom, NUM=pl, SEM=<discipline>] -> 'prātimokṣa-anvitāḥ'
EIGHT[CASE=nom, NUM=pl, SEM=<eight_classes>] -> 'aṣṭau'
MEDITATION[SEM=<(Possess(?meditator,?meditative))>] -> BORN[CASE=ins, NUM=sg, SEM=?meditative] HOLDER[CASE=nom, NUM=sg, SEM=?meditator]
BORN[CASE=ins, NUM=sg, SEM=<meditative>] -> 'dhyāna-jena'
HOLDER[CASE=nom, NUM=sg, SEM=<meditator>] -> 'tad-anvitaḥ'
NOBLE[SEM=<(Possess(?nobles,?pure))>] -> PURE[CASE=ins, NUM=sg, SEM=?pure] NOBLES[CASE=nom, NUM=pl, SEM=?nobles]
PURE[CASE=ins, NUM=sg, SEM=<pure>] -> 'anāsraveṇa'
NOBLES[CASE=nom, NUM=pl, SEM=<nobles>] -> 'ārya-sattvāḥ'
FOLLOW[SEM=<(FollowsMind(?meditative) & FollowsMind(?pure))>] -> LAST[CASE=nom, NUM=dual, SEM=?meditative, SECOND=?pure] FOLLOWING[CASE=nom, NUM=dual]
LAST[CASE=nom, NUM=dual, SEM=<meditative>, SECOND=<pure>] -> 'antyau'
FOLLOWING[CASE=nom, NUM=dual] -> 'citta-anuvartinau'
```

```nltk-dep
'prātimokṣa-anvitāḥ' -> 'aṣṭau' | 'tad-anvitaḥ' | 'ārya-sattvāḥ' | 'citta-anuvartinau'
'tad-anvitaḥ' -> 'dhyāna-jena'
'ārya-sattvāḥ' -> 'anāsraveṇa'
'citta-anuvartinau' -> 'antyau'
```

## 5. Translation

### Literal Translation
> The eight are endowed with prātimokṣa restraint. One endowed with that
> [dhyāna] is endowed with the restraint born from dhyāna. Noble beings are
> endowed with Pure restraint. The latter two follow Consciousness.

### Bhāṣya-informed study translation

> The eight [disciplinary classes] are endowed with prātimokṣa restraint; one
> endowed with dhyāna is endowed with meditation-born restraint. Noble beings
> have Pure restraint. The latter two follow Consciousness.

## 6. Philosophical Translation

> The eight are endowed with prātimokṣa restraint. One endowed with that [dhyāna] is endowed with the restraint born from dhyāna. Noble beings are endowed with Pure restraint. The latter two follow Consciousness.

## 7. Technical Vocabulary

**The eight disciplinary classes**

The “eight” carries forward the nominal series of VAK 4.14, from the monk and
nun through the upavāsa observer. This verse predicates prātimokṣa restraint
of all eight without reopening their internal classification.

**`samādānaśīla`**

The Bhāṣya asks whether outsiders possess no undertaken discipline. Its answer
is carefully differentiated:

```text
outsiders may possess samādānaśīla
outsiders do not thereby possess prātimokṣasaṃvara
```

Vasubandhu does not deny the reality of their discipline. He denies that it
has the specific character and end of prātimokṣa restraint.

**`bhavasaṃniśrita`**

The outsiders’ undertaken discipline is said to be dependent upon `bhava`,
continued existence or becoming. Therefore, according to the Bhāṣya, it does
not conduce to complete release from evil. This is Vasubandhu’s doctrinal
criterion in this passage, not a neutral definition of every non-Buddhist
discipline.

**`sāmantaka`**

The neighboring or preliminary attainment is included under `dhyāna` by
extended designation. The Bhāṣya compares this with calling the outskirts of
a village “the village.” The extension enlarges the range of `dhyāna` for the
present rule without erasing the technical distinction between a preliminary
attainment and dhyāna proper.

**`āryapudgala`**

The Bhāṣya identifies the noble bearers as:

```text
śaikṣa
    one still in training

aśaikṣa
    one requiring no further training
```

Both are endowed with Pure restraint.

**`anāsrava`**

“Pure” renders “without influx” in this restraint classification. It does
not mean “unconditioned”; the Bhāṣya predicates the restraint of noble
persons and distinguishes its relation to Consciousness.

**`acittaka`**

`Acittaka`, a mindless condition, supplies the strongest contrastive test.
Prātimokṣa restraint can continue even there. This does not make it absolutely
uncaused or independent of a continuum; it establishes only that it does not
require the corresponding Consciousness to be presently occurring.

**`sahabhūhetu`**

The Bhāṣya recalls the earlier doctrine of coexistent cause. Meditation-born
and Pure restraint follow Consciousness as co-occurring
determinations. Prātimokṣa restraint has a different mode of continuation.

## 8. Logical Determination

**Three bearers**

```text
prātimokṣa restraint
    → the eight disciplinary classes

meditation-born restraint
    → whoever is endowed with dhyāna
    → sāmantaka included by extended designation

Pure restraint
    → noble persons
    → trainees and non-trainees
```

The relation at issue is `samanvāgama`, possession or endowment. The bearer is
not the restraint, and the restraint is not reduced to a verbal description
of the bearer.

**Two modes of persistence**

```text
mind-following persistence
    meditation-born restraint
    Pure restraint

non-mind-following continuation
    prātimokṣa restraint
```

“Non-mind-following” must not be expanded into “uncaused,” “eternal,” or
“independent of all Consciousness.” It means that the restraint continues
when another Consciousness occurs and even in a mindless state.

**The Bhāṣya’s contrastive proof**

```text
if restraint R requires its corresponding present Consciousness C,
then R is cittānuvartin

dhyāna restraint requires corresponding meditative Consciousness
Pure restraint follows corresponding Consciousness

therefore the latter two are cittānuvartin
```

But:

```text
prātimokṣa restraint continues with another Consciousness
prātimokṣa restraint continues without present Consciousness

therefore prātimokṣa restraint is not cittānuvartin
```

**Outward similarity does not determine the restraint**

An undertaken discipline and prātimokṣa restraint may resemble one another at
the level of observable conduct. The Bhāṣya distinguishes them through their
orientation:

```text
undertaken discipline dependent upon bhava
    ≠
restraint tending toward complete release from evil
```

The practical determination is therefore not exhausted by the visible deed.
Its end belongs to what kind of restraint it is.

Prātimokṣa restraint may continue when Consciousness changes or is absent. The counterexample fixes the scope of the last dual.

```nltk-sem
classes : Possess(eight_classes,discipline)
meditation : Possess(meditator,meditative)
noble : Possess(nobles,pure)
follow : FollowsMind(meditative) & FollowsMind(pure)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Possess(eight_classes,discipline)) & (Possess(meditator,meditative)) & (Possess(nobles,pure)) & (FollowsMind(meditative) & FollowsMind(pure))

# THEORY exception
# EXPECT exception T
ContinuesWithoutMind(discipline) & -FollowsMind(discipline)

# THEORY all_follow
# EXPECT all_follow F
all x.all y.(Possess(x,y) -> FollowsMind(y))
```

```nltk-valuation
eight_classes => eight_classes_d
discipline => discipline_d
meditator => meditator_d
meditative => meditative_d
nobles => nobles_d
pure => pure_d
Possess => {(eight_classes_d,discipline_d), (meditator_d,meditative_d), (nobles_d,pure_d)}
FollowsMind => {meditative_d, pure_d}
ContinuesWithoutMind => {discipline_d}
```

## 9. Interpretive Note

**Translation note.** The words “disciplinary classes,” “necessarily,” “restraint,” and “of the
three restraints” make explicit determinations supplied by the Bhāṣya. They
are not additional words of the kārikā.

**Restraint persists according to its ground**

VAK 4.16 showed restraint arising through the manifest and non-manifest
Aspects of a practical undertaking. VAK 4.17 now prevents those Aspects from
being treated as a single undifferentiated mechanism. A determination can
persist in more than one way.

Meditation-born restraint and Pure restraint are immediately
correlative with determinate Consciousness. When that Consciousness is
present, its restraint is present; when it is absent, that restraint does not
continue as though it had an independent substrate. Their form is
`cittānuvartin`: Consciousness and restraint occur together.

Prātimokṣa restraint has been acquired through an undertaking, but its
continuation is not tied to the uninterrupted presence of the acquisition
Consciousness. It can traverse different mental states and even a mindless
condition. The vow would not govern a life if it disappeared whenever
attention moved elsewhere.

This gives positive precision to `avijñapti`. It need not be imagined as a
hidden transcendent substance. It names a karmically effective determination
whose mode of persistence cannot be reduced to a presently manifest act or a
presently corresponding Consciousness.

**The practical Copula**

At the Organon level, the verse differentiates two operations of the practical
Copula:

```text
corresponding Consciousness
    ↔ its immediately accompanying restraint

undertaking
    → acquired practical determination
    → continuation through altered states
```

The first relation is reciprocal co-presence. The second is an instituted
continuity: the initial act establishes a determination that remains valid
through subsequent variation. Neither operation is adequately described by a
static “A is B.” Each states how a determination becomes effective in a
continuum.

This is the next turn of the wheel. The Middle does not merely project
`vijñapti` and `avijñapti`; it differentiates the modes by which their unity is
sustained. One form follows the present Consciousness. Another, once
instituted, holds across its alteration. The extremes are thus not detached
entities but functional Aspects of distinct practical relations.

This is an Organon reconstruction. Vasubandhu’s explicit claim is the narrower
technical distinction between the two mind-following restraints and the
non-mind-following continuation of prātimokṣa restraint.

**Contact with yama**

The controlled Yoga contact becomes sharper here. `Yama` must govern conduct
when the practitioner is not presently rehearsing the vow. In that respect,
prātimokṣa restraint displays the practical structure required by a durable
vow: an undertaking becomes a determination capable of continuing through
changing mental content.

The comparison does not identify Yoga’s yamas with the Buddhist eight classes
or with the Sarvāstivāda theory of avijñapti. It isolates a shared practical
problem: how a discipline becomes continuously efficacious rather than
remaining an occasional intention.

**Former Philosophical Translation.**
> The three forms of restraint are distributed according to their bearers
> and their grounds. Prātimokṣa restraint belongs to the eight classes that
> undertake it. Restraint born from meditative absorption belongs necessarily
> to one established in that absorption, and Pure restraint belongs
> to noble beings. The latter two accompany the Consciousness that grounds
> them; prātimokṣa restraint can continue when the present Consciousness has
> changed or is absent.

This translation includes the Bhāṣya’s contrastive criterion. “Grounds” is
interpretive language for expressing the different conditions of possession;
it is not a translation of a single Sanskrit term in the verse.

## 10. OWL++ Seed

```text
Class: Restraint
Class: PratimokshaRestraint
Class: MeditationBornRestraint
Class: PureRestraint
Class: DisciplinaryClass
Class: EightDisciplinaryClasses
Class: DhyanaPossessor
Class: NoblePerson
Class: Trainee
Class: NonTrainee
Class: Consciousness
Class: CorrespondingConsciousness
Class: DifferentConsciousness
Class: MindlessState
Class: UndertakenDiscipline
Class: BhavaDependentDiscipline
Class: LiberationOrientedRestraint
Class: MindFollowingRestraint
Class: NonMindFollowingRestraint

ObjectProperty: endowedWith
ObjectProperty: bornFromOrIn
ObjectProperty: follows
ObjectProperty: continuesDuring
ObjectProperty: orientedToward
ObjectProperty: dependsUpon
ObjectProperty: includesByExtension

EightDisciplinaryClasses SubClassOf
    endowedWith some PratimokshaRestraint

DhyanaPossessor SubClassOf
    endowedWith some MeditationBornRestraint

NoblePerson SubClassOf
    endowedWith some PureRestraint

Trainee SubClassOf NoblePerson
NonTrainee SubClassOf NoblePerson

MeditationBornRestraint SubClassOf Restraint
MeditationBornRestraint SubClassOf MindFollowingRestraint
MeditationBornRestraint SubClassOf
    follows some CorrespondingConsciousness

PureRestraint SubClassOf Restraint
PureRestraint SubClassOf MindFollowingRestraint
PureRestraint SubClassOf
    follows some CorrespondingConsciousness

PratimokshaRestraint SubClassOf Restraint
PratimokshaRestraint SubClassOf NonMindFollowingRestraint
PratimokshaRestraint SubClassOf
    continuesDuring some DifferentConsciousness
PratimokshaRestraint SubClassOf
    continuesDuring some MindlessState

BhavaDependentDiscipline SubClassOf UndertakenDiscipline
LiberationOrientedRestraint SubClassOf Restraint

DisjointClasses:
    MindFollowingRestraint,
    NonMindFollowingRestraint

Constraint: NonMindFollowingDoesNotMeanUncaused
    NonMindFollowingRestraint
    does not imply
    unconditioned or eternal entity

Constraint: BearerIsNotRestraint
    endowedWith(x, r)
    does not imply
    x = r

Rule: LatterTwoFollowConsciousness
    MeditationBornRestraint(?r)
    -> MindFollowingRestraint(?r)

    PureRestraint(?r)
    -> MindFollowingRestraint(?r)

Rule: PratimokshaContinuesAcrossMentalChange
    PratimokshaRestraint(?r)
    and continuesDuring(?r, DifferentConsciousness)
    -> NonMindFollowingRestraint(?r)
```

The formal distinction is modal rather than substantial: it records whether
the restraint requires a corresponding present Consciousness, not whether the
restraint is conditioned at all.
