# VAK_6.58 — Regression, First Attainment, and Seeing

## 1. Sanskrit (Devanāgarī)

```sanskrit
गोत्राच्चतुर्णां पञ्चानां फलाद्धानिर्न पूर्वकात् ।
शैक्षानार्याश्च षड्गोत्राः संचारो नास्ति दर्शने ॥ ६.५८ ॥
```

## 2. Sanskrit (IAST)

```text
gotrāc caturṇāṃ pañcānāṃ phalād dhānir na pūrvakāt |
śaikṣānāryāś ca ṣaḍgotrāḥ saṃcāro nāsti darśane || 6.58 ||
```

*Kaḥ … kutaḥ parihīyate?* “Who falls away, and from what?”
The [Bhāṣya](VAK_6.58_bhasya.md) puts that question before the
verse. It quotes the first line on p. 374 and resumes the second
on p. 377. In between, the author endorses an objection to the
loss of arhatship allowed in the first line.

The text follows `vakobhau.txt` lines 1120–1121 and the four
quotations in [Pradhan, p. 374](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=197)
and [p. 377](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=198).
The standalone text leaves *hāniḥ* before *na*. The continuous
verse applies external sandhi. [Gokhale, p. 95, VI.59](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
ends with *dṛṅmārgeṇa na saṃcaret*, “one would not make the
transition by the Path of Seeing.” That reading uses an instrumental
and an optative. The text studied here uses a locative and *asti*.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| **gotrāt** | neuter ablative singular | from a disposition |
| **caturṇām** | genitive plural numeral | of four kinds of arhat |
| **pañcānām** | genitive plural numeral | of five kinds of arhat |
| **phalāt** | neuter ablative singular | from the fruit |
| **hāniḥ** | feminine nominative singular | loss, falling away |
| **na** | negation | excludes the original attainment in each case |
| **pūrvakāt** | neuter ablative singular adjective | from the first [disposition or fruit] |
| **śaikṣa-** | first stem of a copulative compound | trainees |
| **anāryāḥ** | final member, masculine nominative plural | non-noble persons, glossed as ordinary persons |
| **ca** | additive particle | these people too |
| **ṣaṭ-gotrāḥ** | masculine nominative plural possessive compound | of six kinds by disposition |
| **saṃcāraḥ** | masculine nominative singular | transition, specified as a change of faculties |
| **na** | negation | denies occurrence during Seeing |
| **asti** | third person singular present of √as | occurs, exists |
| **darśane** | neuter locative singular | during Seeing, glossed *darśanamārge* |

```text
# tokens: gotrāt caturṇām pañcānām phalāt hāniḥ na₁ pūrvakāt śaikṣa- anāryāḥ ca ṣaṭ-gotrāḥ saṃcāraḥ na₂ asti darśane
```

## 4. Grammar

**Two questions cross in one sentence.** The answer begins with
the object of loss, then gives the two counts, then the second
object. Expand in the order of the prose.

| Who? | From what? | Shared noun |
|---|---|---|
| *caturṇām* | *gotrāt* | *hāniḥ* |
| *pañcānām* | *phalāt* | *hāniḥ* |

*Gotrāt + caturṇām* gives *gotrāc caturṇām*. In *phalāt +
hāniḥ* the final stop voices and *h* takes the corresponding
aspirated stop, giving *phalād dhāniḥ*. Before *na* the noun
appears as *hānir*. There is one noun of loss in the verse.
The commentary supplies *parihāṇiḥ* separately for each pair.

**One negative applies twice.** *Pūrvakāt* fits both neuter
ablatives. Supply *na pūrvakād gotrāt* and *na pūrvakāt phalāt*.
The two corresponding prose clauses each begin *yasya … yat*,
“whichever … is first for a given person.” The negative limits
the objects one can lose. It does not remove a person from
either count.

**Who else has a disposition?** Divide *śaikṣānāryāḥ* as
*śaikṣa + anāryāḥ*. The prose replaces the second member with
*pṛthagjana* in *śaikṣapṛthagjanāḥ*. The first member is a stem.
The final member bears the inflection of the pair. *Ca* adds
both groups to the arhats already discussed. The six dispositions
classify the members of each group.

**What cannot happen?** *Saṃcāraḥ* is the nominative subject
of *asti*. Read *saṃcāraḥ + na + asti* as *saṃcāro nāsti*.
The locative *darśane* limits the denial. The prose expands
it to the Path of Seeing and supplies the faculties as what
would change. It gives the impossibility of the requisite
application as the reason.

The grammar distinguishes the two occurrences of *na* by index.
It ties each numeral to the ablative confirmed by the prose,
supplies the scope of the first negative twice and gives the
second its own verb. `Eligible` records the classes in the
received account. §8 tests its application to particular histories.

```nltk-fcfg
% start S
# tokens: gotrāt caturṇām pañcānām phalāt hāniḥ na₁ pūrvakāt śaikṣa- anāryāḥ ca ṣaṭ-gotrāḥ saṃcāraḥ na₂ asti darśane
S[SEM=<(?loss & ?types & ?block)>] -> LOSS[SEM=?loss] TYPES[SEM=?types] BLOCK[SEM=?block]
LOSS[SEM=<(?lose(?four,?gotra) & ?lose(?five,?fruit) & ?limit(?gotra) & ?limit(?fruit))>] -> DISPOSITION[CASE=abl,GEN=?g,NUM=sg,SEM=?gotra] FOUR[CASE=gen,NUM=pl,SEM=?four] FIVE[CASE=gen,NUM=pl,SEM=?five] FRUIT[CASE=abl,GEN=?g,NUM=sg,SEM=?fruit] DECLINE[CASE=nom,NUM=sg,SEM=?lose] LIMIT[GEN=?g,SEM=?limit]
LIMIT[GEN=?g,SEM=<\x.-LoseFrom(?first,x)>] -> NEG[SCOPE=original] FIRST[CASE=abl,NUM=sg,GEN=?g,SEM=?first]
TYPES[SEM=<(?six(?a) & ?six(?b))>] -> TRAINING[FORM=stem,SEM=?a] ORDINARY[CASE=nom,GEN=?g,NUM=?n,SEM=?b] ALSO[ROLE=addition] SIX[CASE=nom,GEN=?g,NUM=?n,SEM=?six]
BLOCK[SEM=<-?occurs(?event,?time)>] -> CHANGE[CASE=nom,NUM=?n,SEM=?event] NEG[SCOPE=verb] VERB[NUM=?n,PERSON=third,SEM=?occurs] WHEN[CASE=loc,GEN=n,NUM=sg,SEM=?time]
DISPOSITION[CASE=abl,GEN=n,NUM=sg,SEM=<disposition>] -> 'gotrāt'
FOUR[CASE=gen,NUM=pl,SEM=<four>] -> 'caturṇām'
FIVE[CASE=gen,NUM=pl,SEM=<five>] -> 'pañcānām'
FRUIT[CASE=abl,GEN=n,NUM=sg,SEM=<fruit>] -> 'phalāt'
DECLINE[CASE=nom,NUM=sg,SEM=<\x y.Eligible(vaibhasika,x,y)>] -> 'hāniḥ'
NEG[SCOPE=original] -> 'na₁'
FIRST[CASE=abl,GEN=n,NUM=sg,SEM=<first>] -> 'pūrvakāt'
TRAINING[FORM=stem,SEM=<trainees>] -> 'śaikṣa-'
ORDINARY[CASE=nom,GEN=m,NUM=pl,SEM=<ordinary>] -> 'anāryāḥ'
ALSO[ROLE=addition] -> 'ca'
SIX[CASE=nom,GEN=m,NUM=pl,SEM=<\x.ClassifiedBy(x,six)>] -> 'ṣaṭ-gotrāḥ'
CHANGE[CASE=nom,NUM=sg,SEM=<transition>] -> 'saṃcāraḥ'
NEG[SCOPE=verb] -> 'na₂'
VERB[NUM=sg,PERSON=third,SEM=<\x y.OccursIn(x,y)>] -> 'asti'
WHEN[CASE=loc,GEN=n,NUM=sg,SEM=<seeing>] -> 'darśane'
```

```nltk-dep
'hāniḥ' -> 'gotrāt' | 'phalāt' | 'pūrvakāt' | 'ṣaṭ-gotrāḥ' | 'asti'
'gotrāt' -> 'caturṇām'
'phalāt' -> 'pañcānām'
'pūrvakāt' -> 'na₁'
'ṣaṭ-gotrāḥ' -> 'anāryāḥ' | 'ca'
'anāryāḥ' -> 'śaikṣa-'
'asti' -> 'saṃcāraḥ' | 'na₂' | 'darśane'
```

## 5. Translation

### Literal Translation

> From disposition there is loss for four, from fruit for five,
> but never from what was first. Trainees and non-noble persons
> too are of six dispositions. No transition occurs during Seeing.

### Bhāṣya-informed study translation

> On the Vaibhāṣika account, four kinds of arhat can fall from a
> disposition acquired later and five from the fruit of arhatship.
> No one loses the original disposition or the first fruit attained.
> Trainees and ordinary persons also fall into six kinds by disposition.
> The faculties cannot change during the Path of Seeing.

## 6. Philosophical Translation

“I can no longer enter the Dhyāna that I once commanded.”
What has been lost? Before concluding that an affliction has
returned, we must show how its power to arise survived the
Knowing that exhausted it. That is what the long interruption
in the verse asks us to do.

## 7. Technical Vocabulary

**Hāni and parihāṇi.** A single noun in the verse becomes a
series of questions in the prose. In each case ask what the
ablative names. [The full translation](VAK_6.58_bhasya.md#3-continuous-translation)
keeps the order of the questions.

| Point of departure | Meaning of loss | Scope |
|---|---|---|
| *gotrāt* | Losing a stronger disposition acquired later | Types 2–5 in [6.56](VAK_6.56.md) |
| *phalāt* | Losing the fruit of arhatship | Types 1–5 in the Vaibhāṣika account |
| *dṛṣṭadharmasukhavihārebhyaḥ* | Losing mastery over pleasant abiding in this life | Admitted in the argument against loss of arhatship |
| *darśanaheyakleśaprahāṇāt* | Reversal of the abandonment effected by Seeing | Excluded by the argument from the character of views |

**Pūrvaka.** The original disposition is made firm across two
stages of practice. The protection of the first fruit receives
a separate explanation. Stream-entry must be first whenever
it is attained. Once-Return and Non-Return each admit two
histories. The practitioner who has already abandoned the
relevant grades of passion can attain one of them directly at
the sixteenth moment. Compare [6.30](VAK_6.30.md) and
[6.31](VAK_6.31.md). The practitioner's first fruit is the
one protected by *na pūrvakāt*.

**Avastuka and vitathālambana.** A false determination can
have a real Support. The argument distinguishes the Thing
that is there, Form for example, from the self that a view
attributes to it. A disagreeable feature can be there too.
A momentary reaction to it and the deliberate determination
“this is a self” therefore pose different problems after Seeing.
See the [reconstruction of the rope example](VAK_6.58_bhasya.md#52-a-thing-its-support-and-the-determination-made-of-it).

**Sāmayikī vimukti.** In [6.56](VAK_6.56.md) the first five
arhats were called liberated in dependence on an occasion.
[6.57](VAK_6.57.md) explained that Samādhi can become present
at will for the sixth. The new question is whether a designation
of a **person** tells us what the **liberation** that depends on
an occasion consists in. The Sautrāntika argument accepts the
designation of the arhat and identifies the contingent liberation
with Dhyāna. Its key distinction is between *nityānugatatva*,
constant accompaniment, and *punaḥ punar eṣaṇīyatva*, having
to seek something repeatedly.

**Prayoga.** [6.28](VAK_6.28.md) gives Seeing fifteen moments.
Yaśomitra explains that there is no interval in that sequence
for the application required to change faculties. The final
examples of an ordinary person and a faith-resolved trainee
answer the immediate question about those two groups. For the
possibility of sharpening beyond training see [6.57](VAK_6.57.md#7-technical-vocabulary).

## 8. Logical Determination

`Eligible` gives the two counts. `Risk` expands each count by
type, with the school and object kept explicit. Here `fruit`
in the school dispute denotes arhatship. `LoseFrom` distinguishes
original from later attainments in the initial classification.
A later acquisition is a possible object of loss only within
the limits of the relevant type and account.

`FirstFor` and `MayLoseFruit` compare two sample histories of
Non-Return. The later case represents attainment through a mundane
Path. `Course` enumerates the common three outcomes and the extra
returns by type across histories. A return to training is one
outcome. It is distinct from moving to a lower disposition while
remaining an arhat.

`Risk(sautrantika,fallible,abiding)` is the concession. The
next test tries to substitute arhatship for abiding. `Endorses`
records the judgment at [375|12–13] separately from the received
classification voiced in the verse.

The final two cases reconstruct the argument by reasoning under
the Sautrāntika premises. `effective` is a case where the antidote
has eliminated the power of recurrence. `residual` is a case
where that power remains. These two cases test the dilemma.
They make no assignment of an individual's school affiliation.

```nltk-sem
loss : (Eligible(vaibhasika,four,disposition) & Eligible(vaibhasika,five,fruit))
protected : (-LoseFrom(first,disposition) & -LoseFrom(first,fruit))
seeing : -OccursIn(transition,seeing)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Eligible(vaibhasika,four,disposition) & Eligible(vaibhasika,five,fruit) & -LoseFrom(first,disposition) & -LoseFrom(first,fruit) & ClassifiedBy(trainees,six) & ClassifiedBy(ordinary,six) & -OccursIn(transition,seeing))
# THEORY counts
# EXPECT counts T
all x.((Risk(vaibhasika,x,disposition) <-> Member(x,four)) & (Risk(vaibhasika,x,fruit) <-> Member(x,five)))
# THEORY later
# EXPECT later T
(LoseFrom(later,disposition) & LoseFrom(later,fruit))
# THEORY first_personal
# EXPECT first_personal T
all x y.(FirstFor(x,y) -> -MayLoseFruit(x,y))
# THEORY two_histories
# EXPECT two_histories T
(FirstFor(direct,nonreturn) & FirstFor(gradual,streamentry) & LaterMundane(gradual,nonreturn) & MayLoseFruit(gradual,nonreturn))
# THEORY false_view
# EXPECT false_view T
(HasSupport(selfview,truths) & Imputes(selfview,self) & -PresentIn(self,form) & PresentIn(agreeable,form))
# THEORY concession
# EXPECT concession T
(Risk(sautrantika,fallible,abiding) & -exists x.Risk(sautrantika,x,fruit) & Endorses(author,nofruitloss))
# THEORY substitution
# EXPECT substitution F
all x.(Risk(sautrantika,x,abiding) -> Risk(sautrantika,x,fruit))
# THEORY two_tasks
# EXPECT two_tasks T
(Task(occasion,produce) & Task(unshakeable,realize))
# THEORY transition
# EXPECT transition T
(Requires(transition,application) & -OccursIn(application,seeing) & OccursIn(transition,ordinary) & OccursIn(transition,faithresolved))
# THEORY antidote
# EXPECT antidote T
all x.(Case(x) -> ((Effective(x) -> -CanRecur(x)) & (-Effective(x) -> SeedRemains(x)) & (SeedRemains(x) -> -Exhausted(x)) & (Arhat(x) -> Exhausted(x))))
# THEORY recurrence
# EXPECT recurrence F
exists x.(Case(x) & Arhat(x) & CanRecur(x))
```

```nltk-valuation
vaibhasika => vaibhasika
sautrantika => sautrantika
four => four
five => five
six => six
disposition => disposition
fruit => fruit
first => first
later => later
trainees => trainees
ordinary => ordinary
transition => transition
seeing => seeing
application => application
faithresolved => faithresolved
direct => direct
gradual => gradual
nonreturn => nonreturn
streamentry => streamentry
selfview => selfview
truths => truths
self => self
form => form
agreeable => agreeable
fallible => fallible
abiding => abiding
author => author
nofruitloss => nofruitloss
occasion => occasion
unshakeable => unshakeable
produce => produce
realize => realize
Eligible => {(vaibhasika,four,disposition),(vaibhasika,five,fruit)}
Member => {(volition,four),(guarding,four),(steady,four),(penetration,four),(fallible,five),(volition,five),(guarding,five),(steady,five),(penetration,five)}
Risk => {(vaibhasika,volition,disposition),(vaibhasika,guarding,disposition),(vaibhasika,steady,disposition),(vaibhasika,penetration,disposition),(vaibhasika,fallible,fruit),(vaibhasika,volition,fruit),(vaibhasika,guarding,fruit),(vaibhasika,steady,fruit),(vaibhasika,penetration,fruit),(sautrantika,fallible,abiding)}
LoseFrom => {(later,disposition),(later,fruit)}
ClassifiedBy => {(trainees,six),(ordinary,six),(arhats,six)}
FirstFor => {(direct,nonreturn),(gradual,streamentry)}
LaterMundane => {(gradual,nonreturn)}
MayLoseFruit => {(gradual,nonreturn)}
Course => {(fallible,final),(fallible,change),(fallible,training),(volition,final),(volition,change),(volition,training),(volition,fallible),(guarding,final),(guarding,change),(guarding,training),(guarding,fallible),(guarding,volition),(steady,final),(steady,change),(steady,training),(steady,fallible),(steady,volition),(steady,guarding),(penetration,final),(penetration,change),(penetration,training),(penetration,fallible),(penetration,volition),(penetration,guarding),(penetration,steady)}
HasSupport => {(selfview,truths)}
Imputes => {(selfview,self)}
PresentIn => {(agreeable,form)}
Endorses => {(author,nofruitloss)}
Task => {(occasion,produce),(unshakeable,realize)}
Requires => {(transition,application)}
OccursIn => {(transition,ordinary),(transition,faithresolved)}
Case => {effective,residual}
Effective => {effective}
SeedRemains => {residual}
Exhausted => {effective}
Arhat => {effective}
CanRecur => {residual}
```

## 9. Interpretive Note

**The author's choice.** The first line of the verse permits five
types to fall from the fruit. The Bhāṣya's *eṣa eva ca nyāyaḥ*
backs the Sautrāntika denial of that loss. [Yaśomitra, p. 588](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
makes the attribution explicit. This requires a qualification
to our reading of [6.50](VAK_6.50.md). The possibility of
regression explains the distribution of Knowing in the account
given there. Once the author disputes that possibility, the
explanation itself needs to be reconsidered. This passage supplies
no replacement table of immediate successors.

**Organon reading.** Our question about the moment beyond the
End now divides. Has the power of the afflictions to arise been
exhausted? Can the practitioner bring a particular Samāpatti
to presence now? An interruption of mastery answers the second
question. The first calls for an account of what could generate
the affliction anew. That is why the seed enters the argument.

The earlier question about the Copular Middle returns in
*asadālambanās tarhi*. If the self is absent, what does the
judgment take as Support? Form is given. Agency, experience
and control are predicated of a supposed self. The error lies
in what the judgment puts there. The difference between the
existence of the Support and the truth of the predication is
what makes the argument about Seeing possible.

## 10. OWL++ Seed

```text
Class: OriginalDisposition
  SanskritLabel: prathama-gotra
Class: AcquiredDisposition
Class: FirstFruitForPerson
Class: DispositionRegression
  SanskritLabel: gotra-parihāṇi
Class: FruitRegression
  SanskritLabel: phala-parihāṇi
Class: LossOfMastery
  SanskritLabel: vaśitvabhraṃśa
Class: PleasantAbiding
  SanskritLabel: dṛṣṭadharmasukhavihāra
Class: PathOfSeeing
Class: FacultyTransition
  SanskritLabel: indriyasaṃcāra
Class: PreparatoryApplication
  SanskritLabel: prayoga
Class: VaibhasikaPosition
Class: SautrantikaPosition

ObjectProperty: requires
ObjectProperty: excludes
ObjectProperty: asserts
ObjectProperty: endorses
ObjectProperty: concerns

FacultyTransition requires PreparatoryApplication
PathOfSeeing excludes PreparatoryApplication
VaibhasikaPosition asserts PossibleRegressionFromArhatFruit
SautrantikaPosition asserts IrreversibilityOfArhatship
BhasyaAuthor endorses IrreversibilityOfArhatship
LossOfMastery concerns PleasantAbiding

KārikāRule: Four can lose a later disposition and five the fruit in the received account.
BhāṣyaRule: Determine the first disposition and first fruit separately for each person.
BhāṣyaRule: The Sautrāntikas allow loss of mastery while denying loss of arhatship.
ProjectRule: A failure to bring Samādhi to presence cannot by itself establish recurrence of an affliction.
```
