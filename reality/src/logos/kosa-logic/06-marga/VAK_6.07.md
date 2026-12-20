# VAK_6.07 — Two Counterforces, One Root and Four Noble Lineages

## 1. Sanskrit (Devanāgarī)

```sanskrit
विपर्यासात्तद्विपक्षौ त्रिधात्वाप्तामलौ च तौ ।
अलोभ आर्यवंशाश्च तेषां तुष्ट्यात्मकास्त्रयः ॥ ६.७ ॥
```

## 2. Sanskrit (IAST)

```text
viparyāsāt tad-vipakṣau tridhātvāptāmalau ca tau |
alobha āryavaṃśāś ca teṣāṃ tuṣṭyātmakās trayaḥ || 6.7 ||
```

[6.06](VAK_6.06.md#8-logical-determination) distinguished vexation
at what one has from desire for what one hopes to acquire. The
[Bhāṣya](VAK_6.07_bhasya.md#3-continuous-translation) now asks us
to reverse each relation. How many counterforces do we find? How
many answers are there to the question of their intrinsic nature?

**Textual note.** The separate kārikā and the running Bhāṣya agree
on *viparyāsāt*. [Pradhan, p. 335 n. 9](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=177)
records the reading *viparyayāt* printed by
[Gokhale, p. 93, VI.7](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
The prose gloss *viparyayeṇa* makes the intended reversal clear
under either reading.

The second pāda has eight syllables in both printed editions.
[Pradhan, p. 336](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=178)
prints *tridhātvāptāmalau*, Gokhale *tridhātvāptā’malau*. Expanding
this to *tridhātvāptāv amalau* adds a syllable. Both editions support
*tuṣṭyātmakās* in the last pāda, where the separate electronic text
has *tuṣṭayātmakās* and the running text *tuṣṭacyātmakās*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *viparyāsāt* | masculine ablative singular of *viparyāsa* | by reversing the preceding pair |
| *tad-vipakṣau* | masculine nominative dual | the two counterforces to those dispositions |
| *tridhātvāptāmalau* | compact expression ending in the masculine nominative dual | pertaining to the three Realms and also stainless |
| *ca* | postpositive conjunction | adds the stainless case |
| *tau* | masculine nominative dual of *tad* | those same two counterforces |
| *alobhaḥ* | masculine nominative singular | non-greed, the answer to *kaḥ svabhāvaḥ* |
| *ārya-vaṃśāḥ* | masculine nominative plural | the noble lineages |
| *ca* | postpositive conjunction | extends the preceding answer to the lineages |
| *teṣām* | masculine genitive plural of *tad*, partitive | of those lineages |
| *tuṣṭi-ātmakāḥ* | masculine nominative plural adjective | having contentment as their nature |
| *trayaḥ* | masculine nominative plural of *tri* | three members of that group |

```text
# tokens: viparyāsāt tad-vipakṣau tridhātvāptāmalau ca tau alobhaḥ ārya-vaṃśāḥ ca teṣām tuṣṭi-ātmakāḥ trayaḥ
```

## 4. Grammar

**Twice the commentator tells us what to carry forward.** The
expression *iti vartate* marks a word whose force continues after
its first occurrence. Follow the two instructions in sequence.

| Passage | What continues | What changes |
|---|---|---|
| *tad-vipakṣāv iti vartate* [336\|02] | The subject, “the two counterforces” | From identifying the pair to determining its range |
| *alobha iti vartate* [336\|08] | The answer, “non-greed” | From the pair to the noble lineages |

In the first instruction *-au* becomes *-āv* before *iti*. The
citation restores the subject of *tau*. In the second, *alobhaḥ*
appears as *alobha* before *iti*, just as it does before *ārya-*
in the verse. Here it is the predicate that travels.

**Why the changes of gender and number?** *Tad-vipakṣau* and
*tau* are masculine dual. The prose names the two by feminine
abstract nouns, *saṃtuṣṭiḥ* and *alpecchatā*. Thus *alobha-svabhāve
hy ete* has feminine dual agreement, “for these two have non-greed
as their nature.” The singular *alobhaḥ* answers the singular
question *kaḥ … svabhāvaḥ*, “what is the nature of these two?”

The prose then introduces *āryavaṃśāś catvāraḥ*, “four noble
lineages.” The genitive plural *teṣām* looks back to *āryavaṃśāḥ*.
A reference back to the two counterforces would require *tayoḥ*.
The numeral *trayaḥ* selects three from the larger group. *Tuṣṭi*
before *ātmaka* gives *tuṣṭyātmaka*, and *-āḥ* becomes *-ās*
before the *t* of *trayaḥ*.

**What the grammar supplies.** In *tri-dhātu-āpta*, *u* before *ā*
gives *v*. The grammar keeps the compact metrical form intact and
unpacks its two predicates by the prose. *InThree* and *CanBeStainless*
describe possible occurrences. The two occurrences of *ca* have
different jobs. The first completes the range, the second extends
the answer about nature. The final rule counts members satisfying
both “lineage” and “of the nature of contentment.”

```nltk-fcfg
% start S
# tokens: viparyāsāt tad-vipakṣau tridhātvāptāmalau ca tau alobhaḥ ārya-vaṃśāḥ ca teṣām tuṣṭi-ātmakāḥ trayaḥ
S[SEM=<(?p & ?root(?a) & ?root(?b) & (all x.(?group(x) -> ?root(x))) & ?count)>] -> PAIR[LEFT=?a,RIGHT=?b,SEM=?p] NATURE[CASE=nom,NUM=sg,GEN=m,SEM=?root] GROUP[NUM=?n,GEN=?g,SEM=?group] PART[NUM=?n,GEN=?g,SET=?group,SEM=?count]
PAIR[LEFT=?a,RIGHT=?b,SEM=<(?reverse(?a,?b) & ?range(?a) & ?range(?b))>] -> BY[CASE=abl,NUM=sg,SEM=?reverse] OPPOSITES[CASE=nom,NUM=?n,GEN=?g,LEFT=?a,RIGHT=?b] RANGE[CASE=nom,NUM=?n,GEN=?g,SEM=?range] ALSO[ROLE=range] BOTH[CASE=nom,NUM=?n,GEN=?g]
GROUP[NUM=?n,GEN=?g,SEM=?group] -> LINEAGES[CASE=nom,NUM=?n,GEN=?g,SEM=?group] ALSO[ROLE=nature]
PART[NUM=?n,GEN=?g,SET=?group,SEM=<?three(\x.(?group(x) & ?form(x)))>] -> OF[CASE=gen,NUM=?n,GEN=?g] FORM[CASE=nom,NUM=?m,GEN=?h,SEM=?form] THREE[CASE=nom,NUM=?m,GEN=?h,SEM=?three]
BY[CASE=abl,NUM=sg,SEM=<\x y.(Counters(x,discontent) & Counters(y,greatdesire))>] -> 'viparyāsāt'
OPPOSITES[CASE=nom,NUM=du,GEN=m,LEFT=<contentment>,RIGHT=<fewdesires>] -> 'tad-vipakṣau'
RANGE[CASE=nom,NUM=du,GEN=m,SEM=<\x.(InThree(x) & CanBeStainless(x))>] -> 'tridhātvāptāmalau'
ALSO[ROLE=range] -> 'ca'
ALSO[ROLE=nature] -> 'ca'
BOTH[CASE=nom,NUM=du,GEN=m] -> 'tau'
NATURE[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Nature(x,nongreed)>] -> 'alobhaḥ'
LINEAGES[CASE=nom,NUM=pl,GEN=m,SEM=<\x.Lineage(x)>] -> 'ārya-vaṃśāḥ'
OF[CASE=gen,NUM=pl,GEN=m] -> 'teṣām'
FORM[CASE=nom,NUM=pl,GEN=m,SEM=<\x.ContentmentForm(x)>] -> 'tuṣṭi-ātmakāḥ'
THREE[CASE=nom,NUM=pl,GEN=m,SEM=<\P.exists x.(P(x) & exists y.(P(y) & -(x=y) & exists z.(P(z) & -(z=x) & -(z=y) & all u.(P(u) -> ((u=x) | (u=y) | (u=z))))))>] -> 'trayaḥ'
```

```nltk-dep
'tad-vipakṣau' -> 'viparyāsāt'
'tridhātvāptāmalau' -> 'tad-vipakṣau' | 'ca' | 'tau'
'alobhaḥ' -> 'tridhātvāptāmalau' | 'ārya-vaṃśāḥ'
'ārya-vaṃśāḥ' -> 'ca' | 'trayaḥ'
'trayaḥ' -> 'teṣām' | 'tuṣṭi-ātmakāḥ'
```

## 5. Translation

### Literal Translation

> By reversal [one knows] their two counterforces.
> Those two pertain to the three Realms and can also be stainless.
> [Their nature is] non-greed. [So too that of] the noble lineages.
> Of these, three have contentment as their nature.

### Bhāṣya-informed study translation

> Reverse discontent and great desire and you find their counterforces,
> contentment and fewness of desires. Both can occur in any of the
> three Realms and can also occur without influx. Non-greed is the
> nature of both and of the four noble lineages as well. Three of
> these lineages consist in contentment.

## 6. Philosophical Translation

> What would it mean to reverse my relation to the robe? To be
> content with the one I have is one determination. To want little
> in the way of another is a second. Both express non-greed. But I
> can also take delight in the work of abandonment and cultivation.
> How does that delight express the very same non-greed?

This Organon reading takes the robe from 6.06 into the question
that ends the present Bhāṣya. The first three lineages invite us
to ask what one is content with. The fourth asks us to examine
the direction of an activity one positively enjoys.

## 7. Technical Vocabulary

**Viparyāsa and vipakṣa — reversal and counterforce.** The
instrumental *viparyayeṇa* explains the ablative *viparyāsāt*.
The prose supplies *veditavyau*, “the two are to be understood,”
and calls them *pratipakṣau*. Reverse each of the dispositions
last distinguished in 6.06 to identify its particular contrary.

**Saṃtuṣṭi and alpecchatā — contentment and fewness of desires.**
The prose names them in the order of the defects they oppose. It
reverses their order when asking about their common nature. Either
order yields one answer, *alobhaḥ*.

**Tridhātvāpta and amala — belonging to the three Realms and
stainless.** The Bhāṣya restricts the two defects to the Desire
Realm. Each contrary has a wider range. With influx it may belong
to the Desire, Form or Formless Realm. The stainless case is
without influx. See the [textual difficulty at 336|02](VAK_6.07_bhasya.md#5-translation-and-interpretation).

**Alobha and tuṣṭi — non-greed and contentment.** The first
answers the question of *svabhāva* for both counterforces and
all four lineages. The second specifies three lineages more
closely. The prose glosses *tuṣṭyātmakāḥ* with *saṃtuṣṭisvabhāvāḥ*.

**Āryavaṃśa — noble lineage.** The explanation works from the
ablative *ebhyaḥ*, “from these.” Noble persons arise from these
lineages. The first three are distinguished by robes (*cīvara*),
alms-food (*piṇḍapāta*) and lodging (*śayanāsana*).

**Prahāṇa-bhāvanārāmatā — delight in abandonment and cultivation.**
The fourth lineage poses the hardest question. Its positive
description is a delight. The explanation of its nature turns on
*vaimukhya*, turning away from attachment to existence and to
sensual pleasures.

## 8. Logical Determination

**How much does a reversal preserve?** Discontent and great desire
are confined to the Desire Realm. If I infer the range of a
counterforce from the range of what it opposes, I lose the Form and
Formless Realms in the very next pāda. Even knowing the three Realms
leaves the stainless case to be accounted for.

**What exactly does *trayaḥ* count?** Let the verse tell us how many
and let the prose tell us which ones. The grammar requires three
distinct witnesses. Each must be a noble lineage and a form of
contentment. Its final universal clause requires every member
satisfying both conditions to be one of those three. No name of a
particular lineage enters that count.

The prose supplies a stronger test. Exchange lodging and the fourth
lineage in the group of three. The number is still right. The
commentary on *śayanāsana* is now false. Conversely, if we withdraw
non-greed from the fourth, we can still name the three correctly
but we have lost the second *iti vartate*.

**How the examples are read.** *Affiliated* lists possible Realm
connections of a disposition. *Admits* lists possible influx statuses.
The model makes no claim that one occurrence has both statuses.
*Nature* records the common answer *alobha*. *ContentmentForm*
records the narrower specification *tuṣṭyātmaka*. The last test
records the two directions of turning away given as the reason
for including the fourth.

```nltk-sem
pair : (Counters(contentment,discontent) & Counters(fewdesires,greatdesire) & InThree(contentment) & CanBeStainless(contentment) & InThree(fewdesires) & CanBeStainless(fewdesires))
nature : (Nature(contentment,nongreed) & Nature(fewdesires,nongreed) & (all x.(Lineage(x) -> Nature(x,nongreed))))
three : exists x.(Lineage(x) & ContentmentForm(x) & exists y.(Lineage(y) & ContentmentForm(y) & -(x = y) & exists z.(Lineage(z) & ContentmentForm(z) & -(z = x) & -(z = y) & all u.((Lineage(u) & ContentmentForm(u)) -> ((u = x) | (u = y) | (u = z))))))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Counters(contentment,discontent) & Counters(fewdesires,greatdesire) & InThree(contentment) & CanBeStainless(contentment) & InThree(fewdesires) & CanBeStainless(fewdesires) & Nature(contentment,nongreed) & Nature(fewdesires,nongreed) & (all x.(Lineage(x) -> Nature(x,nongreed))) & exists x.(Lineage(x) & ContentmentForm(x) & exists y.(Lineage(y) & ContentmentForm(y) & -(x = y) & exists z.(Lineage(z) & ContentmentForm(z) & -(z = x) & -(z = y) & all u.((Lineage(u) & ContentmentForm(u)) -> ((u = x) | (u = y) | (u = z)))))))

# THEORY range
# EXPECT range T
all x.(InThree(x) <-> (Affiliated(x,desirerealm) & Affiliated(x,formrealm) & Affiliated(x,formlessrealm)))
all y.(Affiliated(discontent,y) <-> (y=desirerealm))
all y.(Affiliated(greatdesire,y) <-> (y=desirerealm))

# THEORY same_range
# EXPECT same_range F
all x y.(Counters(x,y) -> (InThree(x) <-> InThree(y)))

# THEORY influx
# EXPECT influx T
all x.(CanBeStainless(x) <-> Admits(x,withoutinflux))
Admits(contentment,withinflux) & Admits(fewdesires,withinflux)

# THEORY always_stainless
# EXPECT always_stainless F
all x.(CanBeStainless(x) -> -Admits(x,withinflux))

# THEORY four_lineages
# EXPECT four_lineages T
all x.(Lineage(x) <-> ((x=robes) | (x=food) | (x=lodging) | (x=delight)))
-(robes=food) & -(robes=lodging) & -(robes=delight) & -(food=lodging) & -(food=delight) & -(lodging=delight)

# THEORY named_three
# EXPECT named_three T
all x.(Lineage(x) -> (ContentmentForm(x) <-> ((x=robes) | (x=food) | (x=lodging))))

# THEORY common_nature_suffices
# EXPECT common_nature_suffices F
all x.((Lineage(x) & Nature(x,nongreed)) -> ContentmentForm(x))

# THEORY fourth
# EXPECT fourth T
Lineage(delight) & TurnsFrom(delight,existenceattachment) & TurnsFrom(delight,sensualattachment)
```

```nltk-valuation
contentment => contentment
fewdesires => fewdesires
discontent => discontent
greatdesire => greatdesire
nongreed => nongreed
desirerealm => desirerealm
formrealm => formrealm
formlessrealm => formlessrealm
withinflux => withinflux
withoutinflux => withoutinflux
robes => robes
food => food
lodging => lodging
delight => delight
existenceattachment => existenceattachment
sensualattachment => sensualattachment
Counters => {(contentment,discontent), (fewdesires,greatdesire)}
InThree => {contentment, fewdesires}
Affiliated => {(contentment,desirerealm), (contentment,formrealm), (contentment,formlessrealm), (fewdesires,desirerealm), (fewdesires,formrealm), (fewdesires,formlessrealm), (discontent,desirerealm), (greatdesire,desirerealm)}
CanBeStainless => {contentment, fewdesires}
Admits => {(contentment,withinflux), (contentment,withoutinflux), (fewdesires,withinflux), (fewdesires,withoutinflux)}
Nature => {(contentment,nongreed), (fewdesires,nongreed), (robes,nongreed), (food,nongreed), (lodging,nongreed), (delight,nongreed)}
Lineage => {robes, food, lodging, delight}
ContentmentForm => {robes, food, lodging}
TurnsFrom => {(delight,existenceattachment), (delight,sensualattachment)}
```

## 9. Interpretive Note

**Why the fourth invites a question.** With the robe, the food and
the lodging, contentment makes non-greed easy to recognize. In the
fourth case the practitioner positively delights in something.
The Bhāṣya asks how this can have the same nature. Its answer
names the attachments from which that very activity turns away.

**Organon reading.** For the study of Agency, this gives a precise
reason to inquire into the direction of a delight. Knowing that
someone takes pleasure in an activity leaves the question of greed
open. Here we have to know both what the practitioner delights in
doing and what that doing turns the practitioner away from. This is
where the account of the counterforces opens onto the question of
work in [6.08](VAK_6.08.md).

## 10. OWL++ Seed

```text
Class: PathCondition
Class: DesireDefect
Class: Discontent
    SubClassOf: DesireDefect
Class: GreatDesire
    SubClassOf: DesireDefect
Class: Counterforce
Class: Contentment
    SubClassOf: Counterforce
Class: FewnessOfDesires
    SubClassOf: Counterforce
Class: NonGreed
Class: NobleLineage
Class: RobeContentmentLineage
    SubClassOf: NobleLineage
Class: AlmsFoodContentmentLineage
    SubClassOf: NobleLineage
Class: LodgingContentmentLineage
    SubClassOf: NobleLineage
Class: DelightInAbandonmentAndCultivation
    SubClassOf: NobleLineage
Class: Domain
Class: DesireDomain
    SubClassOf: Domain
Class: FormDomain
    SubClassOf: Domain
Class: FormlessDomain
    SubClassOf: Domain
Class: ContaminationStatus

ObjectProperty: counteracts
    Domain: Counterforce
    Range: DesireDefect

ObjectProperty: hasIntrinsicNature
    Domain: PathCondition
    Range: WholesomeRoot

ObjectProperty: hasPracticalRange
    Domain: PathCondition
    Range: PracticalField

ObjectProperty: belongsToDomain
    Domain: PathCondition
    Range: Domain

ObjectProperty: hasContaminationStatus
    Domain: PathCondition
    Range: ContaminationStatus

ObjectProperty: givesRiseTo
    Domain: NobleLineage
    Range: NoblePerson

Assertion: Contentment counteracts Discontent
Assertion: FewnessOfDesires counteracts GreatDesire
Assertion: Contentment hasIntrinsicNature NonGreed
Assertion: FewnessOfDesires hasIntrinsicNature NonGreed
Assertion: Contentment hasPracticalRange PossessedField
Assertion: FewnessOfDesires hasPracticalRange UnpossessedField

Assertion: RobeContentmentLineage hasIntrinsicNature NonGreed
Assertion: AlmsFoodContentmentLineage hasIntrinsicNature NonGreed
Assertion: LodgingContentmentLineage hasIntrinsicNature NonGreed
Assertion: DelightInAbandonmentAndCultivation hasIntrinsicNature NonGreed

Constraint: Contentment
    permitsStatus Sasrava
    permitsStatus Anasrava

Constraint: FewnessOfDesires
    permitsStatus Sasrava
    permitsStatus Anasrava

View: PositiveCounterforceLineage
    Preserves: DefectIdentity, CounterforceIdentity,
               IntrinsicNature, PracticalRange, DomainRange,
               ContaminationStatus, LineageFunction,
               SourceAttribution, SourceProvenance
```

The seed preserves the difference between intrinsic nature, practical
function, domain range, and contamination status. It represents noble lineage
as a condition from which noble persons arise.
