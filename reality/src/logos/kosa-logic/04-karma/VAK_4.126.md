# VAK 4.126 — Method-Generated Action across Body, Speech, and Mind

## 1. Sanskrit (Devanāgarī)

```sanskrit
योगप्रवर्तितं कर्म ससमुत्थापकं त्रिधा ।
लिपिमुद्रे सगणनं काव्यं संख्या यथाक्रमम् ॥ ४.१२६ ॥
```

## 2. Sanskrit (IAST)

```iast
yogapravartitaṃ karma sasamutthāpakaṃ tridhā /
lipimudre sagaṇanaṃ kāvyaṃ saṃkhyā yathākramam // 4.126 //
```

Here `yoga` is locally glossed as a specific method or means
(`upāyaviśeṣa`); the Bhāṣya does not use it here to mean contemplative
Yoga. The examples are classified by their operative mode, not simply
listed as arts or kinds of knowledge.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `yogapravartitam` | nominative singular neuter compound | set in motion through a specific method |
| `karma` | nominative singular neuter | action |
| `sasamutthāpakam` | nominative singular neuter compound adjective | together with what gives rise to or initiates it |
| `tridhā` | indeclinable | threefold |
| `lipimudre` | coordinated nominative dual | writing and sealing |
| `sagaṇanam` | neuter singular form | calculation, grouped with poetry by the Bhāṣya |
| `kāvyam` | nominative singular neuter | poetry or poetic composition |
| `saṃkhyā` | nominative singular feminine | reckoning; mentally collecting Dharmas |
| `yathākramam` | indeclinable | in the corresponding order |

The Bhāṣya resolves the compressed sequence by assigning the first two
activities to bodily action, calculation and poetry to verbal action, and
`saṃkhyā` to mental action.

```text
# tokens: yoga-pravartitam karma sa-samutthāpakam tridhā lipi-mudre sa-gaṇanam kāvyam saṃkhyā yathā-kramam
```

## 4. Grammar

The Bhāṣya glosses *yoga* here as a particular method. *Tridhā* counts modes of
action. Use *yathākramam* to distribute five activities across them. The opening
dual supplies the first pair.

```nltk-fcfg
% start S
# tokens: yoga-pravartitam karma sa-samutthāpakam tridhā lipi-mudre sa-gaṇanam kāvyam saṃkhyā yathā-kramam
S[SEM=<(?division & ?body & ?speech & ?mind)>] -> DIVISION[SEM=?division] BODY[SEM=?body] SPEECH[SEM=?speech] MIND[SEM=?mind]
DIVISION[SEM=<(SetInMotionBy(?action,?method) & Includes(?action,?initiator) & Count(?action,?three))>] -> METHOD[CASE=nom, NUM=sg, SEM=?method] ACTION[CASE=nom, NUM=sg, SEM=?action] INITIATOR[CASE=nom, NUM=sg, SEM=?initiator] COUNT[FORM=adverb, SEM=?three]
METHOD[CASE=nom, NUM=sg, SEM=<method>] -> 'yoga-pravartitam'
ACTION[CASE=nom, NUM=sg, SEM=<action>] -> 'karma'
INITIATOR[CASE=nom, NUM=sg, SEM=<initiator>] -> 'sa-samutthāpakam'
COUNT[FORM=adverb, SEM=<three>] -> 'tridhā'
BODY[SEM=<(Mode(?writing,bodily) & Mode(?sealing,bodily))>] -> PAIR[CASE=nom, NUM=dual, SEM=?writing, SECOND=?sealing]
PAIR[CASE=nom, NUM=dual, SEM=<writing>, SECOND=<sealing>] -> 'lipi-mudre'
SPEECH[SEM=<(Mode(?calculation,verbal) & Mode(?poetry,verbal))>] -> CALCULATION[CASE=nom, NUM=sg, SEM=?calculation] POETRY[CASE=nom, NUM=sg, SEM=?poetry]
CALCULATION[CASE=nom, NUM=sg, SEM=<calculation>] -> 'sa-gaṇanam'
POETRY[CASE=nom, NUM=sg, SEM=<poetry>] -> 'kāvyam'
MIND[SEM=<(Mode(?reckoning,mental))>] -> RECKONING[CASE=nom, NUM=sg, SEM=?reckoning] ORDER[FORM=adverb]
RECKONING[CASE=nom, NUM=sg, SEM=<reckoning>] -> 'saṃkhyā'
ORDER[FORM=adverb] -> 'yathā-kramam'
```

```nltk-dep
'tridhā' -> 'yoga-pravartitam' | 'karma' | 'sa-samutthāpakam' | 'lipi-mudre' | 'kāvyam' | 'saṃkhyā'
'kāvyam' -> 'sa-gaṇanam'
'saṃkhyā' -> 'yathā-kramam'
```

## 5. Translation

### Literal Translation
> Action set in motion by a specific method, together with what gives rise
> to it, is threefold: writing and sealing; calculation and poetry; and
> reckoning, in the corresponding order.

### Bhāṣya-informed study translation

> Action set in motion by a specific method, together with what gives rise to it, is
> threefold: writing and sealing; calculation and poetry; and reckoning, in the
> corresponding order.

## 6. Philosophical Translation

