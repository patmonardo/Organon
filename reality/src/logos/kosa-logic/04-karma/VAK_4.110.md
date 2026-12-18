# VAK 4.110 — The Marks, Merit, and the Bodhisattva's Career

## 1. Sanskrit (Devanāgarī)

```sanskrit
एकैकं पुण्यशतजमसंख्येयत्रयान्त्यजाः ।
विपश्यी दीपकृद् रत्नशिखी शाक्यमुनिः पुरा ॥ ४.११० ॥
```

## 2. Sanskrit (IAST)

```iast
ekaikaṃ puṇyaśatajam asaṃkhyeyatrayāntyajāḥ /
vipaśyī dīpakṛd ratnaśikhī śākyamuniḥ purā // 4.110 //
```

The Bhāṣya reads the first half as a claim about each mark's merit-ground.
It then reconstructs the order of the Buddhas at the ends of the three
incalculable periods and identifies an earlier Buddha Śākyamuni as the
setting of the Bodhisattva's first vow.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `eka-ekam` | distributive nominative/accusative neuter singular; `lakṣaṇam` understood | each individual mark |
| `puṇya-śata-jam` | nominative/accusative neuter singular compound | born from a hundred merits |
| `asaṃkhyeya-traya-antya-jāḥ` | nominative masculine plural compound | those occurring at the ends of three incalculable periods |
| `vipaśyī` | nominative masculine singular | Vipaśyin |
| `dīpa-kṛt` | nominative masculine singular | Dīpaṃkara |
| `ratna-śikhī` | nominative masculine singular | Ratnaśikhin |
| `śākya-muniḥ` | nominative masculine singular | Śākyamuni, identified by the Bhāṣya as an earlier Buddha |
| `purā` | temporal adverb | formerly, before these |

The verse names the period-ending Buddhas in reverse order. The Bhāṣya
assigns Ratnaśikhin to the first period's end, Dīpaṃkara to the second,
and Vipaśyin to the third.

```text
# tokens: eka-ekam puṇya-śata-jam asaṃkhyeya-traya-antya-jāḥ vipaśyī dīpa-kṛt ratna-śikhī śākya-muniḥ purā
```

## 4. Grammar

Distribute *eka-ekam* over individual marks. The plural *antya-jāḥ* governs three
names. Read them in reverse chronological order, then take *purā* with the earlier
Śākyamuni.

```nltk-fcfg
% start S
# tokens: eka-ekam puṇya-śata-jam asaṃkhyeya-traya-antya-jāḥ vipaśyī dīpa-kṛt ratna-śikhī śākya-muniḥ purā
S[SEM=<(?merit & ?periods & ?before)>] -> MERIT[SEM=?merit] PERIODS[SEM=?periods] BEFORE[SEM=?before]
MERIT[SEM=<(Merits(?each_mark,?hundred))>] -> EACH[CASE=nom, NUM=sg, SEM=?each_mark] BORN[CASE=nom, NUM=sg, SEM=?hundred]
EACH[CASE=nom, NUM=sg, SEM=<each_mark>] -> 'eka-ekam'
BORN[CASE=nom, NUM=sg, SEM=<hundred>] -> 'puṇya-śata-jam'
PERIODS[SEM=<(Closes(?vipasyin,?third) & Closes(?dipamkara,?second) & Closes(?ratnasikhin,?first))>] -> ENDS[CASE=nom, NUM=pl, SEM=?third, SECOND=?second, THIRD=?first] LAST[CASE=nom, NUM=sg, SEM=?vipasyin] MIDDLE[CASE=nom, NUM=sg, SEM=?dipamkara] EARLIEST[CASE=nom, NUM=sg, SEM=?ratnasikhin]
ENDS[CASE=nom, NUM=pl, SEM=<third>, SECOND=<second>, THIRD=<first>] -> 'asaṃkhyeya-traya-antya-jāḥ'
LAST[CASE=nom, NUM=sg, SEM=<vipasyin>] -> 'vipaśyī'
MIDDLE[CASE=nom, NUM=sg, SEM=<dipamkara>] -> 'dīpa-kṛt'
EARLIEST[CASE=nom, NUM=sg, SEM=<ratnasikhin>] -> 'ratna-śikhī'
BEFORE[SEM=<(Before(?earlier_sage,first))>] -> NAMESAKE[CASE=nom, NUM=sg, SEM=?earlier_sage] FORMERLY[FORM=adverb]
NAMESAKE[CASE=nom, NUM=sg, SEM=<earlier_sage>] -> 'śākya-muniḥ'
FORMERLY[FORM=adverb] -> 'purā'
```

```nltk-dep
'puṇya-śata-jam' -> 'eka-ekam' | 'asaṃkhyeya-traya-antya-jāḥ' | 'purā'
'asaṃkhyeya-traya-antya-jāḥ' -> 'vipaśyī' | 'dīpa-kṛt' | 'ratna-śikhī'
'purā' -> 'śākya-muniḥ'
```

## 5. Translation

### Literal Translation
> Each individual mark is born from a hundred merits. Vipaśyin,
> Dīpaṃkara, and Ratnaśikhin occur at the ends of the three incalculable
> periods; earlier was Śākyamuni.

### Bhāṣya-informed study translation

> Each individual mark is born from a hundred merits. Vipaśyin, Dīpaṃkara, and
> Ratnaśikhin occur at the ends of the three incalculable periods; before
> all three was an earlier Buddha named Śākyamuni.

## 6. Philosophical Translation

