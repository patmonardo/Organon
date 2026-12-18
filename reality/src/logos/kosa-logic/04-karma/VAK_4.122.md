# VAK 4.122 — Misconduct, Abstention, and Purified Discipline

## 1. Sanskrit (Devanāgarī)

```sanskrit
दौःशील्यमशुभं रूपं शीलं तद्विरतिर्द्विधा ।
प्रतिक्षिप्ताच्च बुद्धेन विशुद्धं तु चतुर्गुणम् ॥ ४.१२२ ॥
```

## 2. Sanskrit (IAST)

```iast
dauḥśīlyam aśubhaṃ rūpaṃ śīlaṃ tadviratir dvidhā /
pratikṣiptāc ca buddhena viśuddhaṃ tu caturguṇam // 4.122 //
```

The Bhāṣya reads the two modes of abstention as `vijñapti` and
`avijñapti`, then explains the four qualities of purified discipline by
quoting 4.123a.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dauḥśīlyam` | nominative singular neuter | misconduct |
| `aśubham` | nominative singular neuter adjective | unwholesome |
| `rūpam` | nominative singular neuter | Form |
| `śīlam` | nominative singular neuter | discipline |
| `tadviratiḥ` | nominative singular feminine compound | abstention from that misconduct |
| `dvidhā` | indeclinable | in two modes |
| `pratikṣiptāt` | ablative singular past passive participle | from what has been prohibited |
| `ca` | indeclinable conjunction | and; also |
| `buddhena` | instrumental singular masculine | by the Buddha |
| `viśuddham` | nominative singular neuter | purified |
| `tu` | contrastive particle | however |
| `caturguṇam` | nominative singular neuter compound | having four qualities |

The Bhāṣya specifies the two modes as `vijñapti` and `avijñapti`.
It extends the object of abstention beyond misconduct by nature to
conduct prohibited for one who has undertaken the training.

```text
# tokens: dauḥśīlyam aśubham rūpam śīlam tad-viratiḥ dvidhā pratikṣiptāt ca buddhena viśuddham tu caturguṇam
```

## 4. Grammar

Resolve *tad* from the first equation. *Dvidhā* counts the modes of abstention.
The ablative *pratikṣiptāt* adds an object of abstention and *buddhena* names who
prohibited it. Save the final four qualities for IV.123.

```nltk-fcfg
% start S
# tokens: dauḥśīlyam aśubham rūpam śīlam tad-viratiḥ dvidhā pratikṣiptāt ca buddhena viśuddham tu caturguṇam
S[SEM=<(?misconduct & ?modes & ?prohibition & ?purity)>] -> MISCONDUCT[SEM=?misconduct, MISCONDUCT=?ref_misconduct] MODES[SEM=?modes, MISCONDUCT=?ref_misconduct, DISCIPLINE=?ref_discipline] PROHIBITION[SEM=?prohibition, DISCIPLINE=?ref_discipline] PURITY[SEM=?purity]
MISCONDUCT[SEM=<(Class(?misconduct,?unwholesome,?form))>, MISCONDUCT=?misconduct] -> SUBJECT[CASE=nom, NUM=sg, SEM=?misconduct] QUALITY[CASE=nom, NUM=sg, SEM=?unwholesome] FORMTERM[CASE=nom, NUM=sg, SEM=?form]
SUBJECT[CASE=nom, NUM=sg, SEM=<misconduct>] -> 'dauḥśīlyam'
QUALITY[CASE=nom, NUM=sg, SEM=<unwholesome>] -> 'aśubham'
FORMTERM[CASE=nom, NUM=sg, SEM=<form>] -> 'rūpam'
MODES[SEM=<(RefrainsFrom(?discipline,?misconduct) & Mode(?discipline,?disclosure) & Mode(?discipline,?continuity))>, MISCONDUCT=?misconduct, DISCIPLINE=?discipline] -> DISCIPLINE[CASE=nom, NUM=sg, SEM=?discipline] ABSTENTION[CASE=nom, NUM=sg, SEM=?misconduct] TWO[FORM=adverb, SEM=?disclosure, SECOND=?continuity]
DISCIPLINE[CASE=nom, NUM=sg, SEM=<discipline>] -> 'śīlam'
ABSTENTION[CASE=nom, NUM=sg, SEM=<misconduct>] -> 'tad-viratiḥ'
TWO[FORM=adverb, SEM=<disclosure>, SECOND=<continuity>] -> 'dvidhā'
PROHIBITION[SEM=<(RefrainsFrom(?discipline,?prohibited) & ProhibitedBy(?prohibited,?buddha))>, DISCIPLINE=?discipline] -> PROHIBITED[CASE=abl, NUM=sg, SEM=?prohibited] ALSO[FORM=particle] AGENT[CASE=ins, NUM=sg, SEM=?buddha]
PROHIBITED[CASE=abl, NUM=sg, SEM=<prohibited>] -> 'pratikṣiptāt'
ALSO[FORM=particle] -> 'ca'
AGENT[CASE=ins, NUM=sg, SEM=<buddha>] -> 'buddhena'
PURITY[SEM=<(Qualities(?purified,?four))>] -> PURE[CASE=nom, NUM=sg, SEM=?purified] TURN[FORM=particle] FOUR[CASE=nom, NUM=sg, SEM=?four]
PURE[CASE=nom, NUM=sg, SEM=<purified>] -> 'viśuddham'
TURN[FORM=particle] -> 'tu'
FOUR[CASE=nom, NUM=sg, SEM=<four>] -> 'caturguṇam'
```

```nltk-dep
'rūpam' -> 'dauḥśīlyam' | 'aśubham' | 'tad-viratiḥ' | 'pratikṣiptāt' | 'caturguṇam'
'tad-viratiḥ' -> 'śīlam' | 'dvidhā'
'pratikṣiptāt' -> 'ca' | 'buddhena'
'caturguṇam' -> 'viśuddham' | 'tu'
```

## 5. Translation

### Literal Translation
> Misconduct is unwholesome Form; discipline is abstention from it in two
> modes, and also abstention from what the Buddha has prohibited. Purified
> discipline, however, has four qualities.

### Bhāṣya-informed study translation

> Misconduct is unwholesome Form; discipline is abstention from it in two modes:
> disclosure (*vijñapti*), through which one refrains, and non-disclosing continuity
> (*avijñapti*), which is that abstention. Discipline also abstains from what the
> Buddha has prohibited; purified discipline has four qualities.

## 6. Philosophical Translation

> Misconduct is unwholesome Form; discipline is abstention from it in two modes, and also abstention from what the Buddha has prohibited. Purified discipline, however, has four qualities.

## 7. Technical Vocabulary

- **`Dauḥśīlya`** — misconduct, identified as unwholesome Form.
- **`Śīla`** — discipline, defined here as abstention.
- **`Virati`** — abstention or restraint; in this passage it has two
  modes.
- **`Vijñapti`** — disclosure; here, the mode through
  which abstention is enacted.
- **`Avijñapti`** — non-disclosing continuity; the Bhāṣya identifies
  this with the abstention itself. Keep it distinct from `vijñapti`.
- **`Prakṛtyā dauḥśīlya`** — misconduct by nature, distinguished from
  a rule made binding through an undertaken training.
- **`Buddhena pratikṣipta`** — prohibited by the Buddha; the example is
  eating at an improper time.
- **`Samāttaśikṣa`** — one who has undertaken the training; violation
  makes the prohibited conduct misconduct for that person.
- **`Smṛtyupasthāna`** — establishment of mindfulness, named as support
  for purified discipline through its relation to the counteragent.
- **`Anāsravaśīla`** — discipline without influx, named among another
  teacher's four kinds of discipline.
- **`Nirvāṇapariṇāmita`** — directed toward nirvāṇa.

## 8. Logical Determination

Eating at an improper time supplies the example. The undertaking of training
matters for the classification. The disclosure is how one refrains. The
non-disclosing continuity is the abstention itself.

```nltk-sem
misconduct : Class(misconduct,unwholesome,form)
modes : RefrainsFrom(discipline,misconduct) & Mode(discipline,disclosure) & Mode(discipline,continuity)
prohibition : RefrainsFrom(discipline,prohibited) & ProhibitedBy(prohibited,buddha)
purity : Qualities(purified,four)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Class(misconduct,unwholesome,form)) & (RefrainsFrom(discipline,misconduct) & Mode(discipline,disclosure) & Mode(discipline,continuity)) & (RefrainsFrom(discipline,prohibited) & ProhibitedBy(prohibited,buddha)) & (Qualities(purified,four))

