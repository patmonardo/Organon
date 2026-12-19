# VAK_5.29 — The First Entry in the Support Matrix

## 1. Sanskrit (Devanāgarī)

```sanskrit
दुःखहेतुदृगभ्यासप्रहेयाः कामधातुजाः ।
स्वकत्रयैकरूपाप्तामलविज्ञानगोचराः ॥ ५.२९ ॥
```

## 2. Sanskrit (IAST)

```text
duḥkhahetudṛgabhyāsapraheyāḥ kāmadhātujāḥ |
svakatrayaikarūpāptāmalavijñānagocarāḥ || 5.29 ||
```

The Bhāṣya identifies this as the first entry in a condensed exposition
(`piṇḍavibhāṣā`) of which Dharma classes can be Supports for which
Consciousness classes. Possible anuśaya adherence is then inferred.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `duḥkha-dṛk-praheyāḥ` | nominative plural compound | dharmas to be abandoned through Seeing suffering |
| `hetu-dṛk-praheyāḥ` | nominative plural compound | dharmas to be abandoned through Seeing its cause or origination |
| `abhyāsa-praheyāḥ` | nominative plural compound | dharmas to be abandoned through Cultivation |
| `kāma-dhātu-jāḥ` | nominative plural compound | belonging to or arisen in the Desire Realm |
| `svaka-traya` | compound member | the three [Consciousness classes] belonging to their own realm |
| `eka-rūpa-āpta` | compound member | one [Consciousness class] belonging to the Form Realm |
| `amala-vijñāna` | compound member | undefiled Cognition |
| `gocarāḥ` | nominative plural masculine | within the cognitive range of |

The first three entries expand one compound. The verse distributes `praheyāḥ` across three
path-indexed classes. The Bhāṣya explicitly analyzes `svakatraya` as “their
own three” and `ekarūpāpta` as “one belonging to the Form Realm.”

```text
# tokens: duḥkha hetu dṛg abhyāsa praheyāḥ kāma-dhātu-jāḥ svaka-traya eka-rūpa-āpta amala vijñāna gocarāḥ
```

## 4. Grammar

Start at the two ends of the verse. *Kāmadhātujāḥ* tells us where the
dharmas arise. *Gocarāḥ* tells us what they are for Cognition. Both are
nominative plural. The dharmas stand as subject. Ask of them, “Which
Cognitions can take these as Support?”

Now open the first compound. *Dṛk* does duty twice, for Seeing suffering and
Seeing its cause. *Abhyāsa* supplies the third way, Cultivation. All three
share *praheyāḥ*, “to be abandoned.” The Bhāṣya gives *samudaya* for *hetu*
and *bhāvanā* for *abhyāsa*.

In the prose *katamo dharmaḥ* asks which dharma. The genitive
*kasya cittasya* asks of which Consciousness it is the Support. This
gives the direction of the relation even when both sides have identical
class names.

In the second line keep *eka* with *rūpāpta*. It counts one class belonging
to Form. *Svaka* qualifies the three. *Amala* gives the last member. Read
*vijñāna* with all three expressions.

```nltk-fcfg
% start S
# tokens: duḥkha hetu dṛg abhyāsa praheyāḥ kāma-dhātu-jāḥ svaka-traya eka-rūpa-āpta amala vijñāna gocarāḥ
S[SEM=<(?a & ?b(?r))>] -> SUBJECT[NUM=?n,REALM=?r,SEM=?a] RANGE[NUM=?n,SEM=?b]
SUBJECT[NUM=?n,REALM=?r,SEM=<(Row(?r,?s) & Row(?r,?o) & Row(?r,?c))>] -> SUFFERING[SEM=?s] CAUSE[SEM=?o] SEEING PRACTICE[SEM=?c] ABANDON[CASE=nom,NUM=?n] REALM[CASE=nom,NUM=?n,SEM=?r]
RANGE[NUM=?n,SEM=<\x.(Includes(x,?a) & Includes(x,?b) & Includes(x,?c))>] -> OWN[SEM=?a] HIGHER[SEM=?b] PURE[SEM=?c] COGNITION FIELD[CASE=nom,NUM=?n]
SUFFERING[SEM=<suffering>] -> 'duḥkha'
CAUSE[SEM=<origin>] -> 'hetu'
SEEING -> 'dṛg'
PRACTICE[SEM=<cultivation>] -> 'abhyāsa'
ABANDON[CASE=nom,NUM=pl] -> 'praheyāḥ'
REALM[CASE=nom,NUM=pl,SEM=<desire>] -> 'kāma-dhātu-jāḥ'
OWN[SEM=<own_three>] -> 'svaka-traya'
HIGHER[SEM=<one_form>] -> 'eka-rūpa-āpta'
PURE[SEM=<pure>] -> 'amala'
COGNITION -> 'vijñāna'
FIELD[CASE=nom,NUM=pl] -> 'gocarāḥ'
```