> Each individual mark is born from a hundred merits. Vipaśyin, Dīpaṃkara, and Ratnaśikhin occur at the ends of the three incalculable periods; before all three was an earlier Buddha named Śākyamuni.

## 7. Technical Vocabulary

- **`Puṇya-śata-ja`** — born from a hundred merits. The Bhāṣya applies
  this distributively to each individual mark.
- **`Puṇya-parimāṇa`** — measure of one merit. The Bhāṣya reports three
  views rather than one settled common metric.
- **`Saṃnikṛṣṭa-bodhisattva`** — the near or proximate bodhisattva
  excluded in one estimate; the precise force of the term is not elaborated
  here.
- **`Karmādhipatya`** — the efficacy or predominance of beings' karma in
  bringing forth the great world-system, offered as another scale for one
  merit.
- **`Kalpa-asaṃkhyeya`** — an incalculable period in the bodhisattva's
  career. The Bhāṣya gives the numbers of Buddhas attended in each.
- **`Praṇidhāna`** — vow or resolve. The Bhāṣya says the Bodhisattva first
  made this vow before an earlier Buddha named Śākyamuni.

## 8. Logical Determination

The number of merits per mark is fixed in the verse. The Bhāṣya reports different
estimates of the unit. An agreed count leaves the measure of one merit open.

```nltk-sem
merit : Merits(each_mark,hundred)
periods : Closes(vipasyin,third) & Closes(dipamkara,second) & Closes(ratnasikhin,first)
before : Before(earlier_sage,first)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Merits(each_mark,hundred)) & (Closes(vipasyin,third) & Closes(dipamkara,second) & Closes(ratnasikhin,first)) & (Before(earlier_sage,first))

# THEORY different_scales
# EXPECT different_scales T
exists x y.(Measure(teachers_a,x) & Measure(teachers_b,y) & -(x = y))

# THEORY recital_order
# EXPECT recital_order F
Closes(vipasyin,first) & Closes(ratnasikhin,third)
```

```nltk-valuation
each_mark => each_mark_d
hundred => hundred_d
vipasyin => vipasyin_d
third => third_d
dipamkara => dipamkara_d
second => second_d
ratnasikhin => ratnasikhin_d
first => first_d
earlier_sage => earlier_sage_d
teachers_a => teachers_a_d
enjoyment => enjoyment_d
teachers_b => teachers_b_d
world_production => world_production_d
Merits => {(each_mark_d,hundred_d)}
Closes => {(vipasyin_d,third_d), (dipamkara_d,second_d), (ratnasikhin_d,first_d)}
Before => {(earlier_sage_d,first_d)}
Measure => {(teachers_a_d,enjoyment_d), (teachers_b_d,world_production_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya asks what one merit measures and reports three different
answers. It also gives counts of Buddhas attended in each period. These
explanations and the first-vow episode are not all stated in the kārikā.
The Bhāṣya reverses the names into chronological order: Ratnaśikhin ends
the first period, Dīpaṃkara the second, and Vipaśyin the third. Before
these, an earlier Buddha named Śākyamuni was present when the Bodhisattva
first vowed, “May I become a Buddha of just this kind.”

The hundredfold statement gives each mark its own merit-ground. The
Bhāṣya then resists reducing “one merit” to a convenient human unit:
reported estimates range from the enjoyment-result of beings to the
karmic efficacy of an entire world-system, while another position reserves
the measure to Buddhas. The number of merits is stated, but the scale of a
single merit remains difficult to quantify.

The vow before the earlier Śākyamuni links that immense accumulation to an
adopted end. This is a source-grounded relation between resolve and career,
not an explicit equation of *praṇidhāna* with *cetanā*. The chronology is
also careful to distinguish the earlier Buddha named Śākyamuni from the
later Buddha whose career is being recounted.

The source witness reads `śāsyamuniḥ` in the verse at `[266|24]`, while the
following prose has `śākyamunir nāma`; the study follows that prose reading.
It also records `pratheme` for `prathame` and `vabhūva` for `babhūva`.
The closing statement about the earlier Buddha's era and teaching is rough
in this witness. Its references to an age of decline and a thousand-year
teaching can be recognized, but their exact syntactic relation is uncertain.
The unit covers `[266|11]–[267|02]` and stops before the question about
the perfections at `[267|03]`.

**Former Philosophical Translation.**
> Each mark has a determinate hundredfold merit-ground, while the measure
> of a single merit is disputed or reserved to Buddha-knowledge. The mark
> is thus presented as a specific result of accumulated action, not a
> quantity that can simply be converted into an ordinary tally. The
> chronology adds a long career and an explicit vow as its organizing end.

## 10. OWL++ Seed

```text
Class: BuddhaMark
Class: Merit
Class: IncalculablePeriod
Class: PeriodEndingBuddha
Class: BodhisattvaVow

Rule: MarkMeritGround
  forEach = BuddhaMark
  meritCount = OneHundred

AlternativeMeasure: OneMerit
  measure1 = EnjoymentResultOfBeingsExceptNearBodhisattva
  measure2 = KarmicEfficacyProducingGreatWorldSystem
  measure3 = KnownOnlyByBuddhas

Rule: PeriodEndingBuddhas
  first = Ratnashikhin
  second = Dipamkara
  third = Vipashyin

Rule: PriorVow
  occursBefore = ThreeIncalculablePeriods
  object = BuddhahoodOfThatKind
  setting = EarlierBuddhaNamedShakyamuni
```