# THEORY training
# EXPECT training T
Prohibited(untimely_meal) & Breach(trainee,untimely_meal)

# THEORY intrinsic
# EXPECT intrinsic F
all x.(Prohibited(x) -> IntrinsicallyWrong(x))
```

```nltk-valuation
misconduct => misconduct_d
unwholesome => unwholesome_d
form => form_d
discipline => discipline_d
disclosure => disclosure_d
continuity => continuity_d
prohibited => prohibited_d
buddha => buddha_d
purified => purified_d
four => four_d
untimely_meal => untimely_meal_d
trainee => trainee_d
Class => {(misconduct_d,unwholesome_d,form_d)}
RefrainsFrom => {(discipline_d,misconduct_d), (discipline_d,prohibited_d)}
Mode => {(discipline_d,disclosure_d), (discipline_d,continuity_d)}
ProhibitedBy => {(prohibited_d,buddha_d)}
Qualities => {(purified_d,four_d)}
Prohibited => {untimely_meal_d}
Breach => {(trainee_d,untimely_meal_d)}
IntrinsicallyWrong => {}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains the two modes as disclosure,
through which one refrains, and non-disclosing continuity, which is the
abstention itself. The same twofold abstention applies to conduct
prohibited by the Buddha, such as eating at an improper time, even if
that conduct is not misconduct by nature. For one who has undertaken
the training, violation becomes misconduct. The Bhāṣya then closes its
brief account of discipline and explains the four qualities of purified
discipline through the quoted first half of 4.123.

