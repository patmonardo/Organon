# VAK 4.124 — Predominant Results and Brahmā-Merit

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्वर्गाय शीलं प्राधान्यात् विसंयोगाय भावना ।
चतुर्णां ब्राह्मपुण्यत्वं कल्पं स्वर्गेषु मोदनात् ॥ ४.१२४ ॥
```

## 2. Sanskrit (IAST)

```iast
svargāya śīlaṃ prādhānyāt visaṃyogāya bhāvanā /
caturṇāṃ brāhmapuṇyatvaṃ kalpaṃ svargeṣu modanāt // 4.124 //
```

The Bhāṣya makes clear that `prādhānyāt` marks a predominant, not an
exclusive, result. It also records two different accounts of Brahmā-merit's
measure, attributed to the Vaibhāṣikas and former teachers.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `svargāya` | dative singular masculine | for heaven; toward heavenly existence |
| `śīlam` | nominative singular neuter | discipline |
| `prādhānyāt` | ablative singular abstract noun | because of predominance; principally |
| `visaṃyogāya` | dative singular masculine | for disjunction |
| `bhāvanā` | nominative singular feminine | cultivation |
| `caturṇām` | genitive plural | of the four [persons] |
| `brāhmapuṇyatvam` | nominative singular neuter compound | the status of Brahmā-merit |
| `kalpam` | accusative singular masculine | for a kalpa |
| `svargeṣu` | locative plural masculine | in the heavens |
| `modanāt` | ablative singular action noun | because of enjoying or delighting |

The Bhāṣya supplies the predominant-result comparison for giving as well
as discipline and cultivation. It does not identify the four persons in
this unit.

```text
# tokens: svargāya śīlam prādhānyāt visaṃyogāya bhāvanā caturṇām brāhma-puṇyatvam kalpam svargeṣu modanāt
```

## 4. Grammar

Carry *prādhānyāt* across both datives. Each names a principal end. In the second
half *caturṇām* leaves the four persons unnamed, *kalpam* supplies duration and
*modanāt* explains the designation.

```nltk-fcfg
% start S
# tokens: svargāya śīlam prādhānyāt visaṃyogāya bhāvanā caturṇām brāhma-puṇyatvam kalpam svargeṣu modanāt
S[SEM=<(?discipline & ?cultivation & ?measure)>] -> DISCIPLINE[SEM=?discipline] CULTIVATION[SEM=?cultivation] MEASURE[SEM=?measure]
DISCIPLINE[SEM=<(PrincipalEnd(?discipline,?heaven))>] -> END[CASE=dat, NUM=sg, SEM=?heaven] CONDUCT[CASE=nom, NUM=sg, SEM=?discipline] PRIMACY[CASE=abl, NUM=sg]
END[CASE=dat, NUM=sg, SEM=<heaven>] -> 'svargāya'
CONDUCT[CASE=nom, NUM=sg, SEM=<discipline>] -> 'śīlam'
PRIMACY[CASE=abl, NUM=sg] -> 'prādhānyāt'
CULTIVATION[SEM=<(PrincipalEnd(?cultivation,?disjunction))>] -> END[CASE=dat, NUM=sg, SEM=?disjunction] PRACTICE[CASE=nom, NUM=sg, SEM=?cultivation]
END[CASE=dat, NUM=sg, SEM=<disjunction>] -> 'visaṃyogāya'
PRACTICE[CASE=nom, NUM=sg, SEM=<cultivation>] -> 'bhāvanā'
MEASURE[SEM=<(AttributedTo(?brahma_merit,?four) & Measure(?brahma_merit,?delight,?heavens,?kalpa))>] -> PERSONS[CASE=gen, NUM=pl, SEM=?four] NAME[CASE=nom, NUM=sg, SEM=?brahma_merit] SPAN[CASE=acc, NUM=sg, SEM=?kalpa] PLACE[CASE=loc, NUM=pl, SEM=?heavens] REASON[CASE=abl, NUM=sg, SEM=?delight]
PERSONS[CASE=gen, NUM=pl, SEM=<four>] -> 'caturṇām'
NAME[CASE=nom, NUM=sg, SEM=<brahma_merit>] -> 'brāhma-puṇyatvam'
SPAN[CASE=acc, NUM=sg, SEM=<kalpa>] -> 'kalpam'
PLACE[CASE=loc, NUM=pl, SEM=<heavens>] -> 'svargeṣu'
REASON[CASE=abl, NUM=sg, SEM=<delight>] -> 'modanāt'
```

```nltk-dep
'śīlam' -> 'svargāya' | 'prādhānyāt' | 'bhāvanā' | 'brāhma-puṇyatvam'
'bhāvanā' -> 'visaṃyogāya'
'brāhma-puṇyatvam' -> 'caturṇām' | 'kalpam' | 'svargeṣu' | 'modanāt'
```

## 5. Translation

### Literal Translation
> Discipline principally conduces to heaven; cultivation principally
> conduces to disjunction. The merit of the four [persons] is called
> Brahmā-merit because of delighting in heaven for a kalpa.

### Bhāṣya-informed study translation

> Discipline principally conduces to heaven; cultivation principally conduces to
> disjunction. The merit of the four [persons] is called Brahmā-merit because of
> delighting in heaven for a kalpa.

## 6. Philosophical Translation

> Discipline principally conduces to heaven; cultivation principally conduces to disjunction. The merit of the four [persons] is called Brahmā-merit because of delighting in heaven for a kalpa.

## 7. Technical Vocabulary

- **`Prādhānya`** — predominance. It marks a characteristic result without
  excluding other results or cooperation among practices.
- **`Svarga`** — heaven or heavenly existence; the result principally
  associated with discipline in this passage.
- **`Visaṃyoga`** — disjunction; the result principally associated with
  cultivation.
- **`Bhāvanā`** — cultivation, defined in 4.123 through concentrated
  wholesomeness conditioning Consciousness.
- **`Brāhmapuṇya`** — Brahmā-merit, whose measure is disputed in the
  Bhāṣya.
- **Vaibhāṣika account** — links Brahmā-merit with the measure for action
  whose maturation produces the Buddha's marks.
- **Former-teacher account** — defines Brahmā-merit by the amount that
  yields enjoyment in the heavens for a kalpa.

## 8. Logical Determination

Giving also conduces to heaven and discipline also to disjunction. What would be
lost by translating “principally” as “exclusively”? The duration account of
Brahmā-merit belongs to the former teachers.

```nltk-sem
discipline : PrincipalEnd(discipline,heaven)
cultivation : PrincipalEnd(cultivation,disjunction)
measure : AttributedTo(brahma_merit,four) & Measure(brahma_merit,delight,heavens,kalpa)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(PrincipalEnd(discipline,heaven)) & (PrincipalEnd(cultivation,disjunction)) & (AttributedTo(brahma_merit,four) & Measure(brahma_merit,delight,heavens,kalpa))

