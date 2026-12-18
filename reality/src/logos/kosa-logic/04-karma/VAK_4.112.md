# VAK 4.112 — The Remaining Perfections and Merit-Activity

## 1. Sanskrit (Devanāgarī)

```sanskrit
तिष्यस्तोत्रेण वीर्यस्य धीसमाध्योरनन्तरम् ।
पुण्यं क्रियाथ तद्वस्तु त्रयं कर्मपथा यथा ॥ ४.११२ ॥
```

The repository witness joins both lines as 4.112. In the electronic
Bhāṣya source, the Tiṣya and perfection material precedes the explicit
verse marker; the marker appears with the second line. This study keeps
the repository's joined verse while recording the source segmentation.

## 2. Sanskrit (IAST)

```iast
tiṣyastotreṇa vīryasya dhīsamādhyor anantaram /
puṇyaṃ kriyātha tadvastu trayaṃ karmapathā yathā // 4.112 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tiṣya-stotreṇa` | instrumental singular compound | through praise of Tiṣya |
| `vīryasya` | genitive neuter singular | of vigor, the perfection completed through the praise |
| `dhī-samādhyoḥ` | genitive dual | of discriminative comprehension and concentration, as explained by the Bhāṣya |
| `anantaram` | adverbial form | immediately; the Bhāṣya specifies immediately before awakening |
| `puṇyam` | nominative neuter singular | merit |
| `kriyā` | nominative feminine singular | activity |
| `atha` | transitional particle | now, then; introduces the next analysis |
| `tad-vastu` | nominative neuter singular compound | its basis |
| `trayam` | nominative neuter singular collective | the triad of giving, discipline, and cultivation, supplied by the prose |
| `karma-pathāḥ` | nominative masculine plural compound | paths of karma; the Bhāṣya treats the relation as an analogy |
| `yathā` | comparative adverb | as, just as |

The Bhāṣya glosses `dhī` as `prajñā` and pairs it with `dhyāna`.
The study translation renders `prajñā` as **discriminative comprehension**;
the Organon's **Science of Principles** is a further project determination.

```text
# tokens: tiṣya-stotreṇa vīryasya dhī-samādhyoḥ anantaram puṇyam kriyā atha tad-vastu trayam karma-pathāḥ yathā
```

## 4. Grammar

Supply “completion” twice from IV.111. The instrumental answers how vigor was
completed. The genitive dual names two more perfections and *anantaram* gives
their time. At *puṇyam* begin a new question. The comparison *yathā* takes us back
to IV.78.

```nltk-fcfg
% start S
# tokens: tiṣya-stotreṇa vīryasya dhī-samādhyoḥ anantaram puṇyam kriyā atha tad-vastu trayam karma-pathāḥ yathā
S[SEM=<(?vigor & ?pair & ?triad)>] -> VIGOR[SEM=?vigor] PAIR[SEM=?pair] TRIAD[SEM=?triad]
VIGOR[SEM=<(CompletedThrough(?vigor,?praise))>] -> MEANS[CASE=ins, NUM=sg, SEM=?praise] PERFECTION[CASE=gen, NUM=sg, SEM=?vigor]
MEANS[CASE=ins, NUM=sg, SEM=<praise>] -> 'tiṣya-stotreṇa'
PERFECTION[CASE=gen, NUM=sg, SEM=<vigor>] -> 'vīryasya'
PAIR[SEM=<(CompletedAt(?comprehension,?before_awakening) & CompletedAt(?concentration,?before_awakening))>] -> PERFECTIONS[CASE=gen, NUM=dual, SEM=?comprehension, SECOND=?concentration] WHEN[FORM=adverb, SEM=?before_awakening]
PERFECTIONS[CASE=gen, NUM=dual, SEM=<comprehension>, SECOND=<concentration>] -> 'dhī-samādhyoḥ'
WHEN[FORM=adverb, SEM=<before_awakening>] -> 'anantaram'
TRIAD[SEM=<(Role(?triad,?merit) & Role(?triad,?activity) & Role(?triad,?basis) & ComparedWith(?triad,?courses))>] -> MERIT[CASE=nom, NUM=sg, SEM=?merit] ACTIVITY[CASE=nom, NUM=sg, SEM=?activity] TURN[FORM=particle] BASIS[CASE=nom, NUM=sg, SEM=?basis] THREE[CASE=nom, NUM=sg, SEM=?triad] COURSES[CASE=nom, NUM=pl, SEM=?courses] AS[FORM=adverb]
MERIT[CASE=nom, NUM=sg, SEM=<merit>] -> 'puṇyam'
ACTIVITY[CASE=nom, NUM=sg, SEM=<activity>] -> 'kriyā'
TURN[FORM=particle] -> 'atha'
BASIS[CASE=nom, NUM=sg, SEM=<basis>] -> 'tad-vastu'
THREE[CASE=nom, NUM=sg, SEM=<triad>] -> 'trayam'
COURSES[CASE=nom, NUM=pl, SEM=<courses>] -> 'karma-pathāḥ'
AS[FORM=adverb] -> 'yathā'
```

