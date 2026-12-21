# VAK_6.30 — Prior Abandonment and the Fruit Approached

## 1. Sanskrit (Devanāgarī)

```sanskrit
यावत्पञ्चप्रकारघ्नौ द्वितीयेऽर्वाङ्नवक्षयात् ।
कामाद्विरक्तावूर्ध्वं वा तृतीयप्रतिपन्नकौ ॥ ६.३० ॥
```

## 2. Sanskrit (IAST)

```text
yāvat pañcaprakāraghnau dvitīye 'rvāṅ navakṣayāt |
kāmād viraktāv ūrdhvaṃ vā tṛtīyapratipannakau || 6.30 ||
```

The first words complete the conditional statement in
[6.29](VAK_6.29.md). The fully bound practitioner was the
first case. How much could someone already have abandoned
and still be approaching that same fruit?

The study follows [Pradhan, pp. 353–354, VI.30](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=186)
in *dvitīye ’rvāṅ* and *viraktāv ūrdhvaṃ*. The separate
`Vasubandhu/Sources/vakobhau.txt`, lines 1064–1065, reads
*dvītīye* but supports *viraktāv*. Compare [Gokhale, p. 94,
VI.31](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13),
who prints *’rvāg* and *viraktād*. The dual *vītarāgau*
in the Bhāṣya supports the dual adopted here.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *yāvat* | indeclinable of extent | up to and including |
| *pañca-prakāra-ghnau* | masculine nominative dual in *-ghna*, from √*han* | the two who have destroyed up to five grades |
| *dvitīye* | neuter locative singular, *phale* understood | directed toward the second fruit |
| *arvāk* | indeclinable governing the ablative | short of, on this side of |
| *nava-kṣayāt* | masculine ablative singular | the exhaustion of all nine grades |
| *kāmāt* | masculine ablative singular | from the Desire Realm |
| *viraktau* | masculine nominative dual, past participle of *vi-√rañj* | the two free of attachment |
| *ūrdhvam* | adverb | higher, beyond that Realm |
| *vā* | disjunctive particle | or, extending the preceding case |
| *tṛtīya-pratipannakau* | masculine nominative dual | the two proceeding toward the third fruit |

```text
# tokens: yāvat pañca-prakāra-ghnau dvitīye arvāk nava-kṣayāt kāmāt viraktau ūrdhvam vā tṛtīya-pratipannakau
```

## 4. Grammar

**Where is the first fruit?** Only “second” and “third” appear
in this verse. *Yāvat* extends the case of *phalādyapratipannakau*
in 6.29. The Bhāṣya restores the missing predicate with *tathaiva*,
“just as before.” The dual *-ghnau* refers to the two followers.
The prose recasts the expression in the passive, with *prakārāḥ*
as subject and *prahīṇāḥ* as predicate. It is the grades that
have been abandoned before entry into Seeing.

**Which endpoint is included?** In *dvitīye ’rvāṅ navakṣayāt*
the initial *a* of *arvāk* disappears after *e*. Its final
consonant becomes nasal before *n*. The ablative supplies the
limit excluded by *arvāk*. The commentary's *tasmāt pareṇa*
means “beyond that,” carrying forward five as the lower boundary.
The explicit enumeration *ṣaṭ, sapta, aṣṭau* leaves no gap.
The gloss *dvitīyanimittam* makes the locative prospective.

**How far does “or higher” reach?** The second ablative, *kāmāt*,
depends on *viraktau*. Before *v*, *kāmāt* becomes *kāmād*.
Before *ū*, *viraktau* becomes *viraktāv*. The same dual is
understood with *ūrdhvaṃ vā*. The Bhāṣya expands the second
alternative as far as the Essence of Nothingness. Both
alternatives share *tṛtīyapratipannakau*.

**How the chart interprets the limits.** The first constituent
passes its upper limit to the second through the shared feature
BOUND. The second passes the excluded endpoint to the third
through LIMIT. The dual links the opening description to the
closing predicate. The first fruit and the numerical sense of
complete detachment enter the chart from the commentary.

