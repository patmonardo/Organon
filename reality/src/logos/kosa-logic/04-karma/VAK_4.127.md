# VAK 4.127 — Practice, Rank, and the Unsurpassed

## 1. Sanskrit (Devanāgarī)

```sanskrit
सावद्या निवृता हीनाः क्लिष्टा धर्माः शुभामलाः ।
प्रणीताः संस्कृतशुभाः सेव्या मोक्षस्त्वनुत्तरः ॥ ४.१२७ ॥
```

## 2. Sanskrit (IAST)

```iast
sāvadyā nivṛtā hīnāḥ kliṣṭā dharmāḥ śubhāmalāḥ /
praṇītāḥ saṃskṛtaśubhāḥ sevyāḥ mokṣas tv anuttaraḥ // 4.127 //
```

The Bhāṣya introduces the verse as a set of `paryāya`, alternative
designations for Dharmas. It then moves from evaluation to practice and
ends by distinguishing conditioned cultivation from unsurpassed
liberation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sāvadyāḥ` | nominative plural masculine | faulty; accompanied by fault |
| `nivṛtāḥ` | nominative plural masculine | obscured or covered |
| `hīnāḥ` | nominative plural masculine | inferior |
| `kliṣṭāḥ` | nominative plural masculine | afflicted |
| `dharmāḥ` | nominative plural masculine | Dharmas; determinations |
| `śubhāḥ` | nominative plural masculine | wholesome |
| `amalāḥ` | nominative plural masculine | stainless |
| `praṇītāḥ` | nominative plural masculine | excellent |
| `saṃskṛtaśubhāḥ` | nominative plural masculine compound | conditioned wholesome [Dharmas] |
| `sevyāḥ` | nominative plural masculine gerundive | to be practiced or cultivated |
| `mokṣaḥ` | nominative singular masculine | liberation |
| `tu` | adversative particle | however |
| `anuttaraḥ` | nominative singular masculine | unsurpassed; having nothing higher |

The Bhāṣya glosses `praṇīta` for two classes, wholesome Dharmas and
Dharmas without influx. It separately identifies conditioned wholesome
Dharmas as those to be practiced.

```text
# tokens: sāvadyāḥ nivṛtāḥ hīnāḥ kliṣṭāḥ dharmāḥ śubhāḥ amalāḥ praṇītāḥ saṃskṛta-śubhāḥ sevyāḥ mokṣaḥ tu anuttaraḥ
```

## 4. Grammar

Carry *dharmāḥ* through the plural predicates. The Bhāṣya applies “excellent” to
two classes. Restrict the gerundive *sevyāḥ* to the conditioned wholesome. At
*mokṣaḥ* both subject and predicate turn singular.

```nltk-fcfg
% start S
# tokens: sāvadyāḥ nivṛtāḥ hīnāḥ kliṣṭāḥ dharmāḥ śubhāḥ amalāḥ praṇītāḥ saṃskṛta-śubhāḥ sevyāḥ mokṣaḥ tu anuttaraḥ
S[SEM=<(?afflicted & ?excellence & ?practice & ?liberation)>] -> AFFLICTED[SEM=?afflicted] EXCELLENCE[SEM=?excellence] PRACTICE[SEM=?practice] LIBERATION[SEM=?liberation]
AFFLICTED[SEM=<(Called(?afflicted,?faulty) & Called(?afflicted,?obscured) & Called(?afflicted,?inferior))>] -> FAULTY[CASE=nom, NUM=pl, SEM=?faulty] COVERED[CASE=nom, NUM=pl, SEM=?obscured] LOW[CASE=nom, NUM=pl, SEM=?inferior] SUBJECT[CASE=nom, NUM=pl, SEM=?afflicted] DHARMAS[CASE=nom, NUM=pl]
FAULTY[CASE=nom, NUM=pl, SEM=<faulty>] -> 'sāvadyāḥ'
COVERED[CASE=nom, NUM=pl, SEM=<obscured>] -> 'nivṛtāḥ'
LOW[CASE=nom, NUM=pl, SEM=<inferior>] -> 'hīnāḥ'
SUBJECT[CASE=nom, NUM=pl, SEM=<afflicted>] -> 'kliṣṭāḥ'
DHARMAS[CASE=nom, NUM=pl] -> 'dharmāḥ'
EXCELLENCE[SEM=<(Called(?wholesome,?excellent) & Called(?stainless,?excellent))>] -> GOOD[CASE=nom, NUM=pl, SEM=?wholesome] PURE[CASE=nom, NUM=pl, SEM=?stainless] HIGH[CASE=nom, NUM=pl, SEM=?excellent]
GOOD[CASE=nom, NUM=pl, SEM=<wholesome>] -> 'śubhāḥ'
PURE[CASE=nom, NUM=pl, SEM=<stainless>] -> 'amalāḥ'
HIGH[CASE=nom, NUM=pl, SEM=<excellent>] -> 'praṇītāḥ'
PRACTICE[SEM=<(Called(?conditioned_good,?to_practice))>] -> RESTRICTED[CASE=nom, NUM=pl, SEM=?conditioned_good] GERUNDIVE[CASE=nom, NUM=pl, SEM=?to_practice]
RESTRICTED[CASE=nom, NUM=pl, SEM=<conditioned_good>] -> 'saṃskṛta-śubhāḥ'
GERUNDIVE[CASE=nom, NUM=pl, SEM=<to_practice>] -> 'sevyāḥ'
LIBERATION[SEM=<(Unsurpassed(?liberation))>] -> SUBJECT[CASE=nom, NUM=sg, SEM=?liberation] TURN[FORM=particle] UNSURPASSED[CASE=nom, NUM=sg]
SUBJECT[CASE=nom, NUM=sg, SEM=<liberation>] -> 'mokṣaḥ'
TURN[FORM=particle] -> 'tu'
UNSURPASSED[CASE=nom, NUM=sg] -> 'anuttaraḥ'
```

```nltk-dep
'dharmāḥ' -> 'sāvadyāḥ' | 'nivṛtāḥ' | 'hīnāḥ' | 'kliṣṭāḥ' | 'praṇītāḥ' | 'sevyāḥ' | 'anuttaraḥ'
'praṇītāḥ' -> 'śubhāḥ' | 'amalāḥ'
'sevyāḥ' -> 'saṃskṛta-śubhāḥ'
'anuttaraḥ' -> 'mokṣaḥ' | 'tu'
```

## 5. Translation

### Literal Translation
> Afflicted Dharmas are faulty, obscured, and inferior. Wholesome Dharmas
> and stainless Dharmas are excellent. Conditioned
> wholesome Dharmas are to be cultivated; liberation, however, is
> unsurpassed.

### Bhāṣya-informed study translation

> Afflicted Dharmas are faulty, obscured, and inferior. Wholesome Dharmas and
> stainless Dharmas are excellent. Conditioned wholesome Dharmas are to
> be cultivated; liberation, however, is unsurpassed.

## 6. Philosophical Translation

> Afflicted Dharmas are faulty, obscured, and inferior. Wholesome Dharmas and stainless Dharmas are excellent. Conditioned wholesome Dharmas are to be cultivated; liberation, however, is unsurpassed.

## 7. Technical Vocabulary

- **`Paryāya`** — alternative designation. The Bhāṣya's term signals that
  the verse is organizing descriptions of established Dharma classes,
  not simply adding new entities.
- **`Kliṣṭa`** — afflicted; the Bhāṣya aligns it here with the
  designations faulty, obscured, and inferior.
- **`Nivṛta`** — obscured or covered. Keep it distinct from `nivṛtta`,
  “ceased” or “turned away.”
- **`Praṇīta`** — excellent. The Bhāṣya applies this designation to
  both wholesome Dharmas and Dharmas without influx, following `śubha`
  and `amala`.
- **`Madhya`** — intermediate. The Bhāṣya infers this rank from the
  inferior and the excellent.
- **`Saṃskṛtaśubha`** — conditioned wholesome Dharma; the class specified
  as `sevyā`, to be practiced.
- **`Sevyā`** — to be practiced or cultivated. Here the prescription
  concerns conditioned wholesome Dharmas, not treating the unconditioned
  as a productive cause.
- **`Sottara` / `anuttara`** — having something higher / unsurpassed. The
  Bhāṣya says all other Dharmas have something superior, while liberation
  has none.
- **`Mokṣa` / `nirvāṇa`** — liberation. The Bhāṣya identifies liberation
  with nirvāṇa and describes it as wholesome and permanent.

## 8. Logical Determination

Can the unsurpassed be practiced? The Bhāṣya asks what can be cultivated
repeatedly and yield a fruit. In this model liberation is excellent and
unconditioned. Try extending the gerundive to everything excellent.

```nltk-sem
afflicted : Called(afflicted,faulty) & Called(afflicted,obscured) & Called(afflicted,inferior)
excellence : Called(wholesome,excellent) & Called(stainless,excellent)
practice : Called(conditioned_good,to_practice)
liberation : Unsurpassed(liberation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Called(afflicted,faulty) & Called(afflicted,obscured) & Called(afflicted,inferior)) & (Called(wholesome,excellent) & Called(stainless,excellent)) & (Called(conditioned_good,to_practice)) & (Unsurpassed(liberation))

