# VAK_5.57 — Feeling and the Secondary Afflictions

## 1. Sanskrit (Devanāgarī)

```sanskrit
दौर्मनस्येन कौकृत्यमीर्ष्या क्रोधो विहिंसनम् ।
उपनाहः प्रदाशश्च मात्सर्यं तु विपर्ययात् ॥ ५.५७ ॥
```

## 2. Sanskrit (IAST)

```text
daurmanasyena kaukṛtyam īrṣyā krodho vihiṃsanam |
upanāhaḥ pradāśaś ca mātsaryaṃ tu viparyayāt || 5.57 ||
```

Having closed the feeling-association analysis of the principal kleśas, VAK
5.57 begins the corresponding classification of the upakleśas. It divides
seven factors between mental distress and its contrary, mental gladness.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `daurmanasyena` | instrumental singular neuter | with mental distress or dejection |
| `kaukṛtyam` | nominative singular neuter | regret or remorse; regarding something as badly done |
| `īrṣyā` | nominative singular feminine | envy or jealousy |
| `krodhaḥ` | nominative singular masculine | anger |
| `vihiṃsanam` | nominative singular neuter | harmfulness or injurious intention |
| `upanāhaḥ` | nominative singular masculine | sustained resentment |
| `pradāśaḥ` | nominative singular masculine | obstinate fault-clinging or refusal of correction |
| `ca` | conjunction | and |
| `mātsaryam` | nominative singular neuter | avarice or miserly withholding |
| `tu` | contrastive particle | but, however |
| `viparyayāt` | ablative singular | by reversal; with the contrary feeling |

The working Bhāṣya prose transmits `upanāhaṃ` where the kārikā has nominative
`upanāhaḥ`. The witnesses are preserved as transmitted; no silent
normalization of the prose is imported into the verse.

```text
# tokens: daurmanasyena kaukṛtyam īrṣyā krodhaḥ vihiṃsanam upanāhaḥ pradāśaḥ ca mātsaryam tu viparyayāt
```

## 4. Grammar

**Supply the missing predicate.** The commentator says *saṃprayuktāni iti
vartate*, “the words ‘are conjoined’ carry over.” Begin with
*daurmanasyena*. Its instrumental governs our reading of six names, through
*pradāśaś ca* on the second line.

*Tu* isolates avarice. What does *viparyayāt* reverse? The specified Feeling
is mental distress. Its opposite here is mental gladness. In 5.55 the same
construction reversed a pair.

```nltk-fcfg
% start S
# tokens: daurmanasyena kaukṛtyam īrṣyā krodhaḥ vihiṃsanam upanāhaḥ pradāśaḥ ca mātsaryam tu viparyayāt
S[SEM=<(?s0 & ?s1)>] -> DISTRESS[SEM=?s0] REVERSE[SEM=?s1]
DISTRESS[SEM=<(With(remorse,?distress) & With(envy,?distress) & With(anger,?distress) & With(harmfulness,?distress) & With(resentment,?distress) & With(obstinacy,?distress))>] -> DISTRESSED[CASE=ins,NUM=sg,SEM=?distress] REMORSE[CASE=nom,NUM=sg] ENVY[CASE=nom,NUM=sg] ANGER[CASE=nom,NUM=sg] HARMFULNESS[CASE=nom,NUM=sg] RESENTMENT[CASE=nom,NUM=sg] OBSTINACY[CASE=nom,NUM=sg] AND
REVERSE[SEM=<With(?avarice,gladness)>] -> AVARICE[CASE=nom,NUM=sg,SEM=?avarice] BUT OPPOSITE[CASE=abl,NUM=sg]
DISTRESSED[CASE=ins,NUM=sg,SEM=<distress>] -> 'daurmanasyena'
REMORSE[CASE=nom,NUM=sg] -> 'kaukṛtyam'
ENVY[CASE=nom,NUM=sg] -> 'īrṣyā'
ANGER[CASE=nom,NUM=sg] -> 'krodhaḥ'
HARMFULNESS[CASE=nom,NUM=sg] -> 'vihiṃsanam'
RESENTMENT[CASE=nom,NUM=sg] -> 'upanāhaḥ'
OBSTINACY[CASE=nom,NUM=sg] -> 'pradāśaḥ'
AND -> 'ca'
AVARICE[CASE=nom,NUM=sg,SEM=<avarice>] -> 'mātsaryam'
BUT -> 'tu'
OPPOSITE[CASE=abl,NUM=sg] -> 'viparyayāt'
```