```nltk-fcfg
% start S
# tokens: yāvat pañca-prakāra-ghnau dvitīye arvāk nava-kṣayāt kāmāt viraktau ūrdhvam vā tṛtīya-pratipannakau
S[SEM=<(?low & ?mid(?b) & ?high(?l))>] -> LOW[NUM=?n,BOUND=?b,SEM=?low] MIDDLE[BOUND=?b,LIMIT=?l,SEM=?mid] HIGH[NUM=?n,LIMIT=?l,SEM=?high]
LOW[NUM=?n,BOUND=?b,SEM=<?upto(?b)>] -> THROUGH[SEM=?upto] GRADES[CASE=nom,NUM=?n,BOUND=?b]
MIDDLE[BOUND=?b,LIMIT=?l,SEM=<\x.?before(x,?l,?fruit)>] -> SECOND[CASE=loc,NUM=sg,SEM=?fruit] BELOW[BOUND=?b,SEM=?before] END[CASE=abl,NUM=sg,LIMIT=?l]
HIGH[NUM=?n,LIMIT=?l,SEM=<\x.(?free(?realm,x,?fruit) & ?higher(?fruit))>] -> REALM[CASE=abl,NUM=sg,SEM=?realm] FREE[CASE=nom,NUM=?n,LIMIT=?l,SEM=?free] ABOVE[SEM=?higher] OR THIRD[CASE=nom,NUM=?n,SEM=?fruit]
THROUGH[SEM=<\x.Through(x,streamentry)>] -> 'yāvat'
GRADES[CASE=nom,NUM=du,BOUND=<five>] -> 'pañca-prakāra-ghnau'
SECOND[CASE=loc,NUM=sg,SEM=<oncereturn>] -> 'dvitīye'
BELOW[BOUND=?b,SEM=<\x y z.Between(x,y,z)>] -> 'arvāk'
END[CASE=abl,NUM=sg,LIMIT=<nine>] -> 'nava-kṣayāt'
REALM[CASE=abl,NUM=sg,SEM=<desire>] -> 'kāmāt'
FREE[CASE=nom,NUM=du,LIMIT=<nine>,SEM=<\x y z.Complete(x,y,z)>] -> 'viraktau'
ABOVE[SEM=<\x.HigherThrough(nothingness,x)>] -> 'ūrdhvam'
OR -> 'vā'
THIRD[CASE=nom,NUM=du,SEM=<nonreturn>] -> 'tṛtīya-pratipannakau'
```

```nltk-dep
'pañca-prakāra-ghnau' -> 'yāvat' | 'dvitīye' | 'tṛtīya-pratipannakau'
'dvitīye' -> 'arvāk'
'arvāk' -> 'nava-kṣayāt'
'tṛtīya-pratipannakau' -> 'viraktau'
'viraktau' -> 'kāmāt' | 'ūrdhvam'
'ūrdhvam' -> 'vā'
```

## 5. Translation

### Literal Translation

> The two who have destroyed up to five grades [proceed as before].
> Beyond that, short of the exhaustion of the nine, [they proceed] toward the second.
> Detached from the Desire Realm or higher, they proceed toward the third.

### Bhāṣya-informed study translation

> Both followers still proceed toward Stream-Entry if they have previously
> abandoned up to five grades of Desire Realm afflictions through a mundane Path.
> With six, seven or eight abandoned, they proceed toward Once-Return.
> With all nine abandoned, they proceed toward Non-Return, even if their
> detachment extends higher, as far as the Essence of Nothingness.

## 6. Philosophical Translation

Two practitioners stand in the same moment of Seeing. One has
already abandoned five grades, the other six. What must change
in our account of them? They can be of the same faculty and
still be approaching different fruits. Conversely, a Faith-Follower
and a Dharma-Follower who have each abandoned six approach the
same fruit. The difference that decides the name of the follower
and the difference that decides the fruit cut across one another.

## 7. Technical Vocabulary

- **Prakāra** — a grade of the afflictions to be abandoned through Cultivation, counted here within the Desire Realm.
- **Pūrvaprahīṇa** — already abandoned before this course of Seeing.
- **Sakṛdāgāmiphala** — the second fruit, Once-Return.
- **Anāgāmiphala** — the third fruit, Non-Return.
- **Ākiñcanyāyatana** — the Essence of Nothingness, the upper limit named for the extension of prior detachment.
- **Pratipannaka** — a practitioner proceeding toward a fruit.

## 8. Logical Determination

*Through* includes its endpoint. *Between* excludes both.
*Complete* fixes the ninth grade within the Desire Realm.
*HigherThrough* records the extension beyond that Realm separately.
The two final predicates give the same destination to alternative
cases. They do not require every practitioner to attain both degrees
of detachment.

The valuation enumerates possible histories for each follower.
*Approaches(person,history,fruit)* describes the fruit approached
given that history. Zero is the case inherited from 6.29.
*Higher* is represented by the limiting case, beyond the nine
Desire Realm grades. The tests check every row for both followers.

