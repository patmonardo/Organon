# VAK_6.40 — Seven Good-Person Courses

## 1. Sanskrit (Devanāgarī)

```sanskrit
ऊर्ध्वस्रोतुरभेदेन सप्त सद्गतयो मताः ।
सदसद्वृत्त्यवृत्तिभ्यां गताप्रत्यागतेश्च ताः ॥ ६.४० ॥
```

## 2. Sanskrit (IAST)

```text
ūrdhva-srotur abhedena sapta sad-gatayo matāḥ |
sad-asad-vṛtty-avṛttibhyāṃ gatāpratyāgateś ca tāḥ || 6.40 ||
```

The sūtra counts seven courses of the good person. The commentary asks first why
seven, then why good.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1084–1085.
Compare [Pradhan, pp. 361](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=190) and [Gokhale, p. 94, VI.41](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Read *-srotur* for *-strotur* in the standalone transcription. The running
quotation has *ūrdhvaṃsrotur*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **ūrdhva-srotuḥ** | masculine genitive singular | of the upward-streamer |
| **abhedena** | masculine instrumental singular | by non-division, through being stated without subdivision |
| **sapta** | numeral | seven |
| **sat-gatayaḥ** | feminine nominative plural compound | good courses; courses of the good person |
| **matāḥ** | feminine nominative plural past participle | are held, accepted, or taught |
| **sat-asat-vṛtti-avṛttibhyām** | instrumental dual compressed compound | because of activity in the wholesome and non-activity in the unwholesome |
| **gata-apratyāgateḥ** | ablatival/genitival compound expression | because, once gone, there is no return |
| **ca** | indeclinable | and |
| **tāḥ** | feminine nominative plural pronoun | those [seven courses] |

```text
# tokens: ūrdhva-srotuḥ abhedena sapta sat-gatayaḥ matāḥ sat-asat-vṛtti-avṛttibhyām gata-apratyāgateḥ ca tāḥ
```

## 4. Grammar

The genitive *ūrdhvasrotuḥ* depends on *abhedena*. The instrumental singular
explains the count. The instrumental dual *-bhyām* pairs *sat* with *vṛtti* and
*asat* with *avṛtti*. The ablative adds a further reason. Feminine plural *tāḥ*
resumes *gatayaḥ* across the half-verse.

```nltk-fcfg
% start S
# tokens: ūrdhva-srotuḥ abhedena sapta sat-gatayaḥ matāḥ sat-asat-vṛtti-avṛttibhyām gata-apratyāgateḥ ca tāḥ
S[SEM=<(?method & ?count & ?grounds)>] -> METHOD[SEM=?method] COUNT[SEM=?count] GROUNDS[SEM=?grounds]
METHOD[SEM=<?whole(?up)>] -> UP[CASE=gen,NUM=sg,SEM=?up] WHOLE[CASE=ins,NUM=sg,SEM=?whole]
COUNT[SEM=<?seven(?ways)>] -> SEVEN[SEM=?seven] WAYS[CASE=nom,NUM=?p,GEN=?g,SEM=?ways] HELD[CASE=nom,NUM=?p,GEN=?g]
GROUNDS[SEM=<(?pair(?they)&?reason(?they))>] -> PAIR[CASE=ins,NUM=du,SEM=?pair] REASON[CASE=abl,NUM=sg,SEM=?reason] AND THEY[CASE=nom,NUM=pl,GEN=f,SEM=?they]
UP[CASE=gen,NUM=sg,SEM=<upward>] -> 'ūrdhva-srotuḥ'
WHOLE[CASE=ins,NUM=sg,SEM=<\x.Undivided(x)>] -> 'abhedena'
SEVEN[SEM=<\x.Seven(x)>] -> 'sapta'
WAYS[CASE=nom,NUM=pl,GEN=f,SEM=<courses>] -> 'sat-gatayaḥ'
HELD[CASE=nom,NUM=pl,GEN=f] -> 'matāḥ'
PAIR[CASE=ins,NUM=du,SEM=<\x.(Active(x,good) & -Active(x,bad))>] -> 'sat-asat-vṛtti-avṛttibhyām'
REASON[CASE=abl,NUM=sg,SEM=<\x.Nonreturn(x)>] -> 'gata-apratyāgateḥ'
AND -> 'ca'
THEY[CASE=nom,NUM=pl,GEN=f,SEM=<courses>] -> 'tāḥ'
```

```nltk-dep
'abhedena' -> 'ūrdhva-srotuḥ'
'matāḥ' -> 'abhedena' | 'sat-gatayaḥ' | 'tāḥ'
'sat-gatayaḥ' -> 'sapta'
'tāḥ' -> 'sat-asat-vṛtti-avṛttibhyām' | 'gata-apratyāgateḥ'
'gata-apratyāgateḥ' -> 'ca'
```

## 5. Translation

### Literal Translation

> By leaving the upward-streamer undivided, seven good courses are recognized.
> They are so called through activity and non-activity in the good and bad
> respectively, and because those who have gone do not return.

### Bhāṣya-informed study translation

> Count the upward-streamer as one and there are seven courses of the good
> person. Those on these courses act in what is wholesome, refrain from what is
> unwholesome and, having entered, do not return.

## 6. Philosophical Translation

A purely negative account of goodness would leave out half the dual. There is a
positive determination of action in the wholesome. The commentary then asks how
strongly this name may already be given to another trainee.

## 7. Technical Vocabulary

**`Sapta satpuruṣa-gatayaḥ` — seven good-person courses**

The Bhāṣya identifies the **seven good courses** as the sūtra's seven
*satpuruṣa-gatis*. The problem is reconciliatory: preceding Abhidharma analysis
produced more finely differentiated non-returners, whereas the sūtra names
seven.

The difference is classificatory resolution, not contradictory doctrine.

**`Abheda-nirdeśa` — enumeration without subdivision**

The sūtra reaches seven because the upward-streamer is stated **without subdivision**:

```text
fine Abhidharma resolution:
    upward-streamer
        → leaper
        → half-leaper
        → complete traverser
        → other destination-differences

sūtra resolution:
    upward-streamer counted as one
        → seven good-person courses
```

Abstraction here preserves the functional unity while suppressing route-specific detail.

**`Kuśala-vṛtti` — wholesome operation**

The first strict criterion is activity in the wholesome. The practitioner is
defined positively by the operation that now governs the course, not merely by
absence of a defect.

**`Akuśala-avṛtti` — unwholesome non-operation**

The second criterion is non-activity in the unwholesome. **Avṛtti** is not bare
non-being; it is the cessation or exclusion of an operation that could otherwise
determine conduct and continuation.

Together:

```text
positive determination:
    wholesome operation occurs

negative determination:
    unwholesome operation does not occur
```

**`Gata-apratyāgati` — no return after entry**

The third criterion is directional irreversibility. Once the practitioner has
entered these courses, there is no return. This does not mean immobility; it
means that further movement cannot reinstate the lower rule already overcome.

**`Paryāyika / niṣparyāya satpuruṣatva` — qualified and strict good-personhood**

The Bhāṣya acknowledges that other trainees may also be called good persons in a
qualified or contextual sense because they possess restraint from five forms of
wrongdoing and have largely abandoned the unwholesome.

It therefore distinguishes:

```text
paryāyika satpuruṣatva
    qualified or contextual good-personhood

niṣparyāya satpuruṣatva
    strict or unqualified good-personhood
```

The present seven concern the strict sense. This lexical qualification prevents
a broader sūtra usage from dissolving the technical boundary of the present
classification.

## 8. Logical Determination

Three intermediate courses plus three after arising plus one upward course make
seven. The negative applies to activity in the unwholesome. The last example
leaves room for the qualified use of “good person”.

```nltk-sem
method : Undivided(upward)
count : Seven(courses)
grounds : ((Active(courses,good) & -Active(courses,bad)) & Nonreturn(courses))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Undivided(upward) & Seven(courses) & ((Active(courses,good) & -Active(courses,bad)) & Nonreturn(courses)))
# THEORY wrong
# EXPECT wrong F
(Active(courses,bad) & Nonreturn(courses))
# THEORY qualified
# EXPECT qualified T
(Qualified(trainee) & -Unqualified(trainee))
```

```nltk-valuation
upward => upward
courses => courses
good => good
bad => bad
trainee => trainee
Undivided => {upward}
Seven => {courses}
Active => {(courses,good)}
Nonreturn => {courses}
Qualified => {trainee}
Unqualified => {courses}
```

## 9. Interpretive Note

The seven here are not the seven of 6.38. Both the direct Formless case and
completion here lie outside the population being subdivided in 6.39–40.

## 10. OWL++ Seed

```text
Class: GoodPersonCourse
  SanskritLabel: satpuruṣagati
Class: SevenfoldCanonicalClassification
Class: FineAbhidharmaClassification
Class: UpwardStreamer
Class: WholesomeActivity
  SanskritLabel: kuśalavṛtti
Class: UnwholesomeNonActivity
  SanskritLabel: akuśalāvṛtti
Class: IrreversibleCourse
Class: QualifiedGoodPersonhood
  SanskritLabel: paryāyikasatpuruṣatva
Class: StrictGoodPersonhood
  SanskritLabel: niṣparyāyasatpuruṣatva

ObjectProperty: abstractsFrom
ObjectProperty: countsWithoutSubdivision
ObjectProperty: permitsOperation
ObjectProperty: excludesOperation
ObjectProperty: excludesReturnTo
ObjectProperty: qualifiesAs

SevenfoldCanonicalClassification abstractsFrom FineAbhidharmaClassification
SevenfoldCanonicalClassification countsWithoutSubdivision UpwardStreamer
GoodPersonCourse permitsOperation WholesomeActivity
GoodPersonCourse excludesOperation UnwholesomeActivity
GoodPersonCourse excludesReturnTo OvercomeCourse
GoodPersonCourse qualifiesAs StrictGoodPersonhood

KārikāRule: Counting the upward-streamer without subdivision yields seven good-person courses.
KārikāRule: These courses have wholesome activity, no unwholesome activity, and no return after entry.
BhāṣyaRule: Other trainees possess good-personhood only in a qualified sense in this context.
```