```nltk-dep
'daurmanasyena' -> 'viparyayāt' | 'kaukṛtyam' | 'īrṣyā' | 'krodhaḥ' | 'vihiṃsanam' | 'upanāhaḥ' | 'pradāśaḥ' | 'ca'
'viparyayāt' -> 'mātsaryam' | 'tu'
```

## 5. Translation

### Literal Translation

> Remorse, envy, anger, harmfulness, sustained resentment, and obstinate
> fault-clinging are [associated] with mental distress; avarice, however, by
> reversal [with the contrary].

### Bhāṣya-informed study translation

> Mental distress can accompany remorse, envy, anger, harmfulness, sustained
> resentment and obstinate fault-clinging. Avarice goes with the opposite
> Feeling, mental gladness.

## 6. Philosophical Translation

> Remorse turns against what has been done; envy suffers another's good; anger,
> harmfulness, sustained resentment, and obstinate fault-clinging sustain or intensify an
> aversive relation. These derivative afflictions therefore occur under the
> mental tone of dejection. Avarice has a different orientation: grounded in
> greed, it takes satisfaction in retaining and withholding what is possessed.
> Pleasant feeling consequently does not certify freedom from affliction; its
> meaning depends upon the relation enacted within the cognitive event.

The Bhāṣya gives operative mode and mental-level status as grounds for the
distress group, and greed lineage and exhilarated mode for avarice.

## 7. Technical Vocabulary

**`Kaukṛtya` — regret or remorse**

A retrospective negative relation to an action done or omitted. Its painful
mental tone is distinct from the judgment by which the mind opposes its own
past conduct.

**`Īrṣyā` — envy**

Distress at another's excellence, success, or possession. The other's good is
experienced through a comparative relation as one's own deprivation.

**`Krodha` — anger**

An acute intensification of hostility in response to opposition or injury.

**`Vihiṃsā` — harmfulness**

The practical direction of hostility toward injuring or diminishing another.
It is not identical with the painful feeling that accompanies it.

**`Upanāha` — sustained resentment**

The repeated enlargement of a basis of injury or resentment, as defined in
5.50.

**`Pradāśa` — obstinate fault-clinging**

Hostile insistence that rejects correction and maintains a defective position
or conduct. “Refusal of correction” preserves the functional emphasis of the
Bhāṣya-controlled study without reducing the term to a modern disposition.

**`Dainyākāra` — mode of dejection**

The Bhāṣya's common explanation for the six factors' conjunction with mental
distress. Their separate definitions are not offered as six independent
proofs of the association.

**`Mātsarya` — avarice or miserly withholding**

A greed-lineage upakleśa that takes satisfaction in exclusive retention. Its
gladness is the affective mode of successful withholding, not evidence of
wholesomeness.

**`Lobhānvaya` — belonging to the lineage of greed**

An afflictive affiliation. The Bhāṣya names it alongside avarice's
exhilarated mode as grounds for conjunction with gladness; the local prose
does not give a temporal sequence between them.

**`Harṣākāra` — mode of exhilaration**

The operative affective form the Bhāṣya names in explaining avarice's
compatibility with `saumanasya`.

**`Manobhūmika` — belonging to the mental plane**

The Bhāṣya's second common reason for pairing the six with mental rather than
bodily painful feeling.

## 8. Logical Determination

**Why separate envy from avarice now?** In 5.42 they met the same two tests.
In 5.48–49 envy derived from hostility and avarice from attachment. Here the
commentator asks how each feels. The first belongs with the dejected group,
the second with the exhilaration of greed.

Gladness therefore gives no guarantee of wholesomeness. Avarice itself
supplies the counterexample. We are still considering the particular
pairings, before the general statement about equanimity.