> Action set in motion by a specific method, together with what gives rise to it, is threefold: writing and sealing; calculation and poetry; and reckoning, in the corresponding order.

## 7. Technical Vocabulary

- **`Yoga`** — in this Bhāṣya, a specific means or method
  (`upāyaviśeṣa`) through which an activity is set in motion.
- **`Pravartita`** — set in motion or brought into operation.
- **`Samutthāpaka`** — what gives rise to or initiates the action. The
  verse includes this factor in its description of method-generated
  action.
- **`Kāyakarma`** — bodily action; the Bhāṣya assigns writing and sealing
  to it.
- **`Vākkarma`** — verbal action; the Bhāṣya assigns calculation and
  poetry to it.
- **`Manaskarma`** — mental action; here it is Mind's collecting or
  reckoning of Dharmas.
- **`Gaṇanā` and `saṃkhyā`** — related to counting or number, but not
  interchangeable here: the Bhāṣya classifies `gaṇanā` as verbal action
  and defines `saṃkhyā` as mental collection.
- **`Pañcaskandhasvabhāva`** — “of the nature of the five Bases,” the
  Bhāṣya's characterization of the first four activities.

## 8. Logical Determination

The tempting merger is calculation with reckoning. In the commentary calculation
goes with poetry. Reckoning is the collection of Dharmas by Mind. Compare the
three actions at IV.1.

```nltk-sem
division : SetInMotionBy(action,method) & Includes(action,initiator) & Count(action,three)
body : Mode(writing,bodily) & Mode(sealing,bodily)
speech : Mode(calculation,verbal) & Mode(poetry,verbal)
mind : Mode(reckoning,mental)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SetInMotionBy(action,method) & Includes(action,initiator) & Count(action,three)) & (Mode(writing,bodily) & Mode(sealing,bodily)) & (Mode(calculation,verbal) & Mode(poetry,verbal)) & (Mode(reckoning,mental))

# THEORY mental_collection
# EXPECT mental_collection T
Collects(reckoning,dharmas) & Mode(reckoning,mental)

# THEORY one_mode
# EXPECT one_mode F
exists x.(Mode(calculation,x) & Mode(reckoning,x))
```

```nltk-valuation
action => action_d
method => method_d
initiator => initiator_d
three => three_d
writing => writing_d
bodily => bodily_d
sealing => sealing_d
calculation => calculation_d
verbal => verbal_d
poetry => poetry_d
reckoning => reckoning_d
mental => mental_d
dharmas => dharmas_d
SetInMotionBy => {(action_d,method_d)}
Includes => {(action_d,initiator_d)}
Count => {(action_d,three_d)}
Mode => {(writing_d,bodily_d), (sealing_d,bodily_d), (calculation_d,verbal_d), (poetry_d,verbal_d), (reckoning_d,mental_d)}
Collects => {(reckoning_d,dharmas_d)}
```

## 9. Interpretive Note

**Translation note.** The verse supplies the ordered examples; the
Bhāṣya assigns writing and sealing to bodily action, calculation and
poetry to verbal action, and `saṃkhyā` to mental action, defined as Mind's
collection of Dharmas. The statement that these first four activities
have the nature of the five Bases follows their assignments in the prose.

VAK 4.125 classifies wholesome activity by its developmental orientation:
merit, nirvāṇa, or penetration. VAK 4.126 turns to a different question:
how familiar worldly skills are set in motion and instantiated as action.
The body–speech–mind triad is therefore not a second list of ends or
values; it differentiates the operation through which an activity occurs.

This is why `gaṇanā` and `saṃkhyā` cannot be flattened into the same
dictionary gloss. The Bhāṣya places calculation with speech, then defines
`saṃkhyā` as Mind's act of collecting Dharmas. A number-related practice
changes classification with its operative mode, not merely its topic.

The Bhāṣya calls the first four activities `pañcaskandhasvabhāva`—of the
nature of the five Bases—then separately identifies `saṃkhyā` as mental
action. In the Interpretation, this does not make the Bases Mind itself:
the Base determination concerns the activity's structured content and
frame, while `manaskarma` names the mental operation that collects
Dharmas.

The source span is `[275|01]–[275|06]`. The question at `[275|01]` asks
about the nature of familiar worldly practices; the next passage, beginning
at `[275|07]`, turns to designations for kinds of Dharmas.

**Former Philosophical Translation.**
> A learned activity is not defined only by its product or subject matter.
> It is methodically set in motion, considered together with what brings
> it about, and differentiated according to its mode of action. Writing
> and sealing enact bodily action; calculation and poetry enact verbal
> action; mental reckoning collects Dharmas through Mind. Thus a practice
> that concerns number can belong either to speech or to mind, depending
> on how it is actually performed.

## 10. OWL++ Seed

```text
Class: MethodGeneratedAction
Class: BodilyAction
Class: VerbalAction
Class: MentalAction
Class: Writing
Class: Sealing
Class: Calculation
Class: Poetry
Class: MentalReckoning

Rule: ActivityByMode
  Writing + Sealing -> BodilyAction
  Calculation + Poetry -> VerbalAction
  MentalReckoning -> MentalAction

Definition: MentalReckoning
  MentalAction = MentalCollectionOfDharmas
```