```nltk-dep
'dṛg' -> 'duḥkha' | 'hetu'
'praheyāḥ' -> 'dṛg' | 'abhyāsa'
'kāma-dhātu-jāḥ' -> 'praheyāḥ'
'gocarāḥ' -> 'kāma-dhātu-jāḥ' | 'vijñāna'
'vijñāna' -> 'svaka-traya' | 'eka-rūpa-āpta' | 'amala'
```

## 5. Translation

### Literal Translation

> Those born in the Desire Realm, to be abandoned through Seeing suffering
> and its cause or through Cultivation, are within the range of three
> Cognitions of their own realm, one belonging to Form and undefiled
> Cognition.

### Bhāṣya-informed study translation

> Take the Desire Realm dharmas to be abandoned through Seeing suffering,
> Seeing origination or Cultivation. Each of these three classes can serve as
> Support for five kinds of Cognition. Three belong to Desire, the same three
> just named. One belongs to Form, the class to be abandoned through
> Cultivation. One is without influx.

## 6. Philosophical Translation

> The three indicated Desire Realm Dharma classes are within the cognitive
> range of their corresponding Desire Realm Consciousness classes, a Form
> Realm Consciousness class, and undefiled Cognition. The Dharma class and
> the Consciousness class must be determined separately. Their Support
> relation is established before possible anuśaya adherence is inferred.

This does not assert that every Consciousness having a contaminated Dharma
as Support is thereby contaminated. Support access and anuśaya adherence
are distinct relations.

## 7. Technical Vocabulary

**`Piṇḍavibhāṣā` — condensed systematic exposition**

The Bhāṣya's name for the method beginning here. Rather than answer a flood of
individual questions, it compresses them into typed classes and reusable
relations.

**The sixteen Dharma and Consciousness classes**

The Bhāṣya supplies the governing classification:

```text
5 Desire Realm classes
5 Form Realm classes
5 Formless Realm classes
1 undefiled class
    = 16 dharma-classes

the same division
    = 16 Consciousness classes
```

The five within each realm are the four classes abandoned through Seeing the four
truths and the class abandoned through Cultivation. VAK 5.29 begins with three of
the five Desire Realm classes.

**`Praheya` — to be abandoned**

A relational determination indexed to a path-operation, not an intrinsic
description detached from that operation.

**`Gocara` — cognitive range**

What a Cognition can range over. The Bhāṣya specifies these Dharmas as
Supports (`ālambana`) of the corresponding Consciousness classes. The
verse and prose terms are related here, not lexically identical.

**`Amala-vijñāna` — undefiled Cognition**

The verse's undefiled Cognition corresponds to the prose's Consciousness
class without influx (`anāsrava`). Its access to contaminated Dharmas
does not by itself make that Consciousness contaminated.

**`Abhyūhitavya` — to be inferred**

The Bhāṣya's methodological instruction: once the Support relation is
known, the possible number of anuśayas lying latent with respect to that
Thing is to be inferred.

## 8. Logical Determination

