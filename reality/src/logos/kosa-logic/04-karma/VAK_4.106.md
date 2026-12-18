# VAK 4.106 — Actions Analogous to Immediate-Result Actions

## 1. Sanskrit (Devanāgarī)

```sanskrit
दूषणं मातुरर्हन्त्या नियतिस्थस्य मारणम् ।
बोधिसत्त्वस्य शैक्षस्य सङ्घायद्वारहारिका ॥ ४.१०६ ॥
```

## 2. Sanskrit (IAST)

```iast
dūṣaṇaṃ mātur arhantyā niyatisthasya māraṇam /
bodhisattvasya śaikṣasya saṃghāyadvārahārikā // 4.106 //
```

The verse lists four acts. Its final compound is compressed and points to
depriving the Saṅgha of a means of subsistence, though the local Bhāṣya
prose is irregular. The commentary supplies the fifth member from the
opening half of 4.107.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dūṣaṇam` | nominative neuter singular action noun | violation; the Bhāṣya specifies sexual misconduct |
| `mātuḥ` | genitive feminine singular | of one's mother |
| `arhantyāḥ` | genitive feminine singular | who is an arhat; qualifies the mother |
| `niyati-sthasya` | genitive masculine singular compound | established in certainty |
| `māraṇam` | nominative neuter singular action noun | killing |
| `bodhisattvasya` | genitive masculine singular | of a bodhisattva |
| `śaikṣasya` | genitive masculine singular | of a trainee |
| `saṃghāyadvārahārikā` | nominative feminine singular compound; internal division uncertain | taking away a source of livelihood from the Saṅgha, provisionally |

The genitives specify the persons involved in the first three acts. The final
expression is difficult to parse in isolation; the Bhāṣya's paraphrase guides
the translation without resolving every detail of the compound.

```text
# tokens: dūṣaṇam mātuḥ arhantyāḥ niyati-sthasya māraṇam bodhisattvasya śaikṣasya saṃghāyadvārahārikā
```

## 4. Grammar

The two feminine genitives qualify one person. Attach *niyati-sthasya* to
*bodhisattvasya* across *māraṇam*, then supply killing again with *śaikṣasya*.
Keep the difficult final compound whole. IV.107 supplies the class name.

```nltk-fcfg
% start S
# tokens: dūṣaṇam mātuḥ arhantyāḥ niyati-sthasya māraṇam bodhisattvasya śaikṣasya saṃghāyadvārahārikā
S[SEM=<(?first & ?pair & ?fourth)>] -> FIRST[SEM=?first] PAIR[SEM=?pair] FOURTH[SEM=?fourth]
FIRST[SEM=<(Act(?violation,?mother) & Status(?mother,?arhat))>] -> ACT[CASE=nom, NUM=sg, SEM=?violation] RELATION[CASE=gen, NUM=sg, SEM=?mother] QUALIFICATION[CASE=gen, NUM=sg, SEM=?arhat]
ACT[CASE=nom, NUM=sg, SEM=<violation>] -> 'dūṣaṇam'
RELATION[CASE=gen, NUM=sg, SEM=<mother>] -> 'mātuḥ'
QUALIFICATION[CASE=gen, NUM=sg, SEM=<arhat>] -> 'arhantyāḥ'
PAIR[SEM=<(Status(?bodhisattva,?certainty) & Act(?killing,?bodhisattva) & Act(?killing,?trainee))>] -> CERTAINTY[CASE=gen, NUM=sg, SEM=?certainty] KILLING[CASE=nom, NUM=sg, SEM=?killing] PERSON[CASE=gen, NUM=sg, SEM=?bodhisattva] TRAINEE[CASE=gen, NUM=sg, SEM=?trainee]
CERTAINTY[CASE=gen, NUM=sg, SEM=<certainty>] -> 'niyati-sthasya'
KILLING[CASE=nom, NUM=sg, SEM=<killing>] -> 'māraṇam'
PERSON[CASE=gen, NUM=sg, SEM=<bodhisattva>] -> 'bodhisattvasya'
TRAINEE[CASE=gen, NUM=sg, SEM=<trainee>] -> 'śaikṣasya'
FOURTH[SEM=<(Act(?deprivation,?community))>] -> LOSS[CASE=nom, NUM=sg, SEM=?deprivation, SECOND=?community]
LOSS[CASE=nom, NUM=sg, SEM=<deprivation>, SECOND=<community>] -> 'saṃghāyadvārahārikā'
```

```nltk-dep
'dūṣaṇam' -> 'mātuḥ' | 'arhantyāḥ' | 'māraṇam' | 'saṃghāyadvārahārikā'
'māraṇam' -> 'niyati-sthasya' | 'bodhisattvasya' | 'śaikṣasya'
```

## 5. Translation

### Literal Translation
> Violation of one's mother when she is an arhat; killing a bodhisattva
> established in certainty; killing a trainee; and taking away the Saṅgha's
> source of livelihood.

### Bhāṣya-informed study translation

> Sexually violating one's mother when she is an arhat; killing a bodhisattva
> established in certainty; killing a trainee; and depriving the Saṅgha of a
> means of subsistence.

## 6. Philosophical Translation

> Violation of one's mother when she is an arhat; killing a bodhisattva established in certainty; killing a trainee; and taking away the Saṅgha's source of livelihood.

## 7. Technical Vocabulary

- **`Ānantarya`** — the immediate-result actions to which this passage
  compares a separate set of five.
- **`Ānantarya-sabhāga`** — sharing a character or analogy with the
  immediate-result actions; the Bhāṣya treats these as a distinct set, not
  as additional members of the original five.
- **`Dūṣaṇa`** — violation; here the Bhāṣya specifies sexual misconduct
  through `abrahmacarya-karaṇa`.
- **`Niyati-stha bodhisattva`** — a bodhisattva established in certainty.
  The verse names this Path-related status but does not explain its stages.
- **`Śaikṣa`** — one who is still in training. The passage locates the
  person within a Path-related category.
- **`Saṃghāyadvārahārikā`** — provisionally, depriving the Saṅgha of a
  source of livelihood. The local prose's `sukhāyadvārikaṃ` is irregular,
  so the precise object remains uncertain.
- **`Stūpa-bhedana`** — destruction of a stūpa, the fifth analogue supplied
  in the next half-verse.

## 8. Logical Determination

The livelihood reading of the fourth expression is provisional. The disagreement
in the commentary concerns when the analogues bear fruit. Distinguish certainty of
the result from certainty of immediate succession.

```nltk-sem
first : Act(violation,mother) & Status(mother,arhat)
pair : Status(bodhisattva,certainty) & Act(killing,bodhisattva) & Act(killing,trainee)
fourth : Act(deprivation,community)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Act(violation,mother) & Status(mother,arhat)) & (Status(bodhisattva,certainty) & Act(killing,bodhisattva) & Act(killing,trainee)) & (Act(deprivation,community))

