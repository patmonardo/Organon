# VAK_5.31 — Completing and Applying the Support Matrix

## 1. Sanskrit (Devanāgarī)

```sanskrit
निरोधमार्गदृग्घेयाः सर्वे स्वाधिकगोचराः ।
अनास्रवास्त्रिधात्वन्त्यत्रयानास्रवगोचराः ॥ ५.३१ ॥
```

## 2. Sanskrit (IAST)

```text
nirodhamārgadṛggheyāḥ sarve svādhikagocarāḥ |
anāsravās tridhātvantyatrayānāsravagocarāḥ || 5.31 ||
```

The Bhāṣya treats this verse as completing the Support ordering between
sixteen Consciousness classes and sixteen Dharma classes begun in 5.29.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `nirodha-dṛk-heyāḥ` | nominative plural compound | dharmas to be abandoned through Seeing cessation |
| `mārga-dṛk-heyāḥ` | nominative plural compound | dharmas to be abandoned through Seeing the Path |
| `sarve` | nominative plural masculine | all, in every realm |
| `sva-adhika-gocarāḥ` | nominative plural compound | in a cognitive range with their own corresponding Consciousness added |
| `anāsravāḥ` | nominative plural masculine | Dharmas without influx |
| `tri-dhātu-antya-traya` | compound member | the final three Consciousness classes in each of the three domains |
| `anāsrava-gocarāḥ` | nominative plural compound | within the range also of Consciousness without influx |

The bare compound `svādhika` could sound like an indefinite “own and
additional” range. The Bhāṣya determines it exactly: the previously established
range is retained, and the Consciousness corresponding to the Dharma's own
abandonment class is added.

```text
# tokens: nirodha mārga dṛg-heyāḥ sarve sva-adhika-gocarāḥ anāsravāḥ tri-dhātu antya-traya anāsrava gocarāḥ
```

## 4. Grammar

What does *sva* add in *svādhikagocarāḥ*? Read *nirodha* and *mārga* one at
a time. A dharma to be abandoned through Seeing cessation gains the
Consciousness class abandoned through Seeing cessation in its own realm. The
Path case gains the corresponding Path class. *Sarve* extends this rule to
all the realms.

Compare *svaka* in 5.29 with *sva* here. There “own” selected three
classes from the same realm. Here it singles out just one. The prose
repeats *tasyaiva*, “of that very one,” separately for cessation and
the Path. A count of six alone cannot tell us which sixth to add.

The two occurrences of *anāsrava* in the second line have different jobs.
The first, *anāsravāḥ*, names the dharmas taken as Support. The second is
inside *-gocarāḥ* and adds Consciousness without influx to those that can
take them. Count the “last three” in the order of the five abandonment
classes. They are Seeing cessation, Seeing the Path and Cultivation.

The example turns on one repeated word. In *sukhendriyālambane vijñāne*
the locative asks about a Cognition whose Support is the Pleasure-Faculty.
In *sukhendriyālambanālambane vijñāne* the inner *ālambana* keeps that
relation intact. Supply *vijñāna* after the inner compound. The outer
*ālambana* makes that first Cognition the Support of a further Cognition.

```nltk-fcfg
% start S
# tokens: nirodha mārga dṛg-heyāḥ sarve sva-adhika-gocarāḥ anāsravāḥ tri-dhātu antya-traya anāsrava gocarāḥ
S[SEM=<(?a & ?b)>] -> EXTEND[SEM=?a] WITHOUT[SEM=?b]
EXTEND[SEM=<(AddOwn(?c) & AddOwn(?p))>] -> STOP[SEM=?c] PATH[SEM=?p] SEEN[CASE=nom,NUM=?n] ALL[CASE=nom,NUM=?n] OWN[CASE=nom,NUM=?n]
WITHOUT[SEM=<(Includes(?x,?r,?t) & Also(?x,?a))>] -> PURE[CASE=nom,NUM=?n,SEM=?x] EVERY[SEM=?r] LAST[SEM=?t] FREE[SEM=?a] FIELD[CASE=nom,NUM=?n]
STOP[SEM=<cessation>] -> 'nirodha'
PATH[SEM=<path>] -> 'mārga'
SEEN[CASE=nom,NUM=pl] -> 'dṛg-heyāḥ'
ALL[CASE=nom,NUM=pl] -> 'sarve'
OWN[CASE=nom,NUM=pl] -> 'sva-adhika-gocarāḥ'
PURE[CASE=nom,NUM=pl,SEM=<pure>] -> 'anāsravāḥ'
EVERY[SEM=<three_realms>] -> 'tri-dhātu'
LAST[SEM=<last_three>] -> 'antya-traya'
FREE[SEM=<pure>] -> 'anāsrava'
FIELD[CASE=nom,NUM=pl] -> 'gocarāḥ'
```

