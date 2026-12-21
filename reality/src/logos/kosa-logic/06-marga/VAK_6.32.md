# VAK_6.32 — Fruit and the Further Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
फले फलविशिष्टस्य लाभो मार्गस्य नास्त्यतः ।
नाप्रयुक्तो विशेषाय फलस्थः प्रतिपन्नकः ॥ ६.३२ ॥
```

## 2. Sanskrit (IAST)

```text
phale phalaviśiṣṭasya lābho mārgasya nāsty ataḥ |
nāprayukto viśeṣāya phalasthaḥ pratipannakaḥ || 6.32 ||
```

[6.30](VAK_6.30.md) placed the practitioner who had already
abandoned five grades on the way to Stream-Entry. In
[6.31](VAK_6.31.md) that person stood in the fruit. With
only one more grade to abandon for Once-Return, why is this
person still called simply a Stream-Enterer?

The verse follows `Vasubandhu/Sources/vakobhau.txt`, lines
1068–1069. Compare [Pradhan, p. 354, VI.32](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=187)
and [Gokhale, p. 94, VI.33](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Both support *nāsty ataḥ*. Gokhale separates the negatives
in *nā ’sty* and *nā ’prayukto*. The running Bhāṣya preserves
a damaged reading at the end of the first line.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *phale* | neuter locative singular | when the present fruit is being attained |
| *phala-viśiṣṭasya* | masculine genitive singular adjective | surpassing that fruit, qualifying *mārgasya* |
| *lābhaḥ* | masculine nominative singular | acquisition |
| *mārgasya* | masculine genitive singular | of the Path |
| *na asti* | negative particle and present third singular of √*as* | there is no such acquisition |
| *ataḥ* | consequential adverb | therefore |
| *na* | negative particle | denies the designation *pratipannakaḥ* |
| *a-prayuktaḥ* | masculine nominative singular, negated participle of *pra-√yuj* | one who has not applied himself |
| *viśeṣāya* | masculine dative singular | for further distinction |
| *phala-sthaḥ* | masculine nominative singular | one standing in a fruit |
| *pratipannakaḥ* | masculine nominative singular predicate | one proceeding toward another fruit |

```text
# tokens: phale phala-viśiṣṭasya lābhaḥ mārgasya na asti ataḥ na a-prayuktaḥ viśeṣāya phala-sthaḥ pratipannakaḥ
```

## 4. Grammar

**When is the Path not acquired?** The Bhāṣya expands *phale*
into the locative absolute *phale labhyamāne*, “while the fruit
is being attained.” In the verse *lābhaḥ* stands between the
two genitives. Read *phalaviśiṣṭasya mārgasya lābhaḥ* together.
The Path surpasses the fruit. The acquisition is of that Path.
The prose makes the attachment unmistakable by putting the
adjective and noun together in the nominative, *phalaviśiṣṭo
mārgaḥ*. Before *m*, *lābhaḥ* becomes *lābho*.

**What follows from that?** In *nāsty ataḥ*, *na + asti*
gives *nāsti* and final *i* becomes *y* before *ataḥ*.
The last word of the first line introduces the consequence
in the second. The commentary repeats it at the head of
the sentence, *ataḥ phalasthaḥ ...*.

**What does the second negative govern?** Resolve *nāprayukto
viśeṣāya* as *na + aprayuktaḥ + viśeṣāya*. The initial *a-*
of the participle describes the person's lack of application.
The independent *na* denies the predicate “proceeding.”
The Bhāṣya separates the two with *yāvat ... tāvat*, “as long
as ... so long.” The dative gives the end toward which one
applies oneself. *Phalāntaraprāptau* supplies the further
fruit at issue.

**Grammar of the judgment.** The chart shares case, number
and gender across the separated genitives. Its two occurrences
of *na* take different scopes. The first negates an acquisition
at a particular time. The second negates a designation under
a condition. A direct dependency between the genitives would cross
the dependency from *asti* to *lābhaḥ*. The projective tree
therefore attaches both to *lābhaḥ*. The shared REF feature
retains the adjective's reference to the Path across that gap.

```nltk-fcfg
% start S
# tokens: phale phala-viśiṣṭasya lābhaḥ mārgasya na asti ataḥ na a-prayuktaḥ viśeṣāya phala-sthaḥ pratipannakaḥ
S[SEM=<(?rule & ?result)>] -> RULE[SEM=?rule] THEREFORE RESULT[SEM=?result]
RULE[SEM=<?neg(?gain(?path,?when))>] -> WHEN[CASE=loc,NUM=sg,SEM=?when] HIGHER[CASE=gen,NUM=?n,GEN=?g,REF=?path] GAIN[CASE=nom,NUM=?s,SEM=?gain] PATH[CASE=gen,NUM=?n,GEN=?g,REF=?path] NEG[SEM=?neg] EXISTS[NUM=?s]
RESULT[SEM=<all x.((?stands(x) & ?idle(x,?end)) -> ?neg(?candidate(x)))>] -> NEG[SEM=?neg] INACTIVE[CASE=nom,NUM=?n,GEN=?g,SEM=?idle] AIM[CASE=dat,NUM=sg,SEM=?end] STANDS[CASE=nom,NUM=?n,GEN=?g,SEM=?stands] CANDIDATE[CASE=nom,NUM=?n,GEN=?g,SEM=?candidate]
WHEN[CASE=loc,NUM=sg,SEM=<attainment>] -> 'phale'
HIGHER[CASE=gen,NUM=sg,GEN=m,REF=<furtherpath>] -> 'phala-viśiṣṭasya'
GAIN[CASE=nom,NUM=sg,SEM=<\x y.AcquiredAt(x,y)>] -> 'lābhaḥ'
PATH[CASE=gen,NUM=sg,GEN=m,REF=<furtherpath>] -> 'mārgasya'
NEG[SEM=<\P.-P>] -> 'na'
EXISTS[NUM=sg] -> 'asti'
THEREFORE -> 'ataḥ'
INACTIVE[CASE=nom,NUM=sg,GEN=m,SEM=<\x y.-Applies(x,y)>] -> 'a-prayuktaḥ'
AIM[CASE=dat,NUM=sg,SEM=<distinction>] -> 'viśeṣāya'
STANDS[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Standing(x)>] -> 'phala-sthaḥ'
CANDIDATE[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Proceeding(x)>] -> 'pratipannakaḥ'
```

```nltk-dep
'asti' -> 'phale' | 'lābhaḥ' | 'na' | 'pratipannakaḥ'
'lābhaḥ' -> 'phala-viśiṣṭasya' | 'mārgasya'
'pratipannakaḥ' -> 'ataḥ' | 'na' | 'phala-sthaḥ'
'phala-sthaḥ' -> 'a-prayuktaḥ'
'a-prayuktaḥ' -> 'viśeṣāya'
```

## 5. Translation

### Literal Translation

> At the fruit there is no acquisition of the Path surpassing the fruit.
> Therefore one standing in the fruit, if not applied to further distinction,
> is not one proceeding [toward another fruit].

### Bhāṣya-informed study translation

> When one attains a fruit, one does not at that moment acquire the Path beyond it.
> Therefore, as long as one established in that fruit has yet to apply oneself
> to further distinction, one is not called a practitioner proceeding toward another fruit.

## 6. Philosophical Translation

I have only one grade left to abandon before Once-Return.
What does that tell you about my present activity? It tells
you how much work remains. To say that I am undertaking that
work requires a further judgment about what I am doing now.

The commentary chooses the person nearest the boundary in
6.30. Even here, proximity to an end cannot tell us whether
the activity directed toward it has begun.

## 7. Technical Vocabulary

- **Lābha** — acquisition. The fruit and the Path surpassing it are distinct objects of acquisition.
- **Phalaviśiṣṭa mārga** — the Path superior to the fruit just attained.
- **Viśeṣāya** — for further distinction, naming the end of renewed application.
- **Prayujyate** — applies oneself, engages in the work.
- **Phalastha / pratipannaka** — standing in the fruit / proceeding toward a further fruit.
- **Saṃmukhīkaroti** — brings into present manifestation.
- **Sukhendriya** — the Pleasure-Faculty, whose possession is at issue in the closing argument.

## 8. Logical Determination

*Standing* and *Proceeding* concern the present fruit and the
next fruit respectively. *Applies* specifies the aim. The model
tests a necessary condition for the second designation. The
verse leaves its converse open. *AcquiredAt* concerns the instant
of attainment. *MustManifest* records a separate requirement in
the third-Dhyāna case without assigning it to that instant.

The five-grade example comes from the opening question. The
other cases are schematic. *LowerBasis* means reliance on a
ground below the third Dhyāna. Only the full combination in the
commentary licenses the special inference in this example.

```nltk-sem
rule : -AcquiredAt(furtherpath,attainment)
consequence : all x.((Standing(x) & -Applies(x,distinction)) -> -Proceeding(x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-AcquiredAt(furtherpath,attainment) & all x.((Standing(x) & -Applies(x,distinction)) -> -Proceeding(x)))
# THEORY example
# EXPECT example T
(Abandoned(fivecase,five) & Established(fivecase,streamentry) & Standing(fivecase) & -Applies(fivecase,distinction) & -Proceeding(fivecase))
# THEORY qualification
# EXPECT qualification T
all x.((DetachedThird(x) & LowerBasis(x) & EntersCertainty(x)) -> MustManifest(x,furtherpath))
# THEORY instance
# EXPECT instance T
(DetachedThird(special) & LowerBasis(special) & EntersCertainty(special) & MustManifest(special,furtherpath))
```

```nltk-valuation
furtherpath => furtherpath
attainment => attainment
distinction => distinction
fivecase => fivecase
five => five
streamentry => streamentry
special => special
AcquiredAt => {}
Standing => {fivecase,secondcase,thirdcase}
Abandoned => {(fivecase,five)}
Established => {(fivecase,streamentry),(secondcase,oncereturn),(thirdcase,nonreturn)}
Applies => {(secondcase,distinction)}
Proceeding => {secondcase}
DetachedThird => {special}
LowerBasis => {special}
EntersCertainty => {special}
MustManifest => {(special,furtherpath)}
```

## 9. Interpretive Note

The sixteenth moment in [6.28](VAK_6.28.md) belongs to the
Path of Cultivation. In [6.31](VAK_6.31.md) the practitioner
stands in the fruit. What this verse withholds is the further
designation of proceeding toward another fruit. Classifying
the moment and determining the person's next undertaking are
two distinct judgments. The [Bhāṣya](VAK_6.32_bhasya.md)
makes the difference explicit.

## 10. OWL++ Seed

```text
Class: FruitEstablishedPerson
  SanskritLabel: phalastha
Class: FruitCandidate
  SanskritLabel: pratipannaka
Class: PresentFruit
Class: HigherFruit
Class: SuperiorPath
  SanskritLabel: phalaviśiṣṭamārga
Class: ApplicationTowardDistinction
  SanskritLabel: viśeṣāya prayujyate
Class: FurtherDistinction
  SanskritLabel: viśeṣa
Class: CompletedPosition
Class: ActiveTransition

ObjectProperty: establishedIn
ObjectProperty: appliesToward
ObjectProperty: directedToward
ObjectProperty: progressesToward
ObjectProperty: superiorTo
ObjectProperty: requires

FruitEstablishedPerson establishedIn PresentFruit
SuperiorPath superiorTo PresentFruit
ApplicationTowardDistinction appliesToward FurtherDistinction
ApplicationTowardDistinction directedToward SuperiorPath
FruitCandidate progressesToward HigherFruit
FruitCandidate requires ApplicationTowardDistinction

Constraint: At attainment of PresentFruit the SuperiorPath is not acquired.
Constraint: FruitEstablishedPerson without renewed application is not FruitCandidate toward HigherFruit.
Constraint: Position and transition are distinct path-determinations.
BhāṣyaRule: The non-simultaneity rule applies across the Noble fruits.
```
```
