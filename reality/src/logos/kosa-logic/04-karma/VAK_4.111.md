# VAK 4.111 — Completion of Giving, Patience, and Discipline

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वत्र सर्वं ददतः कारुण्याद्दानपूरणम् ।
अङ्गच्छेदेऽप्यकोपात्तु रागिणः क्षान्तिशीलयोः ॥ ४.१११ ॥
```

## 2. Sanskrit (IAST)

```iast
sarvatra sarvaṃ dadataḥ kāruṇyād dānapūraṇam /
aṅgacchede 'py akopāt tu rāgiṇaḥ kṣāntiśīlayoḥ // 4.111 //
```

The verse gives two completion-conditions: compassion-governed giving,
and non-arising anger under extreme bodily injury. The Bhāṣya says the
second condition completes both patience and discipline, even while
passion remains.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarvatra` | indeclinable adverb | everywhere, in every relevant case |
| `sarvam` | accusative neuter singular | everything given |
| `dadataḥ` | genitive masculine singular present participle of `√dā` | of one who gives |
| `kāruṇyāt` | ablative neuter singular | from compassion |
| `dāna-pūraṇam` | nominative neuter singular compound | completion of giving |
| `aṅga-cchede` | locative masculine singular compound | when bodily parts are being cut |
| `api` | concessive particle | even |
| `akopāt` | ablative singular | because no anger arises |
| `tu` | contrastive particle | but, and |
| `rāgiṇaḥ` | genitive masculine singular | of one still possessing passion |
| `kṣānti-śīlayoḥ` | genitive feminine dual | of patience and discipline |

The Bhāṣya expands `sarvam` as giving everything to everyone, from eye to
marrow, and clarifies that the giver seeks no exceptional advancement.

```text
# tokens: sarvatra sarvam dadataḥ kāruṇyāt dāna-pūraṇam aṅga-cchede api akopāt tu rāgiṇaḥ kṣānti-śīlayoḥ
```

## 4. Grammar

The two ablatives answer why each perfection is complete. *Dadataḥ* names the
giver, *rāgiṇaḥ* the person still subject to passion. Carry *pūraṇam* over to the
final genitive dual.

```nltk-fcfg
% start S
# tokens: sarvatra sarvam dadataḥ kāruṇyāt dāna-pūraṇam aṅga-cchede api akopāt tu rāgiṇaḥ kṣānti-śīlayoḥ
S[SEM=<(?giving & ?pair)>] -> GIVING[SEM=?giving] PAIR[SEM=?pair]
GIVING[SEM=<(Scope(?giving,?everywhere,?everything) & CompletedThrough(?giving,?compassion))>] -> RANGE[FORM=adverb, SEM=?everywhere] OBJECT[CASE=acc, NUM=sg, SEM=?everything] GIVER[CASE=gen, NUM=sg] GROUND[CASE=abl, NUM=sg, SEM=?compassion] COMPLETION[CASE=nom, NUM=sg, SEM=?giving]
RANGE[FORM=adverb, SEM=<everywhere>] -> 'sarvatra'
OBJECT[CASE=acc, NUM=sg, SEM=<everything>] -> 'sarvam'
GIVER[CASE=gen, NUM=sg] -> 'dadataḥ'
GROUND[CASE=abl, NUM=sg, SEM=<compassion>] -> 'kāruṇyāt'
COMPLETION[CASE=nom, NUM=sg, SEM=<giving>] -> 'dāna-pūraṇam'
PAIR[SEM=<(TestedAt(?passion_present,?injury) & CompletedThrough(?patience,?nonanger) & CompletedThrough(?discipline,?nonanger))>] -> OCCASION[CASE=loc, NUM=sg, SEM=?injury] EVEN[FORM=particle] REASON[CASE=abl, NUM=sg, SEM=?nonanger] TURN[FORM=particle] PERSON[CASE=gen, NUM=sg, SEM=?passion_present] PERFECTIONS[CASE=gen, NUM=dual, SEM=?patience, SECOND=?discipline]
OCCASION[CASE=loc, NUM=sg, SEM=<injury>] -> 'aṅga-cchede'
EVEN[FORM=particle] -> 'api'
REASON[CASE=abl, NUM=sg, SEM=<nonanger>] -> 'akopāt'
TURN[FORM=particle] -> 'tu'
PERSON[CASE=gen, NUM=sg, SEM=<passion_present>] -> 'rāgiṇaḥ'
PERFECTIONS[CASE=gen, NUM=dual, SEM=<patience>, SECOND=<discipline>] -> 'kṣānti-śīlayoḥ'
```

```nltk-dep
'dāna-pūraṇam' -> 'sarvatra' | 'sarvam' | 'dadataḥ' | 'kāruṇyāt' | 'akopāt'
'akopāt' -> 'aṅga-cchede' | 'api' | 'tu' | 'rāgiṇaḥ' | 'kṣānti-śīlayoḥ'
```

