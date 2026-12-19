# VAK_5.67 — Path and Knowledge as Fruit Grounds

## 1. Sanskrit (Devanāgarī)

```sanskrit
आर्यमार्गस्य सर्वाः द्वे लौकिकस्य अन्वयस्य च ।
धर्मज्ञानस्य तिस्रस्तु षट् तत्पक्षस्य पञ्च च ॥ ५.६७ ॥
```

## 2. Sanskrit (IAST)

```text
āryamārgasya sarvāḥ dve laukikasya anvayasya ca |
dharmajñānasya tisras tu ṣaṭ tatpakṣasya pañca ca || 5.67 ||
```

VAK 5.66 distributed the parijñās by meditative basis. VAK 5.67 distributes
the same completed abandonments by comprehensive Path-class, determinate
knowledge-operation, and the wider operative side to which a knowledge
belongs.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `āryamārgasya` | genitive singular masculine | of the noble path |
| `sarvāḥ` | nominative plural feminine | all nine parijñās |
| `dve` | nominative dual feminine | two parijñās |
| `laukikasya` | genitive singular masculine | of the mundane path |
| `anvayasya` | genitive singular | of `anvayajñāna`, higher-realm Anvaya-Knowing |
| `ca` | conjunction | and, also |
| `dharmajñānasya` | genitive singular neuter | of Dharma-Knowing |
| `tisraḥ` | nominative plural feminine | three parijñās |
| `tu` | contrastive particle | but, whereas |
| `ṣaṭ` | numeral | six |
| `tat-pakṣasya` | genitive singular masculine | of its side, the dharmajñāna family |
| `pañca` | numeral | five, of the other knowledge-side |

The final `pañca` is supplied by the Bhāṣya as the count for the
`anvayajñāna-pakṣa`. The compact `tatpakṣa` clause cannot be safely expanded
from surface syntax without that prose control.

```text
# tokens: āryamārgasya sarvāḥ dve laukikasya anvayasya ca dharmajñānasya tisraḥ tu ṣaṭ tat-pakṣasya pañca ca
```

## 4. Grammar

**Read each genitive with the missing “fruit.”** *Sarvāḥ* supplies the full
nine. Supply *dve* again with *anvayasya ca*. The second “two” tells us how
many. The prose must tell us which two.

In *ṣaṭ tatpakṣasya*, “six of its side,” *tat* picks up Dharma-Knowing. The
final *pañca ca* supplies a second total. Restore the corresponding side of
Anvaya-Knowing. A side includes Acceptance as well as Knowing.

```nltk-fcfg
% start S
# tokens: āryamārgasya sarvāḥ dve laukikasya anvayasya ca dharmajñānasya tisraḥ tu ṣaṭ tat-pakṣasya pañca ca
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> PATH[SEM=?s0] TWO[SEM=?s1] THREE[SEM=?s2] SIDES[SEM=?s3]
PATH[SEM=<Count(?noble,?nine)>] -> NOBLE[CASE=gen,NUM=sg,SEM=?noble] EVERY[CASE=nom,NUM=pl,GEN=f,SEM=?nine]
TWO[SEM=<(Count(?mundane,?two) & Count(?anvaya,?two))>] -> PAIR[CASE=nom,NUM=du,GEN=f,SEM=?two] MUNDANE[CASE=gen,NUM=sg,SEM=?mundane] ANVAYA[CASE=gen,NUM=sg,SEM=?anvaya] AND
THREE[SEM=<Count(?dharma,?three)>] -> DHARMA[CASE=gen,NUM=sg,SEM=?dharma] LEXTHREE[CASE=nom,NUM=pl,GEN=f,SEM=?three] BUT
SIDES[SEM=<(Count(?dharma_side,?six) & Count(anvaya_side,?five))>] -> SIX[SEM=?six] SIDE[CASE=gen,NUM=sg,SEM=?dharma_side] FIVE[SEM=?five] AND
NOBLE[CASE=gen,NUM=sg,SEM=<noble>] -> 'āryamārgasya'
EVERY[CASE=nom,NUM=pl,GEN=f,SEM=<nine>] -> 'sarvāḥ'
PAIR[CASE=nom,NUM=du,GEN=f,SEM=<two>] -> 'dve'
MUNDANE[CASE=gen,NUM=sg,SEM=<mundane>] -> 'laukikasya'
ANVAYA[CASE=gen,NUM=sg,SEM=<anvaya>] -> 'anvayasya'
AND -> 'ca'
DHARMA[CASE=gen,NUM=sg,SEM=<dharma>] -> 'dharmajñānasya'
LEXTHREE[CASE=nom,NUM=pl,GEN=f,SEM=<three>] -> 'tisraḥ'
BUT -> 'tu'
SIX[SEM=<six>] -> 'ṣaṭ'
SIDE[CASE=gen,NUM=sg,SEM=<dharma_side>] -> 'tat-pakṣasya'
FIVE[SEM=<five>] -> 'pañca'
```