```nltk-sem
distress : (With(remorse,distress) & With(envy,distress) & With(anger,distress) & With(harmfulness,distress) & With(resentment,distress) & With(obstinacy,distress))
reverse : With(avarice,gladness)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((With(remorse,distress) & With(envy,distress) & With(anger,distress) & With(harmfulness,distress) & With(resentment,distress) & With(obstinacy,distress)) & With(avarice,gladness))

# THEORY different
# EXPECT different T
Fetter(envy) & Fetter(avarice) & With(envy,distress) & With(avarice,gladness)

# THEORY ethical
# EXPECT ethical F
all x.(With(x,gladness) -> -Unwholesome(x))
```

```nltk-valuation
anger => anger
avarice => avarice
distress => distress
envy => envy
gladness => gladness
harmfulness => harmfulness
obstinacy => obstinacy
remorse => remorse
resentment => resentment
With => {(remorse,distress), (envy,distress), (anger,distress), (harmfulness,distress), (resentment,distress), (obstinacy,distress), (avarice,gladness)}
Unwholesome => {avarice}
Fetter => {envy, avarice}
```

## 9. Interpretive Note

**Transition in the source.** The Bhāṣya announces `upakleśānāṃ punaḥ`: the
analysis has moved from kleśas to secondary afflictions. The same feeling-
faculty coordinate is retained while the classified subject changes.

**A common reason for six cases.** The prose groups regret, envy, anger,
harmfulness, rancor, and obstinate indignation under dejected operative form
and mental-plane status. More elaborate individual psychological derivations
may illuminate them, but must not replace the stated Bhāṣya rationale.

**Avarice is the countercase.** `Viparyayāt` is resolved as mental gladness.
The prose cites greed lineage and exhilarated mode together; both are
distinct from the feeling with which avarice is conjoined.

**No hedonic criterion of purity.** Envy feels painful while avarice can feel
pleasing; both remain afflictive. Feeling-tone must be interpreted through the
factor's relational operation and source-controlled classification.

**Organon interpretation.** A later semantic representation needs distinct
edges for lineage, operative mode, and conjunction:

```text
Upakleśa
    hasAfflictiveLineage Klesa
    hasOperativeMode AffectiveMode
    permitsConjunctionWith FeelingFaculty
```

This representation follows the distinct grounds named by the Bhāṣya. It is a
project-level model, not terminology attributed to Vasubandhu.

## 10. OWL++ Seed

```text
Class: Upaklesa
Class: FeelingFaculty
Class: AffectiveMode
Class: KlesaLineage
Class: Dainyakara
    SubClassOf: AffectiveMode
Class: Harsakara
    SubClassOf: AffectiveMode
Class: MentalDistress
    SubClassOf: FeelingFaculty
Class: MentalGladness
    SubClassOf: FeelingFaculty
Class: LobhaLineage
    SubClassOf: KlesaLineage

Individual: Kaukrtya
    Types: Upaklesa
Individual: Irsya
    Types: Upaklesa
Individual: Krodha
    Types: Upaklesa
Individual: Vihimsa
    Types: Upaklesa
Individual: Upanaha
    Types: Upaklesa
Individual: Pradasa
    Types: Upaklesa
Individual: Matsarya
    Types: Upaklesa

ObjectProperty: hasAfflictiveLineage
    Domain: Upaklesa
    Range: KlesaLineage

ObjectProperty: hasOperativeMode
    Domain: Upaklesa
    Range: AffectiveMode

ObjectProperty: permitsConjunctionWith
    Domain: Upaklesa
    Range: FeelingFaculty

Rule: DistressGroup(?x)
    -> hasOperativeMode(?x, Dainyakara)
       AND IsMentalPlaneFactor(?x)
       AND permitsConjunctionWith(?x, MentalDistress)

Assertion: Matsarya hasAfflictiveLineage LobhaLineage
Assertion: Matsarya hasOperativeMode Harsakara
Assertion: Matsarya permitsConjunctionWith MentalGladness

Constraint: hasAfflictiveLineage distinctFrom hasOperativeMode
Constraint: hasOperativeMode distinctFrom permitsConjunctionWith
Constraint: MentalGladnessConjunction doesNotEntail Wholesomeness

View: UpaklesaFeelingMediation
    Preserves: FactorIdentity, AfflictiveLineage, OperativeMode,
               FeelingConjunction, CognitivePlane, SourceProvenance
```

The seed preserves the verse's distinct grounds: lineage and operative
form explain a feeling-conjunction without collapsing into it.
