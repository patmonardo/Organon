# VAK_4.97 — Locus of the Three Obstructions

## 1. Sanskrit (Devanāgarī)

```sanskrit
त्रिषु द्वीपेष्वानन्तर्यं षण्डादीनां तु नेष्यते ।
अल्पोपकारालज्जित्वाच्छेषे गतिषु पञ्चसु ॥ ४.९७ ॥
```

## 2. Sanskrit (IAST)

```iast
triṣu dvīpeṣv ānantaryaṃ śaṇḍhādīnāṃ tu neṣyate /
alpopakārālajjitvāc cheṣe gatiṣu pañcasu // 4.97 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `triṣu` | locative masculine plural | in three |
| `dvīpeṣu` | locative masculine plural | continents; specified in the Bhāṣya |
| `ānantaryam` | nominative neuter singular | the technical action-class discussed in 4.96 |
| `śaṇḍha-ādīnām` | genitive plural compound | for persons classified as *śaṇḍha* and related cases in the source |
| `tu` | contrastive particle | but |
| `na iṣyate` | passive, third-person singular, with negation | is not accepted |
| `alpa-upakārāt` | ablative singular | because of lesser benefit or beneficence |
| `alajjitvāt` | ablative singular abstract | because of absence of the relevant inhibition |
| `śeṣe` | nominative neuter dual, with `āvaraṇe` understood | the remaining two obstructions |
| `gatiṣu` | locative feminine plural | in the destinies |
| `pañcasu` | locative feminine plural | five |

The Bhāṣya supplies the omitted positive predicate in the first pāda and
identifies the three continents. In the second pāda, `śeṣe` refers to the
two remaining obstructions from 4.96, affliction-obstruction and
maturation-obstruction; it does not refer to other actions.

```text
# tokens: triṣu dvīpeṣu ānantaryam śaṇḍha-ādīnām tu na iṣyate alpa-upakārāt alajjitvāt śeṣe gatiṣu pañcasu
```

## 4. Grammar

Supply *iṣyate* positively in the first clause. The two ablatives give the
source’s reasons for its restriction. Read *śeṣe* as a dual looking back to IV.96.
Which two obstructions remain?

```nltk-fcfg
% start S
# tokens: triṣu dvīpeṣu ānantaryam śaṇḍha-ādīnām tu na iṣyate alpa-upakārāt alajjitvāt śeṣe gatiṣu pañcasu
S[SEM=<(?range & ?exclusion & ?remainder)>] -> RANGE[SEM=?range, IMMEDIATE=?ref_immediate] EXCLUSION[SEM=?exclusion, IMMEDIATE=?ref_immediate] REMAINDER[SEM=?remainder]
RANGE[SEM=<(Continents(?immediate,?three))>, IMMEDIATE=?immediate] -> NUMBER[CASE=loc, NUM=pl, SEM=?three] CONTINENTS[CASE=loc, NUM=pl] ACT[CASE=nom, NUM=sg, SEM=?immediate]
NUMBER[CASE=loc, NUM=pl, SEM=<three>] -> 'triṣu'
CONTINENTS[CASE=loc, NUM=pl] -> 'dvīpeṣu'
ACT[CASE=nom, NUM=sg, SEM=<immediate>] -> 'ānantaryam'
EXCLUSION[SEM=<(-Admits(received,?immediate,?source_group) & Cites(received,?lesser_benefit) & Cites(received,?lack_of_shame))>, IMMEDIATE=?immediate] -> GROUP[CASE=gen, NUM=pl, SEM=?source_group] TURN[FORM=particle] NEG[FORM=particle] ADMITTED[FORM=passive] REASON[CASE=abl, NUM=sg, SEM=?lesser_benefit] SECOND[CASE=abl, NUM=sg, SEM=?lack_of_shame]
GROUP[CASE=gen, NUM=pl, SEM=<source_group>] -> 'śaṇḍha-ādīnām'
TURN[FORM=particle] -> 'tu'
NEG[FORM=particle] -> 'na'
ADMITTED[FORM=passive] -> 'iṣyate'
REASON[CASE=abl, NUM=sg, SEM=<lesser_benefit>] -> 'alpa-upakārāt'
SECOND[CASE=abl, NUM=sg, SEM=<lack_of_shame>] -> 'alajjitvāt'
REMAINDER[SEM=<(Destinies(?affliction,?five) & Destinies(?maturation,?five))>] -> PAIR[CASE=nom, NUM=dual, SEM=?affliction, SECOND=?maturation] DESTINIES[CASE=loc, NUM=pl] NUMBER[CASE=loc, NUM=pl, SEM=?five]
PAIR[CASE=nom, NUM=dual, SEM=<affliction>, SECOND=<maturation>] -> 'śeṣe'
DESTINIES[CASE=loc, NUM=pl] -> 'gatiṣu'
NUMBER[CASE=loc, NUM=pl, SEM=<five>] -> 'pañcasu'
```

```nltk-dep
'ānantaryam' -> 'triṣu' | 'dvīpeṣu' | 'iṣyate' | 'śeṣe'
'iṣyate' -> 'śaṇḍha-ādīnām' | 'tu' | 'na' | 'alpa-upakārāt' | 'alajjitvāt'
'śeṣe' -> 'gatiṣu' | 'pañcasu'
```

## 5. Translation

### Literal Translation
> The *ānantarya* action-class is accepted in the three continents, but not
> for persons classified as *śaṇḍha* and related cases, because of lesser
> beneficence and absence of the relevant inhibition. The remaining two
> obstructions are found in the five destinies.

### Bhāṣya-informed study translation

> *Ānantarya* actions are admitted in the three continents, but not for
> persons classified as *śaṇḍha* and related cases, because of lesser
> parental beneficence and lack of inhibiting shame. The remaining two
> obstructions occur in the five destinies.

## 6. Philosophical Translation

> The *ānantarya* action-class is accepted in the three continents, but not for persons classified as *śaṇḍha* and related cases, because of lesser beneficence and absence of the relevant inhibition. The remaining two obstructions are found in the five destinies.

## 7. Technical Vocabulary

- **Three continents** (*triṣu dvīpeṣu*) — Jambudvīpa, Pūrvavideha, and
  Aparagodānīya; Uttarakuru is explicitly excluded from the *ānantarya*
  locus in the Bhāṣya.
- **Action of *ānantarya*** — the technical action-class introduced in
  4.96; this verse specifies its locus and disputed agent restrictions.
- ***Śaṇḍha* and related cases** (*śaṇḍhādi*) — a historical classification
  in the source. Its membership is not mapped onto present-day categories
  here.
- **Beneficence** (*upakāra*) — in the Bhāṣya, parental benefit attributed
  to the relation under discussion.
- **Inhibiting shame** (absence: *alajjitva*; explained with *apatrāpya*) —
  the sense of shame before parents that the Bhāṣya says is relevant to the
  classification.
- **Remaining two** (*śeṣe*) — affliction-obstruction and
  maturation-obstruction, not additional action-types.
- **Five destinies** (*pañca gati*) — the scope assigned by the Bhāṣya to
  the two remaining obstructions; maturation-obstruction is illustrated by
  the Kuru condition among humans and non-percipient beings among gods.
- **Bhadanta** — the authority cited for a possible *ānantarya* case among
  exceptionally intelligent animals; this is a reported qualification.

## 8. Logical Determination

The exclusion and its reasons belong to the historical account. The Bhāṣya also
records a disagreement about animals. Bhadanta allows the possibility for a keenly
intelligent horse.

```nltk-sem
range : Continents(immediate,three)
exclusion : -Admits(received,immediate,source_group) & Cites(received,lesser_benefit) & Cites(received,lack_of_shame)
remainder : Destinies(affliction,five) & Destinies(maturation,five)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Continents(immediate,three)) & (-Admits(received,immediate,source_group) & Cites(received,lesser_benefit) & Cites(received,lack_of_shame)) & (Destinies(affliction,five) & Destinies(maturation,five))