```nltk-dep
'tiṣya-stotreṇa' -> 'vīryasya' | 'anantaram' | 'trayam'
'anantaram' -> 'dhī-samādhyoḥ'
'trayam' -> 'puṇyam' | 'kriyā' | 'atha' | 'tad-vastu' | 'karma-pathāḥ' | 'yathā'
```

## 5. Translation

### Literal Translation
> Through praise of Tiṣya, vigor is completed; discriminative comprehension
> and concentration are completed immediately before awakening. Then, as
> with paths of karma, the triad is merit, activity, and basis according
> to function.

### Bhāṣya-informed study translation

> Through praise of Tiṣya, vigor is completed; immediately before awakening,
> discriminative comprehension and concentration are completed. Then, as with paths
> of karma, the triad is merit, activity, and basis according to function.

## 6. Philosophical Translation

> Through praise of Tiṣya, vigor is completed; discriminative comprehension and concentration are completed immediately before awakening. Then, as with paths of karma, the triad is merit, activity, and basis according to function.

## 7. Technical Vocabulary

- **`Tiṣya-stotra`** — praise of the Buddha Tiṣya. The Bhāṣya describes
  seven days of praise with one verse.
- **`Vīrya-pāramitā`** — perfection of vigor, completed through the Tiṣya
  episode; the Bhāṣya says nine kalpas were turned back.
- **`Dhī` / `prajñā`** — the Bhāṣya glosses `dhī` as `prajñā`, the
  **discriminative comprehension**.
- **`Samādhi` / `dhyāna`** — concentration; the Bhāṣya places its
  completion together with the discriminative comprehension in diamond-like
  concentration immediately before awakening.
- **`Tejodhātu`** — Fire Principle, named in the Bhāṣya's description of
  Tiṣya's attainment.
- **`Pāramitā`** — perfection. The Bhāṣya explains the designation through
  reaching the far shore of the capacity's own excellence.
- **`Puṇyakriyāvastu`** — basis of meritorious activity. The cited triad
  is giving-formed, discipline-formed, and cultivation-formed.
- **`Puṇya`** — merit.
- **`Kriyā`** — activity. In one reported strict analysis,
  `kuśala-cetanā`, wholesome volition, is meritorious activity in the
  ultimate sense.
- **`Vastu`** — basis in this compound; its role is differentiated from
  merit and activity.
- **`Karma-patha`** — paths of karma. The Bhāṣya invokes this as an analogy
  for factors whose relations are not simple synonymy.

## 8. Logical Determination

Read the Bhāṣya’s first account. The bodily or verbal act of giving has all three
predicates. Compare its initiating volition with loving-kindness in cultivation.
Each has two predicates. Which one changes?