Take the Thing left over from [5.28](VAK_5.28.md#8-logical-determination),
the class abandoned through Seeing suffering. Locate it in Desire. Can a
Consciousness to be abandoned through Seeing origination still take it as
Support? Yes. That Consciousness is one of the “own three.”

Read the prose in the order of its verbs. *Jñātvā* asks us first to know
which dharma is the Support of which Consciousness. *Abhyūhitavyam* then
asks us to infer how many anuśayas adhere. “Support Matrix” is our name
for the intervening work. The Bhāṣya calls its method *piṇḍavibhāṣā*,
a condensed exposition.

Here is the first entry in the matrix. Choose **one** of the three classes
on the left. Read across to find **all five** kinds of Consciousness that
can take it as Support. Repeat for the other two. That gives fifteen
possible pairs.

What has the calculation answered? We know where to look for an anuśaya that
may adhere. We still have to establish adherence. The fifth possibility,
Consciousness without influx, makes the difference especially clear. It can
take the Thing as Support without any affliction being conjoined with it.

| Desire Realm Support, classified by abandonment | Desire | Form | Formless | Without influx |
|---|---|---|---|---|
| Seeing suffering | S, O, B | B | — | Yes |
| Seeing origination | S, O, B | B | — | Yes |
| Cultivation | S, O, B | B | — | Yes |

S and O mean Seeing suffering and Seeing origination. B stands for
*bhāvanā*, Cultivation. Each entry names a class **to be abandoned**
in that way. In the model, `Takes` gives the columns common to each row.
Try the [first Workbook exercise](../workbooks/05-anusaya/VAK_5.29-DISTILLATION.md)
before moving the Support to Form.

```nltk-sem
subject : (Row(desire,suffering) & Row(desire,origin) & Row(desire,cultivation))
range : \x.(Includes(x,own_three) & Includes(x,one_form) & Includes(x,pure))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Row(desire,suffering) & Row(desire,origin) & Row(desire,cultivation) & Includes(desire,own_three) & Includes(desire,one_form) & Includes(desire,pure))

# THEORY own
# EXPECT own T
all x.(Row(desire,x) -> Takes(desire,x))

# THEORY crossing
# EXPECT crossing T
Row(desire,suffering) & Takes(desire,origin)

# THEORY higher
# EXPECT higher T
all x.(Takes(form,x) <-> (x = cultivation))

# THEORY all_higher
# EXPECT all_higher F
all x.(Row(desire,x) -> Takes(form,x))

# THEORY influx
# EXPECT influx F
all r.all x.(Takes(r,x) -> WithInflux(r))

# THEORY same_class
# EXPECT same_class F
all x.all y.((Row(desire,x) & Takes(desire,y)) -> (x = y))
```

```nltk-valuation
cultivation => cultivation
desire => desire
form => form
one_form => one_form
origin => origin
own_three => own_three
pure => pure
suffering => suffering
Row => {(desire,suffering), (desire,origin), (desire,cultivation)}
Includes => {(desire,own_three), (desire,one_form), (desire,pure)}
Takes => {(desire,suffering), (desire,origin), (desire,cultivation), (form,cultivation), (free,pure)}
WithInflux => {desire, form, formless}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya classifies Dharmas and Consciousnesses
by the same sixteenfold scheme. It then makes the `ālambana` relation the
lookup key: determine which Consciousness can take which Dharma class as
Support, then infer the possible anuśaya count for a Thing. VAK 5.29 supplies
the first three Dharma rows of this matrix.

**Continuation of VAK 5.28.** The preceding verse showed that an abandoned
Thing may remain the Support of a still-unabandoned affliction. The present
verse begins classifying which Consciousness classes can have specified
Dharma classes as Supports. It begins the typed map needed for that inquiry.

**Yoga–Organon reconstruction.** This is Path rendered as determinate
Objectivity. A path-operation does not merely label a state “abandoned”; it
must know the exact range of cognitive standpoints from which that determination
can still be presented. The bhūmis can therefore display increasingly adequate
rows of transformed relation, while the Path in itself supplies the complete
principle governing their sequence.

**Interpretation.** The extraordinary economy lies in the order of reasoning:

```text
typed classification
    → admissible Consciousness–Support relations
        → inferred anuśaya determinations
```

This is systematic compression without loss of determinacy. The Bhāṣya does
not abbreviate by omitting the relations; it abbreviates by discovering the
rule from which the many cases can be regenerated.

## 10. OWL++ Seed

```text
Class: DharmaClass
Class: ConsciousnessClass
Class: Realm
Class: PathOperation
Class: AnusayaAdherence
Class: SupportRelation

ObjectProperty: belongsToRealm
    Domain: DharmaClass or ConsciousnessClass
    Range: Realm

ObjectProperty: abandonedBy
    Domain: DharmaClass or ConsciousnessClass
    Range: PathOperation

ObjectProperty: takesAsSupport
    Domain: ConsciousnessClass
    Range: DharmaClass

ObjectProperty: permitsInferenceOf
    Domain: SupportRelation
    Range: AnusayaAdherence

Individual: KamaSufferingSeeingDharma
    Types: DharmaClass
    belongsToRealm: KamaDhatu
    abandonedBy: SeeingSuffering

Individual: KamaOriginationSeeingDharma
    Types: DharmaClass
    belongsToRealm: KamaDhatu
    abandonedBy: SeeingOrigination

Individual: KamaCultivationDharma
    Types: DharmaClass
    belongsToRealm: KamaDhatu
    abandonedBy: Cultivation

Rule: CorrespondingKamaConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: RupaCultivationConsciousness(?c)
    AND PresentVerseDharmaClass(?d)
    -> takesAsSupport(?c, ?d)

Rule: UndefiledConsciousness(?c)
    AND PresentVerseDharmaClass(?d)
    -> takesAsSupport(?c, ?d)

Constraint: takesAsSupport(?c, ?d)
    doesNotEntail ContaminatedBy(?c, ?d)
```

The seed represents the Support matrix as an inferential interface. It
does not collapse Consciousness, Support, or anuśaya adherence into one relation.
