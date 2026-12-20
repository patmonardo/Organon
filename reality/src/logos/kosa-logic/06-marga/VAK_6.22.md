# VAK_6.22 — Regression, Reacquisition and Non-Possession

## 1. Sanskrit (Devanāgarī)

```sanskrit
आद्ये द्वे परिहाण्या च मौलैस्तत्रैव सत्यदृक् ।
अपूर्वाप्तिर्विहीनेषु हानी द्वे असमन्वितिः ॥ ६.२२ ॥
```

## 2. Sanskrit (IAST)

```text
ādye dve parihāṇyā ca maulais tatraiva satyadṛk |
apūrvāptir vihīneṣu hānī dve asamanvitiḥ || 6.22 ||
```

The study adopts *maulais* from [Gokhale, p. 93, VI.23](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
[Pradhan, p. 347, VI.22](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=183),
the separate local verse (`vakobhau.txt`, lines 1048–1049)
and the running transcription give *maules*. The instrumental
plural *maulaiḥ* supplies a regular form of *maula* and fits
the plural roots in the prose. The interpretation of the
passage rests on the commentary's explicit relative clause.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *ādye* | neuter accusative dual of *ādya* | the first [roots] |
| *dve* | neuter accusative dual of *dvi* | two, Heat and the Summits |
| *parihāṇyā* | feminine instrumental singular of *parihāṇi* | through regression |
| *ca* | connective particle | also, in addition to death |
| *maulaiḥ* | instrumental plural of *maula*, construed with the neuter roots | through [roots] belonging to a principal Dhyāna |
| *tatra* | adverb | there, glossed as in that birth |
| *eva* | restrictive particle | that very |
| *satya-dṛk* | masculine nominative singular, compound in *-dṛś* | one who sees the Truths |
| *apūrva-āptiḥ* | feminine nominative singular, head *āpti* | acquisition of what is new |
| *vihīneṣu* | neuter locative plural, past participle of *vi* + √*hā* | when the roots have been relinquished |
| *hānī* | feminine nominative dual of *hāni* | losses |
| *dve* | feminine nominative dual of *dvi* | the two, relinquishment and regression |
| *asamanvitiḥ* | feminine nominative singular | non-possession, the nature common to both |

```text
# tokens: ādye dve₁ parihāṇyā ca maulaiḥ tatra eva satya-dṛk apūrva-āptiḥ vihīneṣu hānī dve₂ asamanvitiḥ
```

## 4. Grammar

**Two occurrences of *dve*.** The first continues the
construction of [6.21](VAK_6.21.md). Supply *tyajati* from
the gloss. The ordinary practitioner relinquishes *ādye dve*,
the first two wholesome roots. The first dual is its object.
The last dual, *hānī dve*, is the subject of a nominal
judgment. Here “two” counts ways of losing possession.
The subscripts in the grammar distinguish these occurrences.

**The scope of *ca*.** Read *parihāṇyā ca* with the prose
*tyajati mṛtyunā ca pṛthagjana eva*. The instrumentals
*parihāṇyā* and *mṛtyunā* name two circumstances of loss.
The restriction *pṛthagjana eva* supplies the practitioner.
The verse adds regression to the preceding account of death.

**Which birth?** Before *tatra*, *maulaiḥ* becomes *maulais*.
In *tatra + eva* the vowels yield *ai*. The prose supplies
the relative construction *yo ... utpādayati sa ... paśyati*,
“whoever produces ... sees.” Its *tatraiva janmani* fixes
the time of Seeing as the very birth in which the roots
are produced on a principal Dhyāna ground.

**What is new?** *Apūrva + āptiḥ* gives *apūrvāptiḥ*, with
final *-r* before *vihīneṣu*. In the gloss the feminine
singular noun for acquisition gives way to a neuter plural
subject, *apūrvāṇy eva ... labhyante*. The contrast term
*pūrvaṃ tyaktāni*, “those previously relinquished,” is also
neuter plural. The newness belongs to what is acquired.
*Yadā ... punarlābho bhavati* makes reacquisition conditional.

**One nature for two losses.** In *dve asamanvitiḥ* the
dual ending *-e* is retained before the following vowel
(*pragṛhya*). The predicate noun is singular. The Bhāṣya
expands it into the dual adjective *asamanvāgamasvabhāve*,
“both having non-possession as their nature.”

The grammar separates the four clauses. It uses the prose
to resolve the subject of the opening clause, the referent
of *tatra* and the terms of the comparison in reacquisition.

```nltk-fcfg
% start S
# tokens: ādye dve₁ parihāṇyā ca maulaiḥ tatra eva satya-dṛk apūrva-āptiḥ vihīneṣu hānī dve₂ asamanvitiḥ
S[SEM=<(?fall & ?seeing & ?new & ?nature)>] -> FALL[SEM=?fall] SEEING[SEM=?seeing] AGAIN[SEM=?new] NATURE[SEM=?nature]
FALL[SEM=<(?first(?pair) & ?by(?pair))>] -> FIRST[CASE=acc,NUM=?n,GEN=?g,SEM=?first] TWO[CASE=acc,NUM=?n,GEN=?g,SEM=?pair] REGRESSION[CASE=ins,NUM=sg,SEM=?by] ALSO
SEEING[SEM=<?see(?level,?time)>] -> PRINCIPAL[CASE=ins,NUM=pl,SEM=?level] TIME[SEM=?time] EMPHASIS SEER[CASE=nom,NUM=sg,SEM=?see]
AGAIN[SEM=<?gain(?lost)>] -> ACQUISITION[CASE=nom,NUM=sg,SEM=?gain] LOST[CASE=loc,NUM=pl,GEN=n,SEM=?lost]
NATURE[SEM=<(?count(?losses) & ?common(?losses))>] -> LOSSES[CASE=nom,NUM=?n,GEN=?g,SEM=?losses] TWO[CASE=nom,NUM=?n,GEN=?g,SEM=?count] ABSENCE[CASE=nom,NUM=sg,SEM=?common]
FIRST[CASE=acc,NUM=du,GEN=n,SEM=<\x.FirstPair(x,roots)>] -> 'ādye'
TWO[CASE=acc,NUM=du,GEN=n,SEM=<firsttwo>] -> 'dve₁'
REGRESSION[CASE=ins,NUM=sg,SEM=<\x.MayRegress(ordinary,x)>] -> 'parihāṇyā'
ALSO -> 'ca'
PRINCIPAL[CASE=ins,NUM=pl,SEM=<principal>] -> 'maulaiḥ'
TIME[SEM=<samebirth>] -> 'tatra'
EMPHASIS -> 'eva'
SEER[CASE=nom,NUM=sg,SEM=<\x y.EnsuresSeeing(x,y)>] -> 'satya-dṛk'
ACQUISITION[CASE=nom,NUM=sg,SEM=<\x.all y.(ObtainedAfter(y,x) -> NewRoots(y))>] -> 'apūrva-āptiḥ'
LOST[CASE=loc,NUM=pl,GEN=n,SEM=<relinquishment>] -> 'vihīneṣu'
LOSSES[CASE=nom,NUM=du,GEN=f,SEM=<losses>] -> 'hānī'
TWO[CASE=nom,NUM=du,GEN=f,SEM=<\x.Both(x)>] -> 'dve₂'
ABSENCE[CASE=nom,NUM=sg,SEM=<\x.Nature(x,nonpossession)>] -> 'asamanvitiḥ'
```

```nltk-dep
'satya-dṛk' -> 'dve₁' | 'maulaiḥ' | 'tatra' | 'apūrva-āptiḥ' | 'hānī'
'dve₁' -> 'ādye' | 'parihāṇyā'
'parihāṇyā' -> 'ca'
'tatra' -> 'eva'
'apūrva-āptiḥ' -> 'vihīneṣu'
'hānī' -> 'dve₂' | 'asamanvitiḥ'
```

## 5. Translation

### Literal Translation

> The first two [one relinquishes] also through regression.
> Through [roots] of the principal [Dhyānas], one sees the
> Truths in that very [birth]. When they have been relinquished,
> acquisition is of new ones. The two losses are non-possession.

### Bhāṣya-informed study translation

> An ordinary practitioner can also lose Heat and the Summits
> through regression. Whoever produces the roots on a principal
> Dhyāna ground necessarily sees the Truths in that very birth.
> If relinquished roots are acquired again, one acquires new
> ones. Relinquishment and regression share the nature of
> non-possession.

## 6. Philosophical Translation

> I have lost what I once attained. If I acquire it again,
> what I acquire is new. Must I therefore begin at the beginning?
> That depends in part on whether someone can show me where
> the earlier work had brought me.

In this Organon reading of the Wheel, the history of an
attainment can matter to the next beginning even when the
former attainment is no longer possessed. The interpretation
of the guide follows the parallel discussed in the
[translation notes](VAK_6.22_bhasya.md#5-translation-and-interpretation).

## 7. Technical Vocabulary

**Parihāṇi and vihāni — regression and relinquishment.**
The first implies a fault. The second can accompany a gain
in excellence. *Asamanviti* names the non-possession common
to both. Compare [2.36](../02-indriya/VAK_2.36.md) on obtaining
and possession.

**Maula — principal.** [6.20](VAK_6.20.md) distinguished
the first access, intermediate Dhyāna and four principal
Dhyānas. The guarantee concerning this very birth is attached
to production on a principal ground. The passage leaves the
time of Seeing on other grounds undetermined.

**Punarlābha and apūrvāpti — obtaining again and acquisition
of new roots.** The first expression tells us that the
practitioner has a history of acquisition. The second asks
which dharmas are obtained on the new occasion.

**Niyata and āsannatara — assured and nearer.** After regression
from Heat, the commentary still speaks of an assured eventual
outcome. Its final comparative concerns proximity to Seeing
when no obstacle intervenes. Neither expression by itself
specifies the birth in which Seeing occurs.

## 8. Logical Determination

**Which losses are possible?** The first *dve* restricts
regression. Combine the gloss with the preceding verse to
see why this restriction matters.

| Practitioner | Heat and Summits | Acceptance and Highest Mundane Dharmas |
|---|---|---|
| Ordinary | Regression possible | Regression excluded |
| Noble | Regression excluded | Regression excluded |

The table concerns regression alone. The rules for leaving
a ground and for death remain those of [6.21](VAK_6.21.md).

**What is acquired again?** Consider two acquisitions of
Heat separated by relinquishment. Give the earlier root the
name *oldheat* and the later one *freshheat*. Their kind is
the same. The test of identity asks whether the practitioner
has received the very dharma previously relinquished.
The commentary explicitly denies this. The comparison with
the two starting points for renewed practice is tested
separately.

**What follows from non-possession?** Use the commentary's
case of relinquishment through an advance in quality as a
counterexample to the claim that every loss requires a fault.
The two cases below illustrate possible causes. They do not
make every relinquishment an advance.

```nltk-sem
regression : (FirstPair(firsttwo,roots) & MayRegress(ordinary,firsttwo))
seeing : EnsuresSeeing(principal,samebirth)
newness : all y.(ObtainedAfter(y,relinquishment) -> NewRoots(y))
loss : (Both(losses) & Nature(losses,nonpossession))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FirstPair(firsttwo,roots) & MayRegress(ordinary,firsttwo) & EnsuresSeeing(principal,samebirth) & all y.(ObtainedAfter(y,relinquishment) -> NewRoots(y)) & Both(losses) & Nature(losses,nonpossession))
# THEORY regression_scope
# EXPECT regression_scope T
all x y.(RegressesFrom(x,y) <-> ((x = ordinary) & ((y = heat) | (y = summits))))
# THEORY same_birth
# EXPECT same_birth T
(ProducesOn(practitioner,principal) & IntenseImpetus(practitioner) & SeesIn(practitioner,samebirth))
# THEORY renewal
# EXPECT renewal T
(Relinquished(oldheat) & ObtainedAfter(freshheat,relinquishment) & Kind(oldheat,heat) & Kind(freshheat,heat) & -(oldheat = freshheat))
# THEORY restoration
# EXPECT restoration F
exists x.(Relinquished(x) & ObtainedAfter(x,relinquishment))
# THEORY guidance
# EXPECT guidance T
(StartsAt(guided,later) & StartsAt(unguided,beginning))
# THEORY shared_nature
# EXPECT shared_nature T
(Nature(regression,nonpossession) & Nature(relinquishment,nonpossession))
# THEORY causes
# EXPECT causes T
(RequiresFault(regression) & -RequiresFault(relinquishment) & CanFollow(relinquishment,advance))
# THEORY loss_implies_fault
# EXPECT loss_implies_fault F
all x.(((x = regression) | (x = relinquishment)) -> (Nature(x,nonpossession) -> RequiresFault(x)))
# THEORY heat
# EXPECT heat T
(PreviouslyObtained(caseone,heat) & FellFrom(caseone,heat) & Assured(caseone,finalnirvana))
# THEORY proximity
# EXPECT proximity T
(PreviouslyObtained(caseone,heat) & -Obstructed(caseone) & NearerSeeing(caseone,liberationroot))
```

```nltk-valuation
firsttwo => firsttwo
roots => roots
ordinary => ordinary
noble => noble
acceptance => acceptance
highest => highest
principal => principal
samebirth => samebirth
relinquishment => relinquishment
losses => losses
nonpossession => nonpossession
heat => heat
summits => summits
practitioner => practitioner
oldheat => oldheat
freshheat => freshheat
guided => guided
unguided => unguided
later => later
beginning => beginning
regression => regression
advance => advance
caseone => caseone
finalnirvana => finalnirvana
liberationroot => liberationroot
FirstPair => {(firsttwo,roots)}
MayRegress => {(ordinary,firsttwo)}
EnsuresSeeing => {(principal,samebirth)}
ObtainedAfter => {(freshheat,relinquishment)}
NewRoots => {freshheat}
Both => {losses}
Nature => {(losses,nonpossession),(regression,nonpossession),(relinquishment,nonpossession)}
RegressesFrom => {(ordinary,heat),(ordinary,summits)}
ProducesOn => {(practitioner,principal)}
IntenseImpetus => {practitioner}
SeesIn => {(practitioner,samebirth)}
Relinquished => {oldheat}
Kind => {(oldheat,heat),(freshheat,heat)}
StartsAt => {(guided,later),(unguided,beginning)}
RequiresFault => {regression}
CanFollow => {(relinquishment,advance)}
PreviouslyObtained => {(caseone,heat)}
FellFrom => {(caseone,heat)}
Assured => {(caseone,finalnirvana)}
Obstructed => {}
NearerSeeing => {(caseone,liberationroot)}
```

*RegressesFrom* records admissible cases. *FellFrom* records
an actual regression within the example. The guided case
uses the provisional interpretation of *pareṇa* in the
[paired translation](VAK_6.22_bhasya.md#5-translation-and-interpretation).
The practitioner in the same-birth example and the one who
has fallen from Heat are separate examples. Only the former
is specified as having produced the roots on a principal ground.

## 9. Interpretive Note

At the close of the passage the person who has fallen from
Heat is still called *ūṣmagatalābhī*, “one who has obtained
Heat.” This description remains true of the person's history
when present possession has ended. In the Organon reading of
the Wheel, that history has a further significance. It changes
what can be said of the practitioner's future.

## 10. OWL++ Seed

```text
Class: FactorConduciveToPenetration
Class: Heat
  SubClassOf: FactorConduciveToPenetration
Class: Summit
  SubClassOf: FactorConduciveToPenetration
Class: Acceptance
  SubClassOf: FactorConduciveToPenetration
Class: HighestMundaneDharma
  SubClassOf: FactorConduciveToPenetration

Class: Practitioner
Class: NoblePractitioner
  SubClassOf: Practitioner
Class: OrdinaryPractitioner
  SubClassOf: Practitioner
Class: Regression
Class: Relinquishment
Class: NonPossession
Class: NewAcquisition
Class: PrincipalDhyānaPreparation
Class: SameLifeTruthSeeing
Class: DefectCondition
Class: AdvanceInQuality

ObjectProperty: mayRegressFrom
ObjectProperty: cannotRegressFrom
ObjectProperty: hasResult
ObjectProperty: causedBy
ObjectProperty: ensures
ObjectProperty: reacquiresAs

OrdinaryPractitioner mayRegressFrom Heat
OrdinaryPractitioner mayRegressFrom Summit
NoblePractitioner cannotRegressFrom Heat
NoblePractitioner cannotRegressFrom Summit
Practitioner cannotRegressFrom Acceptance
Practitioner cannotRegressFrom HighestMundaneDharma

Regression Facts:
  hasResult NonPossession
  causedBy DefectCondition

Relinquishment Facts:
  hasResult NonPossession
  mayBeCausedBy AdvanceInQuality

PrincipalDhyānaPreparation ensures SameLifeTruthSeeing
NewAcquisition reacquiresAs NewPreparatoryDharma

Constraint: Reacquired dharmas are numerically new, not restored identical entities.
Constraint: A common state of non-possession does not entail a common cause of loss.
BhāṣyaRule: Even after regression from Heat, final nirvāṇa is assured. Nearness to Seeing is qualified by the absence of an obstacle.
```
