# VAK_6.56 — Six Arhats and Two Modes of Liberation

## 1. Sanskrit (Devanāgarī)

```sanskrit
षडर्हन्तो मतास्तेषां पञ्च श्रद्धाधिमुक्तिजाः ।
विमुक्तिः सामयिक्येषामकोप्याकोप्यधर्मणः ॥ ६.५६ ॥
```

## 2. Sanskrit (IAST)

```text
ṣaḍarhanto matās teṣāṃ pañca śraddhādhimuktijāḥ |
vimuktiḥ sāmayiky eṣām akopyākopyadharmaṇaḥ || 6.56 ||
```

The [Bhāṣya](VAK_6.56_bhasya.md) opens by quoting [6.50](VAK_6.50.md).
“If the arhat is immovable” was the condition under which Knowing
of non-arising immediately followed Knowing of exhaustion. Who
satisfies that condition?

Follow `vakobhau.txt` lines 1116–1117 and [Pradhan, pp. 372–373](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=196)
for *ṣaḍ arhanto* and *śraddhādhimuktijāḥ*. The standalone text
leaves *matāḥ* before *teṣām*. The text above applies external
sandhi. [Gokhale, p. 95, VI.57](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
reverses the opening noun and numeral and reads *śraddhādhimuktajāḥ*.
Both forms of the compound deserve attention.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| **ṣaṭ** | numeral, nominative plural here | six |
| **arhantaḥ** | masculine nominative plural | arhats, counted by kind |
| **matāḥ** | past passive participle of √man, masculine nominative plural | are recognized |
| **teṣām** | masculine genitive plural of *tad* | of those six, partitive |
| **pañca** | numeral, nominative plural here | five [arhats] |
| **śraddhā-adhimukti-jāḥ** | masculine nominative plural, compound in *-ja* | arisen from prior resolve through faith |
| **vimuktiḥ** | feminine nominative singular | liberation |
| **sāmayikī** | feminine nominative singular adjective from *samaya* | dependent on a suitable occasion |
| **eṣām** | masculine genitive plural of *etad* | of these five, possessive |
| **akopyā** | feminine nominative singular adjective | incapable of being shaken |
| **akopya-dharmaṇaḥ** | masculine genitive singular of *akopyadharman* | of the one of immovable disposition |

```text
# tokens: ṣaṭ arhantaḥ matāḥ teṣām pañca śraddhā-adhimukti-jāḥ vimuktiḥ sāmayikī eṣām akopyā akopya-dharmaṇaḥ
```

## 4. Grammar

**Six, then five.** Before the vowel of *arhantaḥ*, *ṣaṭ* gives
*ṣaḍ*. Read *arhantaḥ + matāḥ* as *arhanto matāḥ* and *matāḥ +
teṣām* as *matās teṣām*. The participle agrees with *arhantaḥ*.
In the next predication the noun is understood. *Teṣāṃ pañca*
selects five out of the six. *Śraddhādhimuktijāḥ* agrees with
those five.

**What has arisen?** The *i* in *-mukti-ja* refers to the
resolve, *adhimukti*. The variant *-mukta-ja* names the person,
*śraddhādhimukta*. Pradhan records the latter in the apparatus
at p. 372 n. 2 and the corresponding *-mukta-* in the prose at
p. 373 n. 1. [Yaśomitra, VI.58, p. 583](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
explains that the five themselves formerly held the status named
in [6.31](VAK_6.31.md). The compound speaks of an earlier stage
in the same person's training.

**Whose liberation?** In *sāmayiky eṣām*, final *ī* becomes
*y* before *e*. The Bhāṣya expands *eṣām* to *eṣāṃ pañcānām*.
The two genitive plurals thus have different referents and
different functions. *Teṣām* supplies the whole from which five
are selected. *Eṣām* tells us whose liberation is in question.

**One noun, twice predicated.** Divide the last pāda as
*akopyā + akopyadharmaṇaḥ*. The two adjacent vowels coalesce.
Supply *vimuktiḥ* again, as the prose does in reverse order,
*akopyadharmaṇas tv akopyā vimuktiḥ*. The feminine nominative
describes the liberation. The masculine genitive names its bearer.
The two occurrences of *akopya-* perform different grammatical work.

The grammar carries the two groups forward in the features
`WHOLE` and `PART`. The genitives recover those antecedents.
The two adjectives share the gender and number of *vimuktiḥ*.
The dependency tree attaches the second predicate to the first
and gives each its own possessor.

```nltk-fcfg
% start S
# tokens: ṣaṭ arhantaḥ matāḥ teṣām pañca śraddhā-adhimukti-jāḥ vimuktiḥ sāmayikī eṣām akopyā akopya-dharmaṇaḥ
S[SEM=<(?count & ?origin & ?modes)>] -> COUNT[WHOLE=?w,SEM=?count] ORIGIN[WHOLE=?w,PART=?p,SEM=?origin] MODES[PART=?p,SEM=?modes]
COUNT[WHOLE=?w,SEM=<?recognized(?kind,?w)>] -> SIX[CASE=nom,NUM=?n,REF=?w] ARHATS[CASE=nom,NUM=?n,GEN=?g,SEM=?kind] HELD[CASE=nom,NUM=?n,GEN=?g,SEM=?recognized]
ORIGIN[WHOLE=?w,PART=?p,SEM=<(Selected(?p,?w) & all x.(Member(x,?p) -> ?prior(x)))>] -> OFTHOSE[CASE=gen,NUM=pl,ROLE=partitive,REF=?w] FIVE[CASE=nom,NUM=?n,REF=?p] BORN[CASE=nom,GEN=m,NUM=?n,SEM=?prior]
MODES[PART=?p,SEM=<((all x.(Member(x,?p) -> Mode(x,?thing,?timely))) & Mode(?who,?thing,?steady))>] -> RELEASE[CASE=nom,GEN=?g,NUM=?n,SEM=?thing] TIMELY[CASE=nom,GEN=?g,NUM=?n,SEM=?timely] OFTHESE[CASE=gen,NUM=pl,ROLE=possessor,REF=?p] STEADY[CASE=nom,GEN=?g,NUM=?n,SEM=?steady] OWNER[CASE=gen,NUM=sg,GEN=m,SEM=?who]
SIX[CASE=nom,NUM=pl,REF=<six>] -> 'ṣaṭ'
ARHATS[CASE=nom,GEN=m,NUM=pl,SEM=<arhats>] -> 'arhantaḥ'
HELD[CASE=nom,GEN=m,NUM=pl,SEM=<\x y.Recognized(x,y)>] -> 'matāḥ'
OFTHOSE[CASE=gen,NUM=pl,ROLE=partitive,REF=<six>] -> 'teṣām'
FIVE[CASE=nom,NUM=pl,REF=<five>] -> 'pañca'
BORN[CASE=nom,GEN=m,NUM=pl,SEM=<\x.Prior(x,faithresolved)>] -> 'śraddhā-adhimukti-jāḥ'
RELEASE[CASE=nom,GEN=f,NUM=sg,SEM=<liberation>] -> 'vimuktiḥ'
TIMELY[CASE=nom,GEN=f,NUM=sg,SEM=<occasion>] -> 'sāmayikī'
OFTHESE[CASE=gen,NUM=pl,ROLE=possessor,REF=<five>] -> 'eṣām'
STEADY[CASE=nom,GEN=f,NUM=sg,SEM=<unshakeable>] -> 'akopyā'
OWNER[CASE=gen,GEN=m,NUM=sg,SEM=<fixed>] -> 'akopya-dharmaṇaḥ'
```

```nltk-dep
'matāḥ' -> 'arhantaḥ' | 'śraddhā-adhimukti-jāḥ' | 'sāmayikī'
'arhantaḥ' -> 'ṣaṭ'
'śraddhā-adhimukti-jāḥ' -> 'pañca'
'pañca' -> 'teṣām'
'sāmayikī' -> 'vimuktiḥ' | 'eṣām' | 'akopyā'
'akopyā' -> 'akopya-dharmaṇaḥ'
```

## 5. Translation

### Literal Translation

> Six arhats are recognized. Of them five are born of resolve
> through faith. The liberation of these depends on the occasion.
> That of the one of immovable disposition is unshakeable.

### Bhāṣya-informed study translation

> Six kinds of arhat are recognized. Five were formerly trainees
> resolved through faith. Their liberation of mind depends on a
> suitable occasion. The liberation of the arhat of immovable
> disposition cannot be shaken.

## 6. Philosophical Translation

All six can say that the work has been done. Which of them
can also know that it will never have to be done again?
The difference appears in the very next moment of Knowing.

## 7. Technical Vocabulary

**The six names.** The Bhāṣya supplies the list from a sūtra.
The stems below identify the six in their transmitted order.
[6.57](VAK_6.57_bhasya.md) takes up what each is capable of.

| Order | Stem | Term in the model | Liberation |
|---|---|---|---|
| 1 | *parihāṇadharman* | `fallible` | *sāmayikī* |
| 2 | *cetanādharman* | `volition` | *sāmayikī* |
| 3 | *anurakṣaṇādharman* | `guarding` | *sāmayikī* |
| 4 | *sthitākampya* | `steady` | *sāmayikī* |
| 5 | *prativedhanābhavya* | `penetration` | *sāmayikī* |
| 6 | *akopyadharman* | `fixed` | *akopyā* |

**Sāmayikī and kāntā.** Two adjectives qualify *cetovimuktiḥ*,
liberation of mind. The Bhāṣya explains why it is cherished
(*kāntā*) by the care taken to guard it. It explains dependence
on an occasion (*sāmayikī*) by the circumstances in which
Samādhi becomes present. The duty of care is continual.
The occasion may have to be awaited.

**Samayavimukta.** What is the relation between *samaya* and
*vimukta*? The commentary supplies a missing middle member,
*apekṣa*, “depending on.” Its example is a ghee pot. The
[Bhāṣya study](VAK_6.56_bhasya.md#5-translation-and-interpretation)
examines the two expansions of that example. In this explanation
the conditions are suitable requisites, health and place.
[6.57](VAK_6.57_bhasya.md) will also consider a reading in terms
of duration, introduced by *vā*.

**Akopyā.** The Bhāṣya explains *kopayitum aśakyatvāt*,
“because it cannot be shaken,” by *aparihāṇitaḥ*, “because
there is no falling away.” This supplies the link to the
conditional at [6.50](VAK_6.50_bhasya.md). Even the fourth
type, whose name suggests steadiness, belongs to the five.

## 8. Logical Determination

The valuation uses one representative for each disposition.
`Member` enumerates the two groups denoted by the numerals.
The tests count the members and check the five against the six.
`Prior` records what is affirmed of the five. The text leaves
open the history of the sixth here, so the implication runs in
one direction only.

`Mode` distinguishes the liberation of each representative from
`DependsOn`, which records the circumstances for Samādhi to
become present for the five. `Guard` records what calls for care.
The model distinguishes the possibility of falling from an actual
fall. The last case is a counterexample to the inference that
vulnerability makes regression inevitable.

`CanFollow` concerns the immediate successor of Knowing of
exhaustion. The tests compare each row with the two cases already
specified by 6.50. This is the account recalled at the opening of
the Bhāṣya. The later debate over falling away has its own grounds.

```nltk-sem
earlier : all x.(Member(x,five) -> Prior(x,faithresolved))
occasion : all x.(Member(x,five) -> Mode(x,liberation,occasion))
sixth : Mode(fixed,liberation,unshakeable)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Recognized(arhats,six) & Selected(five,six) & (all x.(Member(x,five) -> Prior(x,faithresolved))) & (all x.(Member(x,five) -> Mode(x,liberation,occasion))) & Mode(fixed,liberation,unshakeable))
# THEORY division
# EXPECT division T
all x.(Member(x,six) <-> (Member(x,five) | (x = fixed)))
# THEORY modes
# EXPECT modes T
all x.(Member(x,six) -> ((Mode(x,liberation,occasion) <-> Member(x,five)) & (Mode(x,liberation,unshakeable) <-> (x = fixed)) & -((x = fixed) & Member(x,five))))
# THEORY same_fruit
# EXPECT same_fruit T
all x.(Member(x,six) -> HasFruit(x,arhatship))
# THEORY care
# EXPECT care T
(Guard(five,liberation) & Cherished(five,liberation))
# THEORY circumstances
# EXPECT circumstances T
(DependsOn(five,manifestation,requisites) & DependsOn(five,manifestation,health) & DependsOn(five,manifestation,place))
# THEORY stability
# EXPECT stability T
all x.(Member(x,six) -> (Mode(x,liberation,unshakeable) <-> -MayFall(x)))
# THEORY successor
# EXPECT successor T
all x.(Member(x,six) -> (CanFollow(x,exhaustion,nonarising) <-> -MayFall(x)))
# THEORY fruit_suffices
# EXPECT fruit_suffices F
all x.(HasFruit(x,arhatship) -> CanFollow(x,exhaustion,nonarising))
# THEORY inevitable
# EXPECT inevitable F
all x.(MayFall(x) -> Falls(x))
```

```nltk-valuation
arhats => arhats
six => six
five => five
faithresolved => faithresolved
fixed => fixed
liberation => liberation
occasion => occasion
unshakeable => unshakeable
arhatship => arhatship
manifestation => manifestation
requisites => requisites
health => health
place => place
exhaustion => exhaustion
nonarising => nonarising
Recognized => {(arhats,six)}
Selected => {(five,six)}
Member => {(fallible,six),(volition,six),(guarding,six),(steady,six),(penetration,six),(fixed,six),(fallible,five),(volition,five),(guarding,five),(steady,five),(penetration,five)}
Prior => {(fallible,faithresolved),(volition,faithresolved),(guarding,faithresolved),(steady,faithresolved),(penetration,faithresolved)}
Mode => {(fallible,liberation,occasion),(volition,liberation,occasion),(guarding,liberation,occasion),(steady,liberation,occasion),(penetration,liberation,occasion),(fixed,liberation,unshakeable)}
HasFruit => {(fallible,arhatship),(volition,arhatship),(guarding,arhatship),(steady,arhatship),(penetration,arhatship),(fixed,arhatship)}
Guard => {(five,liberation)}
Cherished => {(five,liberation)}
DependsOn => {(five,manifestation,requisites),(five,manifestation,health),(five,manifestation,place)}
MayFall => {fallible,volition,guarding,steady,penetration}
Falls => {}
CanFollow => {(fallible,exhaustion,exhaustion),(fallible,exhaustion,rightview),(volition,exhaustion,exhaustion),(volition,exhaustion,rightview),(guarding,exhaustion,exhaustion),(guarding,exhaustion,rightview),(steady,exhaustion,exhaustion),(steady,exhaustion,rightview),(penetration,exhaustion,exhaustion),(penetration,exhaustion,rightview),(fixed,exhaustion,nonarising)}
```

## 9. Interpretive Note

**The question Vasubandhu reopens.** The Bhāṣya quotes only the
first conditional from 6.50. Between that question and this answer
we have considered the fruits, the turning of the Dharma-wheel and
the Realms in which the Path can end. We now learn how much the
word *yadi*, “if,” was carrying.

**Organon reading.** Consider the judgment “I have fully known
suffering.” [7.07](../07-jnana/VAK_7.07_bhasya.md) gives Knowing
of non-arising a further determination, “I need never fully know
it again.” What could warrant that second judgment? Repeating
the first one, however often, would still say only what has been
accomplished. In the account recalled here the warrant concerns
the impossibility of falling away.

This gives our question about the moment beyond the End a
precise test. Two practitioners can reach the same fruit and
differ in what they can know next. The distinction concerns the
necessity of ever undertaking the work again. Whether a particular
Samādhi is present now is a different question.

## 10. OWL++ Seed

```text
Class: Arhat
Class: FirstFiveArhatTypes
Class: FaithResolvedTrainee
  SanskritLabel: śraddhādhimukta
Class: OccasionDependentLiberation
  SanskritLabel: sāmayikī vimuktiḥ
Class: ImmovableArhat
  SanskritLabel: akopyadharman
Class: UnshakeableLiberation
  SanskritLabel: akopyā vimuktiḥ
Class: SamadhiManifestationForFive
  SanskritLabel: samādhisaṃmukhībhāva
Class: PossibilityOfRegression
Class: KnowingOfExhaustion
Class: KnowingOfNonArising

ObjectProperty: formerly
ObjectProperty: possesses
ObjectProperty: dependsOn
ObjectProperty: requires
ObjectProperty: excludes
ObjectProperty: immediatelyFollowedByForImmovable

FirstFiveArhatTypes formerly FaithResolvedTrainee
FirstFiveArhatTypes possesses OccasionDependentLiberation
OccasionDependentLiberation requires ContinualGuarding
SamadhiManifestationForFive dependsOn SuitableRequisites
SamadhiManifestationForFive dependsOn Health
SamadhiManifestationForFive dependsOn SuitablePlace
ImmovableArhat possesses UnshakeableLiberation
UnshakeableLiberation excludes PossibilityOfRegression
KnowingOfExhaustion immediatelyFollowedByForImmovable KnowingOfNonArising

KārikāRule: Of six kinds of arhat the first five share a former status and one mode of liberation.
BhāṣyaRule: The five await suitable circumstances for Samādhi to become present.
BhāṣyaRule: The sixth has unshakeable liberation because falling away is impossible.
ProjectRule: The judgment of completion alone cannot warrant the judgment that the work need never recur.
```
