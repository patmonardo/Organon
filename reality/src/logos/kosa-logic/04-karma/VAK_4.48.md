# VAK_4.48 — Neutral Maturation Below the Fourth Dhyāna

## 1. Sanskrit (Devanāgarī)

```sanskrit
अधोऽपि मध्यमस्त्येके ध्यानान्तरविपाकतः ।
अपूर्वाचरमः पाकस्त्रयाणां चेष्यते यतः ॥ ४.४८ ॥
```

## 2. Sanskrit (IAST)

```iast
adho 'pi madhyam asty eke dhyānāntaravipākataḥ /
apūrvācaramaḥ pākas trayāṇāṃ ceṣyate yataḥ // 4.48 //
```

Padapāṭha-style separation:

```iast
adhaḥ api madhyamaḥ asti eke dhyāna-antara-vipākataḥ /
apūrva-acaramaḥ pākaḥ trayāṇām ca iṣyate yataḥ //
```

`Madhyamaḥ` denotes the middle of the three preceding result-classes: karma
to be experienced as neither pain nor pleasure.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `adhaḥ` | adverb | below; below the fourth dhyāna |
| `api` | particle | also; even |
| `madhyamaḥ` | nominative masculine singular | the middle [class] |
| `asti` | third-person singular present of `√as` | exists; occurs |
| `eke` | nominative masculine plural | some authorities |
| `dhyānāntaravipākataḥ` | ablative compound | because it is the maturation of the intermediate dhyāna |
| `apūrva` | compound member | not prior; not first |
| `acaramaḥ` | nominative masculine singular | not posterior; not last |
| `pākaḥ` | nominative masculine singular | maturation; ripening |
| `trayāṇām` | genitive plural | of the three [karmas] |
| `ca` | conjunction | and; also |
| `iṣyate` | third-person singular passive | is accepted; is maintained |
| `yataḥ` | causal relative adverb | because; since |

**`madhyama`**

The middle class is `aduḥkhāsukhavedanīya`: karma whose maturation is
experienced as neither painful nor pleasant. The verse extends its range; it
does not introduce a fourth result-class.

**`dhyānāntara`**

The intermediate dhyāna lacks both pleasant and painful feeling. Some
authorities therefore argue that its karmic maturation requires the neutral
feeling-class.

**`apūrvācarama`**

The compound means “neither prior nor posterior.” The Bhāṣya's cited sūtra
fixes its force: the three maturations occur together, so none is temporally
first or last.

```text
# tokens: adhaḥ api madhyamaḥ asti eke dhyāna-antara-vipākataḥ apūrva-acaramaḥ pākaḥ trayāṇām ca iṣyate yataḥ
```

## 4. Grammar

**The position of some authorities**

```text
eke [āhuḥ]
adhaḥ api
madhyamaḥ asti
```

> Some authorities maintain that the middle class exists even below.

The verb of saying is understood with `eke`. “Below” means below the fourth
dhyāna, where VAK 4.47 placed the principal range of neutral maturation.

**The intermediate-dhyāna argument**

```text
dhyāna-antara-vipākataḥ
```

> Because it is the maturation of the intermediate dhyāna.

The ablative in `-taḥ` supplies the causal ground for extending the middle
class downward.

**The simultaneous-maturation argument**

```text
yataḥ
trayāṇām pākaḥ
apūrva-acaramaḥ
ca iṣyate
```

> And because a maturation of the three is accepted in which none is prior or
> posterior.

The Bhāṣya explains this as simultaneous maturation, not as an ordering of the
three within the meditative hierarchy.

*Eke* marks the speakers. Both the causal ablative and the clause ending in
*yataḥ* supply reasons for their extension of the middle class.

```nltk-fcfg
% start S
# tokens: adhaḥ api madhyamaḥ asti eke dhyāna-antara-vipākataḥ apūrva-acaramaḥ pākaḥ trayāṇām ca iṣyate yataḥ
S[SEM=<(?claim & ?intermediate & ?together)>] -> CLAIM[SEM=?claim, PROPONENTS=?ref_proponents] INTERMEDIATE[SEM=?intermediate, PROPONENTS=?ref_proponents] TOGETHER[SEM=?together]
CLAIM[SEM=<(Admit(?proponents,?neutral,?below_fourth))>, PROPONENTS=?proponents] -> BELOW[FORM=adverb, SEM=?below_fourth] ALSO[FORM=particle] MIDDLE[CASE=nom, NUM=sg, SEM=?neutral] EXISTS[FORM=finite] TEACHERS[CASE=nom, NUM=pl, SEM=?proponents]
BELOW[FORM=adverb, SEM=<below_fourth>] -> 'adhaḥ'
ALSO[FORM=particle] -> 'api'
MIDDLE[CASE=nom, NUM=sg, SEM=<neutral>] -> 'madhyamaḥ'
EXISTS[FORM=finite] -> 'asti'
TEACHERS[CASE=nom, NUM=pl, SEM=<proponents>] -> 'eke'
INTERMEDIATE[SEM=<(Reason(?proponents,?intermediate))>, PROPONENTS=?proponents] -> GROUND[FORM=adverb, SEM=?intermediate]
GROUND[FORM=adverb, SEM=<intermediate>] -> 'dhyāna-antara-vipākataḥ'
TOGETHER[SEM=<(Timing(?three,?simultaneous))>] -> TIMING[CASE=nom, NUM=sg, SEM=?simultaneous] RIPENING[CASE=nom, NUM=sg] THREE[CASE=gen, NUM=pl, SEM=?three] AND[FORM=particle] ADMITTED[FORM=passive] BECAUSE[FORM=adverb]
TIMING[CASE=nom, NUM=sg, SEM=<simultaneous>] -> 'apūrva-acaramaḥ'
RIPENING[CASE=nom, NUM=sg] -> 'pākaḥ'
THREE[CASE=gen, NUM=pl, SEM=<three>] -> 'trayāṇām'
AND[FORM=particle] -> 'ca'
ADMITTED[FORM=passive] -> 'iṣyate'
BECAUSE[FORM=adverb] -> 'yataḥ'
```