```nltk-dep
'dṛg-heyāḥ' -> 'nirodha' | 'mārga' | 'sarve'
'sva-adhika-gocarāḥ' -> 'dṛg-heyāḥ' | 'gocarāḥ'
'gocarāḥ' -> 'anāsravāḥ' | 'antya-traya' | 'anāsrava'
'antya-traya' -> 'tri-dhātu'
```

## 5. Translation

### Literal Translation

> All those to be abandoned through Seeing cessation or the Path are in the
> range of [the foregoing classes] with their own added. Those without influx
> are in the range of the last three in the three realms and of
> [Consciousness] without influx.

### Bhāṣya-informed study translation

> In each realm add one class of Consciousness to the preceding list. For
> dharmas to be abandoned through Seeing cessation add the cessation class,
> and for those to be abandoned through Seeing the Path add the Path class.
> Dharmas without influx serve as Support for ten classes, the last three in
> each realm and Consciousness without influx.

## 6. Philosophical Translation

> The cessation- and Path-seeing Dharma classes extend an established
> cognitive range by one class: the Consciousness corresponding to their
> own abandonment type. Dharmas without influx have a different ten-class
> range. With these additions the sixteen-class Support ordering is
> complete. The Bhāṣya then uses that result twice, first for Cognition
> taking the Pleasure-Faculty as Support and then for Cognition taking that
> Cognition as Support. Each step requires its own anuśaya assessment.

The Support relation does not make a Dharma identical with the Consciousness
or Cognition taking it. Nor does an admissible Support relation by itself
show that an anuśaya lies latent there.

## 7. Technical Vocabulary

**`Nirodha-dṛg-heya` and `mārga-dṛg-heya` — abandoned through Seeing cessation and the Path**

The third and fourth of the five abandonment classes within each realm.
Each gains its own corresponding Consciousness class in addition to
the range already established for its domain.

**`Svādhika` — with one's own added**

The Bhāṣya gives an exact operation:

```text
ExtendedRange = PreviousDomainRange ∪ {OwnCorrespondingConsciousness}
```

**`Antya-traya` — the final three**

The Consciousness classes to be abandoned through Seeing cessation, Seeing the
Path, and Cultivation in each of the three domains.

**`Anāsrava` — without influx**

Here it describes both a Dharma class and a Consciousness class. The Dharma
class without influx is Support for nine final domain-based classes plus
the Consciousness class without influx, making ten.

**`Ālambana-vyavasthā` and `diṅmātra` — Support ordering and indication**

The completed matrix orders which of sixteen Dharma classes can be Supports
for which of sixteen Consciousness classes. `Diṅmātra` introduces an
example of applying that ordering to anuśaya questions, not a full answer
to every possible question.

**`Sukhendriya` — Pleasure-Faculty**

The worked example first classifies it into seven kinds: one Desire Realm
kind to be abandoned through Cultivation, five Form Realm kinds, and one without
influx. Those kinds serve as Supports for twelve Cognition classes.

**`Saṃskṛtālambana` — taking conditioned Dharmas as Supports**

This qualifies the Form Realm anuśayas in the first and second applications.
It is a restriction on their Support, not a name for all Form Realm
Consciousness classes.

**`Sukhendriyālambanālambana` — taking a Cognition of the Pleasure-Faculty as Support**

The second question nests the relation: the Pleasure-Faculty is Support for
a first Cognition; that Cognition is Support for a second. This expands the
second Cognition's admissible classes from twelve to fourteen.

## 8. Logical Determination

