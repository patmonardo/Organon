# VAK_6.35 — Candidate for the Second Fruit and Once-Return

## 1. Sanskrit (Devanāgarī)

```sanskrit
आपञ्चमप्रकारघ्नो द्वितीयप्रतिपन्नकः ।
क्षीणषष्ठप्रकारस्तु सकृदागाम्यसौ पुनः ॥ ६.३५ ॥
```

## 2. Sanskrit (IAST)

```text
ā-pañcama-prakāra-ghno dvitīya-pratipannakaḥ |
kṣīṇa-ṣaṣṭha-prakāras tu sakṛd-āgāmy asau punaḥ || 6.35 ||
```

The family-to-family practitioner of 6.34 can already be proceeding toward a
second fruit. The two descriptions overlap.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1074–1075.
Compare [Pradhan, pp. 357–358](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=188) and [Gokhale, p. 94, VI.36](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **ā-pañcama-prakāra-ghnaḥ** | masculine nominative singular compound | destroying up to and including the fifth grade |
| **dvitīya-pratipannakaḥ** | masculine nominative singular | one proceeding toward the second fruit |
| **kṣīṇa-ṣaṣṭha-prakāraḥ** | masculine nominative singular compound | one in whom the sixth grade is exhausted |
| **tu** | indeclinable | but, whereas; marks the threshold contrast |
| **sakṛt-āgāmī** | masculine nominative singular | once-returner |
| **asau** | masculine nominative singular pronoun | that one; the practitioner under discussion |
| **punaḥ** | indeclinable | again, in turn; advances the sequential classification |

```text
# tokens: ā-pañcama-prakāra-ghnaḥ dvitīya-pratipannakaḥ kṣīṇa-ṣaṣṭha-prakāraḥ tu sakṛd-āgāmī asau punaḥ
```

## 4. Grammar

The inclusive *ā-* sets the limit of *-ghnaḥ* (√han, striking down). In
*kṣīṇa-ṣaṣṭha-prakāraḥ* the completed condition belongs to the grade. The
compound describes its bearer. Restore *sakṛd-āgāmī + asau* across the glide in
*āgāmy asau*. The demonstrative resumes the practitioner across the change of
predicate.

```nltk-fcfg
% start S
# tokens: ā-pañcama-prakāra-ghnaḥ dvitīya-pratipannakaḥ kṣīṇa-ṣaṣṭha-prakāraḥ tu sakṛd-āgāmī asau punaḥ
S[SEM=<(?approach & ?fruit)>] -> APPROACH[SEM=?approach] FRUIT[SEM=?fruit]
APPROACH[SEM=<?next(?cut)>] -> CUT[CASE=nom,NUM=?n,SEM=?cut] NEXT[CASE=nom,NUM=?n,SEM=?next]
FRUIT[SEM=<(?sixth(?that)&?return(?that))>] -> SIXTH[CASE=nom,NUM=?m,SEM=?sixth] BUT RETURN[CASE=nom,NUM=?m,SEM=?return] THAT[CASE=nom,NUM=?m,SEM=?that] AGAIN
CUT[CASE=nom,NUM=sg,SEM=<throughfive>] -> 'ā-pañcama-prakāra-ghnaḥ'
NEXT[CASE=nom,NUM=sg,SEM=<\x.Candidate(x,second)>] -> 'dvitīya-pratipannakaḥ'
SIXTH[CASE=nom,NUM=sg,SEM=<\x.Exhausted(x,sixth)>] -> 'kṣīṇa-ṣaṣṭha-prakāraḥ'
BUT -> 'tu'
RETURN[CASE=nom,NUM=sg,SEM=<\x.Once(x)>] -> 'sakṛd-āgāmī'
THAT[CASE=nom,NUM=sg,SEM=<later>] -> 'asau'
AGAIN -> 'punaḥ'
```

```nltk-dep
'dvitīya-pratipannakaḥ' -> 'ā-pañcama-prakāra-ghnaḥ' | 'sakṛd-āgāmī'
'sakṛd-āgāmī' -> 'kṣīṇa-ṣaṣṭha-prakāraḥ' | 'asau' | 'punaḥ'
'kṣīṇa-ṣaṣṭha-prakāraḥ' -> 'tu'
```

## 5. Translation

### Literal Translation

> One destroying grades up through the fifth is proceeding toward the second.
> But that same one, the sixth grade exhausted, is in turn a once-returner.

### Bhāṣya-informed study translation

> From abandonment of the first grade through the fifth, the stream-enterer
> proceeds toward the second fruit. With the sixth exhausted, that same
> practitioner stands in the second fruit as a once-returner.

## 6. Philosophical Translation

A fruit already attained and an act directed beyond it can belong to the same
practitioner. What changes at the sixth is the truth of the second judgment. The
person who was proceeding has arrived.

## 7. Technical Vocabulary

**`Dvitīya-pratipannaka` — candidate for the second fruit**

The **candidate for the second fruit** is not a separate personal kind. It is
the stream-enterer, already established in the first fruit, whose renewed
cultivation has abandoned one through five grades:

```text
first fruit possessed
    → renewed cultivation
    → one to five grades abandoned
    → second-fruit candidate
```

The Bhāṣya stresses the sequential context. The same number of prior
abandonments can have a different classification when it occurs before the Path
of Seeing; here the abandonments occur after stream-entry within the Path of
Cultivation.

**`Pratipannaka / phalastha` — candidate / fruit-established**

The verse instantiates the distinction established in VAK 6.32:

```text
pratipannaka
    Path toward a determinate fruit is active

phalastha
    that fruit has been attained and possessed
```

The same continuum can alternate between these determinations.
Fruit-establishment is not a permanent personal identity, and candidacy is not
merely the absence of a fruit; each names a present function in the Path.

**`Ṣaṣṭha-prakāra` — sixth grade**

The sixth cultivation-removable grade is the threshold of the second fruit. Its
destruction is not merely another increment after the fifth. It completes the
determinate course toward once-returning and changes the practitioner's
classification.

**`Sakṛdāgāmin` — once-returner**

The **once-returner** is one who has attained the second fruit. The Bhāṣya
explains the name through one further coming to the human world after existence
among the gods. This remaining range externally manifests an internal causal
condition rather than an arbitrary itinerary.

**`Tanutva` — attenuation**

The Bhāṣya says that greed, hatred, and delusion have become attenuated because
only their mild grades remain. Thus:

```text
six grades destroyed
    → only mild grades remain
    → greed, hatred, and delusion attenuated
    → rebirth-producing force reduced
    → once-return condition
```

The fruit-name and its cosmological range are grounded in the transformed afflictive structure.

## 8. Logical Determination

The constants distinguish two positions of one practitioner. Test whether the
name once-returner can be carried back across the sixth-grade boundary.

```nltk-sem
approach : Candidate(throughfive,second)
fruit : (Exhausted(later,sixth) & Once(later))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Candidate(throughfive,second) & (Exhausted(later,sixth) & Once(later)))
# THEORY boundary
# EXPECT boundary F
(Once(throughfive) & Once(later))
# THEORY residue
# EXPECT residue T
(Once(later) & Remains(later,mild))
```

```nltk-valuation
throughfive => throughfive
second => second
later => later
sixth => sixth
mild => mild
Candidate => {(throughfive,second)}
Exhausted => {(later,sixth)}
Once => {later}
Remains => {(later,mild)}
```

## 9. Interpretive Note

The fifth belongs to the range of approach even though 6.34 denies it a stable
family-to-family designation. An inclusive limit and a place of rest answer
different questions.

## 10. OWL++ Seed

```text
Class: StreamEnterer
Class: FirstFruit
Class: SecondFruit
Class: SecondFruitCandidate
  SanskritLabel: dvitīyapratipannaka
Class: OnceReturner
  SanskritLabel: sakṛdāgāmin
Class: CultivationAbandonableAffliction
Class: FifthGrade
Class: SixthGrade
Class: MildResidualAffliction
Class: Attenuation
  SanskritLabel: tanutva

ObjectProperty: establishedIn
ObjectProperty: progressesToward
ObjectProperty: hasAbandonedThrough
ObjectProperty: hasExhausted
ObjectProperty: leavesRemaining
ObjectProperty: attenuates
ObjectProperty: boundsReturn
ObjectProperty: crossesThresholdInto

StreamEnterer establishedIn FirstFruit
SecondFruitCandidate progressesToward SecondFruit
SecondFruitCandidate hasAbandonedThrough FifthGrade
OnceReturner establishedIn SecondFruit
OnceReturner hasExhausted SixthGrade
ExhaustionOfSixthGrade leavesRemaining MildResidualAffliction
MildResidualAffliction boundsReturn OneReturn
ExhaustionOfSixthGrade crossesThresholdInto SecondFruit

KārikāRule: Active abandonment through grades one to five marks approach to the second fruit.
KārikāRule: Exhaustion of the sixth grade implies once-returner status.
BhāṣyaRule: OnceReturner has attained the second fruit.
BhāṣyaRule: Only mild grades remain, so greed, hatred, and delusion are attenuated.
```
