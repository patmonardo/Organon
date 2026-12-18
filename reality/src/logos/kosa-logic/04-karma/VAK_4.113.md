# VAK 4.113 — Giving as a Wholesome Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
दीयते येन तद्दानं पूजानुग्रहकाम्यया ।
कायवाक्कर्म सोत्थानं महाभोग्यफलं च तत् ॥ ४.११३ ॥
```

## 2. Sanskrit (IAST)

```iast
dīyate yena tad dānaṃ pūjānugrahakāmyayā /
kāyavākkarma sotthānaṃ mahābhogyaphalaṃ ca tat // 4.113 //
```

The verse defines giving as the means through which something is given,
qualifies it by the wish to honor or benefit others, and names bodily or
verbal action with its activation as well as its result.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dīyate` | third-person singular present passive of `√dā` | is given |
| `yena` | instrumental neuter singular relative pronoun | by or through which |
| `tat` | nominative neuter singular correlative pronoun | that; refers to giving |
| `dānam` | nominative neuter singular | giving as a wholesome action |
| `pūjā` | compound member | honor |
| `anugraha` | compound member | benefit or assistance |
| `kāmyayā` | instrumental feminine singular | with the wish for |
| `kāya-vāk-karma` | nominative neuter singular compound | bodily or verbal action |
| `sa-utthānam` | nominative neuter singular compound | together with its activation |
| `mahā-bhogya-phalam` | nominative neuter singular compound | having abundant enjoyment as its result |
| `ca` | coordinating particle | and |

The Bhāṣya expands `yena dīyate` as the cluster of factors by which the
giving-action is brought into operation. The thing given and the action
through which it is given are distinct.

```text
# tokens: dīyate yena tat dānam pūjā-anugraha-kāmyayā kāya-vāk-karma sa-utthānam mahā-bhogya-phalam ca tat
```

## 4. Grammar

The instrumental relative *yena* asks through what something is given. Both
occurrences of *tat* point back to giving. The second instrumental specifies a
wish. *Sa-utthānam* includes what sets the bodily or verbal act in motion.

```nltk-fcfg
% start S
# tokens: dīyate yena tat dānam pūjā-anugraha-kāmyayā kāya-vāk-karma sa-utthānam mahā-bhogya-phalam ca tat
S[SEM=<(?means & ?motive & ?action & ?fruit)>] -> MEANS[SEM=?means, GIVING=?ref_giving] MOTIVE[SEM=?motive, GIVING=?ref_giving] ACTION[SEM=?action, GIVING=?ref_giving] FRUIT[SEM=?fruit, GIVING=?ref_giving]
MEANS[SEM=<(MeansOfTransfer(?giving))>, GIVING=?giving] -> GIVEN[FORM=passive] RELATIVE[CASE=ins, NUM=sg] RESUME[CASE=nom, NUM=sg, SEM=?giving] DEFINITION[CASE=nom, NUM=sg]
GIVEN[FORM=passive] -> 'dīyate'
RELATIVE[CASE=ins, NUM=sg] -> 'yena'
RESUME[CASE=nom, NUM=sg, SEM=<giving>] -> 'tat'
DEFINITION[CASE=nom, NUM=sg] -> 'dānam'
MOTIVE[SEM=<(Motive(?giving,?honor) & Motive(?giving,?help))>, GIVING=?giving] -> WISH[CASE=ins, NUM=sg, SEM=?honor, SECOND=?help]
WISH[CASE=ins, NUM=sg, SEM=<honor>, SECOND=<help>] -> 'pūjā-anugraha-kāmyayā'
ACTION[SEM=<(Medium(?giving,?body) & Medium(?giving,?speech) & Includes(?giving,?activation))>, GIVING=?giving] -> MEDIA[CASE=nom, NUM=sg, SEM=?body, SECOND=?speech] WITH[CASE=nom, NUM=sg, SEM=?activation]
MEDIA[CASE=nom, NUM=sg, SEM=<body>, SECOND=<speech>] -> 'kāya-vāk-karma'
WITH[CASE=nom, NUM=sg, SEM=<activation>] -> 'sa-utthānam'
FRUIT[SEM=<(Fruit(?giving,?abundance))>, GIVING=?giving] -> RESULT[CASE=nom, NUM=sg, SEM=?abundance] AND[FORM=particle] RESUME[CASE=nom, NUM=sg, SEM=?giving]
RESULT[CASE=nom, NUM=sg, SEM=<abundance>] -> 'mahā-bhogya-phalam'
AND[FORM=particle] -> 'ca'
RESUME[CASE=nom, NUM=sg, SEM=<giving>] -> 'tat'
```

```nltk-dep
'dānam' -> 'dīyate' | 'yena' | 'tat' | 'pūjā-anugraha-kāmyayā' | 'kāya-vāk-karma' | 'mahā-bhogya-phalam'
'kāya-vāk-karma' -> 'sa-utthānam'
'mahā-bhogya-phalam' -> 'ca' | 'tat'
```

## 5. Translation

### Literal Translation
> Giving is that through which something is given from the wish to honor
> or benefit others. It is bodily or verbal action together with its
> activation, and it has abundant enjoyment as its result.

### Bhāṣya-informed study translation

> Giving is that through which something is given from the wish to honor or benefit
> others. It is bodily or verbal action together with its activation, and it has
> abundant enjoyment as its result.

