# VAK_6.31 — The Sixteenth Moment and Fruit-Establishment

## 1. Sanskrit (Devanāgarī)

```sanskrit
षोडशे तु फलस्थौ तौ यत्र यः प्रतिपन्नकः ।
श्रद्धाधिमुक्तदृष्ट्याप्तौ मृदुतीक्ष्णेन्द्रियौ तदा ॥ ६.३१ ॥
```

## 2. Sanskrit (IAST)

```text
ṣoḍaśe tu phalasthau tau yatra yaḥ pratipannakaḥ |
śraddhādhimuktadṛṣṭyāptau mṛdutīkṣṇendriyau tadā || 6.31 ||
```

[6.29](VAK_6.29.md) distinguished the two followers.
[6.30](VAK_6.30.md) distinguished three fruits they could
approach. What happens to both classifications when the
sixteenth moment arises?

The verse follows `Vasubandhu/Sources/vakobhau.txt`, lines
1066–1067. Compare [Pradhan, p. 354, VI.31](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=187)
and [Gokhale, p. 94, VI.32](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Both support *dṛṣṭyāptau* and *mṛdutīkṣṇendriyau* where
the running e-text is damaged.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *ṣoḍaśe* | neuter locative singular ordinal, *citte* supplied | at the sixteenth moment of consciousness |
| *tu* | particle marking a turn | now, in contrast to the preceding fifteen |
| *phala-sthau* | masculine nominative dual, from √*sthā* | the two standing in the fruit |
| *tau* | masculine nominative dual demonstrative | those same two followers |
| *yatra* | relative adverb of place | in whichever fruit |
| *yaḥ* | masculine nominative singular relative pronoun | whichever one, each in turn |
| *pratipannakaḥ* | masculine nominative singular | one who had been proceeding toward it |
| *śraddhā-adhimukta-dṛṣṭi-āptau* | masculine nominative dual, coordinate compound | Faith-Resolved and Attained through Seeing |
| *mṛdu-tīkṣṇa-indriyau* | masculine nominative dual, possessive | those of gentle and sharp faculty respectively |
| *tadā* | temporal adverb | then, at that very moment |

```text
# tokens: ṣoḍaśe tu phala-sthau tau yatra yaḥ pratipannakaḥ śraddhā-adhimukta dṛṣṭi-āptau mṛdu tīkṣṇa-indriyau tadā
```

## 4. Grammar

**When?** In *ṣoḍaśe tu* the commentary supplies the noun
and the event, *citte utpanne*, “when the moment of consciousness
has arisen.” *Tadā* at the end returns to this opening locative.
Establishment in the fruit and the change of name occur together.

**Which fruit for which person?** The main statement has two
duals, *phalasthau tau*. The relative clause changes to singular
*yaḥ pratipannakaḥ*. The prose fills out two correlations,
*yaḥ ... saḥ* for the person and *yatra phale ... tatra*
for the fruit. It also supplies the earlier time through *bhūtaḥ*.
The person who was proceeding toward a particular fruit now
stands in that same fruit. The dual alone would leave open
whether both persons must stand in a single common fruit.

**Which name for which faculty?** The order of expression in
[6.29](VAK_6.29.md) was faculties followed by names. Here the
names come first. *Śraddhā + adhimukta* contracts to
*śraddhādhimukta*, *dṛṣṭi + āpta* gives *dṛṣṭyāpta*, and
*tīkṣṇa + indriya* gives *tīkṣṇendriya*. The dual endings
close the compounds. The final member *indriya* belongs with
both *mṛdu* and *tīkṣṇa*.

**What does the grammar preserve?** The chart splits the two
coordinated compounds at their internal divisions. TIME links
*ṣoḍaśe* to *tadā*. The dual is shared across the main
predicates while the relative clause requires a singular person.
Within its semantic expression the same variables *x* and *y*
carry the person and fruit from approach into establishment.
FIRST and SECOND pair each new designation with its faculty.

```nltk-fcfg
% start S
# tokens: ṣoḍaśe tu phala-sthau tau yatra yaḥ pratipannakaḥ śraddhā-adhimukta dṛṣṭi-āptau mṛdu tīkṣṇa-indriyau tadā
S[SEM=<(?each(?stand,?t) & Named(?a,?first,?t) & Named(?b,?second,?t))>] -> WHEN[CASE=loc,NUM=sg,TIME=?t] TURN STAND[CASE=nom,NUM=?n,GEN=?g,SEM=?stand] BOTH[CASE=nom,NUM=?n,GEN=?g] RELATIVE[GEN=?g,SEM=?each] NAMES[NUM=?n,GEN=?g,FIRST=?first,SECOND=?second] FACULTIES[NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] THEN[TIME=?t]
RELATIVE[GEN=?g,SEM=<?where(?approach)>] -> WHERE[SEM=?where] WHO[CASE=nom,NUM=sg,GEN=?g] CANDIDATE[CASE=nom,NUM=sg,GEN=?g,SEM=?approach]
NAMES[NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] -> RESOLVED[FORM=stem,SEM=?a] ATTAINED[CASE=nom,NUM=?n,GEN=?g,SEM=?b]
FACULTIES[NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] -> GENTLE[FORM=stem,SEM=?a] SHARP[CASE=nom,NUM=?n,GEN=?g,SEM=?b]
WHEN[CASE=loc,NUM=sg,TIME=<sixteenth>] -> 'ṣoḍaśe'
TURN -> 'tu'
STAND[CASE=nom,NUM=du,GEN=m,SEM=<\x y t.Established(x,y,t)>] -> 'phala-sthau'
BOTH[CASE=nom,NUM=du,GEN=m] -> 'tau'
WHERE[SEM=<\P Q t.all x y.(P(x,y) -> Q(x,y,t))>] -> 'yatra'
WHO[CASE=nom,NUM=sg,GEN=m] -> 'yaḥ'
CANDIDATE[CASE=nom,NUM=sg,GEN=m,SEM=<\x y.Approached(x,y)>] -> 'pratipannakaḥ'
RESOLVED[FORM=stem,SEM=<faithresolved>] -> 'śraddhā-adhimukta'
ATTAINED[CASE=nom,NUM=du,GEN=m,SEM=<throughseeing>] -> 'dṛṣṭi-āptau'
GENTLE[FORM=stem,SEM=<gentle>] -> 'mṛdu'
SHARP[CASE=nom,NUM=du,GEN=m,SEM=<sharp>] -> 'tīkṣṇa-indriyau'
THEN[TIME=<sixteenth>] -> 'tadā'
```

```nltk-dep
'phala-sthau' -> 'ṣoḍaśe' | 'tu' | 'tau' | 'pratipannakaḥ' | 'dṛṣṭi-āptau'
'pratipannakaḥ' -> 'yatra' | 'yaḥ'
'dṛṣṭi-āptau' -> 'śraddhā-adhimukta' | 'tīkṣṇa-indriyau' | 'tadā'
'tīkṣṇa-indriyau' -> 'mṛdu'
```

## 5. Translation

### Literal Translation

> At the sixteenth, however, those two stand in the fruit toward which each had proceeded.
> Then the two of gentle and sharp faculties are Faith-Resolved and Attained through Seeing.

### Bhāṣya-informed study translation

> When the sixteenth moment of consciousness arises, each of the two followers
> stands in the very fruit toward which that practitioner had been proceeding.
> The former Faith-Follower of gentle faculty is then called Faith-Resolved,
> the former Dharma-Follower of sharp faculty, Attained through Seeing.

## 6. Philosophical Translation

What becomes of the person who was following Meaning? The
Bhāṣya answers twice. Asked where the person stands, it
points back to the fruit approached. Asked what the person
is called, it points back to the faculty and the earlier way
of following. The fruit can be the same for two people whose
new names differ. The new name can be the same for two people
who stand in different fruits.

## 7. Technical Vocabulary

- **Ṣoḍaśaṃ cittam** — the sixteenth moment, Anvaya-Knowing concerning the Path, the first moment of Cultivation in [6.28](VAK_6.28.md).
- **Pratipannaka / phalastha** — proceeding toward a fruit / standing in that fruit.
- **Śraddhādhimukta** — Faith-Resolved. The commentary relates predominance of faith to *adhimokṣa*, resolve.
- **Dṛṣṭyāpta / dṛṣṭiprāpta** — Attained through Seeing. The second is the prose designation, associated with predominance of Prajñā.
- **Bhavāgra** — the summit of conditioned existence. Earlier dispassion by a mundane Path cannot extend to this last ground.

## 8. Logical Determination

The example chooses two different histories allowed by
[6.30](VAK_6.30.md). The gentle practitioner approaches
Stream-Entry and the sharp practitioner Non-Return. The tests
vary both independently. *Named* gives the designation by
faculty at the sixteenth moment. *Former* records a prior
designation. The verse checks preservation of the fruit in
the forward direction. The commentary rules out a different
fruit and the continued use of the former designations.

```nltk-sem
continuity : all x y.(Approached(x,y) -> Established(x,y,sixteenth))
names : (Named(gentle,faithresolved,sixteenth) & Named(sharp,throughseeing,sixteenth))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x y.(Approached(x,y) -> Established(x,y,sixteenth))) & Named(gentle,faithresolved,sixteenth) & Named(sharp,throughseeing,sixteenth))
# THEORY same_fruit
# EXPECT same_fruit T
all x y.(Established(x,y,sixteenth) -> Approached(x,y))
# THEORY individual
# EXPECT individual T
(all x y.(Faculty(x,y) -> exists z.Approached(x,z)) & all x y z.((Approached(x,y) & Approached(x,z)) -> (y = z)))
# THEORY histories
# EXPECT histories T
(Former(personone,faithfollower) & Faculty(personone,gentle) & Former(persontwo,dharmafollower) & Faculty(persontwo,sharp))
# THEORY designations
# EXPECT designations T
all x y z.((Former(x,y) & Faculty(x,z)) -> (-Named(z,y,sixteenth) & -Candidate(x,sixteenth)))
# THEORY predominance
# EXPECT predominance T
(Predominates(gentle,faith) & Predominates(sharp,prajna) & MarkedBy(faithresolved,resolve) & MarkedBy(throughseeing,seeing))
# THEORY initial_limit
# EXPECT initial_limit T
(-Abandons(seeingpath,cultivationafflictions) & -PriorDispassion(summit) & all x.-Established(x,arhatship,sixteenth))
```

```nltk-valuation
personone => personone
persontwo => persontwo
sixteenth => sixteenth
gentle => gentle
sharp => sharp
faithresolved => faithresolved
throughseeing => throughseeing
faithfollower => faithfollower
dharmafollower => dharmafollower
streamentry => streamentry
oncereturn => oncereturn
nonreturn => nonreturn
arhatship => arhatship
faith => faith
prajna => prajna
resolve => resolve
seeing => seeing
seeingpath => seeingpath
cultivationafflictions => cultivationafflictions
summit => summit
Approached => {(personone,streamentry),(persontwo,nonreturn)}
Established => {(personone,streamentry,sixteenth),(persontwo,nonreturn,sixteenth)}
Named => {(gentle,faithresolved,sixteenth),(sharp,throughseeing,sixteenth)}
Former => {(personone,faithfollower),(persontwo,dharmafollower)}
Faculty => {(personone,gentle),(persontwo,sharp)}
Candidate => {}
Predominates => {(gentle,faith),(sharp,prajna)}
MarkedBy => {(faithresolved,resolve),(throughseeing,seeing)}
Abandons => {}
PriorDispassion => {}
```

## 9. Interpretive Note

The small word *tadā*, “then,” makes the two changes simultaneous.
A single moment closes the earlier approach and opens Cultivation.
The [Bhāṣya](VAK_6.31_bhasya.md) is precise about the limit of
that achievement. Even the highest prior detachment admitted in
6.30 leaves something still to be abandoned.

## 10. OWL++ Seed

```text
Class: FruitCandidate
  SanskritLabel: pratipannaka
Class: FruitEstablishedPerson
  SanskritLabel: phalastha
Class: SixteenthMoment
Class: FaithFollower
Class: DharmaFollower
Class: FaithResolved
  SanskritLabel: śraddhādhimukta
Class: AttainedThroughView
  SanskritLabel: dṛṣṭiprāpta
Class: StreamEntryFruit
Class: OnceReturnFruit
Class: NonReturnFruit
Class: PathOfCultivation
Class: CultivationAbandonableAffliction

ObjectProperty: transitionsFrom
ObjectProperty: transitionsTo
ObjectProperty: becomesEstablishedIn
ObjectProperty: preservesFaculty
ObjectProperty: initiates
ObjectProperty: cannotImmediatelyAttain

SixteenthMoment Facts:
  transitionsFrom FruitCandidate
  transitionsTo FruitEstablishedPerson
  initiates PathOfCultivation

FaithResolved transitionsFrom FaithFollower
AttainedThroughView transitionsFrom DharmaFollower

Constraint: The fruit at this first establishment is one of StreamEntryFruit, OnceReturnFruit or NonReturnFruit.

SixteenthMoment cannotImmediatelyAttain Arhatship

Constraint: Each practitioner becomes established in the fruit previously approached.
Constraint: Faculty-type persists while the path-person designation changes.
Constraint: Immediate arhatship is excluded because cultivation-abandonable afflictions remain and prior mundane detachment cannot include bhavāgra.
BhāṣyaRule: Faith predominates and resolve shapes FaithResolved; Prajñā predominates and Seeing shapes AttainedThroughView.
```