# THEORY dissent
# EXPECT dissent T
Admits(bhadanta,immediate,horse) & -Admits(received,immediate,horse)

# THEORY all_three
# EXPECT all_three F
Destinies(affliction,five) & Destinies(immediate,five)
```

```nltk-valuation
immediate => immediate_d
three => three_d
received => received_d
ordinary_human => ordinary_human_d
bhadanta => bhadanta_d
horse => horse_d
lesser_benefit => lesser_benefit_d
lack_of_shame => lack_of_shame_d
affliction => affliction_d
five => five_d
maturation => maturation_d
source_group => source_group_d
Continents => {(immediate_d,three_d)}
Admits => {(received_d,immediate_d,ordinary_human_d), (bhadanta_d,immediate_d,horse_d)}
Cites => {(received_d,lesser_benefit_d), (received_d,lack_of_shame_d)}
Destinies => {(affliction_d,five_d), (maturation_d,five_d)}
```

## 9. Interpretive Note

**Translation note.** The agent restrictions and their rationale are the Bhāṣya's classifications,
not general empirical claims. The source's category *śaṇḍha* is retained
without equating it with any present-day identity. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Among these obstructions, where is each to be understood? The actions of *ānantarya* are admitted in the three continents—not in Uttarakuru, the other destinies, or another realm; even there, only for women and men. They are not admitted for persons classified in the text as *śaṇḍha* and related cases. The Bhāṣya recalls its earlier explanation concerning non-restraint and adds lesser parental beneficence and lesser shame before parents, assigning these reasons respectively to the parents and the persons. It attributes the claimed difference in beneficence to embodied condition and parental affection. It extends the exclusion to animals and pretas, while Bhadanta allows a possible case among those of exceptional intelligence, such as a well-bred horse. A human who kills nonhuman parents is also said not to incur *ānantarya*. The Bhāṣya then clarifies that the “remaining” two are affliction-obstruction and maturation-obstruction, which occur across the five destinies; it identifies the Kuru condition among humans and non-percipient beings among gods as instances of the latter.

The verse clarifies the scope of the three-obstruction scheme rather than
adding another action-type. Its compressed `śeṣe` depends on the structure
of 4.96: the two obstructions remaining after action-obstruction are the
afflictive and maturation forms. The commentary's historical agent
classification is ethically difficult; this study preserves its argument
and attributions while refusing to project its categories onto present-day
persons.

**Former Philosophical Translation.**
> The technical classification of *ānantarya* is restricted by the source
> to specified world-loci and agent conditions. The visible description of
> an act is therefore not enough, within this system, to establish that
> classification. The verse then distinguishes this restricted action-class
> from affliction-obstruction and maturation-obstruction, whose scope
> extends across the five destinies.

## 10. OWL++ Seed

```text
Class: Obstruction
Class: ActionObstruction
  SubClassOf: Obstruction
Class: AfflictionObstruction
  SubClassOf: Obstruction
Class: MaturationObstruction
  SubClassOf: Obstruction

Class: AnantaryaAction
Class: ThreeContinentLocus
Class: FiveDestinyLocus
Class: SourceHistoricalAgentClass

ObjectProperty: hasObstructionLocus
  Domain: Obstruction

Rule: AnantaryaLocus
  obstruction = ActionObstruction
  locus = ThreeContinentLocus
  qualification = SourceHistoricalAgentClass

Rule: RemainingObstructionLocus
  obstruction = {AfflictionObstruction, MaturationObstruction}
  locus = FiveDestinyLocus

Constraint: ResolveSheṣeToTheTwoRemainingObstructions
Constraint: KeepHistoricalAgentRestrictionsAttributedToSource
Constraint: DoNotMapSourceHistoricalCategoriesOntoModernIdentities
```
