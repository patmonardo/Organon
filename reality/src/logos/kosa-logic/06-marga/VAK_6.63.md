# VAK_6.63 — Seven Designations and Six Path Positions

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रयोगाक्षसमापत्तिविमुक्त्युभयतः कृताः ।
पुद्गलाः सप्त षट् त्वेते द्वौ द्वौ मार्गत्रये यतः ॥ ६.६३ ॥
```

## 2. Sanskrit (IAST)

```text
prayogākṣasamāpattivimuktyubhayataḥ kṛtāḥ |
pudgalāḥ sapta ṣaṭ tv ete dvau dvau mārgatraye yataḥ || 6.63 ||
```

The seven disciples in [6.62](VAK_6.62.md) were all beyond
training. The opening *sarva eva tv āryapudgalāḥ* now takes
in **all noble persons**. Seven names again, but an entirely
different seven. Why can the same persons also be counted as six?

The text follows `vakobhau.txt`, lines 1130–1131, and
[Pradhan, p. 380, lines 6–7, 13, 15](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=200).
[Gokhale, p. 95, VI.64](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
ends with *ṣaḍ v aita evaṃ mārgatraye dviśaḥ*. His *dviśaḥ*,
“two at a time,” confirms the force of *dvau dvau* here.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *prayoga-* | noun stem in compound | application, how one first approached Meaning |
| *akṣa-* | noun stem in compound | faculty, glossed by *indriya* |
| *samāpatti-* | feminine stem in compound | attainment, here attainment of cessation |
| *vimukti-* | feminine stem in compound | liberation |
| *ubhayataḥ* | *ubhaya* with adverbial *-tas* | on both grounds, attainment and liberation |
| *kṛtāḥ* | past passive participle of √kṛ, masculine nominative plural | distinguished, designated |
| *pudgalāḥ* | masculine nominative plural | persons |
| *sapta* | cardinal, nominative plural | seven by name |
| *ṣaṭ* | cardinal, nominative plural | six by the Path reckoning |
| *tu* | adversative particle | marks the change of reckoning |
| *ete* | masculine nominative plural demonstrative | these same persons |
| *dvau dvau* | masculine nominative dual repeated distributively | two in each |
| *mārga-traye* | locative singular of neuter *mārgatraya* | in the triad of Paths |
| *yataḥ* | causal adverb | because |

```text
# tokens: prayoga- akṣa- samāpatti- vimukti- ubhayataḥ kṛtāḥ pudgalāḥ sapta ṣaṭ tu ete dvau₁ dvau₂ mārga-traye yataḥ
```

## 4. Grammar

**Five ways of making a designation.** *Prayoga + akṣa*
gives *prayogākṣa-*. In *vimukti + ubhayataḥ*, final *i*
becomes *y*. The one ending *-tas* serves the list. The
commentary repeats it for each member, substituting *indriya*
for *akṣa*. It then expands the last into *samāpatti-vimuktitaḥ*.
This controls the reference of “both.” The last member takes
the preceding two together.

**Where the sentence turns.** *Kṛtāḥ* agrees across the
line break with *pudgalāḥ*. Read *pudgalāḥ sapta* together.
The question answered by the opening compound is on what
grounds these persons have been distinguished. *Ṣaṭ tu ete*
gives *ṣaṭ tv ete*. The demonstrative resumes the persons.
The prose supplies *bhavanti* and makes the two respects
explicit with *nāmataḥ*, “by name,” and *dravyataḥ*, “in
actuality.” Both expressions use the same suffix as the
grounds of designation.

**Two each.** The dual *dvau* agrees with supplied *pudgalau*.
Its repetition distributes a pair over each member of the
singular collective *mārgatraye*. The indices below mark
two occurrences of one numeral. The prose expands the locative
three times. Here *yataḥ* closes the reason already given.
In [6.61](VAK_6.61.md) it opened a reason across a verse break.

**Those very two.** *Tau + eva* gives *tāv eva*. The prose
uses the dual verb *bhavataḥ* as it follows the pair into
cultivation, then *tau punar* and the dual again for the
Path beyond training. Look closely at the two predicates
it supplies for that last Path. They differ from the last
two names of the opening list.

The grammar shares the third and fourth terms with the
interpretation of *ubhaya*. It also shares the reference
of *pudgalāḥ* and *ete*. The two counts differ only once
their respective grounds have been specified.

```nltk-fcfg
% start S
# tokens: prayoga- akṣa- samāpatti- vimukti- ubhayataḥ kṛtāḥ pudgalāḥ sapta ṣaṭ tu ete dvau₁ dvau₂ mārga-traye yataḥ
S[SEM=<(?names & ?actual & ?reason)>] -> NAMES[REF=?who,GEN=?g,NUM=?n,SEM=?names] ACTUAL[REF=?who,GEN=?g,NUM=?n,SEM=?actual] REASON[GEN=?g,SEM=?reason]
NAMES[REF=?who,GEN=?g,NUM=?n,SEM=<(?by(?who,?p,?i,?s,?v,?b) & Joint(?b,?s,?v) & Count(?who,names,?seven))>] -> BASIS[APP=?p,FAC=?i,ATT=?s,LIB=?v,BOTH=?b] MADE[CASE=nom,GEN=?g,NUM=?n,SEM=?by] PERSON[CASE=nom,GEN=?g,NUM=?n,REF=?who] SEVEN[CASE=nom,NUM=?n,SEM=?seven]
BASIS[APP=?p,FAC=?i,ATT=?s,LIB=?v,BOTH=?b] -> APPLICATION[FORM=stem,SEM=?p] FACULTY[FORM=stem,SEM=?i] ATTAIN[FORM=stem,SEM=?s] LIBERATION[FORM=stem,SEM=?v] BOTH[ENDING=tas,SEM=?b]
ACTUAL[REF=?who,GEN=?g,NUM=?n,SEM=<Count(?who,positions,?six)>] -> SIX[CASE=nom,NUM=?n,SEM=?six] BUT[ROLE=contrast] THESE[CASE=nom,GEN=?g,NUM=?n,REF=?who]
REASON[GEN=?g,SEM=<all x.(?paths(x) -> Count(x,positions,?k))>] -> TWO[CASE=nom,GEN=?g,NUM=du,ROLE=base,SEM=?k] TWO[CASE=nom,GEN=?g,NUM=du,ROLE=repeat,SEM=?k] TRIAD[CASE=loc,NUM=sg,GEN=neut,SEM=?paths] BECAUSE[ROLE=cause]
APPLICATION[FORM=stem,SEM=<application>] -> 'prayoga-'
FACULTY[FORM=stem,SEM=<faculty>] -> 'akṣa-'
ATTAIN[FORM=stem,SEM=<attainment>] -> 'samāpatti-'
LIBERATION[FORM=stem,SEM=<liberation>] -> 'vimukti-'
BOTH[ENDING=tas,SEM=<both>] -> 'ubhayataḥ'
MADE[CASE=nom,GEN=m,NUM=pl,SEM=<Bases>] -> 'kṛtāḥ'
PERSON[CASE=nom,GEN=m,NUM=pl,REF=<noble>] -> 'pudgalāḥ'
SEVEN[CASE=nom,NUM=pl,SEM=<seven>] -> 'sapta'
SIX[CASE=nom,NUM=pl,SEM=<six>] -> 'ṣaṭ'
BUT[ROLE=contrast] -> 'tu'
THESE[CASE=nom,GEN=m,NUM=pl,REF=<noble>] -> 'ete'
TWO[CASE=nom,GEN=m,NUM=du,ROLE=base,SEM=<two>] -> 'dvau₁'
TWO[CASE=nom,GEN=m,NUM=du,ROLE=repeat,SEM=<two>] -> 'dvau₂'
TRIAD[CASE=loc,NUM=sg,GEN=neut,SEM=<Path>] -> 'mārga-traye'
BECAUSE[ROLE=cause] -> 'yataḥ'
```

```nltk-dep
'kṛtāḥ' -> 'ubhayataḥ' | 'pudgalāḥ' | 'ṣaṭ'
'ubhayataḥ' -> 'prayoga-' | 'akṣa-' | 'samāpatti-' | 'vimukti-'
'pudgalāḥ' -> 'sapta'
'ṣaṭ' -> 'tu' | 'ete' | 'dvau₁'
'dvau₁' -> 'dvau₂' | 'mārga-traye' | 'yataḥ'
```

## 5. Translation

### Literal Translation

> Seven persons are distinguished according to application,
> faculty, attainment, liberation and both. Yet these are six,
> because there are two apiece in the three Paths.

### Bhāṣya-informed study translation

> Seven noble persons are distinguished by name according to
> application, faculty, Samāpatti, liberation, or Samāpatti and
> liberation together. In actuality these same persons count
> as six, since each of the three Paths has two.

## 6. Philosophical Translation

Ask what someone has directly realized and you can call that
person a bodily witness. Ask which faculty predominates and
you can call the same person Faith-Resolved or Attained through
Seeing. The attainment warrants a judgment that the faculty
alone could never warrant. It adds a name without adding a
third place in the Path of cultivation.

## 7. Technical Vocabulary

**The seven names, *nāmataḥ*.** The commentary distributes
the names across the opening compound.

| Ground of designation | Sanskrit | Name |
|---|---|---|
| Application | *śraddhānusārin* | Faith-Follower |
| Application | *dharmānusārin* | Dharma-Follower |
| Faculty | *śraddhādhimukta* | Faith-Resolved |
| Faculty | *dṛṣṭiprāpta* | Attained through Seeing |
| Samāpatti | *kāyasākṣin* | Bodily Witness |
| Liberation | *prajñāvimukta* | Liberated by Prajñā |
| Samāpatti and liberation | *ubhayatobhāgavimukta* | Liberated in Both Respects |

**The six, *dravyataḥ*.** Vasubandhu counts two on each Path.

| Path | First | Second |
|---|---|---|
| Seeing | Faith-Follower | Dharma-Follower |
| Cultivation | Faith-Resolved | Attained through Seeing |
| Beyond training | *samayavimukta*, liberated on occasion | *asamayavimukta*, liberated independently of occasion |

The first four names recur. The last row introduces a different
pair. It asks about dependence on an occasion, the question of
[6.56–57](VAK_6.57.md). The last two of the seven ask about
Prajñā and the attainment of cessation, the question taken up
in [6.64](VAK_6.64_bhasya.md). One cannot get the second table
simply by deleting the Bodily Witness from the first.

**Where Samāpatti enters twice.** In [6.43](VAK_6.43_bhasya.md)
the non-returner who has attained cessation is a *kāyasākṣin*.
Here that realization supplies a name in its own right. Then
*ubhaya* brings Samāpatti back together with liberation.
[Yaśomitra, VI.65cd–66ab, p. 594](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
explicitly includes both Buddhas of [6.62](VAK_6.62.md) in the
last designation. The change from nine to seven leaves room
for both.

**How far does the identity extend?** *Tāv eva* tracks the
two followers across the change of names. The account of
sharpening in [6.61](VAK_6.61.md) permits a Faith-Resolved
trainee to become one Attained through Seeing. The two columns
therefore describe the paired reckoning. Treating them as
two irrevocable personal destinies would conflict with that
earlier account.

## 8. Logical Determination

`NamedBy` assigns a ground to each of seven names. `Position`
lists the pairs that explain six. `Joint` expands “both.”
`DirectlyRealizes` gives the content of the name Bodily Witness.
The examples in `Included` are Yaśomitra's. His further
explanation on pp. 596–597 supplies a positive test. `Compatible`
allows either faculty designation in cultivation to coexist
with Bodily Witness. Each of the two liberation names can
also occur with either predicate of dependence on an occasion.
The negative tests reject substituting one pair for the other
and obtaining six simply by deleting one name.

For the Faith-Follower the commentary changes the question
once again. How many cases can fall under **one** name?
The factors below belong to the calculation in the
[Bhāṣya](VAK_6.63_bhasya.md#6-counting-the-faith-follower).
The tests reconstruct the factors and check their product
against the Sanskrit numeral. No multiplication by Samāpatti
or liberation occurs in this calculation.

```nltk-sem
names : Count(noble,names,seven)
positions : Count(noble,positions,six)
distribution : all x.(Path(x) -> Count(x,positions,two))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Bases(noble,application,faculty,attainment,liberation,both) & Joint(both,attainment,liberation) & Count(noble,names,seven)) & Count(noble,positions,six) & (all x.(Path(x) -> Count(x,positions,two))))
# THEORY application
# EXPECT application T
all x.(NamedBy(x,application) <-> ((x = faithfollower) | (x = dharmafollower)))
# THEORY faculty
# EXPECT faculty T
all x.(NamedBy(x,faculty) <-> ((x = faithresolved) | (x = throughseeing)))
# THEORY witness
# EXPECT witness T
(NamedBy(witness,attainment) & DirectlyRealizes(witness,cessation) & -Position(cultivation,witness))
# THEORY liberation
# EXPECT liberation T
(NamedBy(wisefree,liberation) & NamedBy(bothfree,both) & Included(pratyeka,bothfree) & Included(buddha,bothfree))
# THEORY pairs
# EXPECT pairs T
(Position(seeing,faithfollower) & Position(seeing,dharmafollower) & Position(cultivation,faithresolved) & Position(cultivation,throughseeing) & Position(beyond,timed) & Position(beyond,independent))
# THEORY witness_placement
# EXPECT witness_placement T
all x.(Compatible(witness,x) <-> Position(cultivation,x))
# THEORY liberated_pairs
# EXPECT liberated_pairs T
all x.((Compatible(wisefree,x) & Compatible(bothfree,x)) <-> Position(beyond,x))
# THEORY drop_witness
# EXPECT drop_witness F
all x y.((NamedBy(x,y) & -(x = witness)) -> (exists z.Position(z,x)))
# THEORY final_pair
# EXPECT final_pair F
(Position(beyond,wisefree) | Position(beyond,bothfree))
# THEORY refinements
# EXPECT refinements T
(Factor(faculty,three) & Factor(disposition,five) & Factor(moment,fifteen) & Factor(dispassion,seventythree) & Factor(birth,nine) & Total(faithfollower,combined))
```

```nltk-valuation
noble => noble
application => application
faculty => faculty
attainment => attainment
liberation => liberation
both => both
names => names
positions => positions
two => two
six => six
seven => seven
faithfollower => faithfollower
dharmafollower => dharmafollower
faithresolved => faithresolved
throughseeing => throughseeing
witness => witness
cessation => cessation
wisefree => wisefree
bothfree => bothfree
pratyeka => pratyeka
buddha => buddha
seeing => seeing
cultivation => cultivation
beyond => beyond
timed => timed
independent => independent
disposition => disposition
moment => moment
dispassion => dispassion
birth => birth
three => 3
five => 5
fifteen => 15
seventythree => 73
nine => 9
combined => 147825
Bases => {(noble,application,faculty,attainment,liberation,both)}
Joint => {(both,attainment,liberation)}
Count => {(noble,names,seven),(noble,positions,six),(seeing,positions,two),(cultivation,positions,two),(beyond,positions,two)}
NamedBy => {(faithfollower,application),(dharmafollower,application),(faithresolved,faculty),(throughseeing,faculty),(witness,attainment),(wisefree,liberation),(bothfree,both)}
DirectlyRealizes => {(witness,cessation)}
Compatible => {(witness,faithresolved),(witness,throughseeing),(wisefree,timed),(wisefree,independent),(bothfree,timed),(bothfree,independent)}
Included => {(pratyeka,bothfree),(buddha,bothfree)}
Path => {seeing,cultivation,beyond}
Position => {(seeing,faithfollower),(seeing,dharmafollower),(cultivation,faithresolved),(cultivation,throughseeing),(beyond,timed),(beyond,independent)}
Factor => {(faculty,3),(disposition,5),(moment,15),(dispassion,73),(birth,9)}
Total => {(faithfollower,147825)}
```

## 9. Interpretive Note

**Organon reading.** The most interesting word for our
question about the unity of the person is *eva* in *tāv eva*,
“those very two.” What entitles us to say “the same” when
the grounds of our judgments change? One name remembers
how someone approached Meaning before Seeing. Another
expresses which faculty now predominates. A third records
what that person has directly realized.

Samāpatti has a precise logical function here. It suffices
for the designation Bodily Witness in the case of the
non-returner. It enters a second judgment as one of two
grounds for the designation Liberated in Both Respects.
The commentary can thus count the same realization in
different relations. Whether this amounts to a genetic
account of Samāpatti itself remains a further question.

## 10. OWL++ Seed

```text
Class: NoblePerson
  SanskritLabel: āryapudgala
