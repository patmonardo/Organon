# VAK_6.57 — Original and Sharpened Arhat Dispositions

## 1. Sanskrit (Devanāgarī)

```sanskrit
अतोऽसमयमुक्तोऽसौ दृष्टिप्राप्तान्वयश्च सः ।
तद्गोत्रा आदितः केचित्केचिदुत्तापनागताः ॥ ६.५७ ॥
```

## 2. Sanskrit (IAST)

```text
ato 'samayamukto 'sau dṛṣṭiprāptānvayaś ca saḥ |
tadgotrā āditaḥ kecit kecid uttāpanāgatāḥ || 6.57 ||
```

[6.56](VAK_6.56.md) ended with the sixth arhat. The first
half of this verse still speaks of that one person. The second
half asks how **any of the six** came to be of that disposition.

Follow `vakobhau.txt` lines 1118–1119 and [Pradhan, p. 373](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=196)
for *ato 'samayamukto 'sau* and the long *ā* in *prāpta*.
[Gokhale, p. 95, VI.58](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
reads *ato 'samayamuktaḥ so*. Both readings resume the same
arhat. The [Bhāṣya](VAK_6.57_bhasya.md) supplies the question
that changes the subject at the half-verse.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| **ataḥ** | ablatival adverb | therefore, referring to the close of 6.56 |
| **asamaya-muktaḥ** | masculine nominative singular | liberated independently of a suitable occasion |
| **asau** | masculine nominative singular of *adas* | that one, the immovable arhat |
| **dṛṣṭi-prāpta-anvayaḥ** | masculine nominative singular compound | belonging to the succession of the *dṛṣṭiprāpta* |
| **ca** | coordinating particle | adds the second predicate |
| **saḥ** | masculine nominative singular of *tad* | the same arhat |
| **tat-gotrāḥ** | masculine nominative plural possessive compound | having that disposition, in each case the one under discussion |
| **āditaḥ** | ablatival adverb | from the beginning |
| **kecit … kecit** | twice masculine nominative plural indefinite | some … others |
| **uttāpanā-āgatāḥ** | masculine nominative plural compound ending in the participle of *ā-√gam* | arrived [at that disposition] by sharpening |

```text
# tokens: ataḥ asamaya-muktaḥ asau dṛṣṭi-prāpta-anvayaḥ ca saḥ tat-gotrāḥ āditaḥ kecit₁ kecit₂ uttāpanā-āgatāḥ
```

## 4. Grammar

**One subject, two predicates.** Resolve *ato 'samayamukto 'sau*
as *ataḥ + asamayamuktaḥ + asau*. Each *-aḥ* before short *a*
gives *-o '*. The first elided vowel is the negative prefix of
*asamaya-*. The second begins the pronoun. In *dṛṣṭiprāptānvayaś
ca saḥ*, *prāpta + anvaya* gives *prāptānvaya*, and *-ḥ* becomes
*ś* before *c*. Both *asau* and *saḥ* point to the *akopyadharman*.

**What comes at will?** In the Bhāṣya, *icchātaḥ* is an adverb
formed from *icchā* with *-tas*. It qualifies *samādhi-saṃmukhībhāva*,
the coming to presence of Samādhi. The ablative *-bhāvāt* makes
this the reason for the designation *asamayamukta*. The grammar
locates the exercise of will quite precisely. The arhat can enter
Samādhi at will. The passage gives no corresponding power to
choose the Knowing that follows exhaustion.

**From one to six.** The commentary asks whether *ete ṣaḍ arhantaḥ*,
“these six arhats,” have their respective dispositions from the
outset or only later. This supplies the antecedent for the plural
*tadgotrāḥ*. The final stop of *tat* voices before *g*, and *-āḥ*
loses its visarga before the vowel of *āditaḥ*. The distributive
force of *tat* matters. The verse is no longer asking about the
sixth disposition alone.

**Two ways to arrive.** In the second clause supply the disposition
at which the others have arrived. The commentary gives an
instrumental of means, *indriyāṇām uttāpanayā*, and an accusative
of destination, *cetanādharmatāṃ gataḥ*. The instrumental supports
the feminine stem *uttāpanā* in the analysis above. The long vowel
at the compound boundary alone would also permit *uttāpana + āgata*.
The second *kecit* becomes *kecid* before *u*. The indices distinguish
the two occurrences for the parser.

The grammar unifies the two singular subjects. The plural predicates
share a disposition supplied distributively. Each *kecit* introduces
its own existential claim. The commentary supplies an example in
which two different people have the very same disposition.

```nltk-fcfg
% start S
# tokens: ataḥ asamaya-muktaḥ asau dṛṣṭi-prāpta-anvayaḥ ca saḥ tat-gotrāḥ āditaḥ kecit₁ kecit₂ uttāpanā-āgatāḥ
S[SEM=<(?one & ?many)>] -> SINGLE[SEM=?one] ROUTES[SEM=?many]
SINGLE[SEM=<(?free(?who) & ?line(?who))>] -> THUS[ROLE=inference] FREE[CASE=nom,NUM=sg,GEN=?g,SEM=?free] THAT[CASE=nom,NUM=sg,GEN=?g,REF=?who] LINE[CASE=nom,NUM=sg,GEN=?g,SEM=?line] AND[ROLE=addition] SAME[CASE=nom,NUM=sg,GEN=?g,REF=?who]
ROUTES[SEM=<(?some(?type)(?start) & ?others(?type)(?gain))>] -> TYPE[CASE=nom,NUM=pl,GEN=?g,SEM=?type] FIRST[ROLE=time,SEM=?start] SOME[CASE=nom,NUM=pl,GEN=?g,POS=first,SEM=?some] SOME[CASE=nom,NUM=pl,GEN=?g,POS=second,SEM=?others] ARRIVED[CASE=nom,NUM=pl,GEN=?g,SEM=?gain]
THUS[ROLE=inference] -> 'ataḥ'
FREE[CASE=nom,NUM=sg,GEN=m,SEM=<\x.IndependentOf(x,occasion)>] -> 'asamaya-muktaḥ'
THAT[CASE=nom,NUM=sg,GEN=m,REF=<fixed>] -> 'asau'
LINE[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Line(x,throughseeing)>] -> 'dṛṣṭi-prāpta-anvayaḥ'
AND[ROLE=addition] -> 'ca'
SAME[CASE=nom,NUM=sg,GEN=m,REF=<fixed>] -> 'saḥ'
TYPE[CASE=nom,NUM=pl,GEN=m,SEM=<\x y.OfType(x,y)>] -> 'tat-gotrāḥ'
FIRST[ROLE=time,SEM=<\x y.Original(x,y)>] -> 'āditaḥ'
SOME[CASE=nom,NUM=pl,GEN=m,POS=first,SEM=<\P Q.exists x y.(P(x,y) & Q(x,y))>] -> 'kecit₁'
SOME[CASE=nom,NUM=pl,GEN=m,POS=second,SEM=<\P Q.exists x y.(P(x,y) & Q(x,y))>] -> 'kecit₂'
ARRIVED[CASE=nom,NUM=pl,GEN=m,SEM=<\x y.BySharpening(x,y)>] -> 'uttāpanā-āgatāḥ'
```

```nltk-dep
'asamaya-muktaḥ' -> 'ataḥ' | 'asau' | 'dṛṣṭi-prāpta-anvayaḥ' | 'tat-gotrāḥ'
'dṛṣṭi-prāpta-anvayaḥ' -> 'ca' | 'saḥ'
'tat-gotrāḥ' -> 'āditaḥ' | 'kecit₁' | 'uttāpanā-āgatāḥ'
'uttāpanā-āgatāḥ' -> 'kecit₂'
```

## 5. Translation

### Literal Translation

> Therefore that one is liberated independently of occasion,
> and he is of the line of the one attained through Seeing.
> Some are of that disposition from the beginning, others
> have arrived at it through sharpening.

### Bhāṣya-informed study translation

> The immovable arhat is therefore liberated without having to
> await a suitable occasion and belongs to the line of those
> who attained through Seeing. Some arhats have their respective
> disposition from the outset. Others reach it by sharpening
> their faculties.

## 6. Philosophical Translation

For the immovable arhat, Samādhi can become present when wished.
How did that freedom become possible? A person already established
in the final fruit can still sharpen the faculties. What changes
in that case is what the person can do while holding that fruit.

## 7. Technical Vocabulary

**Occasion and duration.** The *samaya* of [6.56](VAK_6.56.md)
is the conjunction of requisites, health and place. For the
sixth arhat Samādhi can become present without awaiting that
conjunction. *Vā* introduces a second account of the pair of
names. On that account the distinction is between liberation
for a time and definitive liberation, according as falling away
is possible or impossible. The second account answers a question
about duration. The first answers a question about availability.

**Dṛṣṭiprāptānvaya.** The Bhāṣya expands this as having previously
been a *dṛṣṭiprāpta*. [Yaśomitra, p. 583](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
asks **when** the faculties became sharp.

| When the faculties are sharp | Prior status of the immovable arhat |
|---|---|
| Sharp by nature | *Dṛṣṭiprāpta* at the sixteenth moment in [6.31](VAK_6.31.md) |
| Sharpened as a trainee | Becomes *dṛṣṭiprāpta* during training |
| Sharpened only after attaining arhatship | No prior *dṛṣṭiprāpta* stage in this case |

The last row is Yaśomitra's explicit qualification of the prose.
The later [6.62](VAK_6.62_bhasya.md) counts two forms of the
immovable disposition within one type.

**Gotra and uttāpanā.** The example begins with the second
disposition, *cetanādharman*. One person has it from the start.
Another begins as *parihāṇadharman* and reaches the second by
sharpening. Why start with the second? Yaśomitra observes that
the first is never a result of sharpening. The example extends
up to immovability without requiring a passage through every type.

**Bhavya and saṃbhava.** The prose repeatedly joins *bhavyaḥ*
to an infinitive. It asks what a person is capable of doing.
The final *na … avaśyam* denies necessity even in the two cases
at opposite ends of the discussion, falling away and penetrating
to immovability. The [six definitions](VAK_6.57_bhasya.md#6-six-capacities-and-their-formation)
also distinguish the quality of application during training from
the strength of the faculties.

## 8. Logical Determination

`Line` records the verse's classification of the sixth type.
`Former` records the history of a particular person. The three
cases in §7 test the inference from one to the other. `AtWill`
records the availability of Samādhi. A possible moment at which
the arhat has yet to exercise that capacity tests the inference
to uninterrupted presence. This moment is a model assumption.

`OfType` describes the resulting disposition in each example.
`Original` and `BySharpening` separate the routes. The two
witnesses for *cetanādharman* are required independently of the
more general existential claims. `Can` lists the two examples
chosen for the denial of necessity. `Occurs` is empty in a
possible case where neither event happens.

The final comparison counts **admissible types** by Realm.
`Allows` keeps the reading by possibility separate from the
view attributed to those who require the event. The tests
enumerate the two distributions using the Realms of 6.55 and
the six types of 6.56.

```nltk-sem
sixth : (IndependentOf(fixed,occasion) & Line(fixed,throughseeing))
initial : exists x y.(OfType(x,y) & Original(x,y))
later : exists x y.(OfType(x,y) & BySharpening(x,y))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(IndependentOf(fixed,occasion) & Line(fixed,throughseeing) & (exists x y.(OfType(x,y) & Original(x,y))) & (exists x y.(OfType(x,y) & BySharpening(x,y))))
# THEORY occasion
# EXPECT occasion T
(AtWill(fixed,samadhi) & IndependentOf(fixed,occasion))
# THEORY continuous
# EXPECT continuous F
all x.(AtWill(x,samadhi) -> PresentNow(x,samadhi))
# THEORY two_routes
# EXPECT two_routes T
(Original(first,volition) & OfType(first,volition) & Earlier(second,fallible) & BySharpening(second,volition) & OfType(second,volition) & -(first = second))
# THEORY lowest
# EXPECT lowest T
-exists x.BySharpening(x,fallible)
# THEORY timing
# EXPECT timing T
(Former(natural,throughseeing) & Former(traineechange,throughseeing) & BySharpening(late,fixed) & OfType(late,fixed) & -Former(late,throughseeing))
# THEORY universal_history
# EXPECT universal_history F
all x.(OfType(x,fixed) -> Former(x,throughseeing))
# THEORY capacities
# EXPECT capacities T
(Can(fallible,regress) & Can(penetration,advance) & -Can(fixed,regress))
# THEORY inevitable
# EXPECT inevitable F
all x y.(Can(x,y) -> Occurs(x,y))
# THEORY applications
# EXPECT applications T
(Practice(penetration,both) & Practice(fixed,both) & Faculty(penetration,gentle) & Faculty(fixed,sharp))
# THEORY possibility
# EXPECT possibility T
all x y.((Realm(x) & Disposition(y)) -> Allows(possible,x,y))
# THEORY necessity
# EXPECT necessity T
all x y.((Realm(x) & Disposition(y)) -> (Allows(necessary,x,y) <-> ((x = desire) | (y = steady) | (y = fixed))))
```

```nltk-valuation
fixed => fixed
occasion => occasion
throughseeing => throughseeing
samadhi => samadhi
first => first
second => second
volition => volition
fallible => fallible
natural => natural
traineechange => traineechange
late => late
regress => regress
advance => advance
penetration => penetration
both => both
gentle => gentle
sharp => sharp
possible => possible
necessary => necessary
desire => desire
steady => steady
IndependentOf => {(fixed,occasion)}
Line => {(fixed,throughseeing)}
AtWill => {(fixed,samadhi)}
PresentNow => {}
OfType => {(first,volition),(second,volition),(natural,fixed),(traineechange,fixed),(late,fixed)}
Original => {(first,volition),(natural,fixed)}
Earlier => {(second,fallible)}
BySharpening => {(second,volition),(traineechange,fixed),(late,fixed)}
Former => {(natural,throughseeing),(traineechange,throughseeing)}
Can => {(fallible,regress),(penetration,advance)}
Occurs => {}
Practice => {(fallible,deficient),(volition,deficient),(guarding,continuous),(steady,careful),(penetration,both),(fixed,both)}
Faculty => {(penetration,gentle),(fixed,sharp)}
Realm => {desire,form,formless}
Disposition => {fallible,volition,guarding,steady,penetration,fixed}
Allows => {(possible,desire,fallible),(possible,desire,volition),(possible,desire,guarding),(possible,desire,steady),(possible,desire,penetration),(possible,desire,fixed),(possible,form,fallible),(possible,form,volition),(possible,form,guarding),(possible,form,steady),(possible,form,penetration),(possible,form,fixed),(possible,formless,fallible),(possible,formless,volition),(possible,formless,guarding),(possible,formless,steady),(possible,formless,penetration),(possible,formless,fixed),(necessary,desire,fallible),(necessary,desire,volition),(necessary,desire,guarding),(necessary,desire,steady),(necessary,desire,penetration),(necessary,desire,fixed),(necessary,form,steady),(necessary,form,fixed),(necessary,formless,steady),(necessary,formless,fixed)}
```

## 9. Interpretive Note

**The Bhāṣya's comparison.** The fifth and sixth arhats both
practised continuously and with care. The difference that remains
is *indriya*. The fifth can attain immovability. The sixth has
attained it. This is the precise point at which the sharpening
of a faculty can change the answer to a question about freedom.

**Organon reading.** Return to the moment after the End. What
remains for Practical Reason if the work of the Four Truths
has been done? Yaśomitra allows a case in which the practitioner
is already an arhat when the faculties change. Completion itself
therefore leaves room for a further history of the power to act.

There are two distinct judgments here. “I need never perform
that task again” concerns the necessity of repeating the work.
“I can enter Samādhi when I wish” concerns the freedom to exercise
a power. The second would lose its sense if *at will* meant that
the act was perpetually under way. The passage gives us a way
to think about the activity of mind beyond the End while leaving
the identification of *manas* with intellectual intuition open.

## 10. OWL++ Seed

```text
Class: ImmovableArhat
  SanskritLabel: akopyadharman
Class: OccasionIndependentLiberatedPerson
  SanskritLabel: asamayamukta
Class: SeeingAttainedTrainee
  SanskritLabel: dṛṣṭiprāpta
Class: Disposition
  SanskritLabel: gotra
Class: FacultySharpening
  SanskritLabel: indriyāṇām uttāpanā
Class: SamadhiManifestation
  SanskritLabel: samādhisaṃmukhībhāva
Class: OriginalDisposition
Class: AcquiredDisposition

ObjectProperty: canBringToPresenceAtWill
ObjectProperty: canBeAcquiredThrough
ObjectProperty: canOccurAfter
ObjectProperty: belongsToLine

ImmovableArhat belongsToLine SeeingAttainedTrainee
OccasionIndependentLiberatedPerson canBringToPresenceAtWill SamadhiManifestation
AcquiredDisposition canBeAcquiredThrough FacultySharpening
FacultySharpening canOccurAfter Arhatship

KārikāRule: Some have the disposition from the start and others gain it by sharpening.
BhāṣyaRule: Samādhi becomes present at will for the immovable arhat.
BhāṣyaRule: The six names express capacities and do not require the events to occur.
YaśomitraRule: Sharpening after arhatship limits the inference to a prior trainee status.
ProjectRule: The freedom to exercise a power differs from the necessity of repeating a task.
```