# THEORY overlap
# EXPECT overlap T
Conduces(giving,heaven) & Conduces(discipline,disjunction)

# THEORY exclusive
# EXPECT exclusive F
all x y.(Conduces(x,y) -> PrincipalEnd(x,y))

# THEORY voices
# EXPECT voices T
Explains(former_teachers,duration) & Explains(vaibhasikas,mark_action)
```

```nltk-valuation
discipline => discipline_d
heaven => heaven_d
cultivation => cultivation_d
disjunction => disjunction_d
brahma_merit => brahma_merit_d
four => four_d
delight => delight_d
heavens => heavens_d
kalpa => kalpa_d
giving => giving_d
former_teachers => former_teachers_d
duration => duration_d
vaibhasikas => vaibhasikas_d
mark_action => mark_action_d
PrincipalEnd => {(discipline_d,heaven_d), (cultivation_d,disjunction_d)}
AttributedTo => {(brahma_merit_d,four_d)}
Measure => {(brahma_merit_d,delight_d,heavens_d,kalpa_d)}
Conduces => {(giving_d,heaven_d), (discipline_d,heaven_d), (discipline_d,disjunction_d), (cultivation_d,disjunction_d)}
Explains => {(former_teachers_d,duration_d), (vaibhasikas_d,mark_action_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya clarifies that giving also conduces to
heaven and discipline also conduces to disjunction. It leaves the four
persons unidentified. The Vaibhāṣikas refer to the measure used for
action whose maturation produces the Buddha's marks. Former teachers
define Brahmā-merit by enjoyment in the heavens for a kalpa, citing the
kalpa-long lifespan of Brahmā's ministers. Another collection transmits
a verse stating this result.

VAK 4.124 completes the discussion of giving, discipline, and cultivation
by describing their predominant results. The Bhāṣya's `prādhānyāt`
prevents a rigid one-practice/one-result scheme: giving may conduce to
heaven, and discipline may conduce to disjunction, though their chief
orientations differ.

The two Brahmā-merit accounts measure exceptional conditioned results in
different ways. A kalpa of heavenly enjoyment is not the same result as
disjunction merely because it is vast in duration. The four persons named
in the cited sūtra remain unidentified in this passage.

The source span is `[274|05]–[274|13]`. The witness has `sutra` at
`[274|07]`, normalized as `sūtra`; `prasavantī` is resolved to
`prasavanti` before a separate `iti`. Its `modata` at `[274|13]` is
regularized as `modate`, supported by the same line in a related Sanskrit
sūtra. The Vaibhāṣika reference points back
to the earlier account of action producing the Buddha's marks; the
measure is not repeated here. The next topic begins with material giving
at `[274|14]`.

**Former Philosophical Translation.**
> The practices are distinguished by what they principally conduce to,
> not by exclusive ownership of a single result. Giving can support
> heavenly existence; discipline chiefly orders action toward it, while
> also supporting disjunction; cultivation principally conduces to
> disjunction. The competing measures of Brahmā-merit remain conditioned
> results, whether framed through a measure associated with the Buddha's
> marks or through a kalpa of heavenly enjoyment. Magnitude and duration
> do not, by themselves, turn a heavenly result into disjunction.

## 10. OWL++ Seed

```text
Class: Giving
Class: Discipline
Class: Cultivation
Class: Heaven
Class: Disjunction
Class: BrahmāMerit
Class: VaibhāṣikaMeasure
Class: FormerTeacherMeasure

Rule: PredominantResults
  Discipline -> principally Heaven
  Cultivation -> principally Disjunction
  Giving -> mayConduceTo Heaven
  Discipline -> mayConduceTo Disjunction

Attribution: BrahmāMeritMeasures
  Vaibhāṣika = MeasureAssociatedWithBuddhaMarks
  FormerTeachers = KalpaOfHeavenlyEnjoyment
```
