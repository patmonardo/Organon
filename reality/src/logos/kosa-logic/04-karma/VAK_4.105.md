# VAK_4.105 — Greatest Culpability and Greatest Fruit

## 1. Sanskrit (Devanāgarī)

```sanskrit
सङ्घभेदे मृषावादो महावद्यतमो मतः ।
भवाग्रचेतना लोके महाफलतमा शुभे ॥ ४.१०५ ॥
```

## 2. Sanskrit (IAST)

```iast
saṃghabhede mṛṣāvādo mahāvadyatamo mataḥ /
bhavāgracetanā loke mahāphalatamā śubhe // 4.105 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `saṃgha-bhede` | locative masculine singular | in the context of Saṅgha division |
| `mṛṣā-vādaḥ` | nominative masculine singular | false speech that occasions the division |
| `mahā-avadya-tamaḥ` | nominative masculine singular superlative | the most culpable |
| `mataḥ` | nominative masculine singular past passive participle of `√man` | is regarded |
| `bhava-agra-cetanā` | nominative feminine singular compound | volition at the summit of becoming |
| `loke` | locative masculine singular | within the world |
| `mahā-phala-tamā` | nominative feminine singular superlative | greatest in fruit |
| `śubhe` | locative neuter singular | among wholesome actions |

The two superlatives have different comparison classes. The Bhāṣya
specifies the first as a comparison among immediate-result actions and
the second as a comparison of maturation-result among wholesome actions
within the world.

```text
# tokens: saṃgha-bhede mṛṣā-vādaḥ mahā-avadya-tamaḥ mataḥ bhava-agra-cetanā loke mahā-phala-tamā śubhe
```

## 4. Grammar

The two superlatives agree with different subjects. The masculine one ranks false
speech on the occasion of division. The feminine one ranks volition. Read *loke*
and *śubhe* before deciding what “greatest” means.

```nltk-fcfg
% start S
# tokens: saṃgha-bhede mṛṣā-vādaḥ mahā-avadya-tamaḥ mataḥ bhava-agra-cetanā loke mahā-phala-tamā śubhe
S[SEM=<(?fault & ?fruit)>] -> FAULT[SEM=?fault] FRUIT[SEM=?fruit]
FAULT[SEM=<(MostCulpable(immediate,?false_speech,?division))>] -> OCCASION[CASE=loc, NUM=sg, SEM=?division] ACT[CASE=nom, NUM=sg, SEM=?false_speech] HIGHEST[CASE=nom, NUM=sg] HELD[CASE=nom, NUM=sg]
OCCASION[CASE=loc, NUM=sg, SEM=<division>] -> 'saṃgha-bhede'
ACT[CASE=nom, NUM=sg, SEM=<false_speech>] -> 'mṛṣā-vādaḥ'
HIGHEST[CASE=nom, NUM=sg] -> 'mahā-avadya-tamaḥ'
HELD[CASE=nom, NUM=sg] -> 'mataḥ'
FRUIT[SEM=<(Greatest(?summit,?worldly,?wholesome))>] -> VOLITION[CASE=nom, NUM=sg, SEM=?summit] WORLD[CASE=loc, NUM=sg, SEM=?worldly] GREATEST[CASE=nom, NUM=sg] GOOD[CASE=loc, NUM=sg, SEM=?wholesome]
VOLITION[CASE=nom, NUM=sg, SEM=<summit>] -> 'bhava-agra-cetanā'
WORLD[CASE=loc, NUM=sg, SEM=<worldly>] -> 'loke'
GREATEST[CASE=nom, NUM=sg] -> 'mahā-phala-tamā'
GOOD[CASE=loc, NUM=sg, SEM=<wholesome>] -> 'śubhe'
```

```nltk-dep
'mahā-avadya-tamaḥ' -> 'saṃgha-bhede' | 'mṛṣā-vādaḥ' | 'mataḥ' | 'mahā-phala-tamā'
'mahā-phala-tamā' -> 'bhava-agra-cetanā' | 'loke' | 'śubhe'
```

## 5. Translation

### Literal Translation
> In Saṅgha division, false speech is regarded as the most culpable.
> Among wholesome actions in the world, volition at the summit of becoming
> has the greatest fruit.

### Bhāṣya-informed study translation

> Among *ānantarya* actions, the false speech that divides the Saṅgha is held
> most culpable. Among wholesome actions in the world, volition at the summit
> of becoming has the greatest maturation-result.

## 6. Philosophical Translation

> In Saṅgha division, false speech is regarded as the most culpable. Among wholesome actions in the world, volition at the summit of becoming has the greatest fruit.

## 7. Technical Vocabulary

- **`Mṛṣāvāda`** — false speech; here the speech occasioning Saṅgha
  division.
- **`Manodaṇḍa`** — mental rod; the Bhāṣya cites its ranking among the
  three rods, then resolves it by restricting the comparison to the three
  actions.
- **`Mahā-avadya`** — great culpability. The Bhāṣya specifies the
  comparison class before applying the superlative.
- **`Cetanā`** — volition. The verse names it directly in
  `bhavāgra-cetanā`; the Bhāṣya also names
  `vajropama-samādhi-cetanā`.
- **`Bhavāgra`** — the summit of becoming, still within the world named
  by `loke`.
- **`Vipāka-phala`** — maturation-result. This is the axis on which
  `bhavāgra-cetanā` is greatest.
- **`Visaṃyoga-phala`** — disconnection-result. This is the separate
  axis on which volition of diamond-like concentration is greatest.
- **`Āsrava-kṣaya`** — exhaustion of Influx, listed among the practices
  obstructed by Saṅgha division.
- **`Vajropama-samādhi-cetanā`** — volition of diamond-like
  concentration; its fruit is the exhaustion of all fetters.

## 8. Logical Determination

Hold the question “Which volition has the greatest result?” fixed. The answer
changes when the Bhāṣya turns from maturation to disconnection, the exhaustion of
fetters.

```nltk-sem
fault : MostCulpable(immediate,false_speech,division)
fruit : Greatest(summit,worldly,wholesome)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MostCulpable(immediate,false_speech,division)) & (Greatest(summit,worldly,wholesome))

