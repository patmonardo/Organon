# VAK 4.119 — Six Factors of Karmic Weight

## 1. Sanskrit (Devanāgarī)

```sanskrit
पृष्ठं क्षेत्रमधिष्ठानं प्रयोगश्चेतनाशयः ।
एषां मृद्वधिमात्रत्वात् कर्ममृद्वधिमात्रता ॥ ४.११९ ॥
```

## 2. Sanskrit (IAST)

```iast
pṛṣṭhaṃ kṣetram adhiṣṭhānaṃ prayogaś cetanāśayaḥ /
eṣāṃ mṛdvadhimātratvāt karmamṛdvadhimātratā // 4.119 //
```

The verse's `cetanāśayaḥ` enumerates two factors, `cetanā` and `āśayaḥ`;
the Bhāṣya explicitly counts six causes.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `pṛṣṭham` | nominative singular neuter | subsequent repetition of what has been done |
| `kṣetram` | nominative singular neuter | field in which benefit or harm is done |
| `adhiṣṭhānam` | nominative singular neuter | the action-course (`karmapatha`) |
| `prayogaḥ` | nominative singular masculine | bodily or verbal undertaking for that course |
| `cetanā` | nominative singular feminine | volition by which the action-course is completed |
| `āśayaḥ` | nominative singular masculine | underlying intention or resolve |
| `eṣām` | genitive plural pronoun | of these six |
| `mṛdvadhimātratvāt` | ablative singular abstract compound | because of their mildness or intensity |
| `karmamṛdvadhimātratā` | nominative singular feminine compound | the action's mildness or intensity |

The Bhāṣya supplies the technical senses. In particular, it distinguishes
the completion-volition `cetanā` from the intention or resolve `āśaya`.

```text
# tokens: pṛṣṭham kṣetram adhiṣṭhānam prayogaḥ cetanā āśayaḥ eṣām mṛdu-adhimātratvāt karma-mṛdu-adhimātratā
```

## 4. Grammar

Read *cetanā āśayaḥ* as two items. *Eṣām* collects six factors. Compare the
ablative ending *-tvāt*, which gives the ground, with the nominative ending *-tā*,
which names the resulting degree of weight.

```nltk-fcfg
% start S
# tokens: pṛṣṭham kṣetram adhiṣṭhānam prayogaḥ cetanā āśayaḥ eṣām mṛdu-adhimātratvāt karma-mṛdu-adhimātratā
S[SEM=<(?factors & ?weight)>] -> FACTORS[SEM=?factors] WEIGHT[SEM=?weight]
FACTORS[SEM=<(Factor(?repetition) & Factor(?field) & Factor(?course) & Factor(?undertaking) & Factor(?volition) & Factor(?resolve))>] -> RENEWAL[CASE=nom, NUM=sg, SEM=?repetition] FIELD[CASE=nom, NUM=sg, SEM=?field] COURSE[CASE=nom, NUM=sg, SEM=?course] EFFORT[CASE=nom, NUM=sg, SEM=?undertaking] COMPLETION[CASE=nom, NUM=sg, SEM=?volition] INTENT[CASE=nom, NUM=sg, SEM=?resolve]
RENEWAL[CASE=nom, NUM=sg, SEM=<repetition>] -> 'pṛṣṭham'
FIELD[CASE=nom, NUM=sg, SEM=<field>] -> 'kṣetram'
COURSE[CASE=nom, NUM=sg, SEM=<course>] -> 'adhiṣṭhānam'
EFFORT[CASE=nom, NUM=sg, SEM=<undertaking>] -> 'prayogaḥ'
COMPLETION[CASE=nom, NUM=sg, SEM=<volition>] -> 'cetanā'
INTENT[CASE=nom, NUM=sg, SEM=<resolve>] -> 'āśayaḥ'
WEIGHT[SEM=<(DependsOn(?weight,?intensity,?six))>] -> RESUME[CASE=gen, NUM=pl, SEM=?six] GROUND[CASE=abl, NUM=sg, SEM=?intensity] DEGREE[CASE=nom, NUM=sg, SEM=?weight]
RESUME[CASE=gen, NUM=pl, SEM=<six>] -> 'eṣām'
GROUND[CASE=abl, NUM=sg, SEM=<intensity>] -> 'mṛdu-adhimātratvāt'
DEGREE[CASE=nom, NUM=sg, SEM=<weight>] -> 'karma-mṛdu-adhimātratā'
```

```nltk-dep
'cetanā' -> 'pṛṣṭham' | 'kṣetram' | 'adhiṣṭhānam' | 'prayogaḥ' | 'āśayaḥ' | 'karma-mṛdu-adhimātratā'
'karma-mṛdu-adhimātratā' -> 'eṣām' | 'mṛdu-adhimātratvāt'
```

## 5. Translation

### Literal Translation
> Repetition, field, action-course, undertaking, volition, and resolve:
> according to whether these are mild or intense, action is mild or intense.

### Bhāṣya-informed study translation

> Repetition, field, action-course, undertaking, volition, and resolve: according to
> whether these are mild or intense, action is mild or intense.

## 6. Philosophical Translation

> Repetition, field, action-course, undertaking, volition, and resolve: according to whether these are mild or intense, action is mild or intense.

