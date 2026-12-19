# VAK_5.51 — Sources of Two Stains and Two Modes of Abandonment

## 1. Sanskrit (Devanāgarī)

```sanskrit
दृष्ट्यामर्शात् प्रदाशस्तु शाठ्यं दृष्टिसमुत्थितम् ।
तत्राह्रीक्यानपत्राप्यस्त्यानमिद्धोद्धवा द्विधा ॥ ५.५१ ॥
```

## 2. Sanskrit (IAST)

```text
dṛṣṭyāmarśāt pradāśas tu śāṭhyaṃ dṛṣṭi-samutthitam |
tatrāhrīkyānapatrāpyastyānamiddhoddhavā dvidhā || 5.51 ||
```

VAK 5.51 completes the genealogy of the six stains and then changes the axis
of analysis from afflictive origin to mode of abandonment. Five
paryavasthānas are twofold because their Path-status follows the kleśas with
which they are conjoined.

**Textual caution.** As in VAK 5.47, the kārikā witness has `uddhava`, while
the doctrinal factor is identified as `auddhatya`. The Bhāṣya e-text also has
`āhlīkya` for expected `āhrīkya`. Witness and interpreted technical form remain
distinct.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dṛṣṭi-āmarśāt` | ablative singular compound | from grasping at view |
| `pradāśaḥ` | nominative singular masculine | obstinate fault-clinging or resistance to correction |
| `tu` | adversative particle | but, marking the remaining genealogy |
| `śāṭhyam` | nominative singular neuter | crookedness or duplicity |
| `dṛṣṭi-samutthitam` | nominative singular neuter compound | arisen from view |
| `tatra` | locative adverb | among these, in that group |
| `āhrīkyam` | nominative singular neuter | shamelessness |
| `anapatrāpyam` | nominative singular neuter | lack of moral concern |
| `styānam` | nominative singular neuter | torpor |
| `middham` | nominative singular neuter | sleepiness |
| `uddhavaḥ` | transmitted nominative singular masculine | excitation or restlessness (`auddhatya`) |
| `dvidhā` | indeclinable adverb | twofold with respect to abandonment |

The Bhāṣya specifies `dvidhā` as `darśana-bhāvanā-prahātavya`: abandoned
through seeing or through cultivation.

```text
# tokens: dṛṣṭi-āmarśāt pradāśaḥ tu śāṭhyam dṛṣṭi-samutthitam tatra āhrīkya-anapatrāpya-styāna-middha-uddhavāḥ dvidhā
```

## 4. Grammar

**Keep the first two compounds apart.** *Dṛṣṭyāmarśāt* gives the source of
obstinate fault-clinging in the ablative. *Dṛṣṭi-samutthitam* agrees with
neuter *śāṭhyam* and says what crookedness arises from. The first expression
includes the act of holding fast.

At *tatra* the commentator takes us back to the ten envelopments. Read the
long compound as a plural enumeration ending in *-uddhavāḥ*. Its five
members are given separately in the lexical table. *Dvidhā* answers the
question about abandonment.

```nltk-fcfg
% start S
# tokens: dṛṣṭi-āmarśāt pradāśaḥ tu śāṭhyam dṛṣṭi-samutthitam tatra āhrīkya-anapatrāpya-styāna-middha-uddhavāḥ dvidhā
S[SEM=<(?s0 & ?s1 & ?s2)>] -> GRASP[SEM=?s0] VIEW[SEM=?s1] MODES[SEM=?s2]
GRASP[SEM=<Source(?obstinacy,?grasping)>] -> FROMGRASPING[CASE=abl,NUM=sg,SEM=?grasping] OBSTINACY[CASE=nom,NUM=sg,SEM=?obstinacy] BUT
VIEW[SEM=<Source(?crookedness,?view)>] -> CROOKEDNESS[CASE=nom,NUM=sg,GEN=n,SEM=?crookedness] FROMVIEW[CASE=nom,NUM=sg,GEN=n,SEM=?view]
MODES[SEM=<(TwoModes(shamelessness) & TwoModes(unconcern) & TwoModes(torpor) & TwoModes(sleepiness) & TwoModes(excitation))>] -> AMONG FIVE[CASE=nom,NUM=pl] TWOFOLD
FROMGRASPING[CASE=abl,NUM=sg,SEM=<grasping>] -> 'dṛṣṭi-āmarśāt'
OBSTINACY[CASE=nom,NUM=sg,SEM=<obstinacy>] -> 'pradāśaḥ'
BUT -> 'tu'
CROOKEDNESS[CASE=nom,NUM=sg,GEN=n,SEM=<crookedness>] -> 'śāṭhyam'
FROMVIEW[CASE=nom,NUM=sg,GEN=n,SEM=<view>] -> 'dṛṣṭi-samutthitam'
AMONG -> 'tatra'
FIVE[CASE=nom,NUM=pl] -> 'āhrīkya-anapatrāpya-styāna-middha-uddhavāḥ'
TWOFOLD -> 'dvidhā'
```

```nltk-dep
'pradāśaḥ' -> 'dṛṣṭi-samutthitam' | 'dvidhā' | 'dṛṣṭi-āmarśāt' | 'tu'
'dṛṣṭi-samutthitam' -> 'śāṭhyam'
'dvidhā' -> 'tatra' | 'āhrīkya-anapatrāpya-styāna-middha-uddhavāḥ'
```

## 5. Translation

### Literal Translation

> `Pradāśa`, however, arises from grasping at view, while crookedness arises
> from view. Among these [envelopments], shamelessness, lack of moral
> concern, torpor, sleepiness, and excitation are twofold.

### Bhāṣya-informed study translation

> Obstinate fault-clinging comes from holding fast to a view, crookedness
> from view. Five envelopments can be abandoned through Seeing or through
> Cultivation. They are shamelessness, lack of moral concern, torpor,
> sleepiness and excitation.

## 6. Philosophical Translation

> An afflictive factor is not fully determined by its origin. Once the final
> stains are traced to view and grasping at view, the text asks a new question:
> by what Path-operation is each factor removed? For five envelopments the
> answer depends upon conjunction. The same named kind receives seeing-
> abandonment when operating with a seeing-abandoned kleśa and cultivation-
> abandonment when operating with a cultivation-abandoned kleśa. Path-status
> is therefore relational and event-sensitive: it belongs to the factor as
> concretely associated, not to its detached name alone.

The two modes are source doctrine; the broader formulation in terms of
relation-indexed classification is the Organon's analytical reconstruction.

## 7. Technical Vocabulary

**`Dṛṣṭyāmarśa` — grasping at view**

The stated source of `pradāśa`. The compound marks grasping or insistence in
relation to view, but this passage does not license expanding it into a full
psychology of personal identification with one's doctrine.

**`Pradāśa` — obstinate fault-clinging**

Previously defined as firm adherence to a blameworthy matter that refuses
proper correction. Here its genetic source is assigned to grasping at view.

**`Dṛṣṭi-samutthita` — arisen from view**

The source-relation assigned to crookedness. The Bhāṣya restates it as
`dṛṣṭi-niḥṣyanda`, a derivative or outflow of view.

**`Śāṭhya` — crookedness or duplicity**

Crookedness of Consciousness preventing disclosure of matters as they are. Its class,
operation, and origin are now all stated on separate textual grounds.

**The five twofold factors**

```text
āhrīkya       shamelessness
anapatrāpya   lack of moral concern
styāna         torpor
middha         sleepiness
auddhatya      excitation
```

Each may be seeing-abandoned or cultivation-abandoned according to its
conjunction.

**`Darśana-prahātavya` — to be abandoned through seeing**

A Path-status acquired here when one of the five is conjoined with a kleśa
abandoned by the corresponding seeing.

**`Bhāvanā-prahātavya` — to be abandoned through cultivation**

The complementary Path-status when the factor is conjoined with a
cultivation-abandoned kleśa.

**`Ubhayaprakāra-kleśa-saṃprayoga` — conjunction with both kinds of kleśa**

The explicit reason why the five factor-kinds are `dvidhā`. `Saṃprayoga` is
the mediating relation between factor and abandonment class.

## 8. Logical Determination

**How can one name have two answers?** Take torpor. First suppose it
accompanies an affliction abandoned through Seeing suffering. Then that
Seeing removes the associated torpor. Now take torpor conjoined with an
affliction abandoned through Cultivation. Its mode of abandonment changes
with its companion.

The twofold classification belongs to the kind across occurrences. It gives
no reason to abandon one occurrence twice. Keep the question of what gave
rise to torpor in 5.48 separate from the question of what removes it here.

```nltk-sem
grasp : Source(obstinacy,grasping)
view : Source(crookedness,view)
modes : (TwoModes(shamelessness) & TwoModes(unconcern) & TwoModes(torpor) & TwoModes(sleepiness) & TwoModes(excitation))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Source(obstinacy,grasping) & Source(crookedness,view) & (TwoModes(shamelessness) & TwoModes(unconcern) & TwoModes(torpor) & TwoModes(sleepiness) & TwoModes(excitation)))