# THEORY distinct_results
# EXPECT distinct_results T
Highest(maturation,summit) & Highest(disconnection,diamond)

# THEORY one_ranking
# EXPECT one_ranking F
exists x.(Highest(maturation,x) & Highest(disconnection,x))
```

```nltk-valuation
immediate => immediate_d
false_speech => false_speech_d
division => division_d
summit => summit_d
worldly => worldly_d
wholesome => wholesome_d
maturation => maturation_d
disconnection => disconnection_d
diamond => diamond_d
MostCulpable => {(immediate_d,false_speech_d,division_d)}
Greatest => {(summit_d,worldly_d,wholesome_d)}
Highest => {(maturation_d,summit_d), (disconnection_d,diamond_d)}
```

## 9. Interpretive Note

**Translation note.** The grounds for ranking Saṅgha-dividing false speech, the effects of
division on communal practice, and the distinction between maturation-
and disconnection-result are explained by the Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Among the immediate-result actions, false speech producing Saṅgha division is regarded as the most culpable. Among wholesome actions in the world, volition at the summit of becoming is greatest with respect to maturation-result. Its maturation is exceptionally tranquil and endures for eighty thousand kalpas. With respect to disconnection-result, however, volition of diamond-like concentration is greatest because its fruit is the exhaustion of all fetters.

This verse puts *cetanā* at the center of its second comparison. It
distinguishes the greatest wholesome volition **within the world** from
the volition whose fruit is disconnection from all fetters. The first
has an exceptionally tranquil maturation lasting eighty thousand
kalpas; the second is measured by the exhaustion of fetters. They are
not competing claims on one scale.

This gives a precise boundary for the wider Yoga Vidya discussion: the
Kośa can rank worldly maturation without making it the measure of
liberative action. The verse calls *bhavāgra-cetanā* wholesome in the
world; it does not identify that worldly maximum with the distinct
disconnection-result of diamond-like concentration.

The source unit runs from the question at `[264|03]` through the
explanation of `loke` at `[264|21]`. It stops before the next question,
on whether only immediate-result actions necessarily lead to rebirth in
hell, at `[264|22]`.

**Former Philosophical Translation.**
> “Greatest” is relative to what is being compared and to the kind of
> result being measured. Volition at the summit of becoming has the
> greatest maturation-result within wholesome action in the world; it is
> not thereby the greatest with respect to liberation. The volition of
> diamond-like concentration is greatest on the distinct axis of
> disconnection-result.

## 10. OWL++ Seed

```text
Class: ImmediateResultAction
Class: SaṅghaDividingFalseSpeech
Class: WholesomeActionInTheWorld
Class: BhavāgraVolition
Class: VajropamaSamādhiVolition
Class: MaturationResult
Class: DisconnectionResult
Class: InfluxExhaustion

Rule: GreatestCulpability
  comparisonClass = ImmediateResultAction
  maximum = SaṅghaDividingFalseSpeech

Rule: GreatestWorldlyMaturation
  comparisonClass = WholesomeActionInTheWorld
  maximum = BhavāgraVolition
  resultKind = MaturationResult
  duration = EightyThousandKalpas

Rule: GreatestDisconnectionResult
  comparisonClass = ActionsComparedByDisconnectionResult
  maximum = VajropamaSamādhiVolition
  result = ExhaustionOfAllFetters

Constraint: MaturationResult != DisconnectionResult
```
