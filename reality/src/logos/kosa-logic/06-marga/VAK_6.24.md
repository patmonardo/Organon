# VAK_6.24 — One Sitting and the Prior Liberation Root

## 1. Sanskrit (Devanāgarī)

```sanskrit
आबोधेः सर्वमेकत्र ध्यानान्त्ये शास्तृखड्गयोः ।
प्राक्तेभ्यो मोक्षभागीयं क्षिप्रं मोक्षस्त्रिभिर्भवैः ॥ ६.२४ ॥
```

## 2. Sanskrit (IAST)

```text
ābodheḥ sarvam ekatra dhyānāntye śāstṛkhaḍgayoḥ |
prāk tebhyo mokṣabhāgīyaṃ kṣipraṃ mokṣas tribhir bhavaiḥ || 6.24 ||
```

One sitting and three lives measure different stretches of
practice. The first line follows two practitioners up to
Awakening. The second asks what must already have happened
before the roots conducive to penetration arise.

Compare `vakobhau.txt`, lines 1052–1053, [Pradhan, pp. 348–349,
VI.24](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=184)
and [Gokhale, p. 93, VI.25](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
The study retains the local *dhyānāntye*. Gokhale has
*dhyāne ’ntye*, “in the last Dhyāna.”

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *ā bodheḥ* | limit particle with ablative singular of *bodhi* | up to Awakening |
| *sarvam* | neuter nominative singular | the whole course specified in the gloss |
| *ekatra* | locative adverb | in one place, glossed as one sitting |
| *dhyāna-antye* | locative singular, compound with *antya* | in the last Dhyāna |
| *śāstṛ-khaḍgayoḥ* | genitive dual, coordinative compound | for the Teacher and the rhinoceros-like one |
| *prāk* | adverb governing an ablative | before |
| *tebhyaḥ* | neuter ablative plural of *tad* | those roots conducive to penetration |
| *mokṣa-bhāgīyam* | neuter nominative singular | the wholesome root conducive to liberation |
| *kṣipram* | adverbial accusative | at the quickest |
| *mokṣaḥ* | masculine nominative singular | liberation |
| *tribhiḥ* | instrumental masculine plural of *tri* | three |
| *bhavaiḥ* | instrumental masculine plural of *bhava* | through existences, glossed as births |

```text
# tokens: ā bodheḥ sarvam ekatra dhyāna-antye śāstṛ-khaḍgayoḥ prāk tebhyaḥ mokṣa-bhāgīyam kṣipram mokṣaḥ tribhiḥ bhavaiḥ
```

## 4. Grammar

**The range of *sarvam*.** *Ā bodheḥ* supplies the endpoint.
The commentary supplies the beginning with *nirvedhabhāgīyāny
ārabhya*, “beginning with the roots conducive to penetration.”
Its *ekatraivāsane* resolves the adverb *ekatra*. The dual
*tayoḥ* resumes the two practitioners together.

**Where is the last Dhyāna?** The long *ā* in *dhyānāntye*
admits the division *dhyāna + antye*. Gokhale's two locatives
make the agreement explicit. The commentary gives *caturtham
eva dhyānaṃ niśritya*, “relying on the fourth Dhyāna alone.”

**Before what?** *Tebhyaḥ* becomes *tebhyo* before *m*.
Its plural resumes the roots, whereas the practitioners were
dual. The prose supplies *utpādayitavyam*, “must be produced,”
agreeing with the singular *mokṣabhāgīyam*.

**A minimum.** *Mokṣaḥ* becomes *mokṣas* before *t* and
*tribhiḥ* becomes *tribhir* before *bh*. The commentary's
*sarvasvalpam* and its three ordinal expressions fix the
force of *kṣipram*. The instrumental counts births. The
grammar assigns the minimum to the course beginning with
the liberation root.

```nltk-fcfg
% start S
# tokens: ā bodheḥ sarvam ekatra dhyāna-antye śāstṛ-khaḍgayoḥ prāk tebhyaḥ mokṣa-bhāgīyam kṣipram mokṣaḥ tribhiḥ bhavaiḥ
S[SEM=<(?course & ?prior & ?minimum)>] -> COURSE[SEM=?course] PRIOR[SEM=?prior] MINIMUM[SEM=?minimum]
COURSE[SEM=<(?end(?c,?e) & ?one(?c) & ?ground(?c) & ?who(?c))>] -> LIMIT[SEM=?end] AWAKENING[CASE=abl,NUM=sg,SEM=?e] WHOLE[CASE=nom,NUM=sg,SEM=?c] ONE[SEM=?one] LAST[CASE=loc,NUM=sg,SEM=?ground] PAIR[CASE=gen,NUM=du,SEM=?who]
PRIOR[SEM=<?before(?root,?them)>] -> BEFORE[SEM=?before] THOSE[CASE=abl,NUM=pl,SEM=?them] ROOT[CASE=nom,NUM=sg,SEM=?root]
MINIMUM[SEM=<?min(?goal,?n,?unit)>] -> QUICK[SEM=?min] GOAL[CASE=nom,NUM=sg,SEM=?goal] THREE[CASE=ins,NUM=?p,GEN=?g,SEM=?n] LIVES[CASE=ins,NUM=?p,GEN=?g,SEM=?unit]
LIMIT[SEM=<\x y.EndsAt(x,y)>] -> 'ā'
AWAKENING[CASE=abl,NUM=sg,SEM=<awakening>] -> 'bodheḥ'
WHOLE[CASE=nom,NUM=sg,SEM=<course>] -> 'sarvam'
ONE[SEM=<\x.OneSitting(x)>] -> 'ekatra'
LAST[CASE=loc,NUM=sg,SEM=<\x.ReliesOn(x,fourth)>] -> 'dhyāna-antye'
PAIR[CASE=gen,NUM=du,SEM=<\x.(AppliesTo(x,teacher) & AppliesTo(x,solitary))>] -> 'śāstṛ-khaḍgayoḥ'
BEFORE[SEM=<\x y.Precedes(x,y)>] -> 'prāk'
THOSE[CASE=abl,NUM=pl,SEM=<penetrationroots>] -> 'tebhyaḥ'
ROOT[CASE=nom,NUM=sg,SEM=<liberationroot>] -> 'mokṣa-bhāgīyam'
QUICK[SEM=<\x y z.Minimum(x,y,z)>] -> 'kṣipram'
GOAL[CASE=nom,NUM=sg,SEM=<liberation>] -> 'mokṣaḥ'
THREE[CASE=ins,NUM=pl,GEN=m,SEM=<three>] -> 'tribhiḥ'
LIVES[CASE=ins,NUM=pl,GEN=m,SEM=<births>] -> 'bhavaiḥ'
```

```nltk-dep
'sarvam' -> 'bodheḥ' | 'ekatra' | 'dhyāna-antye' | 'śāstṛ-khaḍgayoḥ' | 'mokṣa-bhāgīyam' | 'mokṣaḥ'
'bodheḥ' -> 'ā'
'mokṣa-bhāgīyam' -> 'prāk'
'prāk' -> 'tebhyaḥ'
'mokṣaḥ' -> 'kṣipram' | 'bhavaiḥ'
'bhavaiḥ' -> 'tribhiḥ'
```

## 5. Translation

### Literal Translation

> For the Teacher and the rhinoceros-like one, everything up
> to Awakening in one place, in the last Dhyāna. Before those
> [roots], the one conducive to liberation. At the quickest,
> liberation through three existences.

### Bhāṣya-informed study translation

> For the Buddha and the rhinoceros-like Pratyekabuddha, the
> course from the roots conducive to penetration through Awakening
> takes place in one sitting, relying on the fourth Dhyāna.
> A root conducive to liberation must precede those roots.
> The quickest course to liberation takes three births.

## 6. Philosophical Translation

> If I begin counting when I sit down, I miss what made this
> sitting possible. If I begin with the first orientation
> toward liberation, I can ask how it matured into the power
> to see.

The Organon reading follows the change of starting point.
The text itself supplies the image of seed, crop and fruit.

## 7. Technical Vocabulary

**Śāstṛ and khaḍga.** The Teacher is the Buddha. The gloss
expands *khaḍga* to *khaḍgaviṣāṇakalpa*, comparable to a
rhinoceros horn. The specification matters for the exception
to the lineage rule of [6.23](VAK_6.23.md).

**Bodhi — Awakening.** The gloss names Knowledge of exhaustion
and Knowledge of non-arising together. Compare [7.07](../07-jnana/VAK_7.07.md).

**Mokṣabhāgīya and nirvedhabhāgīya.** The earlier root orients
the continuum toward liberation. The four roots formed through
cultivation prepare penetration. [6.25](VAK_6.25.md) specifies
how the earlier root is formed.

## 8. Logical Determination

The sitting has an endpoint and two reported starting points.
The minimum course has three successive births. The assignment
of the Noble Path to the third birth belongs to the example
of that minimum. The two accounts answer different questions,
and the text does not assign the Teacher's sitting a numbered
birth in the example.

```nltk-sem
sitting : (EndsAt(course,awakening) & OneSitting(course) & ReliesOn(course,fourth) & AppliesTo(course,teacher) & AppliesTo(course,solitary))
priority : Precedes(liberationroot,penetrationroots)
minimum : Minimum(liberation,three,births)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(EndsAt(course,awakening) & OneSitting(course) & ReliesOn(course,fourth) & AppliesTo(course,teacher) & AppliesTo(course,solitary) & Precedes(liberationroot,penetrationroots) & Minimum(liberation,three,births))
# THEORY starts
# EXPECT starts T
(Starts(main,penetrationroots) & Starts(others,impure))
# THEORY awakening
# EXPECT awakening T
(Includes(awakening,exhaustion) & Includes(awakening,nonarising))
# THEORY order
# EXPECT order T
(InBirth(first,liberationroot) & InBirth(second,penetrationroots) & InBirth(third,noblepath))
# THEORY continuum
# EXPECT continuum T
(Phase(first,entry) & Phase(second,maturation) & Phase(third,release))
# THEORY first_birth
# EXPECT first_birth F
(InBirth(first,liberationroot) & InBirth(first,penetrationroots))
# THEORY one_sitting_one_birth
# EXPECT one_sitting_one_birth F
(OneSitting(course) & Minimum(liberation,one,births))
```

```nltk-valuation
course => course
awakening => awakening
fourth => fourth
teacher => teacher
solitary => solitary
liberationroot => liberationroot
penetrationroots => penetrationroots
liberation => liberation
three => three
births => births
main => main
others => others
impure => impure
exhaustion => exhaustion
nonarising => nonarising
first => first
second => second
third => third
noblepath => noblepath
entry => entry
maturation => maturation
release => release
one => one
EndsAt => {(course,awakening)}
OneSitting => {course}
ReliesOn => {(course,fourth)}
AppliesTo => {(course,teacher),(course,solitary)}
Precedes => {(liberationroot,penetrationroots)}
Minimum => {(liberation,three,births)}
Starts => {(main,penetrationroots),(others,impure)}
Includes => {(awakening,exhaustion),(awakening,nonarising)}
InBirth => {(first,liberationroot),(second,penetrationroots),(third,noblepath)}
Phase => {(first,entry),(second,maturation),(third,release)}
```

## 9. Interpretive Note

In [6.20](VAK_6.20.md) the question was what the four roots
could bring about. *Prāk tebhyaḥ* turns the inquiry around.
What must already have been produced for those roots to arise?
The order in which the commentary discovers the presupposition
is the reverse of the order in which the continuum develops.

## 10. OWL++ Seed

```text
Class: LiberationConduciveRoot
  SanskritLabel: mokṣabhāgīya
Class: PenetrationConduciveRoot
  SanskritLabel: nirvedhabhāgīya
Class: NoblePath
Class: Awakening
Class: FourthDhyāna
Class: OneSittingSequence
Class: ThreeLifeSequence
Class: LiberativeEntry
  SanskritLabel: avatāra
Class: Maturation
  SanskritLabel: paripāka
Class: Liberation
  SanskritLabel: vimukti
Class: LiberativeAspiration

ObjectProperty: precedes
ObjectProperty: supportedBy
ObjectProperty: completedWithin
ObjectProperty: maturesInto
ObjectProperty: governedBy

LiberationConduciveRoot precedes PenetrationConduciveRoot
PenetrationConduciveRoot precedes NoblePath

TeacherSequence Facts:
  supportedBy FourthDhyāna
  completedWithin OneSittingSequence
  maturesInto Awakening

RhinocerosLikePratyekabuddhaSequence Facts:
  supportedBy FourthDhyāna
  completedWithin OneSittingSequence
  maturesInto Awakening

ThreeLifeSequence Structure:
  LiberativeEntry precedes Maturation
  Maturation precedes Liberation

LiberationConduciveAction governedBy LiberativeAspiration

Constraint: Penetration-conducive roots require a prior liberation-conducive root.
Constraint: The three-life sequence states the quickest course, not every practitioner's timetable.
BhāṣyaRule: Liberation-conducive discriminative comprehension is hearing-born or reflection-born, not cultivation-born.
```
