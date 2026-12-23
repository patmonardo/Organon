# VAK_6.62 — Faculty Change and the Nine Person Types

## 1. Sanskrit (Devanāgarī)

```sanskrit
सविशेषं फलं त्यक्त्वा फलमाप्नोति वर्धयन् ।
द्वौ बुद्धौ श्रावकाः सप्त नवैते नवधेन्द्रियाः ॥ ६.६२ ॥
```

## 2. Sanskrit (IAST)

```text
saviśeṣaṃ phalaṃ tyaktvā phalam āpnoti vardhayan |
dvau buddhau śrāvakāḥ sapta navaite navadhendriyāḥ || 6.62 ||
```

Read the first half straight on from *yataḥ*, “because,”
at the end of [6.61](VAK_6.61.md). The word *phalam* occurs
twice. Only the first occurrence has *saviśeṣam*. What does
the practitioner give up that is missing from what is gained?

The text agrees with `vakobhau.txt`, lines 1128–1129, and
[Pradhan, p. 379, lines 13 and 18](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=199).
[Gokhale, p. 95, VI.63](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
has *sapta caite navavidhendriyāḥ*. His *navavidha-* makes
particularly clear how to construe the last word here.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *sa-viśeṣam* | adjective, neuter accusative singular | together with the advance beyond it |
| *phalam* | neuter accusative singular | fruit relinquished |
| *tyaktvā* | absolutive of √tyaj | having given up |
| *phalam* | neuter accusative singular | fruit attained |
| *āpnoti* | present active, third singular of √āp | attains |
| *vardhayan* | present active participle of the causative of √vṛdh, masculine nominative singular | one strengthening [the faculties] |
| *dvau* | masculine nominative dual | two |
| *buddhau* | masculine nominative dual | Buddhas |
| *śrāvakāḥ* | masculine nominative plural | disciples |
| *sapta* | cardinal, nominative plural | seven |
| *nava* | cardinal, nominative plural | nine [persons] |
| *ete* | demonstrative, masculine nominative plural | these, resuming both groups |
| *navadhā-indriyāḥ* | possessive compound, masculine nominative plural | whose faculties are graded nine ways |

```text
# tokens: sa-viśeṣam phalam₁ tyaktvā phalam₂ āpnoti vardhayan dvau buddhau śrāvakāḥ sapta nava ete navadhā-indriyāḥ
```

## 4. Grammar

**One agent, two objects.** Restore *indriyāṇi* with
*vardhayan* from the question of 6.61. The prose substitutes
*indriyāṇi … saṃcaran*, “changing the faculties.” The participle
names the agent of both *tyaktvā* and *āpnoti*. The absolutive
orders the relinquishment before the acquisition. It says
nothing about the length of an interval between them.

Read *saviśeṣam phalam* with *tyaktvā*. Both final nasals
appear as anusvāra before consonants. The second *phalam*
keeps its *m* before *āpnoti*. The subscripts in the grammar
mark syntactic positions. They make no decision about whether
the practitioner has advanced to a higher fruit.

**The missing adjective.** The commentary opens out the
first object into *phalaṃ phalaviśiṣṭaṃ ca … mārgam*,
“the fruit and the Path surpassing the fruit.” Compare the
same adjective in [6.32](VAK_6.32.md). On the other side
it has *phalamārgam eva*, “only the Path of the fruit.”
Here *eva* tells us just how far to carry the parallel.
The grammar represents the expanded first object and the
bare second object separately.

**Who are the nine?** The numeral precedes the dual *buddhau*
and follows the plural *śrāvakāḥ*. In *nava + ete* the vowels
*a + e* give *ai*. Supply *pudgalāḥ* with *ete* from the
closing sentence of the commentary. The second half has
no expressed finite verb. The prose supplies *bhavanti*.

**Why masculine?** In *navadhā + indriyāḥ* the vowels *ā + i*
give *e*. The ending belongs to the whole possessive compound.
An independent plural of neuter *indriya* would be *indriyāṇi*,
the very form we saw in the prose above. Expand the adjective
as *navadhā indriyāṇi yeṣāṃ te*, “those whose faculties are
ninefold.” The cardinal *nava* counts persons. The adverb
*navadhā* inside the compound gives the manner of division.

```nltk-fcfg
% start S
# tokens: sa-viśeṣam phalam₁ tyaktvā phalam₂ āpnoti vardhayan dvau buddhau śrāvakāḥ sapta nava ete navadhā-indriyāḥ
S[SEM=<(?change & ?list)>] -> CHANGE[SEM=?change] LIST[SEM=?list]
CHANGE[SEM=<(?give(?who,?old) & ?give(?who,?extra) & ?gain(?who,?new))>] -> PRIOR[FRUIT=?old,PLUS=?extra,SEM=?give] FRUIT[CASE=acc,NUM=sg,ROLE=result,SEM=?new] GAIN[NUM=?n,PER=third,SEM=?gain] AGENT[CASE=nom,NUM=?n,SEM=?who]
PRIOR[FRUIT=?old,PLUS=?extra,SEM=?give] -> WITH[CASE=?c,NUM=?n,GEN=?g,SEM=?extra] FRUIT[CASE=?c,NUM=?n,GEN=?g,ROLE=prior,SEM=?old] GIVE[FORM=abs,OBJ=?c,SEM=?give]
LIST[SEM=<(Size(?b,?two) & Size(?s,?seven) & Size(?all,?nine) & GradedBy(?all,?division))>] -> TWO[CASE=nom,NUM=?d,GEN=?g,SEM=?two] BUDDHA[CASE=nom,NUM=?d,GEN=?g,SEM=?b] DISCIPLE[CASE=nom,NUM=?n,GEN=?g,SEM=?s] SEVEN[CASE=nom,NUM=?n,SEM=?seven] NINE[CASE=nom,NUM=?n,SEM=?nine] THESE[CASE=nom,NUM=?n,GEN=?g,SEM=?all] GRADED[CASE=nom,NUM=?n,GEN=?g,SEM=?division]
WITH[CASE=acc,NUM=sg,GEN=neut,SEM=<furtherpath>] -> 'sa-viśeṣam'
FRUIT[CASE=acc,NUM=sg,GEN=neut,ROLE=prior,SEM=<priorfruit>] -> 'phalam₁'
GIVE[FORM=abs,OBJ=acc,SEM=<Relinquishes>] -> 'tyaktvā'
FRUIT[CASE=acc,NUM=sg,GEN=neut,ROLE=result,SEM=<fruitpath>] -> 'phalam₂'
GAIN[NUM=sg,PER=third,SEM=<Gains>] -> 'āpnoti'
AGENT[CASE=nom,NUM=sg,SEM=<practitioner>] -> 'vardhayan'
TWO[CASE=nom,NUM=du,GEN=m,SEM=<two>] -> 'dvau'
BUDDHA[CASE=nom,NUM=du,GEN=m,SEM=<buddhas>] -> 'buddhau'
DISCIPLE[CASE=nom,NUM=pl,GEN=m,SEM=<disciples>] -> 'śrāvakāḥ'
SEVEN[CASE=nom,NUM=pl,SEM=<seven>] -> 'sapta'
NINE[CASE=nom,NUM=pl,SEM=<nine>] -> 'nava'
THESE[CASE=nom,NUM=pl,GEN=m,SEM=<persons>] -> 'ete'
GRADED[CASE=nom,NUM=pl,GEN=m,SEM=<facultygrades>] -> 'navadhā-indriyāḥ'
```

```nltk-dep
'āpnoti' -> 'tyaktvā' | 'phalam₂' | 'vardhayan' | 'navadhā-indriyāḥ'
'tyaktvā' -> 'phalam₁'
'phalam₁' -> 'sa-viśeṣam'
'navadhā-indriyāḥ' -> 'ete'
'ete' -> 'buddhau' | 'śrāvakāḥ' | 'nava'
'buddhau' -> 'dvau'
'śrāvakāḥ' -> 'sapta'
```

## 5. Translation

### Literal Translation

> … because one strengthening [the faculties], having given
> up the fruit together with the advance beyond it, attains
> the fruit. Two Buddhas and seven disciples. These nine
> have faculties graded nine ways.

### Bhāṣya-informed study translation

> … because one who strengthens the faculties gives up the
> fruit and any progress beyond it made with gentle faculties,
> and gains only the Path of the fruit with sharp faculties.
> Two Buddhas and seven disciples make nine persons,
> distinguished by nine grades of faculty.

## 6. Philosophical Translation

Two things can be true of a trainee at once. The trainee
stands in a fruit and has gone some way beyond it. In the
change of faculties the fruit is gained anew. To say how
far the practitioner has now gone beyond it requires a
second judgment.

## 7. Technical Vocabulary

**The further Path, *phalaviśiṣṭa mārga*.** In [6.32](VAK_6.32_bhasya.md)
Vasubandhu gave a rule. At the moment one acquires a fruit
one does not also acquire the Path beyond it. Here he applies
the same distinction to someone who has already done further
work. The result of sharpening can be stated exactly.

| What may be relinquished | What is acquired in this change |
|---|---|
| The fruit held with gentle faculties | The Path of that fruit with sharp faculties |
| The Path already cultivated beyond the fruit | No corresponding further Path at this acquisition |

The *eva* in *phalamārgam eva* limits the acquisition. A
person can subsequently undertake further work. Nor does
relinquishing a Path by itself demonstrate the return of
abandoned afflictions. [6.46–47](VAK_6.46_bhasya.md) already
tested precisely that inference.

**The reason for six grounds.** A trainee may have progressed
beyond the fruit on a higher ground. What must be possible on
the ground used for sharpening is the acquisition of the
**fruit Path itself**. The fruit of non-return has no place
on a formless ground. This closes the question in [6.61](VAK_6.61.md).
The restriction concerns this operation. It gives no general
prohibition on a trainee entering a formless attainment.

**How six become nine.** Keep the five beginning with
*parihāṇadharman* from [6.56](VAK_6.56.md). The remaining
designation, *akopyadharman*, now requires four entries.

| Within the immovable type | What determines the entry |
|---|---|
| Disciple who arrived by sharpening | *uttāpanāgata* |
| Disciple originally of that disposition | *āditaś ca tadgotraḥ* |
| Pratyekabuddha | First of the two Buddhas |
| Fully awakened Buddha | Second of the two Buddhas |

The first two complete the seven disciples. The last two
complete the nine. The [Bhāṣya notes](VAK_6.62_bhasya.md#5-translation-and-interpretation)
explain why *akopyabheda eva* reaches forward to the Buddhas.
The nine grades begin with *mṛdumṛdu*, gentle within gentle.
Compare the repeated division into three in [6.33](VAK_6.33.md).
Here the object of division is the faculty.

## 8. Logical Determination

The first model takes the case in which the trainee has already
cultivated a further Path. `Gains` refers to this acquisition
alone. `Only` is expressed by the biconditional in the theory
`only_fruit_path`. A separate counterexample tests the tempting
inference that the sharper counterpart of every relinquished
Path has been gained. The grade of faculty and the rank of
the fruit are different predicates.

The ground test uses the three lower formless grounds of 6.61.
It checks the particular exclusion given in the commentary.
The second model projects each of the nine persons onto one
of the six dispositions. The tests count the members of each
group and the four entries under `fixed`. No complete assignment
of named persons to the nine grades is assumed.

```nltk-sem
relinquishment : (Relinquishes(practitioner,priorfruit) & Relinquishes(practitioner,furtherpath))
acquisition : Gains(practitioner,fruitpath)
division : GradedBy(persons,facultygrades)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Relinquishes(practitioner,priorfruit) & Relinquishes(practitioner,furtherpath) & Gains(practitioner,fruitpath)) & (Size(buddhas,two) & Size(disciples,seven) & Size(persons,nine) & GradedBy(persons,facultygrades)))
# THEORY only_fruit_path
# EXPECT only_fruit_path T
all x.(Gains(practitioner,x) <-> (x = fruitpath))
# THEORY same_rank
# EXPECT same_rank T
(Rank(priorfruit,oncereturn) & Rank(fruitpath,oncereturn) & Faculty(priorfruit,gentle) & Faculty(furtherpath,gentle) & Faculty(fruitpath,sharp))
# THEORY parallel_gain
# EXPECT parallel_gain F
all x y.((Relinquishes(practitioner,x) & Counterpart(x,y)) -> Gains(practitioner,y))
# THEORY six_ground_reason
# EXPECT six_ground_reason T
all x.(LowerFormless(x) -> (-Includes(x,nonreturn) & -MayUse(training,x)))
# THEORY division
# EXPECT division T
all x.(Member(x,persons) <-> (Member(x,disciples) | Member(x,buddhas)))
# THEORY disjoint
# EXPECT disjoint T
all x.(Member(x,disciples) -> -Member(x,buddhas))
# THEORY histories
# EXPECT histories T
all x.((Member(x,disciples) & Disposition(x,fixed)) <-> ((x = sharpened) | (x = natural)))
# THEORY buddhas
# EXPECT buddhas T
all x.(Member(x,buddhas) -> Disposition(x,fixed))
# THEORY only_disciples_immovable
# EXPECT only_disciples_immovable F
all x.(Disposition(x,fixed) -> Member(x,disciples))
```

```nltk-valuation
practitioner => practitioner
priorfruit => priorfruit
furtherpath => furtherpath
fruitpath => fruitpath
oncereturn => oncereturn
gentle => gentle
sharp => sharp
nonreturn => nonreturn
training => training
two => two
seven => seven
nine => nine
buddhas => buddhas
disciples => disciples
persons => persons
facultygrades => facultygrades
fixed => fixed
sharpened => sharpened
natural => natural
Relinquishes => {(practitioner,priorfruit),(practitioner,furtherpath)}
Gains => {(practitioner,fruitpath)}
Rank => {(priorfruit,oncereturn),(fruitpath,oncereturn)}
Faculty => {(priorfruit,gentle),(furtherpath,gentle),(fruitpath,sharp),(sharpadvance,sharp)}
Counterpart => {(priorfruit,fruitpath),(furtherpath,sharpadvance)}
LowerFormless => {space,consciousness,nothingness}
Includes => {(first,nonreturn),(space,arhatship),(consciousness,arhatship),(nothingness,arhatship)}
MayUse => {(training,access),(training,intermediate),(training,first),(training,second),(training,third),(training,fourth)}
Size => {(buddhas,two),(disciples,seven),(persons,nine)}
GradedBy => {(persons,facultygrades)}
Member => {(fallible,disciples),(volition,disciples),(guarding,disciples),(steady,disciples),(penetration,disciples),(sharpened,disciples),(natural,disciples),(pratyeka,buddhas),(buddha,buddhas),(fallible,persons),(volition,persons),(guarding,persons),(steady,persons),(penetration,persons),(sharpened,persons),(natural,persons),(pratyeka,persons),(buddha,persons)}
Disposition => {(fallible,fallible),(volition,volition),(guarding,guarding),(steady,steady),(penetration,penetration),(sharpened,fixed),(natural,fixed),(pratyeka,fixed),(buddha,fixed)}
```

## 9. Interpretive Note

**Organon reading.** Consider the judgment “This person is
a Once-Returner.” Its predicate can remain true across a
change of faculties. What warranted the further judgment
“This person is proceeding beyond that fruit” was the
exercise of another Path. Has that Path been acquired in
the change? The force of *eva* is to say no.

This gives the Copular Middle a precise task. We have to
say **in what respect** the determination persists. The
rank answers one question, the faculty with which the
fruit is held another, and the further act a third.
The second half of the verse asks a related question about
the predicate “immovable.” It can be true of four entries
in the present division. The predicate alone will never
tell us how a disciple came to be immovable.

## 10. OWL++ Seed

```text
Class: FacultyStrengthening
Class: FruitPath
  SanskritLabel: phalamārga
Class: PathBeyondFruit
  SanskritLabel: phalaviśiṣṭa mārga
Class: ImmovableArhat
  SanskritLabel: akopyadharman
Class: Disciple
  SanskritLabel: śrāvaka
Class: Pratyekabuddha
Class: FullyAwakenedBuddha

ObjectProperty: relinquishes
ObjectProperty: mayRelinquish
ObjectProperty: acquiresOnly
ObjectProperty: distinguishedBy
ObjectProperty: fallsUnder

FacultyStrengthening relinquishes PriorFruit
FacultyStrengthening mayRelinquish PathBeyondFruit
FacultyStrengthening acquiresOnly SharpFacultyFruitPath
NinePersons distinguishedBy NineFacultyGrades
SharpenedImmovableDisciple fallsUnder ImmovableArhat
OriginallyImmovableDisciple fallsUnder ImmovableArhat
Pratyekabuddha fallsUnder ImmovableArhat
FullyAwakenedBuddha fallsUnder ImmovableArhat

KārikāRule: Only the relinquished fruit bears the qualification sa-viśeṣa.
BhāṣyaRule: The newly acquired Path is restricted to the fruit itself.
BhāṣyaRule: The first five disciples and two immovable disciples together with the two Buddhas make nine.
ProjectRule: Distinguish continuity of fruit rank from acquisition of a further Path.
```