The Bhāṣya closes the giving-based basis of meritorious action and turns
to discipline. It treats abstention as an action-form with a manifest
mode and a non-disclosing continuity; it does not reduce discipline to
an empty gap in behavior. At the same time, `avijñapti` remains distinct
from `vijñapti`, as required by the Dhātu dyad, rather than becoming a
second name for the same disclosure.

The distinction between misconduct by nature and a prohibited training
rule also matters: the same behavior can have different status depending
on whether the agent has undertaken that training. The later alternatives
are attributed to other teachers, not silently combined with the
Bhāṣya's four qualities of purified discipline.

The source span is `[273|02]–[273|22]`. It includes the Bhāṣya's
quotation of 4.123a, which supplies the four qualities. The witness has
`dauḥśītlama`, `dauḥśīlayaṃ`, `tamāsena`, `dauḥśītyena`, and
`nirvāṇapariṇāmitavāt`; the readable
forms in the paired study are local normalizations. The next study
continues with the second half of 4.123 at `[273|23]`.

**Former Philosophical Translation.**
> Discipline is not mere non-occurrence. It is an abstention with two
> distinguishable determinations: its disclosure and the
> non-disclosing continuity that is the abstention itself. Its scope also
> depends on the training undertaken: some conduct is unwholesome by
> nature, while other conduct becomes misconduct through violating a
> received prohibition. Purified discipline further requires freedom
> from misconduct and its causes, support from its counteragent, and
> orientation toward nirvāṇa.

## 10. OWL++ Seed

```text
Class: Misconduct
Class: UnwholesomeForm
Class: Discipline
Class: Abstention
Class: Vijñapti
Class: Avijñapti
Class: PurifiedDiscipline
Class: UndertakenTraining

Rule: TwoModesOfAbstention
  Abstention -> Vijñapti
  Abstention -> Avijñapti

Rule: TrainingProhibition
  UndertakenTraining + ViolationOfBuddhaProhibition -> Misconduct

Attribution: PurifiedDisciplineFourQualities
  source = BhāṣyaExplanationOf4.123a
```