# THEORY scope
# EXPECT scope T
all x.(Practiced(x) <-> (Conditioned(x) & Wholesome(x)))

# THEORY limit
# EXPECT limit T
Unsurpassed(liberation) & Excellent(liberation) & -Conditioned(liberation) & -Practiced(liberation)

# THEORY excellence_suffices
# EXPECT excellence_suffices F
all x.(Excellent(x) -> Practiced(x))
```

```nltk-valuation
afflicted => afflicted_d
faulty => faulty_d
obscured => obscured_d
inferior => inferior_d
wholesome => wholesome_d
excellent => excellent_d
stainless => stainless_d
conditioned_good => conditioned_good_d
to_practice => to_practice_d
liberation => liberation_d
cultivation => cultivation_d
Called => {(afflicted_d,faulty_d), (afflicted_d,obscured_d), (afflicted_d,inferior_d), (wholesome_d,excellent_d), (stainless_d,excellent_d), (conditioned_good_d,to_practice_d)}
Unsurpassed => {liberation_d}
Excellent => {liberation_d, cultivation_d}
Wholesome => {liberation_d, cultivation_d}
Conditioned => {cultivation_d}
Practiced => {cultivation_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya calls faulty, obscured, and inferior
alternative designations for afflicted Dharmas. It applies “excellent”
to two classes, wholesome Dharmas and Dharmas without influx, and infers
an intermediate rank between inferior and excellent. Conditioned
wholesome Dharmas are to be practiced; the remainder are not. The
unconditioned is not repeatedly cultivated for a further fruit. All
other Dharmas have something higher, while liberation is unsurpassed:
nirvāṇa is superior because it is
wholesome and permanent.

VAK 4.127 closes the chapter by joining three questions: how Dharmas are
evaluated, which conditioned Dharmas are to be practiced, and what stands
unsurpassed. The opening `paryāya` keeps the first movement relational:
the verse supplies alternative designations for classes already under
discussion. The Bhāṣya then infers an intermediate rank, gives a
practice-directive for conditioned wholesome Dharmas, and marks the
limit of that practice in liberation.

This is the systematic point behind the chapter's final turn. In 4.124,
merit has measures and conditioned results; in 4.125, wholesome activity
has distinct developmental orientations; in 4.126, worldly skills are
classified by their mode of action. Here these analyses are placed under
a practical limit: conditioned wholesome means are to be cultivated, but
liberation is not another product in the same causal series.

That limit gives force to the user's “No Merit” provocation without
misquoting this passage. The Bhāṣya does not deny merit or the practice of
conditioned wholesome activity; it denies that cultivation is the
unconditioned end itself. The Bodhidharma “no merit” story can be read as
a later challenge to treating merit as ultimate spiritual currency, not
as the Kośa's own wording or a denial of its causal distinctions.

Within the user's Brahman Chakra reading, `anuttara` can mark the horizon
of Infinite Satya-Jñāna beyond any finite measure of merit. That is an
Organon interpretation, not the lexical meaning of `mokṣa` or a term
attributed to Vasubandhu. The source's own statement is that liberation
is unsurpassed and that nirvāṇa is wholesome and permanent. The chapter's
`brāhmapuṇya` in 4.124 names Brahmā-merit; it should not be confused with
the project-level Brahman Chakra.

The verse and Bhāṣya occupy `[275|07]–[275|19]`. The witness's
`karmanirddeśo` in the colophon is normalized as `karmanirdeśo` in the
paired transcription. The colophon at `[275|20–21]` closes the fourth
Kośa chapter, the Karmanirdeśa; the fifth chapter begins immediately
afterward.

**Former Philosophical Translation.**
> Affliction marks a defective and obscured mode of determination.
> Conditioned wholesome activity is to be practiced because it has a
> causal role; yet that practice is not self-justifying, and its
> refinement is not the unsurpassed end. The unconditioned is not another
> habituated cause to be manufactured for a further fruit. Liberation is
> unsurpassed—not a larger unit of merit, but the end that no other Dharma
> surpasses.

## 10. OWL++ Seed

```text
Class: AfflictedDharma
Class: WholesomeDharma
Class: WithoutInfluxDharma
Class: IntermediateDharma
Class: ConditionedWholesomeDharma
Class: UnconditionedDharma
Class: Liberation

Attribution: Bhāṣya
  AfflictedDharma -> Faulty + Obscured + Inferior
  WholesomeDharma -> Excellent
  WithoutInfluxDharma -> Excellent
  IntermediateDharma -> BetweenInferiorAndExcellent
  ConditionedWholesomeDharma -> ToBePracticed
  OtherDharmas -> HaveSomethingHigher
  Liberation -> Unsurpassed + Wholesome + Permanent
```