Class: BodilyWitness
  SanskritLabel: kāyasākṣin
Class: CessationAttainment
  SanskritLabel: nirodhasamāpatti
Class: LiberatedByPrajna
  SanskritLabel: prajñāvimukta
Class: LiberatedInBothRespects
  SanskritLabel: ubhayatobhāgavimukta

ObjectProperty: designatedBy
ObjectProperty: directlyRealizes
ObjectProperty: countedOn
ObjectProperty: includedIn

FaithFollower designatedBy Application
DharmaFollower designatedBy Application
FaithResolved designatedBy Faculty
AttainedThroughSeeing designatedBy Faculty
BodilyWitness directlyRealizes CessationAttainment
LiberatedByPrajna designatedBy Liberation
LiberatedInBothRespects designatedBy AttainmentAndLiberation
OccasionDependentLiberated countedOn PathBeyondTraining
OccasionIndependentLiberated countedOn PathBeyondTraining
Pratyekabuddha includedIn LiberatedInBothRespects
FullyAwakenedBuddha includedIn LiberatedInBothRespects

KārikāRule: Five grounds distinguish seven persons. A pair on each of three Paths gives six.
BhāṣyaRule: The last Path pair differs from the last pair of names.
ProjectRule: Identity across changes of designation coexists with a change in the grounds of judgment.
```
