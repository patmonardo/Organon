# VAK_6.29 — Two Followers Proceeding toward the First Fruit

## 1. Sanskrit (Devanāgarī)

```sanskrit
मृदुतीक्ष्णेन्द्रियौ तेषु श्रद्धाधर्मानुसारिणौ ।
अहीनभावनाहेयौ फलाद्यप्रतिपन्नकौ ॥ ६.२९ ॥
```

## 2. Sanskrit (IAST)

```text
mṛdutīkṣṇendriyau teṣu śraddhādharmānusāriṇau |
ahīnabhāvanāheyau phalādyapratipannakau || 6.29 ||
```

[6.28](VAK_6.28.md) ended by counting the moments of Seeing.
The plural *teṣu*, “in those,” keeps all fifteen in view.
The dual endings now direct us to the persons living through
them. How do the two come to be named, and what determines
the fruit each approaches?

Compare `Vasubandhu/Sources/vakobhau.txt`, lines 1062–1063,
[Pradhan, p. 353, VI.29](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=186)
and [Gokhale, p. 94, VI.30](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The study retains *-anusāriṇau* with the separate local verse
and *phalādyapratipannakau* with the running Bhāṣya and both
prints. The separate e-text has *phalādyuapratipannakau*.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *mṛdu-tīkṣṇa-indriyau* | masculine nominative dual, possessive | the two whose faculties are respectively gentle and sharp |
| *teṣu* | masculine locative plural of *tad* | during those fifteen moments of Seeing |
| *śraddhā-dharma-anusāriṇau* | masculine nominative dual, shared final member *anusārin* | the Faith-Follower and the Dharma-Follower |
| *ahīna-bhāvanā-heyau* | masculine nominative dual, possessive | the two for whom what Cultivation must abandon remains unabandoned |
| *phala-ādya-pratipannakau* | masculine nominative dual | the two proceeding toward the first of the fruits |

```text
# tokens: mṛdu tīkṣṇa-indriyau teṣu śraddhā dharma-anusāriṇau ahīna-bhāvanā-heyau phala-ādya-pratipannakau
```

## 4. Grammar

**Which two, and in what?** The four endings in *-au* refer
to the same two people. *Teṣu* alone is plural. Its antecedent
is *pañcadaśa kṣaṇāḥ*, the fifteen moments, supplied again in
the commentary. The prose shifts to the singular twice to
resolve the correspondence. One is *mṛdvindriyaḥ*, the other
*tīkṣṇendriyaḥ*. In the verse *tīkṣṇa + indriya* gives
*tīkṣṇendriya*. The first member shares *indriya* with the second.

**Who follows what?** In *dharmānusāriṇau*, *dharma + anusārin*
gives *dharmānusārin*. The shared final member yields two names.
The Bhāṣya explains the first with instrumental *śraddhayā*,
“through faith.” It then explains both histories with the same
*artha-anusaraṇa*, following Meaning. The grammatical distinction
between means and object is decisive for the translation.

**When do they approach the first fruit?** *Heya* is a gerundive
of √*hā*, “to be abandoned.” *Ahīna* says the abandonment has
yet to occur. The prose makes the condition explicit with *yadi*,
“if,” and the prior means with *laukikena mārgeṇa*, “by a
mundane Path.” It glosses *phalādya* as *phalānām ādyam*,
“the first of the fruits.” *Pratipannaka* describes the person
who has entered upon the course toward it.

**How the grammar carries the pair.** The two coordinated
compounds are split at the first member. FIRST and SECOND
retain the order of the two faculties and the two names.
The rule applies the same conditional predicate to each
follower individually. The conditional comes from the Bhāṣya.
A change in one person's prior abandonment leaves the other's
case intact.

```nltk-fcfg
% start S
# tokens: mṛdu tīkṣṇa-indriyau teṣu śraddhā dharma-anusāriṇau ahīna-bhāvanā-heyau phala-ādya-pratipannakau
S[SEM=<(Faculty(?x,?a) & Faculty(?y,?b) & ?during(?x) & ?during(?y) & ?case(?x) & ?case(?y))>] -> FACULTIES[NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] DURING[CASE=loc,NUM=pl,SEM=?during] FOLLOWERS[NUM=?n,GEN=?g,FIRST=?x,SECOND=?y] PROSPECT[NUM=?n,GEN=?g,SEM=?case]
FACULTIES[NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] -> GENTLE[FORM=stem,SEM=?a] SHARP[CASE=nom,NUM=?n,GEN=?g,SEM=?b]
FOLLOWERS[NUM=?n,GEN=?g,FIRST=?x,SECOND=?y] -> FAITH[FORM=stem,SEM=?x] DHARMA[CASE=nom,NUM=?n,GEN=?g,SEM=?y]
PROSPECT[NUM=?n,GEN=?g,SEM=<\x.(?condition(x) -> ?fruit(x))>] -> BOUND[CASE=nom,NUM=?n,GEN=?g,SEM=?condition] GOAL[CASE=nom,NUM=?n,GEN=?g,SEM=?fruit]
GENTLE[FORM=stem,SEM=<gentle>] -> 'mṛdu'
SHARP[CASE=nom,NUM=du,GEN=m,SEM=<sharp>] -> 'tīkṣṇa-indriyau'
DURING[CASE=loc,NUM=pl,SEM=<\x.During(x,fifteen)>] -> 'teṣu'
FAITH[FORM=stem,SEM=<faithfollower>] -> 'śraddhā'
DHARMA[CASE=nom,NUM=du,GEN=m,SEM=<dharmafollower>] -> 'dharma-anusāriṇau'
BOUND[CASE=nom,NUM=du,GEN=m,SEM=<\x.NoneAbandoned(x)>] -> 'ahīna-bhāvanā-heyau'
GOAL[CASE=nom,NUM=du,GEN=m,SEM=<\x.Approaches(x,streamentry)>] -> 'phala-ādya-pratipannakau'
```

```nltk-dep
'dharma-anusāriṇau' -> 'tīkṣṇa-indriyau' | 'teṣu' | 'śraddhā' | 'phala-ādya-pratipannakau'
'tīkṣṇa-indriyau' -> 'mṛdu'
'phala-ādya-pratipannakau' -> 'ahīna-bhāvanā-heyau'
```

## 5. Translation

### Literal Translation

> In those [moments], the two of gentle and sharp faculties
> are the Faith-Follower and the Dharma-Follower.
> With what is to be abandoned through Cultivation still unabandoned,
> they proceed toward the first of the fruits.

### Bhāṣya-informed study translation

> During the fifteen moments of Seeing, the practitioner of gentle faculty
> is called a Faith-Follower and the practitioner of sharp faculty a Dharma-Follower.
> Either proceeds toward the first fruit, Stream-Entry, if none of the afflictions
> to be abandoned through Cultivation have previously been abandoned
> by means of a mundane Path.

## 6. Philosophical Translation

What did I follow when I trusted another's word? Meaning.
What did I follow when I examined the teaching for myself?
Again, Meaning. The Bhāṣya places both acts in the past.
The names given to the two persons during Seeing preserve
the history of how they approached what they now see.

A second inquiry reaches back into that history. How much
had the practitioner already abandoned? This question determines
what fruit lies ahead. Knowing that a person examined the
Sūtras independently does not answer it.

## 7. Technical Vocabulary

- **Pudgala** — the person classified here by position on the Noble Path.
- **Indriya** — faculty, distinguished as gentle (*mṛdu*) or sharp (*tīkṣṇa*).
- **Śraddhānusārin** — Faith-Follower, one accustomed to following through faith.
- **Dharmānusārin** — Dharma-Follower, one who earlier pursued Meaning personally through teachings such as the Sūtras.
- **Arthānusaraṇa** — following Meaning, common to both accounts.
- **Bhāvanāheya** — what must be abandoned through Cultivation.
- **Sakalabandhana** — still possessing all the bonds in question.
- **Srotaāpattiphalapratipannaka** — one proceeding toward the fruit of Stream-Entry.

## 8. Logical Determination

The two constants stand for representative practitioners during
Seeing. *EarlierRoute* records the means by which each followed
the same Meaning. *NoneAbandoned* is restricted to prior mundane
abandonment of the afflictions at issue. The example instantiates
the condition for both practitioners. The verse supplies a
sufficient condition, leaving other cases to the following verse.

```nltk-sem
faculties : (Faculty(faithfollower,gentle) & Faculty(dharmafollower,sharp))
position : (During(faithfollower,fifteen) & During(dharmafollower,fifteen))
prospect : all x.((During(x,fifteen) & NoneAbandoned(x)) -> Approaches(x,streamentry))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Faculty(faithfollower,gentle) & Faculty(dharmafollower,sharp) & During(faithfollower,fifteen) & During(dharmafollower,fifteen) & (NoneAbandoned(faithfollower) -> Approaches(faithfollower,streamentry)) & (NoneAbandoned(dharmafollower) -> Approaches(dharmafollower,streamentry)))
# THEORY meaning
# EXPECT meaning T
(EarlierRoute(faithfollower,meaning,trustanother) & EarlierRoute(dharmafollower,meaning,personalstudy))
# THEORY bonds
# EXPECT bonds T
all x.(During(x,fifteen) -> (NoneAbandoned(x) <-> FullyBound(x)))
# THEORY first
# EXPECT first T
(FirstFruit(streamentry) & all x.(Approaches(x,streamentry) -> -Established(x,streamentry)))
```

```nltk-valuation
faithfollower => faithfollower
dharmafollower => dharmafollower
gentle => gentle
sharp => sharp
fifteen => fifteen
meaning => meaning
trustanother => trustanother
personalstudy => personalstudy
streamentry => streamentry
Faculty => {(faithfollower,gentle),(dharmafollower,sharp)}
During => {(faithfollower,fifteen),(dharmafollower,fifteen)}
EarlierRoute => {(faithfollower,meaning,trustanother),(dharmafollower,meaning,personalstudy)}
NoneAbandoned => {faithfollower,dharmafollower}
FullyBound => {faithfollower,dharmafollower}
FirstFruit => {streamentry}
Approaches => {(faithfollower,streamentry),(dharmafollower,streamentry)}
Established => {}
```

## 9. Interpretive Note

The [commentary](VAK_6.29_bhasya.md) opens with a change in
what is classified. The fifteen moments now serve as the
location of a judgment concerning a person. For the Organon
study this matters because a description of a present act
can leave two questions open. How did this person come to
its Meaning? What had this person already accomplished?

## 10. OWL++ Seed

```text
Class: PathOfSeeingPractitioner
Class: FaithFollower
  SanskritLabel: śraddhānusārin
  SubClassOf: PathOfSeeingPractitioner
Class: DharmaFollower
  SanskritLabel: dharmānusārin
  SubClassOf: PathOfSeeingPractitioner
Class: GentleFaculty
Class: SharpFaculty
Class: MediatedFollowingOfMeaning
Class: DharmaGuidedFollowingOfMeaning
Class: CultivationAbandonableDefilement
Class: CompleteBinding
Class: CandidateTowardFruit
Class: StreamEntryFruit
Class: FifteenMomentSeeing

ObjectProperty: hasFaculty
ObjectProperty: previouslyFollowedMeaningThrough
ObjectProperty: traverses
ObjectProperty: hasIncomingAbandonmentState
ObjectProperty: progressesToward

FaithFollower Facts:
  hasFaculty GentleFaculty
  previouslyFollowedMeaningThrough MediatedFollowingOfMeaning
  traverses FifteenMomentSeeing

DharmaFollower Facts:
  hasFaculty SharpFaculty
  previouslyFollowedMeaningThrough DharmaGuidedFollowingOfMeaning
  traverses FifteenMomentSeeing

Constraint: FaithFollower and DharmaFollower traverse the same Path of Seeing and realize the same Truths.
Constraint: If no cultivation-abandonable defilements were previously abandoned, the target is StreamEntryFruit.
Constraint: CandidateTowardFruit is distinct from being established in the fruit.
BhāṣyaRule: Faculty and prior mode of following Meaning determine the follower-designation.
```