```nltk-dep
'asti' -> 'adhaḥ' | 'api' | 'madhyamaḥ' | 'eke' | 'dhyāna-antara-vipākataḥ' | 'iṣyate'
'iṣyate' -> 'apūrva-acaramaḥ' | 'pākaḥ' | 'trayāṇām' | 'ca' | 'yataḥ'
```

## 5. Translation

### Literal Translation
> Some maintain that the middle class exists even below, because it is the
> maturation of the intermediate dhyāna, and because a maturation of the three
> is accepted in which none is prior or posterior.

### Bhāṣya-informed study translation

> Some maintain that the middle class also exists below, because it is the
> maturation of the intermediate dhyāna and because the maturation of the three
> is accepted as neither prior nor posterior.
## 6. Philosophical Translation

> Some maintain that the middle class exists even below, because it is the maturation of the intermediate dhyāna, and because a maturation of the three is accepted in which none is prior or posterior.

## 7. Technical Vocabulary

**First ground: affective structure of the intermediate dhyāna**

```text
intermediate dhyāna
    lacks pleasant feeling
    lacks painful feeling
    → neutral-feeling maturation required
```

The Bhāṣya records alternatives. One view assigns `sukhendriya` as the
maturation; another says its maturation is not feeling at all. The latter is
rejected as contrary to the treatise because the śāstra allows mental feeling
as the maturation of wholesome karma without `vitarka`.

**Second ground: the cited sūtra**

```text
pleasant-result karma
    → rūpa

painful-result karma
    → citta-caitta dharmas

neutral-result karma
    → citta-viprayukta dharmas
```

These three results can mature simultaneously. The Bhāṣya says this conjunction
of all three maturations occurs only in the Desire Realm.

**`yugapat`**

`Yugapat`, “simultaneously,” is the Bhāṣya's decisive temporal explanation of
the kārikā's `apūrvācarama`.

**`bāhulika`**

The preceding rule is `bāhulika`: a description of what occurs predominantly
or in the general run of cases.

```text
predominant rule
    ≠ exceptionless universal
```

**Textual uncertainty**

After asking whether the exceptional karma is wholesome or unwholesome, the
available Sanskrit witness reads only `durbalaṃ tu tat`, “but it is weak.” The
passage is too compressed to reconstruct the missing doctrinal determination
securely; the uncertainty remains open.

## 8. Logical Determination

**General rule and boundary case**

```text
GENERAL RULE
    wholesome karma through third dhyāna
        → pleasant maturation

BOUNDARY CASE
    intermediate dhyāna has neither pleasure nor pain
        → neutral maturation
```

The boundary case does not destroy the classification. It corrects the range
assigned to one member.

**Scriptural counterexample**

```text
Desire Realm
    → simultaneous maturation of all three result-classes
    → neutral-result karma exists below the fourth dhyāna
```

This directly prevents the earlier distribution from being read as universal.

**Revised quantification**

```text
initial appearance
    ALL lower wholesome karma → pleasant result

Bhāṣya determination
    PREDOMINANTLY lower wholesome karma → pleasant result
    SOME lower karma → neutral result
```

**Simultaneity without identity**

```text
three karmic causes
    → three differently constituted maturations
    → one temporal conjunction
```

Simultaneous actuality does not collapse the differences among the results.

**Dhātu as concrete range**

The Desire Realm is not defined here by one exclusive feeling-result. Its
concrete structure can support the conjunction of all three:

```text
one dhātu
    → multiple karmic determinations
    → simultaneous differentiated maturation
```

In the cited case three karmas ripen together. They yield different things. The
coincidence of maturations does not require three feelings to occur together.

```nltk-sem
claim : Admit(proponents,neutral,below_fourth)
intermediate : Reason(proponents,intermediate)
together : Timing(three,simultaneous)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Admit(proponents,neutral,below_fourth)) & (Reason(proponents,intermediate)) & (Timing(three,simultaneous))

# THEORY three_products
# EXPECT three_products T
Yields(pleasant,form) & Yields(painful,mind) & Yields(neutral,dissociated)

# THEORY one_product
# EXPECT one_product F
exists x.(Yields(pleasant,x) & Yields(painful,x) & Yields(neutral,x))
```

