# VAK_6.61 — Strengthening the Faculties on Six or Nine Grounds

## 1. Sanskrit (Devanāgarī)

```sanskrit
दृष्ट्याप्ततायामेकैकोऽनास्रवा नृषु वर्धनम् ।
अशैक्षो नव निश्रित्य भूमीः शैक्षस्तु षड् यतः ॥ ६.६१ ॥
```

## 2. Sanskrit (IAST)

```text
dṛṣṭyāptatāyām ekaiko ’nāsravā nṛṣu vardhanam |
aśaikṣo nava niśritya bhūmīḥ śaikṣas tu ṣaḍ yataḥ || 6.61 ||
```

[6.60](VAK_6.60.md) counted nine Paths of each kind.
*Ekaikaḥ*, “one of each,” answers the same question for
the trainee. By the time *nava* occurs again, Vasubandhu
has changed the question. Now he is counting grounds.

The opening follows [Pradhan, pp. 378–379](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=199).
I join the separately quoted quarters in continuous sandhi.
The analysis below restores the individual endings.
[Gokhale, p. 95, VI.62](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
opens with *ekaikaśo dṛṣṭilabdhe*. His second line agrees
with the joined reading here. See the [textual notes](VAK_6.61_bhasya.md#5-translation-and-interpretation)
for both local witnesses.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *dṛṣṭyāptatāyām* | feminine locative singular of *dṛṣṭyāptatā* | on entering the state of one Attained through Seeing |
| *ekaikaḥ* | distributive numeral, masculine nominative singular | one of each kind of Path |
| *anāsravāḥ* | masculine nominative plural | uncontaminated, qualifying the Paths taken together |
| *nṛṣu* | locative plural of *nṛ* | among human beings |
| *vardhanam* | neuter nominative singular action noun from √vṛdh | strengthening [of faculties] |
| *aśaikṣaḥ* | masculine nominative singular | one beyond training |
| *nava* | cardinal used in the accusative | nine |
| *niśritya* | absolutive of *ni-√śri* | relying upon |
| *bhūmīḥ* | feminine accusative plural of *bhūmi* | grounds |
| *śaikṣaḥ* | masculine nominative singular | one in training |
| *tu* | adversative particle | marks the change of subject |
| *ṣaṭ* | cardinal used in the accusative | six [grounds] |
| *yataḥ* | causal adverb | because, opening the next clause |

```text
# tokens: dṛṣṭyāptatāyām ekaikaḥ anāsravāḥ nṛṣu vardhanam aśaikṣaḥ nava niśritya bhūmīḥ śaikṣaḥ tu ṣaṭ yataḥ
```

## 4. Grammar

**One of each, then all.** *Dṛṣṭi + āpta* gives *dṛṣṭyāpta*.
With *-tā* the designation of a person in [6.31](VAK_6.31.md)
becomes the name of a condition. The locative asks what occurs
upon entering it. Read *eka + ekaḥ* as *ekaikaḥ*. The prose
expands the singular twice, *eka eva ānantaryamārgo bhavati,
eko vimuktimārgaḥ*. It then gathers the Paths of both cases
into the plural *te punaḥ sarva eva … mārgāḥ*. This is the
subject of *anāsravāḥ*.

**Joining the quarters.** *Ekaikaḥ + anāsravāḥ* gives
*ekaiko ’nāsravāḥ*. The initial *a* elides, leaving eight
syllables in the second quarter. The visarga then drops
before *nṛṣu*. In the second line *aśaikṣaḥ + nava* gives
*aśaikṣo nava*, *śaikṣaḥ + tu* gives *śaikṣas tu*, and
*ṣaṭ + yataḥ* gives *ṣaḍ yataḥ*.

**Two questions about place.** *Kva … vardhante?* asks
where the faculties grow stronger. *Nṛṣu* answers with
a locative. *Katamāṃ bhūmiṃ niśritya?* asks which ground
a person can rely on. *Bhūmīḥ* is the accusative object
of *niśritya*, separated from *nava* by that very absolutive.
The singular in the question matters. Nine and six give
the alternatives available to each practitioner.

**Restoring the predicate.** The commentary supplies *indriyāṇi
saṃcarati*, “changes the faculties.” In each clause the same
person relies on a ground and changes the faculties. Supply
*bhūmīḥ* and *niśritya* again with *śaikṣas tu ṣaṭ*. The
question *kiṃ kāraṇam?* immediately follows the exclusion
of the formless grounds. *Yataḥ* opens the answer. Its clause
has a finite verb only in [6.62](VAK_6.62_bhasya.md).

The grammar takes the two Path names from the preceding
question. The distributive singular and the collective plural
are separate predications. The final causal dependency is
recorded as open here.

```nltk-fcfg
% start S
# tokens: dṛṣṭyāptatāyām ekaikaḥ anāsravāḥ nṛṣu vardhanam aśaikṣaḥ nava niśritya bhūmīḥ śaikṣaḥ tu ṣaṭ yataḥ
S[SEM=<(?paths & ?place & ?grounds)>] -> PATHS[SEM=?paths] PLACE[SEM=?place] GROUNDS[SEM=?grounds]
PATHS[SEM=<(Count(?target,uninterrupted,?k) & Count(?target,release,?k) & (all x y.(Direct(x,y) -> ?quality(x,y))))>] -> ENTRY[CASE=loc,NUM=sg,SEM=?target] EACH[CASE=nom,GEN=?g,NUM=sg,SEM=?k] QUALITY[CASE=nom,GEN=?g,NUM=pl,SEM=?quality]
PLACE[SEM=<all x.(OccursAmong(?act,x) <-> (x = ?where))>] -> HUMAN[CASE=loc,NUM=pl,SEM=?where] GROWTH[CASE=nom,NUM=sg,SEM=?act]
GROUNDS[SEM=<(?range(?arhat,?n) & ?range(?trainee,?m) & OpensReason(?trainee,?next))>] -> ARHAT[CASE=nom,NUM=?s,SEM=?arhat] NINE[CASE=?c,NUM=?p,SEM=?n] RELY[FORM=abs,OBJ=?c] GROUND[CASE=?c,NUM=?p,SEM=?range] TRAINEE[CASE=nom,NUM=?s,SEM=?trainee] BUT[ROLE=contrast] SIX[CASE=?c,NUM=?p,SEM=?m] BECAUSE[ROLE=cause,SEM=?next]
ENTRY[CASE=loc,NUM=sg,SEM=<throughseeing>] -> 'dṛṣṭyāptatāyām'
EACH[CASE=nom,GEN=m,NUM=sg,SEM=<one>] -> 'ekaikaḥ'
QUALITY[CASE=nom,GEN=m,NUM=pl,SEM=<Uncontaminated>] -> 'anāsravāḥ'
HUMAN[CASE=loc,NUM=pl,SEM=<human>] -> 'nṛṣu'
GROWTH[CASE=nom,NUM=sg,SEM=<strengthening>] -> 'vardhanam'
ARHAT[CASE=nom,NUM=sg,SEM=<beyond>] -> 'aśaikṣaḥ'
NINE[CASE=acc,NUM=pl,SEM=<nine>] -> 'nava'
RELY[FORM=abs,OBJ=acc] -> 'niśritya'
GROUND[CASE=acc,NUM=pl,SEM=<GroundCount>] -> 'bhūmīḥ'
TRAINEE[CASE=nom,NUM=sg,SEM=<training>] -> 'śaikṣaḥ'
BUT[ROLE=contrast] -> 'tu'
SIX[CASE=acc,NUM=pl,SEM=<six>] -> 'ṣaṭ'
BECAUSE[ROLE=cause,SEM=<nextverse>] -> 'yataḥ'
```

```nltk-dep
'vardhanam' -> 'ekaikaḥ' | 'anāsravāḥ' | 'nṛṣu' | 'niśritya'
'ekaikaḥ' -> 'dṛṣṭyāptatāyām'
'niśritya' -> 'aśaikṣaḥ' | 'nava' | 'bhūmīḥ' | 'ṣaṭ'
'ṣaṭ' -> 'śaikṣaḥ' | 'tu' | 'yataḥ'
```

## 5. Translation

### Literal Translation

> On attaining through Seeing, one of each. [The Paths] are
> uncontaminated. Strengthening occurs among humans. One
> beyond training relies on nine grounds, but a trainee on
> six, because …

### Bhāṣya-informed study translation

> For a trainee to become one Attained through Seeing takes
> one uninterrupted Path and one Path of liberation. In both
> cases all such Paths are uncontaminated. Only among humans
> are the faculties strengthened. One beyond training can
> rely on any of nine grounds, a trainee on only six, because …

## 6. Philosophical Translation

The human being who strengthens a faculty can do so on the
ground of a formless attainment. The person is still human.
The question of who can act and the question of what that
action can rest on have different answers. Here the difference
becomes visible only when we reach the arhat.

## 7. Technical Vocabulary

**What *ekaikaḥ* distributes.** The word counts one of each
of the two Paths named in [6.60](VAK_6.60_bhasya.md). The
commentary then adds a third kind with a count of its own.

| Change | Preparatory Path | Uninterrupted Paths | Paths of liberation |
|---|---:|---:|---:|
| Trainee becoming *dṛṣṭiprāpta* | 1 | 1 | 1 |
| Arhat entering *akopyagotra* | 1 | 9 | 9 |

*Sarvatraika eva* means “just one in every case.” The next
sentence expressly names the last two columns when it calls
the Paths *anāsrava*. This sentence leaves the quality of
preparation unspecified.

**Where can it happen?** The prose restricts the discussion
to *āryāṇām indriyasaṃcāraḥ*, change of faculties in noble
persons. [Yaśomitra, VI.63–64, pp. 593–594](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
recalls the earlier case of a change before one became noble.
He also explains why the possibility of decline matters.
Fear of falling away can move someone to sharpen the faculties.
The argument requires no actual fall.

**What can the practitioner rely on?**

| Ground | In training | Beyond training |
|---|---:|---:|
| First access, *anāgamya* | 1 | 1 |
| Intermediate Dhyāna, *dhyānāntara* | 1 | 1 |
| Four Dhyānas | 4 | 4 |
| Boundless space, boundless consciousness, nothingness | 0 | 3 |
| **Total** | **6** | **9** |

The six recur in [6.20](VAK_6.20_bhasya.md). Add first access
to the eight noble grounds distinguished in [6.48](VAK_6.48.md)
and we have the nine. The summit of existence is absent from
both lists. See the [Bhāṣya](VAK_6.61_bhasya.md#5-translation-and-interpretation)
for the difficulty in the Sanskrit enumeration.

## 8. Logical Determination

`Count` indexes a Path by the change undertaken. `GroundCount`
indexes a set of possible grounds by the practitioner's status.
The two occurrences of nine can now be checked independently.
`Direct` selects precisely the two kinds of Path to which the
prose applies *anāsravāḥ* in each change.

`OccursAmong` gives the human basis of noble faculty change.
`MayUse` records possible meditative grounds for that operation.
The example combines human birth and a formless ground. The
false converse would infer that birth in the formless Realm
also permits this change. `OpensReason` records where the
answer to the last question begins.

```nltk-sem
trainee : (Count(throughseeing,uninterrupted,one) & Count(throughseeing,release,one))
quality : all x y.(Direct(x,y) -> Uncontaminated(x,y))
place : all x.(OccursAmong(strengthening,x) <-> (x = human))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Count(throughseeing,uninterrupted,one) & Count(throughseeing,release,one) & (all x y.(Direct(x,y) -> Uncontaminated(x,y)))) & (all x.(OccursAmong(strengthening,x) <-> (x = human))) & (GroundCount(beyond,nine) & GroundCount(training,six) & OpensReason(training,nextverse)))
# THEORY previous
# EXPECT previous T
(Count(fixed,uninterrupted,nine) & Count(fixed,release,nine))
# THEORY preparation
# EXPECT preparation T
(Count(fixed,preparation,one) & Count(throughseeing,preparation,one))
# THEORY direct
# EXPECT direct T
all x y.(Direct(x,y) <-> (((x = throughseeing) | (x = fixed)) & ((y = uninterrupted) | (y = release))))
# THEORY six_grounds
# EXPECT six_grounds T
all x.(MayUse(training,x) <-> CommonGround(x))
# THEORY nine_grounds
# EXPECT nine_grounds T
all x.(MayUse(beyond,x) <-> (CommonGround(x) | LowerFormless(x)))
# THEORY human_arhat
# EXPECT human_arhat T
(OccursAmong(strengthening,human) & MayUse(beyond,space) & LowerFormless(space))
# THEORY birth_from_ground
# EXPECT birth_from_ground F
MayUse(beyond,space) -> OccursAmong(strengthening,formless)
# THEORY trainee_has_all_grounds
# EXPECT trainee_has_all_grounds F
all x.(MayUse(beyond,x) -> MayUse(training,x))
```

```nltk-valuation
throughseeing => throughseeing
fixed => fixed
uninterrupted => uninterrupted
release => release
preparation => preparation
strengthening => strengthening
human => human
formless => formless
space => space
training => training
beyond => beyond
one => one
six => six
nine => nine
nextverse => nextverse
Count => {(throughseeing,uninterrupted,one),(throughseeing,release,one),(fixed,uninterrupted,nine),(fixed,release,nine),(throughseeing,preparation,one),(fixed,preparation,one)}
Direct => {(throughseeing,uninterrupted),(throughseeing,release),(fixed,uninterrupted),(fixed,release)}
Uncontaminated => {(throughseeing,uninterrupted),(throughseeing,release),(fixed,uninterrupted),(fixed,release)}
OccursAmong => {(strengthening,human)}
GroundCount => {(beyond,nine),(training,six)}
CommonGround => {access,intermediate,first,second,third,fourth}
LowerFormless => {space,consciousness,nothingness}
MayUse => {(training,access),(training,intermediate),(training,first),(training,second),(training,third),(training,fourth),(beyond,access),(beyond,intermediate),(beyond,first),(beyond,second),(beyond,third),(beyond,fourth),(beyond,space),(beyond,consciousness),(beyond,nothingness)}
OpensReason => {(training,nextverse)}
```

## 9. Interpretive Note

**Organon reading.** In [6.31](VAK_6.31.md) predominance of
faith and predominance of Prajñā gave us two names for trainees.
Here the second name has acquired an abstract ending, *-tā*,
and the commentary asks how someone enters that condition.
A distinction first made in classifying persons has become
a question about the genesis of a capacity.

There is a second move. *Nṛṣu* holds the human basis constant
while *niśritya* varies the ground of the act. An arhat can
exercise a power on a formless ground while living a human
life. That gives our inquiry into activity beyond the End a
precise example. It leaves open what account of *manas* would
explain that power.

## 10. OWL++ Seed

```text
Class: NobleFacultyChange
  SanskritLabel: āryāṇām indriyasaṃcāraḥ
Class: AttainmentThroughSeeing
  SanskritLabel: dṛṣṭiprāptatā
Class: HumanBasis
Class: MeditativeGround
  SanskritLabel: bhūmi
Class: Trainee
  SanskritLabel: śaikṣa
Class: BeyondTraining
  SanskritLabel: aśaikṣa

ObjectProperty: occursAmong
ObjectProperty: requires
ObjectProperty: canRelyOn
ObjectProperty: explainedIn

NobleFacultyChange occursAmong HumanBasis
NobleFacultyChange requires OnePreparatoryPath
AttainmentThroughSeeing requires OneUninterruptedPath
AttainmentThroughSeeing requires OneLiberationPath
Trainee canRelyOn SixCommonGrounds
BeyondTraining canRelyOn SixCommonGrounds
BeyondTraining canRelyOn ThreeLowerFormlessGrounds
TraineeRestriction explainedIn VAK_6.62ab

KārikāRule: The trainee has one of each Path. Both kinds are uncontaminated. Human practitioners have six or nine grounds according to status.
BhāṣyaRule: Preparation is one in either case. The trainee's six exclude the formless grounds.
ProjectRule: Distinguish the human life in which the power is exercised from the meditative ground on which the exercise rests.
```