# THEORY range
# EXPECT range T
exists x.exists y.(Instance(x,torpor) & Instance(y,torpor) & RemovedBy(x,seeing) & RemovedBy(y,cultivation))

# THEORY twice
# EXPECT twice F
exists x.(RemovedBy(x,seeing) & RemovedBy(x,cultivation))
```

```nltk-valuation
crookedness => crookedness
cultivation => cultivation
excitation => excitation
grasping => grasping
obstinacy => obstinacy
seeing => seeing
shamelessness => shamelessness
sleepiness => sleepiness
torpor => torpor
unconcern => unconcern
view => view
Source => {(obstinacy,grasping), (crookedness,view)}
TwoModes => {shamelessness, unconcern, torpor, sleepiness, excitation}
Instance => {(first,torpor), (second,torpor)}
RemovedBy => {(first,seeing), (second,cultivation)}
```

## 9. Interpretive Note

**Source determination.** The first half finishes the stain genealogy left
open by VAK 5.50. The second half begins a new question, stated explicitly in
the Bhāṣya: “Which of these is to be abandoned in which way?”

**Twofold through conjunction.** The five factors are not assigned two fixed
internal essences. Their abandonment classification changes with the kleśa
present in the same associated event:

```text
same factor-kind
    + seeing-abandoned associate
        → seeing-abandoned instance