```nltk-valuation
proponents => proponents_d
neutral => neutral_d
below_fourth => below_fourth_d
intermediate => intermediate_d
three => three_d
simultaneous => simultaneous_d
pleasant => pleasant_d
form => form_d
painful => painful_d
mind => mind_d
dissociated => dissociated_d
Admit => {(proponents_d,neutral_d,below_fourth_d)}
Reason => {(proponents_d,intermediate_d)}
Timing => {(three_d,simultaneous_d)}
Yields => {(pleasant_d,form_d), (painful_d,mind_d), (neutral_d,dissociated_d)}
```

## 9. Interpretive Note

**Translation note.** The simultaneous force of `apūrvācarama`, the Desire Realm
restriction, and the qualification of the preceding rule as predominant are supplied
by the Bhāṣya. The Bhāṣya identifies the middle class as neutral-result karma and
reads the three maturations as simultaneous, possible together only in the Desire
Realm. It records differing explanations of the intermediate-dhyāna result and
treats the preceding distribution as predominant, not exceptionless.

**The field corrects the abstract rule**

VAK 4.47 gave a clean distribution by level. VAK 4.48 tests it against the
concrete content of intermediate dhyāna and against the sūtra's counterexample.
The result is not skepticism about classification but a more exact law.

```text
classification
    → application
    → counterexample
    → qualified classification
```

**The middle appears below**

Neutral maturation is not restricted to a highest terminal position. As the
middle determination, it can appear within the lower field when the concrete
conditions exclude both pleasure and pain.

**The Desire Realm field permits differentiated coexistence**

The simultaneous Desire Realm case shows that a karmic field is not a
homogeneous quality shared by everything within it. It is a systematic range
in which distinct determinations can arise, relate, and become actual
together. This is a project-level field interpretation, not a translation of
`dhātu` as “field.”

**Doctrinal restraint**

The kārikā attributes the initial intermediate-dhyāna position to “some.” The
Bhāṣya then supplies arguments and a scriptural case. The textual uncertainty
after `durbalaṃ tu tat` prevents us from forcing a complete sectarian
resolution beyond what the witness supports.

This is the Organon contact. The alternative views, śāstra rejection, sūtra
distribution, Desire Realm restriction, and `bāhulika` qualification belong
to the Bhāṣya.

**Former Philosophical Translation.**
> A general classification must be revised when the concrete field presents a
> boundary case. The intermediate dhyāna lacks the feelings assigned by the
> neighboring categories, while the Desire Realm permits all three karmic
> result-types to mature together. The original law is not discarded; its
> quantificational force is corrected from exceptionless universality to
> predominance, and the extension of the neutral class becomes more adequate
> to the field.

Distinct causal determinations need not produce their effects successively:
their maturations can remain distinct while becoming actual simultaneously.

## 10. OWL++ Seed

```text
Class: Karma
Class: PleasantResultKarma
Class: PainfulResultKarma
Class: NeutralResultKarma
Class: Maturation
Class: SimultaneousMaturation
Class: IntermediateDhyana
Class: DesireRealm
Class: GeneralRule
Class: PredominantRule
Class: BoundaryCase
Class: DoctrinalPosition
Class: SomeAuthoritiesPosition

ObjectProperty: hasMaturation
ObjectProperty: occursIn
ObjectProperty: attributedTo
ObjectProperty: qualifiesRule
ObjectProperty: maturesSimultaneouslyWith
ObjectProperty: suppliesCounterexampleTo

PleasantResultKarma SubClassOf Karma
PainfulResultKarma SubClassOf Karma
NeutralResultKarma SubClassOf Karma
SimultaneousMaturation SubClassOf Maturation
PredominantRule SubClassOf GeneralRule
SomeAuthoritiesPosition SubClassOf DoctrinalPosition

Rule: IntermediateDhyanaRequiresNeutralResultClass
    Karma(?k)
    and occursIn(?k, IntermediateDhyana)
    -> NeutralResultKarma(?k)

Rule: ThreeResultsCanMatureSimultaneouslyInDesireRealm
    PleasantResultKarma(?p)
    and PainfulResultKarma(?d)
    and NeutralResultKarma(?n)
    and occursIn(?p, DesireRealm)
    and occursIn(?d, DesireRealm)
    and occursIn(?n, DesireRealm)
    -> maturesSimultaneouslyWith(?p, ?d)
    and maturesSimultaneouslyWith(?d, ?n)

Constraint: EarlierDistributionIsPredominant
    rule stated in VAK_4_47
    has status PredominantRule
    not exceptionless universal

Constraint: ApurvacaramaIsTemporal
    apurvacarama
    means none of three maturations is temporally first or last
    because the maturations occur simultaneously

Constraint: UncertainPassageRemainsOpen
    exact doctrinal force following durbalam tu tat
    is not reconstructed from the present witness
```

The seed records the exception without erasing the general rule and models
simultaneous maturation as conjunction without identity.
