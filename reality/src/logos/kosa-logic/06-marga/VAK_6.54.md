# VAK_6.54 — What Sets the Dharma-Wheel in Motion?

## 1. Sanskrit (Devanāgarī)

```sanskrit
ब्राह्मण्यं ब्रह्मचक्रं च तदेव ब्रह्मवर्तनात् ।
धर्मचक्रं तु दृङ्मार्ग आशुगत्वाद्यरादिभिः ॥ ६.५४ ॥
```

## 2. Sanskrit (IAST)

```text
brāhmaṇyaṃ brahmacakraṃ ca tad eva brahmavartanāt |
dharmacakraṃ tu dṛṅmārga āśugatvādyarādibhiḥ || 6.54 ||
```

After the fruits in [6.51–53](VAK_6.51.md), *tad eva* returns to
what bears fruit, *śrāmaṇya*. The first line gives two names for
that same Path. The second singles out Seeing. The [Bhāṣya](VAK_6.54_bhasya.md)
then asks whether Seeing alone can account for everything said
of the Dharma-wheel.

Read *brahmavartanāt* and *āśugatvādyarādibhiḥ* with
`vakobhau.txt` lines 1112–1113 and [Pradhan, pp. 370–371](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=195).
The standalone text leaves *dṛṅmārgaḥ* before the vowel. The
continuous verse above applies external sandhi. [Gokhale, p. 95,
VI.55](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
has *brāhmaṇyam eva tad brahmacakraṃ tu brahmavartanāt* and
agrees on the final *-ādyarādibhiḥ*. The earlier study's
*āśugatvād arādibhiḥ* loses the first *ādi*. The commentary's
two expansions settle the division.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **brāhmaṇyam** | neuter nominative singular abstract noun | the quality of being a brāhmaṇa |
| **brahma-cakram** | neuter nominative singular compound | the wheel of Brahmā |
| **ca** | coordinating particle | joins two predicates |
| **tat** | neuter nominative singular demonstrative | that *śrāmaṇya* already defined |
| **eva** | restrictive or emphatic particle | that very same |
| **brahma-vartanāt** | neuter ablative singular compound | because Brahmā set it in motion |
| **dharma-cakram** | neuter nominative singular compound | the Dharma-wheel |
| **tu** | adversative particle | however, introducing a more specific predication |
| **dṛk-mārgaḥ** | masculine nominative singular compound | Path of Seeing, glossed *darśanamārgaḥ* |
| **āśugatva-ādi** | first member of a coordinated compound | swift movement and the other ways a wheel moves |
| **ara-ādibhiḥ** | final member bearing the instrumental plural ending | spokes and the other parts of the wheel |

```text
# tokens: brāhmaṇyam brahma-cakram ca tat eva brahma-vartanāt dharma-cakram tu dṛk-mārgaḥ āśugatva-ādi ara-ādibhiḥ
```

## 4. Grammar

**Which “that”?** *Tat + eva* gives *tad eva*. The pronoun takes
up neuter *śrāmaṇyam* in [6.51](VAK_6.51_bhasya.md). The four
fruits and the two mixed fruits have intervened. The commentary
resumes the earlier subject explicitly before quoting the verse.
*Ca* joins *brāhmaṇyam* and *brahmacakram*. The prose gives each
its own reason and quotes *brahmavartanāt* only after reintroducing
*brahmacakraṃ tu*. This fixes the scope of the ablative.

**A new subject.** In *dṛṅmārgaḥ* the final stop of *dṛk* takes
the corresponding nasal before *m*. Final *-aḥ* becomes *-a*
before *āśu-*. The two nominatives keep their respective genders.
The commentary reverses their order, *darśanamārgo dharmacakram*.
Its question *kuta etat*, “How do we know this?”, now challenges
the grounds for that predication.

**Two beginnings in one instrumental.** Read the end of the verse as
*āśugatva-ādi + ara-ādibhiḥ*. The *i* of the first *ādi* becomes
*y* before the *a* of *ara*. The final *-bhiḥ* serves both members.
[Yaśomitra, VI.55–56, pp. 578–579](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
expands this as *āśugatvādibhir arādibhiś ca*. The ablative
*āśugatvāt* does occur in the **prose**, where it introduces
the first particular resemblance. It cannot account for the
*y* in the **verse**.

The grammar keeps the two comparisons at the level of the name
“Dharma-wheel.” The prose applies motion to Seeing and attributes
the account of the parts to Ghoṣaka. The dependency tree uses the second
coordinated predicate as head to keep its causal ablative local.
The particle *tu* marks the change of subject. It supplies no “only.”

```nltk-fcfg
% start S
# tokens: brāhmaṇyam brahma-cakram ca tat eva brahma-vartanāt dharma-cakram tu dṛk-mārgaḥ āśugatva-ādi ara-ādibhiḥ
S[SEM=<(?first & ?second)>] -> NAMES[SEM=?first] WHEEL[SEM=?second]
NAMES[SEM=<(Named(?ref,?quality) & Named(?ref,?wheel) & ?reason(?wheel))>] -> QUALITY[CASE=nom,GEN=?g,NUM=?n,SEM=?quality] BRAHMA[CASE=nom,GEN=?g,NUM=?n,SEM=?wheel] AND[ROLE=coord] SAME[GEN=?g,NUM=?n,SEM=?ref] TURN[CASE=abl,NUM=sg,SEM=?reason]
SAME[GEN=?g,NUM=?n,SEM=?ref] -> THAT[CASE=nom,GEN=?g,NUM=?n,SEM=?ref] EMPH[FOCUS=identity]
WHEEL[SEM=<(WheelIn(verse,?path) & ?compare(?name))>] -> DHARMA[CASE=nom,NUM=?n,SEM=?name] BUT[ROLE=contrast] SEEING[CASE=nom,GEN=m,NUM=?n,SEM=?path] ANALOGIES[CASE=ins,NUM=pl,SEM=?compare]
ANALOGIES[CASE=?c,NUM=?n,SEM=<\x.(ComparedBy(x,?motion) & ComparedBy(x,?parts))>] -> MOTION[FORM=stem,SEM=?motion] PARTS[CASE=?c,NUM=?n,SEM=?parts]
QUALITY[CASE=nom,GEN=n,NUM=sg,SEM=<brahmanya>] -> 'brāhmaṇyam'
BRAHMA[CASE=nom,GEN=n,NUM=sg,SEM=<brahmawheel>] -> 'brahma-cakram'
AND[ROLE=coord] -> 'ca'
THAT[CASE=nom,GEN=n,NUM=sg,SEM=<sramanya>] -> 'tat'
EMPH[FOCUS=identity] -> 'eva'
TURN[CASE=abl,NUM=sg,SEM=<\x.Turns(brahma,x)>] -> 'brahma-vartanāt'
DHARMA[CASE=nom,GEN=n,NUM=sg,SEM=<dharmawheel>] -> 'dharma-cakram'
BUT[ROLE=contrast] -> 'tu'
SEEING[CASE=nom,GEN=m,NUM=sg,SEM=<seeing>] -> 'dṛk-mārgaḥ'
MOTION[FORM=stem,SEM=<motion>] -> 'āśugatva-ādi'
PARTS[CASE=ins,NUM=pl,SEM=<parts>] -> 'ara-ādibhiḥ'
```

```nltk-dep
'brahma-cakram' -> 'brāhmaṇyam' | 'ca' | 'tat' | 'brahma-vartanāt' | 'dṛk-mārgaḥ'
'tat' -> 'eva'
'dṛk-mārgaḥ' -> 'dharma-cakram' | 'tu' | 'ara-ādibhiḥ'
'ara-ādibhiḥ' -> 'āśugatva-ādi'
```

## 5. Translation

### Literal Translation

> That very [śrāmaṇya] is brāhmaṇya and the Brahma-wheel, because
> of Brahmā's turning [it]. The Dharma-wheel, however, is the Path
> of Seeing, by [resemblance in] swiftness and the like, and spokes
> and the like.

### Bhāṣya-informed study translation

> That very stainless Path is called brāhmaṇya because it carries
> away afflictions, and the Brahma-wheel because the Buddha, here
> called Brahmā, set it in motion. The Dharma-wheel, however, is
> the Path of Seeing. The comparisons begin with swift movement
> and with the spokes of a wheel.

## 6. Philosophical Translation

When Seeing arose in Kauṇḍinya, the Buddha was said to have set
the wheel in motion. How much of the wheel had turned? If Seeing
is the first turn, the work of Cultivation and its completion
still lie ahead. The report can be true of the whole Path precisely
because it tells us when the turning began.

## 7. Technical Vocabulary

**Brāhmaṇya and brahmacakra.** The Bhāṣya explains *brāhmaṇya*
by the carrying away of afflictions. It calls the Blessed One
*Brahmā* because he possesses unsurpassed *brāhmaṇya*.
*Brahmaṇā* in Yaśomitra's gloss gives the agent of the turning.
The question here is who set the wheel in motion. The passage
does not decide the earlier question of *brahma-nirvāṇa* in
[6.51 §9](VAK_6.51.md#9-interpretive-note).

**Motion and parts.** The first analogy follows what a wheel
does. It travels swiftly, leaves one place for another, conquers
new territory, holds what it has conquered, and rises and falls.
Yaśomitra compares conquering and holding with the uninterrupted
Path and the liberation Path in [6.28](VAK_6.28.md). Ghoṣaka's
analogy asks what the wheel is made of.

| Part | Factors of the noble eightfold Path |
|---|---|
| Spokes, *ara* | Right View, intention, effort and recollection |
| Hub, *nābhi* | Right speech, action and livelihood |
| Rim, *nemi* | Right Samādhi |

Yaśomitra explains the rim by *tenetareṣām upagrahāt*, because
Samādhi holds the others together. His gloss helps distinguish
the role of one factor within the eight from the question of
what constitutes the whole wheel.

**Three turns and two ways to count twelve.** In the first account
take one Truth, for example suffering. At each turn the text names
eye (*cakṣus*), Knowing (*jñāna*), illumination (*vidyā*) and
understanding (*buddhi*). Three turns give twelve aspects **for
that Truth**. The same pattern recurs for each of the other Truths.

In the exposition account the four columns below are the Four
Truths themselves. Read each row across before proceeding to the
next. The twelve positions now cover **the entire exposition**.

| Turn | Suffering | Origin | Cessation | Path |
|---|---|---|---|---|
| What it is | *duḥkham* | *samudayaḥ* | *nirodhaḥ* | *mārgaḥ* |
| What is to be done | *parijñeyam* | *praheyam* | *sākṣātkartavyam* | *bhāvayitavyam* |
| What has been done | *parijñātam* | *prahīṇam* | *sākṣātkṛtam* | *bhāvitam* |

The second row assigns four different tasks. Fully know suffering,
abandon its origin, directly realize cessation and cultivate the
Path. The third row declares those very tasks accomplished. Compare
[Knowing of exhaustion in 7.07](../07-jnana/VAK_7.07_bhasya.md).

## 8. Logical Determination

*WheelIn(account, bearer)* keeps the verse, Ghoṣaka, the reply
and the final alternative distinct. The model can therefore test the
verse's predication without assuming that every account chooses
the same bearer. *Shows* records the Vaibhāṣika assignment. If
each turn indicates a different Path, Seeing alone cannot stand
for all three. The alternative includes Seeing as the beginning
of the whole noble Path.

*Turn* is the shared axis of both counts. The other axis is
*ArisingTerm* for each Truth separately and *Truth* for the entire
exposition. The tests enumerate both products, check the order
against [6.02](VAK_6.02.md) and keep the four tasks paired with
their completions. The two accounts of turning are indexed to their
respective bearers. They formalize the explanations given for
this case, without a general law that hearing a discourse produces
Seeing in every listener. The final counterexample represents
the moment of inception. It tests the inference from “has been
set in motion” to “all the tasks are complete in the listener.”

```nltk-sem
same : (Named(sramanya,brahmanya) & Named(sramanya,brahmawheel) & Turns(brahma,brahmawheel))
seeing : (WheelIn(verse,seeing) & ComparedBy(dharmawheel,motion) & ComparedBy(dharmawheel,parts))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Named(sramanya,brahmanya) & Named(sramanya,brahmawheel) & Turns(brahma,brahmawheel) & WheelIn(verse,seeing) & ComparedBy(dharmawheel,motion) & ComparedBy(dharmawheel,parts))
# THEORY names
# EXPECT names T
(DefinedAs(sramanya,path) & Removes(path,afflictions) & (brahma = buddha))
# THEORY accounts
# EXPECT accounts T
(WheelIn(ghosaka,eightfold) & WheelIn(reply,exposition) & WheelIn(alternative,whole))
# THEORY stages
# EXPECT stages T
(Shows(statement,seeing) & Shows(task,cultivation) & Shows(completion,beyond))
# THEORY seeing_alone
# EXPECT seeing_alone F
all x.(Turn(x) -> Shows(x,seeing))
# THEORY full_path
# EXPECT full_path T
all x y.(Shows(x,y) -> Includes(whole,y))
# THEORY exposition_turning
# EXPECT exposition_turning T
(WheelIn(reply,exposition) & MakesKnown(exposition,meaning,listener) & Enters(exposition,listener))
# THEORY beginning
# EXPECT beginning T
(WheelIn(alternative,whole) & SeeingArisesIn(listener) & BeginsWith(whole,seeing) & SetInMotion(whole,listener))
# THEORY completed_at_inception
# EXPECT completed_at_inception F
all x.(SetInMotion(whole,x) -> TasksCompleteIn(x))
```

```nltk-valuation
sramanya => sramanya
brahmanya => brahmanya
brahmawheel => brahmawheel
brahma => buddha
buddha => buddha
dharmawheel => dharmawheel
motion => motion
parts => parts
path => path
afflictions => afflictions
verse => verse
ghosaka => ghosaka
reply => reply
alternative => alternative
seeing => seeing
eightfold => eightfold
exposition => exposition
whole => whole
statement => statement
task => task
completion => completion
cultivation => cultivation
beyond => beyond
meaning => meaning
listener => kaundinya
Named => {(sramanya,brahmanya),(sramanya,brahmawheel)}
Turns => {(buddha,brahmawheel)}
DefinedAs => {(sramanya,path)}
Removes => {(path,afflictions)}
ComparedBy => {(dharmawheel,motion),(dharmawheel,parts)}
WheelIn => {(verse,seeing),(ghosaka,eightfold),(reply,exposition),(alternative,whole)}
Part => {(view,spoke),(intention,spoke),(effort,spoke),(recollection,spoke),(speech,hub),(action,hub),(livelihood,hub),(samadhi,rim)}
Turn => {statement,task,completion}
Shows => {(statement,seeing),(task,cultivation),(completion,beyond)}
Includes => {(whole,seeing),(whole,cultivation),(whole,beyond)}
Truth => {suffering,origin,cessation,path}
ArisingTerm => {eye,knowing,illumination,understanding}
NextTruth => {(suffering,origin),(origin,cessation),(cessation,path)}
Work => {(suffering,parijneyam,parijnatam),(origin,praheyam,prahinam),(cessation,saksatkartavyam,saksatkrtam),(path,bhavayitavyam,bhavitam)}
MakesKnown => {(exposition,meaning,kaundinya)}
Enters => {(exposition,kaundinya)}
SeeingArisesIn => {kaundinya}
BeginsWith => {(whole,seeing)}
SetInMotion => {(whole,kaundinya)}
TasksCompleteIn => {buddha}
```

## 9. Interpretive Note

**Where the End becomes a beginning.** In the discourse quoted by
[Yaśomitra, pp. 579–580](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm),
the Buddha can say *bhāvitam*, “the Path has been cultivated.”
When the wheel is first said to have turned, what has happened in
Kauṇḍinya? Seeing has arisen. If the report required the disciple
to have completed the Path, it would be premature.

The Bhāṣya makes two distinct moves. In the first, the Dharma
exposition goes into another continuum through making Meaning
known. In the second, introduced by *athavā*, the whole noble Path
is the wheel. It has **begun** to turn when Seeing arises in
another continuum. Yaśomitra locates the force of beginning in
the prefix *pra-* of *pravartita*. The same event that first
supported the identification with Seeing can thus support a
more comprehensive account of the wheel.

For the Organon reading of Practical Reason, the critical words
are *bhāvayitavyam* and *bhāvitam*. A listener can understand the
teacher's declaration “the Path has been cultivated” and still
have the task “the Path is to be cultivated.” The Meaning can be
made known to another. Each practitioner must accomplish the
task. In this reading of Reflective Judgment, the
decisive distinction is between knowing **what counts as the
beginning** and knowing **what the whole requires**.

## 10. OWL++ Seed

```text
Class: Sramanya
Class: Brahmanya
Class: BrahmaWheel
Class: DharmaWheel
Class: PathOfSeeing
Class: NobleEightfoldPath
Class: DharmaExposition
  SanskritLabel: dharma-paryāya
Class: OtherContinuum
  SanskritLabel: para-saṃtāna
Class: MeaningCommunication
  SanskritLabel: artha-jñāpana
Class: ThreeTurnings
  SanskritLabel: tri-parivarta
Class: PerTruthTwelveAspects
  SanskritLabel: dvādaśa-ākāra
Class: ExpositionTwelvePositions
Class: WholeNoblePath

ObjectProperty: removes
ObjectProperty: setInMotionBy
ObjectProperty: hasWheelPart
ObjectProperty: makesMeaningKnownTo
ObjectProperty: entersContinuum
ObjectProperty: beginsWith
ObjectProperty: hasTwelvefoldReckoning

Brahmanya removes Affliction
BrahmaWheel setInMotionBy Buddha
NobleEightfoldPath hasWheelPart RightPathFactor
DharmaExposition makesMeaningKnownTo OtherContinuum
DharmaExposition entersContinuum OtherContinuum
WholeNoblePath beginsWith PathOfSeeing
DharmaExposition structuredBy ThreeTurnings
ThreeTurnings hasTwelvefoldReckoning PerTruthTwelveAspects
DharmaExposition hasTwelvefoldReckoning ExpositionTwelvePositions

KārikāRule: The Path of Seeing is called the Dharma-wheel.
GhoṣakaRule: The noble eightfold Path corresponds to spokes, hub and rim.
VaibhasikaRule: The three turns indicate Seeing, Cultivation and the Path beyond training in order.
VasubandhuRule: The Dharma exposition accommodates all three turns and twelve aspects.
AlternativeRule: The whole noble Path begins to turn when Seeing arises in another continuum.
ProjectRule: The teacher's declaration of completion can give the listener a task.
```