```nltk-dep
'sarvāḥ' -> 'dve' | 'tisraḥ' | 'tat-pakṣasya' | 'āryamārgasya'
'dve' -> 'laukikasya' | 'anvayasya' | 'ca'
'tisraḥ' -> 'dharmajñānasya' | 'tu'
'tat-pakṣasya' -> 'ṣaṭ' | 'pañca' | 'ca'
```

## 5. Translation

### Literal Translation

> All are fruits of the noble Path, two of the mundane and also of Anvaya,
> but three of Dharma-Knowing. Six belong to its side and five to the other.

### Bhāṣya-informed study translation

> All nine are fruits of the noble Path. Two belong to the mundane Path and
> two to Anvaya-Knowing. Three belong to Dharma-Knowing. Include the
> corresponding Acceptances and the Dharma side has six, the Anvaya side
> five.

## 6. Philosophical Translation

> A completed abandonment may be fruit of the noble Path as a whole, of a
> particular knowledge in its counteractive operation, and of the larger
> group of Acceptance and Knowing containing that operation. These predicates do
> not compete because they determine the result at different levels. The
> numerical asymmetry follows from operative reach: Dharma-Knowing counters
> cultivation-abandonable afflictions across all three realms, while
> Anvaya-Knowing reaches the final two higher-realm completions.

The verse therefore measures relational efficacy, not the intrinsic dignity
of one knowledge over another.

## 7. Technical Vocabulary

**`Āryamārga` — noble path**

The comprehensive uncontaminated Path-class whose fruits include all nine
parijñās. This universal classification can coexist with more specific
knowledge-level classifications.

**`Laukikamārga` — mundane path**

Its two fruits are:

```text
avarabhāgīya-kṣaya-parijñā
rūparāga-kṣaya-parijñā
```

Its abandonment-efficacy is genuine but its parijñā range is restricted.

**`Anvayajñāna` — Anvaya-Knowing**

Knowledge concerning the higher-realm truths. Its fruits are the final two
parijñās:

```text
rūparāga-kṣaya-parijñā
sarva-saṃyojana-paryādāna-parijñā
```

**`Dharmajñāna` — Dharma-Knowing**

Its fruits are the final three parijñās. The Bhāṣya's exact ground is
`tridhātuka-bhāvanāheya-pratipakṣatva`: it functions as counteragent to
cultivation-abandonable afflictions throughout all three realms.

**Reference range and counteractive range**

Dharmajñāna is named in relation to the Desire Realm truths, yet its
cultivation-path efficacy extends through all three realms. The truth-range after
which a knowledge is named does not by itself delimit every operation it can
perform.

**`Pakṣa` — side or operative family**

The Bhāṣya explicitly includes both corresponding `kṣāntis` and `jñānas`.
`Dharmajñāna-pakṣa` and `anvayajñāna-pakṣa` are therefore broader
classificatory subjects than dharmajñāna and anvayajñāna taken alone.

**The two knowledge-sides**

```text
dharmajñāna-pakṣa   → six parijñās
anvayajñāna-pakṣa   → five parijñās
```

The additional fruits belong to moments of Acceptance included by the expanded
family scope.

## 8. Logical Determination

**Do the two twos coincide?** The mundane Path yields abandonment of the
lower fetters and exhaustion of attachment to form. Anvaya-Knowing yields
exhaustion of attachment to form and the final exhaustion of all fetters.
The middle member is common to both.

**Why can six and five be counted among nine?** Add three completions of
Seeing to the respective three and two of Knowing. On this reconstruction
the two final completions occur on both sides. Counting the union gives
nine. The prose gives the totals and the rule for including Acceptance.