same factor-kind
    + cultivation-abandoned associate
        → cultivation-abandoned instance
```

This continues the chapter's insistence that meaning and status emerge through
specified relations rather than isolated names.

**No speculative inflation of the genealogies.** The source states that
`pradāśa` arises from grasping at view and that crookedness is a derivative of
view. The official study does not add that doctrinal opposition is necessarily
experienced as personal attack or that crookedness is always strategic
self-presentation; those mechanisms are not supplied here.

**Organon interpretation.** A proposed Dataset would record the contextual assertion:

```text
AbandonmentAssertion
    hasFactorInstance
    conjoinedWith KleśaInstance
    hasPathOperation
    hasSeeingType when applicable
    supportedBy SourceSpan
```

This prevents a global monadic label from erasing the conjunction that
actually determines Path-status. The architecture is project interpretation,
while the conjunction rule is explicit Bhāṣya doctrine.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Paryavasthana
    SubClassOf: AfflictiveFactor
Class: KlesaMala
    SubClassOf: AfflictiveFactor
Class: Klesa
Class: AbandonmentMode
Class: SeeingAbandonment
    SubClassOf: AbandonmentMode
Class: CultivationAbandonment
    SubClassOf: AbandonmentMode
Class: AbandonmentAssertion
Class: CognitiveEvent

ObjectProperty: arisesFrom
    Domain: AfflictiveFactor
    Range: AfflictiveFactor

ObjectProperty: conjoinedWith
    Domain: AfflictiveFactor
    Range: Klesa

ObjectProperty: hasAbandonmentMode
    Domain: AbandonmentAssertion
    Range: AbandonmentMode

ObjectProperty: concernsFactor
    Domain: AbandonmentAssertion
    Range: AfflictiveFactor

ObjectProperty: occursInEvent
    Domain: AfflictiveFactor
    Range: CognitiveEvent

Rule: TwofoldParyavasthana(?x)
    AND conjoinedWith(?x, ?k)
    AND SeeingAbandonedKlesa(?k)
    -> HasContextualAbandonmentMode(?x, SeeingAbandonment)

Rule: TwofoldParyavasthana(?x)
    AND conjoinedWith(?x, ?k)
    AND CultivationAbandonedKlesa(?k)
    -> HasContextualAbandonmentMode(?x, CultivationAbandonment)

Constraint: TwofoldParyavasthana(?x)
    doesNotEntail OneFixedAbandonmentMode(?x)

View: ContextualAbandonmentClassification
    Preserves: FactorKind, FactorInstance, ConjoinedKlesa,
               SeeingType, PathOperation, SourceProvenance
```

The seed makes conjunction the explicit mediator between a factor-instance and
its mode of abandonment, while preserving origin and class as independent
determinations.