## 7. Technical Vocabulary

- **`Pṛṣṭha`** — follow-up repetition or renewed enactment of what has
  already been done.
- **`Kṣetra`** — field in which benefit or harm is done. The recipient field
  in 4.117–4.118 is one case of this broader use.
- **`Adhiṣṭhāna` / `karmapatha`** — the action-course itself.
- **`Prayoga`** — bodily or verbal undertaking directed toward the
  action-course.
- **`Cetanā`** — volition by which the action-course is completed. It is
  one of the six factors here, not a synonym for the entire action or for
  all mental activity.
- **`Āśaya`** — intention or resolve, expressed as what one will or will
  not do; distinct from the completing volition.
- **`Mṛdu` / `adhimātra`** — mild / intense, describing the degree of the
  factors.
- **`Laghu` / `guru`** — light / heavy, the Bhāṣya's terms for the
  corresponding action-weight.
- **`Vipāka-niyama`** — certainty of maturation, invoked to explain how
  repetition alone can make an action heavy.

## 8. Logical Determination

The commentary distinguishes the resolve about how to act from the volition that
completes the course. It allows repetition alone or the field alone to make an act
heavy. Try making every factor necessary.

```nltk-sem
factors : Factor(repetition) & Factor(field) & Factor(course) & Factor(undertaking) & Factor(volition) & Factor(resolve)
weight : DependsOn(weight,intensity,six)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Factor(repetition) & Factor(field) & Factor(course) & Factor(undertaking) & Factor(volition) & Factor(resolve)) & (DependsOn(weight,intensity,six))

# THEORY functions
# EXPECT functions T
Function(resolve,deciding) & Function(volition,completing)

# THEORY different_grounds
# EXPECT different_grounds T
Heavy(repeated) & Intense(repeated,repetition) & Heavy(exceptional) & -Intense(exceptional,repetition)

# THEORY all_required
# EXPECT all_required F
all x y.((Heavy(x) & Factor(y)) -> Intense(x,y))
```

```nltk-valuation
repetition => repetition_d
field => field_d
course => course_d
undertaking => undertaking_d
volition => volition_d
resolve => resolve_d
weight => weight_d
intensity => intensity_d
six => six_d
completing => completing_d
deciding => deciding_d
repeated => repeated_d
exceptional => exceptional_d
Factor => {repetition_d, field_d, course_d, undertaking_d, volition_d, resolve_d}
DependsOn => {(weight_d,intensity_d,six_d)}
Function => {(volition_d,completing_d), (resolve_d,deciding_d)}
Heavy => {repeated_d, exceptional_d}
Intense => {(repeated_d,repetition_d), (exceptional_d,field_d)}
```

## 9. Interpretive Note

**Translation note.** The six definitions, examples of a single factor's
force, and limiting cases come from the Bhāṣya. Its definition of `kṣetra`
includes acts of benefit and harm. Its definition of `cetanā` assigns
volition the specific function of completing the action-course; its
definition of `āśaya` gives the intention expressed as what one will or
will not do. Repetition alone, field alone, or the action-course within a
field can make an action heavy. When all six factors are intense, the
action is extremely heavy; when they are mild, it is extremely mild.

After 4.114–4.118 distinguish the giver, thing given, and recipient field
within giving, 4.119 generalizes the inquiry to factors that determine
action-weight. It especially clarifies the role of `cetanā`: this passage
does not reduce karma to volition, but it does identify volition as the
factor that completes the action-course. `Āśaya` remains a separate
intention, and `prayoga` names bodily or verbal undertaking.

These are differentiated factors in action, not an equation of Mind with
any one factor or an inventory of Bases. The verse's “mild/intense” and
the Bhāṣya's “light/heavy” concern karmic weight; they do not by
themselves classify the action as wholesome or unwholesome.

The source span is `[271|08]–[271|18]`. The witness reads `prayiogaḥ`
in the verse, normalized here as `prayogaḥ`, and `mātāitroḥ` in the
parental example, normalized as `mātāpitror`. The next question at
`[271|19]` concerns when an action is said to be done and accumulated.

**Former Philosophical Translation.**
> The action is not weighted by volition in isolation. The Bhāṣya gives
> volition a precise and decisive function: it completes the action-course.
> That function is distinct from the resolve that frames what one will or
> will not do, from the bodily or verbal undertaking, and from the course
> enacted in a field. Repetition can further determine the action after it
> has been performed. Karmic weight emerges through these distinguishable
> factors; sometimes one factor is sufficient for heaviness, while the
> convergence of all six establishes the extreme case.

## 10. OWL++ Seed

```text
Class: KarmicWeight
Class: Pṛṣṭha
Class: Kṣetra
Class: Adhiṣṭhāna
Class: Prayoga
Class: Cetanā
Class: Āśaya
Class: Mild
Class: Intense

Rule: SixWeightFactors
  KarmicWeight -> Pṛṣṭha
  KarmicWeight -> Kṣetra
  KarmicWeight -> Adhiṣṭhāna
  KarmicWeight -> Prayoga
  KarmicWeight -> Cetanā
  KarmicWeight -> Āśaya

Attribution: CetanāCompletesActionCourse
  source = Bhāṣya
```