```nltk-sem
vigor : CompletedThrough(vigor,praise)
pair : CompletedAt(comprehension,before_awakening) & CompletedAt(concentration,before_awakening)
triad : Role(triad,merit) & Role(triad,activity) & Role(triad,basis) & ComparedWith(triad,courses)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CompletedThrough(vigor,praise)) & (CompletedAt(comprehension,before_awakening) & CompletedAt(concentration,before_awakening)) & (Role(triad,merit) & Role(triad,activity) & Role(triad,basis) & ComparedWith(triad,courses))

# THEORY all_three
# EXPECT all_three T
Merit(giving_act) & Activity(giving_act) & Basis(giving_act)

# THEORY different_pairs
# EXPECT different_pairs T
Activity(volition) & -Basis(volition) & Basis(kindness) & -Activity(kindness)

# THEORY merit_alone
# EXPECT merit_alone T
Merit(other_factors) & -Activity(other_factors) & -Basis(other_factors)

# THEORY same_extension
# EXPECT same_extension F
all x.(Basis(x) <-> Activity(x))
```

```nltk-valuation
vigor => vigor_d
praise => praise_d
comprehension => comprehension_d
before_awakening => before_awakening_d
concentration => concentration_d
triad => triad_d
merit => merit_d
activity => activity_d
basis => basis_d
courses => courses_d
giving_act => giving_act_d
volition => volition_d
kindness => kindness_d
other_factors => other_factors_d
CompletedThrough => {(vigor_d,praise_d)}
CompletedAt => {(comprehension_d,before_awakening_d), (concentration_d,before_awakening_d)}
Role => {(triad_d,merit_d), (triad_d,activity_d), (triad_d,basis_d)}
ComparedWith => {(triad_d,courses_d)}
Merit => {giving_act_d, volition_d, kindness_d, other_factors_d}
Activity => {giving_act_d, volition_d}
Basis => {giving_act_d, kindness_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya describes the Bodhisattva praising the Buddha Tiṣya for seven
days with a single verse while standing on one foot; this completion is
said also to have shortened the career by nine kalpas. Concentration and
the discriminative comprehension were completed in diamond-like concentration
immediately before awakening, not immediately after the praise. The
analysis then turns to giving, discipline, and cultivation, the three bases
of meritorious activity, and classifies their factors by function.

The Tiṣya episode, the nine-kalpa contraction, the timing before awakening,
the scriptural triad, and the factor-by-factor analysis are supplied by the
Bhāṣya.

This passage makes *cetanā* explicit in the classification of action. In
the giving-formed structure, the volition that brings bodily or verbal
action forth is both merit and activity, while the accompanying factors
may be merit alone. In the cultivation-formed structure, volition associated
with loving-kindness is also classified by its role. The Bhāṣya then reports
an alternative view: wholesome volition is meritorious activity in the
strict sense, and giving, discipline, and cultivation are its bases. That is
one attributed analysis, not a silent replacement for the preceding
factor-by-factor account.

The Tiṣya praise completes vigor; it is not the moment immediately before
the completion of concentration and the discriminative comprehension. The latter
are placed in diamond-like concentration immediately before awakening.
The source unit runs from `[267|10]` through `[268|08]`, including both
successive topics and the transition to the three bases. It stops before
the question about giving at `[268|09]`.

**Former Philosophical Translation.**
> A perfection is completed at the threshold determined by its own
> activity: vigor through praise of Tiṣya, and concentration and the
> discriminative comprehension immediately before awakening. The later analysis
> refuses to treat merit, activity, and basis as fixed synonyms. A factor's
> role depends on its place in the concrete structure of giving, discipline,
> or cultivation.

## 10. OWL++ Seed

```text
Class: GivingFormedMeritoriousActivity
Class: DisciplineFormedMeritoriousActivity
Class: CultivationFormedMeritoriousActivity
Class: Merit
Class: Activity
Class: Basis
Class: WholesomeVolition
Class: BodilyOrVerbalAction

Rule: GivingFactorRoles
  bodilyOrVerbalAction = Merit + Activity + Basis
  initiatingVolition = Merit + Activity
  otherCoArisingFactors = Merit

Rule: DisciplineFactorRoles
  bodilyOrVerbalAction = Merit + Activity + Basis

Rule: CultivationFactorRoles
  lovingKindness = Merit + Basis
  associatedVolitionAndDiscipline = Merit + Activity
  otherCoArisingFactors = Merit

AlternativeAnalysis: StrictMeritoriousActivity
  activity = WholesomeVolition
  bases = Giving + Discipline + Cultivation
```