Take the Desire row of [5.29](VAK_5.29.md#8-logical-determination). To its
five possibilities add Seeing cessation. Start again with the same five and
add Seeing the Path. Each row now has six entries. They differ in precisely
the sixth entry. Repeat with the eight and ten of
[5.30](VAK_5.30.md#8-logical-determination).

Here is the whole matrix in compact form. A row names a **Support**. The
entries tell us which classes of **Consciousness** can take it. Each line
marked S, O or B represents three identical rows.

| Support | Desire | Form | Formless | Without influx | Count |
|---|---|---|---|---|---:|
| Desire, S, O or B | S · O · B | B | — | Yes | 5 |
| Desire, C | S · O · C · B | B | — | Yes | 6 |
| Desire, P | S · O · P · B | B | — | Yes | 6 |
| Form, S, O or B | S · O · B | S · O · B | B | Yes | 8 |
| Form, C | S · O · B | S · O · C · B | B | Yes | 9 |
| Form, P | S · O · B | S · O · P · B | B | Yes | 9 |
| Formless, S, O or B | S · O · B | S · O · B | S · O · B | Yes | 10 |
| Formless, C | S · O · B | S · O · B | S · O · C · B | Yes | 11 |
| Formless, P | S · O · B | S · O · B | S · O · P · B | Yes | 11 |
| Without influx | C · P · B | C · P · B | C · P · B | Yes | 10 |

S, O, C and P stand for abandonment through Seeing suffering, origination,
cessation and the Path. B stands for abandonment through Cultivation
(*bhāvanā*). Read each letter separately.

**What happens when Cognition itself becomes the Support?**

Begin with the [Pleasure-Faculty](../02-indriya/VAK_2.07.md). The Bhāṣya
gives seven cases. One belongs to Desire (B), five to Form (all five),
and one is without influx.

Why does Form alone supply C in the first count? The seven include a
Form Realm case **to be abandoned through Seeing cessation**. This gives
Form its own C entry. It does not make that instance of pleasure cessation.

There is a second possible source of C, the last row. That row gathers
possibilities across all dharmas without influx. Here we have a particular
one. The Pleasure-Faculty is Feeling. As a conditioned dharma without
influx it falls on the Path side of [1.04–05](../01-dhatu/VAK_1.05.md),
so we use P and B from each realm, together with the class without influx.
Compare [5.14–15](VAK_5.15_bhasya.md) on the two uncontaminated Supports.
This restriction reconstructs the Bhāṣya's count. The prose itself lists
the cases.

| What is taken as Support? | Desire | Form | Formless | Without influx | Total |
|---|---|---|---|---|---:|
| The Pleasure-Faculty | S · O · P · B | S · O · C · P · B | P · B | Yes | 12 |
| A Cognition taking the Pleasure-Faculty | S · O · P · B | S · O · C · P · B | S · O · P · B | Yes | 14 |

For the first count, combine the rows for the seven cases and count each
class once. For the second, use those twelve classes as Supports in turn.
Again the member without influx is conditioned. Now a Formless Cognition
of class B can itself be taken as Support. Look up Formless B above. It
admits Formless S and O. Those are exactly the two new entries.

The two new classes also settle a question of inference. A Formless S
Cognition can take a Formless B Cognition as Support. That B Cognition
can take the Pleasure-Faculty as Support. Yet Formless S is absent from
the first row. Two successive acts of taking a Support do not license
the direct relation. Try the [worked example](../workbooks/05-anusaya/VAK_5.31-DISTILLATION.md).

The numbers twelve and fourteen count kinds of Cognition. The Bhāṣya
then asks which anuśayas adhere, *yathāsaṃbhavam*, “as each case allows.”
[5.32](VAK_5.32.md#8-logical-determination) asks how far that answer goes.

```nltk-sem
extend : (AddOwn(cessation) & AddOwn(path))
without : (Includes(pure,three_realms,last_three) & Also(pure,pure))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AddOwn(cessation) & AddOwn(path) & Includes(pure,three_realms,last_three) & Also(pure,pure))

# THEORY different
# EXPECT different T
AddOwn(cessation) & AddOwn(path) & -AddOwn(cultivation)

# THEORY last
# EXPECT last T
all x.(Last(x) <-> (AddOwn(x) | (x = cultivation)))

# THEORY first
# EXPECT first F
First(desire,cessation) | First(formless,cessation)

# THEORY form
# EXPECT form T
First(form,cessation) & First(form,path)

# THEORY retained
# EXPECT retained T
all r.all x.(First(r,x) -> Second(r,x))

# THEORY gain
# EXPECT gain T
all r.all x.((Second(r,x) & -First(r,x)) <-> ((r = formless) & ((x = suffering) | (x = origin))))

# THEORY direct
# EXPECT direct F
all r.all x.(Second(r,x) -> First(r,x))
```

```nltk-valuation
cessation => cessation
cultivation => cultivation
desire => desire
form => form
formless => formless
last_three => last_three
origin => origin
path => path
pure => pure
suffering => suffering
three_realms => three_realms
AddOwn => {cessation, path}
Includes => {(pure,three_realms,last_three)}
Also => {(pure,pure)}
Last => {cessation, path, cultivation}
Pleasure => {(desire,cultivation), (form,suffering), (form,origin), (form,cessation), (form,path), (form,cultivation), (free,pure)}
First => {(desire,suffering), (desire,origin), (desire,path), (desire,cultivation), (form,suffering), (form,origin), (form,cessation), (form,path), (form,cultivation), (formless,path), (formless,cultivation), (free,pure)}
Second => {(desire,suffering), (desire,origin), (desire,path), (desire,cultivation), (form,suffering), (form,origin), (form,cessation), (form,path), (form,cultivation), (formless,suffering), (formless,origin), (formless,path), (formless,cultivation), (free,pure)}
```

## 9. Interpretive Note

**Source determination.** 5.31 completes the five abandonment classes in
each of the three domains and the class without influx: sixteen Dharma
classes in all. The same sixteenfold classification applies to Consciousness.
The Bhāṣya then demonstrates the Support ordering on a nested case, moving
from seven forms of a faculty to twelve and fourteen Cognition classes.

**The Product as a new premise.** As an Organon reconstruction, the prior
five-, eight-, and ten-class ranges become premises for the additive six-,
nine-, and eleven-class ranges. The completed matrix then becomes a premise
for the two pleasure-faculty questions. This names a logical reuse of the
result; the Bhāṣya supplies the counts and relations, not the fourfold
Organon vocabulary.

**Comparative synthesis.** For the inquiry into individual cognition, the
nested case is especially useful: one Cognition can take another Cognition
as Support while that first Cognition takes a faculty as Support. The Kośa
states the admissible classes and applicable anuśayas; any comparison with
Yoga stages or triadic cognitive powers must preserve those typed relations
before proposing a wider model.

## 10. OWL++ Seed

```text
Class: DharmaClass
Class: ConsciousnessClass
Class: CognitionClass
Class: Domain
Class: AbandonmentType
Class: SupportRelation

ObjectProperty: belongsToRealm
    Domain: DharmaClass or ConsciousnessClass
    Range: Domain

ObjectProperty: hasAbandonmentType
    Domain: DharmaClass or ConsciousnessClass
    Range: AbandonmentType

ObjectProperty: takesAsSupport
    Domain: ConsciousnessClass or CognitionClass
    Range: DharmaClass or CognitionClass

ObjectProperty: extendsRangeWith
    Domain: DharmaClass
    Range: ConsciousnessClass

Rule: NirodhaAbandonableDharma(?d)
    AND PreviousRealmRangeMember(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: NirodhaAbandonableDharma(?d)
    AND OwnNirodhaConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: MargaAbandonableDharma(?d)
    AND PreviousRealmRangeMember(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: MargaAbandonableDharma(?d)
    AND OwnMargaConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: UndefiledDharma(?d)
    AND FinalThreeRealmConsciousness(?c)
    -> takesAsSupport(?c, ?d)

Rule: UndefiledDharma(?d)
    AND UndefiledConsciousness(?c)
    -> takesAsSupport(?c, ?d)

Constraint: takesAsSupport(?c, ?d)
    doesNotEntail determinateAnusayaCount(?d)
```

The seed completes the typed Support layer, including Cognition as a possible
Support, while leaving anuśaya adherence as a further inference.