## 6. Philosophical Translation

> Giving is that through which something is given from the wish to honor or benefit others. It is bodily or verbal action together with its activation, and it has abundant enjoyment as its result.

## 7. Technical Vocabulary

- **`Dāna`** — giving as the action through which a thing is given, not
  the thing considered by itself.
- **`Pūjā-kāmatā`** — wish to honor others.
- **`Anugraha-kāmatā`** — wish to benefit or assist others.
- **`Kāya-vāk-karma`** — bodily or verbal action through which the
  transfer is effected.
- **`Utthāna`** — the cluster of factors by which the action is brought
  into operation; the Bhāṣya does not reduce it here to a single factor.
- **`Śubha-manas`** — wholesome Mind, the wording used in the Bhāṣya's
  cited verse.
- **`Kuśala-skandha`** — wholesome Base. The cited verse refers to the
  wholesome Bases present at the moment of giving.
- **`Dānamaya-puṇyakriyāvastu`** — the basis of meritorious activity
  constituted as giving. The Bhāṣya explains `-maya` through examples of
  a grass-formed house and a leaf-formed vessel.
- **`Mahā-bhogya-phala`** — abundant enjoyment as the result of this
  giving-action.

## 8. Logical Determination

Either wish can qualify the act. Hold the resource fixed and change the motive.
Both transfers fit ordinary usage. The commentary excludes the one driven by
passion from this definition of meritorious giving.

```nltk-sem
means : MeansOfTransfer(giving)
motive : Motive(giving,honor) & Motive(giving,help)
action : Medium(giving,body) & Medium(giving,speech) & Includes(giving,activation)
fruit : Fruit(giving,abundance)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MeansOfTransfer(giving)) & (Motive(giving,honor) & Motive(giving,help)) & (Medium(giving,body) & Medium(giving,speech) & Includes(giving,activation)) & (Fruit(giving,abundance))

# THEORY qualifying_wish
# EXPECT qualifying_wish T
all x.(Giving(x) <-> exists y.(Aim(x,y) & Motive(giving,y)))

# THEORY transfer_suffices
# EXPECT transfer_suffices F
all x.(Transfers(x,resource) -> Giving(x))
```

```nltk-valuation
giving => giving_d
honor => honor_d
help => help_d
body => body_d
speech => speech_d
activation => activation_d
abundance => abundance_d
aid => aid_d
resource => resource_d
attachment => attachment_d
passion => passion_d
MeansOfTransfer => {giving_d}
Motive => {(giving_d,honor_d), (giving_d,help_d)}
Medium => {(giving_d,body_d), (giving_d,speech_d)}
Includes => {(giving_d,activation_d)}
Fruit => {(giving_d,abundance_d)}
Transfers => {(aid_d,resource_d), (attachment_d,resource_d)}
Aim => {(aid_d,help_d), (attachment_d,passion_d)}
Giving => {aid_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya distinguishes the thing given from the
giving-action and specifies its motive, activating cluster, and result.
A thing may also be handed over through passion and other afflictions,
but those cases fall outside the giving defined here. The cited verse
calls the wholesome Bases present when someone gives a personal resource
with a wholesome Mind “giving.”

The preceding verse explicitly names *cetanā* in its analysis of
meritorious activity. This verse does not: its definition names the wish
to honor or benefit, bodily or verbal action, and an activating cluster.
The cited verse speaks of a wholesome Mind and wholesome Bases. Those
expressions should not be silently collapsed into *cetanā*, nor should
`utthāna` be narrowed to volition alone.

In the project reading, the Bases are the content and frames of the
giving-event, not Mind itself. The quoted line keeps wholesome Mind
(`śubha-manas`) distinct from wholesome Bases (`kuśala-skandha`); the
Bases name the gathered content/frame of the event, not a mental
substance.

The `-maya` examples explain constitution: a grass house is constituted
of grass, and a leaf vessel of leaves; likewise, the meritorious-activity
basis here is constituted as giving. The source unit is `[268|09]–[268|20]`.
The witness reads `daddānam`
at `[268|09–10]`; the study separates `tad dānam` according to the
relative-correlative syntax. The cited verse has `tat kṣaṇaṃ` as two
words. The study stops at the colon introducing the next topic at
`[268|20]`; 4.114 begins at `[268|21]`.

**Former Philosophical Translation.**
> Giving is not merely the resource that changes hands, nor is it any
> transfer regardless of motive. The Bhāṣya defines it through a
> recipient-directed wish, bodily or verbal action, and the factors that
> activate that action. The same outward transfer can therefore belong
> to a different action-class when passion rather than the stated wish
> governs it.

## 10. OWL++ Seed

```text
Class: GivingAction
Class: ThingGiven
Class: WishToHonor
Class: WishToBenefit
Class: BodilyAction
Class: VerbalAction
Class: ActivatingFactorCluster
Class: WholesomeMind
Class: WholesomeBase
Class: AbundantEnjoymentResult

Rule: MeritoriousGiving
  motive = WishToHonor + WishToBenefit
  means = BodilyAction + VerbalAction
  activation = ActivatingFactorCluster
  result = AbundantEnjoymentResult

Rule: CitedGivingEvent
  condition = WholesomeMind
  eventBases = WholesomeBase

Constraint: ThingGiven != GivingAction
Constraint: AfflictiveTransfer != MeritoriousGiving
```