## 5. Translation

### Literal Translation
> Giving is complete for one who gives everything everywhere from
> compassion. Patience and discipline are complete for one still
> possessing passion who does not become angry even when bodily parts
> are being cut.

### Bhāṣya-informed study translation

> Giving is complete for one who gives everything everywhere from compassion.
> Patience and discipline are complete for one still possessing passion who does not
> become angry even when bodily parts are being cut.

## 6. Philosophical Translation

> Giving is complete for one who gives everything everywhere from compassion. Patience and discipline are complete for one still possessing passion who does not become angry even when bodily parts are being cut.

## 7. Technical Vocabulary

- **`Dāna-pūraṇa`** — completion of giving. The Bhāṣya expands the
  recipients to everyone and the gift to everything.
- **`Kāruṇya`** — compassion, the stated ground of giving.
- **`Abhyudaya-viśeṣa`** — exceptional advancement or prosperity sought
  for oneself; the Bhāṣya says this is not the giver's aim.
- **`Aṅga-ccheda`** — cutting of bodily parts, the extreme situation in
  which non-anger is tested.
- **`Akopa`** — absence of anger; the Bhāṣya intensifies this as not
  becoming angry in the slightest.
- **`Rāgin` / `avītarāga`** — still possessing passion; the Bhāṣya
  explicitly says the person is not yet free from passion.
- **`Kṣānti`** — patience; paired with discipline as complete through
  non-arising anger in this passage.
- **`Śīla`** — discipline; the Bhāṣya says its perfection is complete
  together with patience under the same condition.

## 8. Logical Determination

Read *rāgiṇaḥ* with the second case. The test for patience is precisely a case
where anger fails to arise in someone still subject to passion. Requiring prior
freedom from passion would lose the example.

```nltk-sem
giving : Scope(giving,everywhere,everything) & CompletedThrough(giving,compassion)
pair : TestedAt(passion_present,injury) & CompletedThrough(patience,nonanger) & CompletedThrough(discipline,nonanger)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Scope(giving,everywhere,everything) & CompletedThrough(giving,compassion)) & (TestedAt(passion_present,injury) & CompletedThrough(patience,nonanger) & CompletedThrough(discipline,nonanger))

# THEORY hard_case
# EXPECT hard_case T
HasPassion(practitioner) & Patient(practitioner) & -Angry(practitioner)

# THEORY prior_freedom
# EXPECT prior_freedom F
all x.(Patient(x) -> -HasPassion(x))
```

```nltk-valuation
giving => giving_d
everywhere => everywhere_d
everything => everything_d
compassion => compassion_d
passion_present => passion_present_d
injury => injury_d
patience => patience_d
nonanger => nonanger_d
discipline => discipline_d
practitioner => practitioner_d
Scope => {(giving_d,everywhere_d,everything_d)}
CompletedThrough => {(giving_d,compassion_d), (patience_d,nonanger_d), (discipline_d,nonanger_d)}
TestedAt => {(passion_present_d,injury_d)}
HasPassion => {practitioner_d}
Patient => {practitioner_d}
Angry => {}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya specifies giving everything to everyone,
extending from the eye to the marrow, without seeking exceptional personal
advancement. It explains that, although passion has not yet been abandoned,
not even the slightest anger arises during the bodily injury. The verse's
dual `kṣāntiśīlayoḥ` names both perfections under this single condition.

The verse specifies compassion as the ground of giving and non-anger as
the decisive condition shared by patience and discipline. It does not
name *cetanā* here; the motive is expressed through compassion and the
absence of a desire for special advancement. These terms should not be
silently collapsed into a technical identity.

The bodily giving and injury examples belong to the source's account. The study covers
`[267|03]–[267|09]`; 4.112 begins at `[267|10]` with the perfection of
vigor.

**Former Philosophical Translation.**
> Giving reaches completion when its whole field and extent are governed
> by compassion rather than the giver's pursuit of special advancement.
> Patience and discipline reach completion under a different test: even
> though passion has not been entirely abandoned, the specified injury
> does not produce anger. The Bhāṣya thus distinguishes completion of
> these practical courses from the claim that every passion has already
> ceased.

## 10. OWL++ Seed

```text
Class: GivingPerfection
Class: PatiencePerfection
Class: DisciplinePerfection
Class: Compassion
Class: ExceptionalPersonalAdvancement
Class: RemainingPassion
Class: BodilyInjury
Class: NonArisingAnger

Rule: CompleteGiving
  action = GivesEverythingToEveryone
  ground = Compassion
  excludesAim = ExceptionalPersonalAdvancement

Rule: CompletePatienceAndDiscipline
  condition = BodilyInjury
  anger = NonArisingAnger
  allows = RemainingPassion
  result = PatiencePerfection + DisciplinePerfection
```