```nltk-sem
path : Count(noble,nine)
two : (Count(mundane,two) & Count(anvaya,two))
three : Count(dharma,three)
sides : (Count(dharma_side,six) & Count(anvaya_side,five))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(noble,nine) & (Count(mundane,two) & Count(anvaya,two)) & Count(dharma,three) & (Count(dharma_side,six) & Count(anvaya_side,five)))

# THEORY overlap
# EXPECT overlap T
exists x.(Fruit(mundane,x) & Fruit(anvaya,x))

# THEORY identical
# EXPECT identical F
all x.(Fruit(mundane,x) <-> Fruit(anvaya,x))
```

```nltk-valuation
anvaya => anvaya
anvaya_side => anvaya_side
dharma => dharma
dharma_side => dharma_side
five => five
mundane => mundane
nine => nine
noble => noble
six => six
three => three
two => two
Count => {(noble,nine), (mundane,two), (anvaya,two), (dharma,three), (dharma_side,six), (anvaya_side,five)}
Fruit => {(mundane,lower), (mundane,form), (anvaya,form), (anvaya,final), (dharma,lower), (dharma,form), (dharma,final)}
```

## 9. Interpretive Note

**Classification by productive operation.** The verse no longer asks from
which meditative state a Path proceeds, but under which Path or knowledge-
operation a completed abandonment counts as fruit.

**Mundane efficacy without universal range.** The mundane path yields two
real parijñā completions. The passage does not reduce them to mere temporary
appearance, yet it reserves the complete ninefold range for the noble Path.

**Reference does not exhaust efficacy.** Dharmajñāna's name is Desire Realm
indexed, but its counteractive function on the cultivation path spans all
three realms. Its truth-reference and operational range must be modeled
separately.

**Knowledge versus knowledge-family.** Moving from `jñāna` to `pakṣa` changes
the classificatory subject. The extra fruits do not belong to an isolated
knowledge considered more powerful; they belong to the Acceptance-and-knowledge
sequence taken as a whole.

**Organon interpretation.** A later Dataset should type both the producer and
its level of abstraction:

```text
ParijñāFruitAssertion
    hasResult Parijñā
    hasProductiveSubject
    hasSubjectLevel {PathClass, Knowledge, KnowledgeSide}
    hasCounteractiveRange
    supportedBy SourceSpan
```

This is a project-level representation of the source distinctions, not
formal vocabulary attributed to the Bhāṣya.

## 10. OWL++ Seed

```text
Class: Parijna
Class: ProductiveSubject
Class: PathClass
    SubClassOf: ProductiveSubject
Class: KnowledgeOperation
    SubClassOf: ProductiveSubject
Class: KnowledgeSide
    SubClassOf: ProductiveSubject
Class: ParijnaFruitAssertion
Class: CounteractiveRange

Individual: NoblePath
    Types: PathClass
Individual: MundanePath
    Types: PathClass
Individual: Dharmajnana
    Types: KnowledgeOperation
Individual: Anvayajnana
    Types: KnowledgeOperation
Individual: DharmajnanaSide
    Types: KnowledgeSide
Individual: AnvayajnanaSide
    Types: KnowledgeSide

ObjectProperty: hasProductiveSubject
    Domain: ParijnaFruitAssertion
    Range: ProductiveSubject

ObjectProperty: hasResult
    Domain: ParijnaFruitAssertion
    Range: Parijna

ObjectProperty: includesPathMoment
    Domain: KnowledgeSide
    Range: PathMoment

ObjectProperty: hasCounteractiveRange
    Domain: KnowledgeOperation
    Range: CounteractiveRange

Assertion: NoblePath hasParijnaFruitCount 9
Assertion: MundanePath hasParijnaFruitCount 2
Assertion: Anvayajnana hasParijnaFruitCount 2
Assertion: Dharmajnana hasParijnaFruitCount 3
Assertion: DharmajnanaSide hasParijnaFruitCount 6
Assertion: AnvayajnanaSide hasParijnaFruitCount 5

Assertion: Dharmajnana hasCounteractiveRange AllThreeRealmCultivationAbandonables

Rule: KnowledgeSide(?side)
      AND includesPathMoment(?side, ?moment)
      AND ProducesParijna(?moment, ?p)
    -> HasParijnaFruit(?side, ?p)

Constraint: FruitOf(?p, ?specificSubject)
    doesNotEntail NotFruitOf(?p, ?comprehensiveSubject)

View: ParijnaProductiveOperationMap
    Preserves: ParijnaIdentity, ProductiveSubject, SubjectLevel,
               KnowledgeFamilyMembership, CounteractiveRange,
               FruitCardinality, SourceProvenance
```

The seed preserves the central structure: one completed abandonment can be a
fruit under several nested but non-identical productive descriptions.