```nltk-sem
first : Through(five,streamentry)
second : Between(five,nine,oncereturn)
third : (Complete(desire,nine,nonreturn) & HigherThrough(nothingness,nonreturn))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Through(five,streamentry) & Between(five,nine,oncereturn) & Complete(desire,nine,nonreturn) & HigherThrough(nothingness,nonreturn))
# THEORY first
# EXPECT first T
all x y.((Follower(x) & Low(y)) -> Approaches(x,y,streamentry))
# THEORY second
# EXPECT second T
all x y.((Follower(x) & Middle(y)) -> Approaches(x,y,oncereturn))
# THEORY third
# EXPECT third T
all x y.((Follower(x) & ((y = nine) | (y = higher))) -> Approaches(x,y,nonreturn))
# THEORY unique
# EXPECT unique T
all x y z.(Approaches(x,y,z) -> ((Low(y) & (z = streamentry)) | (Middle(y) & (z = oncereturn)) | (((y = nine) | (y = higher)) & (z = nonreturn))))
```

```nltk-valuation
five => five
nine => nine
higher => higher
streamentry => streamentry
oncereturn => oncereturn
nonreturn => nonreturn
desire => desire
nothingness => nothingness
Through => {(five,streamentry)}
Between => {(five,nine,oncereturn)}
Complete => {(desire,nine,nonreturn)}
HigherThrough => {(nothingness,nonreturn)}
Follower => {faithfollower,dharmafollower}
Low => {zero,one,two,three,four,five}
Middle => {six,seven,eight}
Approaches => {(faithfollower,zero,streamentry),(faithfollower,one,streamentry),(faithfollower,two,streamentry),(faithfollower,three,streamentry),(faithfollower,four,streamentry),(faithfollower,five,streamentry),(faithfollower,six,oncereturn),(faithfollower,seven,oncereturn),(faithfollower,eight,oncereturn),(faithfollower,nine,nonreturn),(faithfollower,higher,nonreturn),(dharmafollower,zero,streamentry),(dharmafollower,one,streamentry),(dharmafollower,two,streamentry),(dharmafollower,three,streamentry),(dharmafollower,four,streamentry),(dharmafollower,five,streamentry),(dharmafollower,six,oncereturn),(dharmafollower,seven,oncereturn),(dharmafollower,eight,oncereturn),(dharmafollower,nine,nonreturn),(dharmafollower,higher,nonreturn)}
```

## 9. Interpretive Note

*Pūrvam*, “previously,” reaches across the boundary of the
Noble Path. The earlier mundane work remains consequential
during Seeing. The [Bhāṣya](VAK_6.30_bhasya.md) asks which
fruit is approached. [6.31](VAK_6.31.md) changes the question
to establishment in that fruit.

## 10. OWL++ Seed

```text
Class: PathOfSeeingCandidate
Class: PriorAbandonmentState
Class: ZeroToFiveGradesAbandoned
  SubClassOf: PriorAbandonmentState
Class: SixToEightGradesAbandoned
  SubClassOf: PriorAbandonmentState
Class: NineGradesAbandoned
  SubClassOf: PriorAbandonmentState
Class: HigherLevelDetachment
  SubClassOf: PriorAbandonmentState

Class: FirstFruitCandidate
Class: SecondFruitCandidate
Class: ThirdFruitCandidate
Class: StreamEntryFruit
Class: OnceReturnFruit
Class: NonReturnFruit

ObjectProperty: hasPriorAbandonmentState
ObjectProperty: determinesCandidateStatus
ObjectProperty: progressesToward
ObjectProperty: entersInvariantPath

ZeroToFiveGradesAbandoned determinesCandidateStatus FirstFruitCandidate
SixToEightGradesAbandoned determinesCandidateStatus SecondFruitCandidate
NineGradesAbandoned determinesCandidateStatus ThirdFruitCandidate
HigherLevelDetachment determinesCandidateStatus ThirdFruitCandidate

FirstFruitCandidate progressesToward StreamEntryFruit
SecondFruitCandidate progressesToward OnceReturnFruit
ThirdFruitCandidate progressesToward NonReturnFruit

Constraint: All candidate-types traverse the same fifteen-moment Path of Seeing.
Constraint: Zero through five previously abandoned grades still imply first-fruit candidacy.
Constraint: Six through eight previously abandoned grades imply second-fruit candidacy.
Constraint: Complete Desire Realm detachment implies third-fruit candidacy.
BhāṣyaRule: Prior mundane abandonment is preserved as an input to Noble fruit-classification.
```