# THEORY reported_limit
# EXPECT reported_limit T
Certain(main,hell_rebirth) & Admits(others,analogy) & -RequiresImmediate(others)

# THEORY analogy_fixes_time
# EXPECT analogy_fixes_time F
all x.(Admits(x,analogy) -> RequiresImmediate(x))
```

```nltk-valuation
violation => violation_d
mother => mother_d
arhat => arhat_d
bodhisattva => bodhisattva_d
certainty => certainty_d
killing => killing_d
trainee => trainee_d
deprivation => deprivation_d
community => community_d
main => main_d
hell_rebirth => hell_rebirth_d
others => others_d
analogy => analogy_d
Act => {(violation_d,mother_d), (killing_d,bodhisattva_d), (killing_d,trainee_d), (deprivation_d,community_d)}
Status => {(mother_d,arhat_d), (bodhisattva_d,certainty_d)}
Certain => {(main_d,hell_rebirth_d)}
Admits => {(others_d,analogy_d)}
RequiresImmediate => {}
```

## 9. Interpretive Note

**Translation note.** The analogy, the first act's sexual sense, the fifth member, and the
qualification about timing are supplied by the Bhāṣya, not all stated in
this kārikā. The informed translation also included: The Bhāṣya identifies
these as the first four actions analogous to the five immediate-result
actions; destruction of a stūpa, stated in 4.107, is the fifth. It says
that these analogues necessarily lead to a hell rebirth, while reporting
another view that the rebirth need not immediately follow.

The verse does bring Path-determined persons into the account: a bodhisattva
established in certainty and a trainee. This gives the action-classification
a genuine Path and *ārya*-related resonance, especially in the case of
`śaikṣa`; the verse itself does not use the word *ārya*. The Bhāṣya's point
here, however, is the analogy between grave actions and the immediate-result
class, not a doctrine of subsequent births.

This distinction matters alongside 4.105. There *bhavāgra-cetanā* is
identified as greatest for maturation-result among wholesome actions in the
world, with an exceptionally tranquil maturation lasting eighty thousand
kalpas. That statement alone does not say that only certain or “proper”
births follow from *bhavāgra*, nor does it name Tantra. A Yoga or Tantra
account of a Path whose trajectory determines later birth may be a fruitful
Organon extension, but it needs its own textual basis and should not be
silently attributed to these two verses.

The source unit for this verse-pair begins with the question at `[264|22]`
and runs through the prose list at `[265|04]`. It includes the opening half
of 4.107 because the Bhāṣya uses it to complete the five-member set.

**Former Philosophical Translation.**
> A course of action may resemble an established karmic class without
> becoming numerically identical to it. Here the Bhāṣya groups five grave
> acts by ordered analogy with the five immediate-result actions, yet
> preserves a distinction over whether their result must immediately follow.
> Similarity of structure does not erase difference of class or timing.

## 10. OWL++ Seed

```text
Class: StrictImmediateResultAction
Class: ImmediateResultAnalogue
Class: CertainHellRebirth
Class: BodhisattvaEstablishedInCertainty
Class: Trainee
Class: SaṅghaMeansOfSubsistence
Class: StupaDestruction

Rule: AnalogueCorrespondence
  domain = ImmediateResultAnalogue
  cardinality = Five
  correspondsInOrderTo = StrictImmediateResultAction

Rule: AnalogueRebirth
  domain = ImmediateResultAnalogue
  result = CertainHellRebirth

Constraint: CertainHellRebirth != NecessarilyImmediateNextRebirth
```
