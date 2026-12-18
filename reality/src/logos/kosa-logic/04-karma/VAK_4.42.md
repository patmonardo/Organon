# VAK_4.42 — Loss by Realm Shift, Abandonment by Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामाप्तं कुशलारूपं मूलच्छेदोर्ध्वजन्मतः ।
प्रतिपक्षोदयात् क्लिष्टमरूपं तु विहीयते ॥ ४.४२ ॥
```

## 2. Sanskrit (IAST)

```iast
kāmāptaṃ kuśalārūpaṃ mūlacchedordhvajanmataḥ /
pratipakṣodayāt kliṣṭam arūpaṃ tu vihīyate // 4.42 //
```



The Bhāṣya explicitly glosses both classes as `arūpasvabhāva`, non-Form
by nature. `Arūpa` here does not mean avijñapti, which Sarvāstivāda classifies
as `rūpa`, and it does not mean the formless realm (`ārūpya`).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kāmāptam` | nominative neuter singular compound | belonging to the desire realm |
| `kuśalārūpam` | nominative neuter singular compound | wholesome non-Form dharma |
| `mūlacchedāt` | ablative singular compound | through severance of the root |
| `ūrdhvajanmataḥ` | ablative singular compound | through birth above; rebirth in a higher realm |
| `pratipakṣodayāt` | ablative singular compound | through arising of the counteragent |
| `kliṣṭam` | nominative neuter singular | defiled; afflicted |
| `arūpam` | nominative neuter singular | non-Form dharma |
| `tu` | contrastive particle | but; however |
| `vihīyate` | third-person singular present passive from `vi-√hā` | is abandoned, lost, left behind |


**Word division (verse order).** `kāma-āptam kuśala-arūpam mūla-cchedāt ūrdhva-janmataḥ / pratipakṣa-udayāt kliṣṭam arūpam tu vihīyate //`

**`arūpa` and `ārūpya`**

```text
arūpa
    non-Form by nature

ārūpya
    the Formless Realm
    or a formless attainment

avijñapti
    imperceptible but classified as Form (`rūpa`)
```

The earlier report incorrectly associated `arūpa` with avijñapti. The
Bhāṣya rules that out.

**`kāmāpta`**

The Bhāṣya glosses this as `kāmāvacara`, belonging to the desire realm. The
wholesome non-Form dharma depends both on wholesome roots and on present
possession within that realm.

**`mūlaccheda`**

The root is specified as the wholesome roots (`kuśalamūla`). Their complete
severance removes the causal basis of the wholesome non-Form dharma.

**`ūrdhvajanman`**

Birth above is explicitly rebirth in either:

```text
rūpadhātu
    the Form Realm

ārūpyadhātu
    the Formless Realm
```

The Desire Realm dharma is no longer possessed after transition to a higher
realm.

**`pratipakṣa`**

A `pratipakṣa` is a determinate counteragent. The Bhāṣya identifies it with
the corresponding Path of abandonment (`prahāṇamārga`) appropriate to a
specific kind of defilement.

```text
# tokens: kāma-āptam kuśala-arūpam mūla-cchedāt ūrdhva-janmataḥ pratipakṣa-udayāt kliṣṭam arūpam tu vihīyate
```

## 4. Grammar

**Wholesome non-Form dharma**

```text
kāma-āptam kuśalam arūpam
mūla-cchedāt ūrdhva-janmataḥ [ca]
vihīyate
```

> Wholesome non-Form dharma belonging to the desire realm is abandoned
> through severance of the wholesome roots or through birth above.

The two ablatives state alternative causes. The verb appears only in the
second half but governs both clauses.

**Defiled non-Form dharma**

```text
kliṣṭam arūpam tu
pratipakṣa-udayāt
vihīyate
```

> Defiled non-Form dharma, however, is abandoned through arising of its
> counteragent.

`Tu` contrasts the causal structure of defiled dharmas with the two losses of
Desire Realm wholesome dharmas.

The final passive governs both halves. The Desire Realm qualification belongs to the wholesome non-Form case. The second half specifies the appropriate counteragent for a defiled dharma.

```nltk-fcfg
% start S
# tokens: kāma-āptam kuśala-arūpam mūla-cchedāt ūrdhva-janmataḥ pratipakṣa-udayāt kliṣṭam arūpam tu vihīyate
S[SEM=<(?wholesome & ?defiled)>] -> WHOLESOME[SEM=?wholesome] DEFILED[SEM=?defiled]
WHOLESOME[SEM=<(LostBy(?desire_good,?severance) & LostBy(?desire_good,?higher_birth))>] -> REALM[CASE=nom, NUM=sg] GOOD[CASE=nom, NUM=sg, SEM=?desire_good] CUT[CASE=abl, NUM=sg, SEM=?severance] REBIRTH[FORM=adverb, SEM=?higher_birth]
REALM[CASE=nom, NUM=sg] -> 'kāma-āptam'
GOOD[CASE=nom, NUM=sg, SEM=<desire_good>] -> 'kuśala-arūpam'
CUT[CASE=abl, NUM=sg, SEM=<severance>] -> 'mūla-cchedāt'
REBIRTH[FORM=adverb, SEM=<higher_birth>] -> 'ūrdhva-janmataḥ'
DEFILED[SEM=<(LostBy(?defiled,?counteragent))>] -> REMEDY[CASE=abl, NUM=sg, SEM=?counteragent] AFFLICTED[CASE=nom, NUM=sg, SEM=?defiled] NONFORM[CASE=nom, NUM=sg] BUT[FORM=particle] ABANDONED[FORM=passive]
REMEDY[CASE=abl, NUM=sg, SEM=<counteragent>] -> 'pratipakṣa-udayāt'
AFFLICTED[CASE=nom, NUM=sg, SEM=<defiled>] -> 'kliṣṭam'
NONFORM[CASE=nom, NUM=sg] -> 'arūpam'
BUT[FORM=particle] -> 'tu'
ABANDONED[FORM=passive] -> 'vihīyate'
```

```nltk-dep
'kuśala-arūpam' -> 'kāma-āptam' | 'mūla-cchedāt' | 'ūrdhva-janmataḥ' | 'vihīyate'
'vihīyate' -> 'pratipakṣa-udayāt' | 'kliṣṭam' | 'arūpam' | 'tu'
```

## 5. Translation

### Literal Translation
> Wholesome non-Form dharma belonging to the desire realm is abandoned
> through severance of the root or through birth above. Defiled non-Form
> dharma, however, is abandoned through the arising of its counteragent.

### Bhāṣya-informed study translation

> A wholesome non-Form dharma belonging to the desire realm is lost through
> severance of the roots or birth in a higher realm; a defiled non-Form
> dharma, however, is abandoned through arising of its counteragent.

## 6. Philosophical Translation

> Wholesome non-Form dharma belonging to the desire realm is abandoned through severance of the root or through birth above. Defiled non-Form dharma, however, is abandoned through the arising of its counteragent.

## 7. Technical Vocabulary

**Wholesome non-Form dharmas of the desire realm**

These are wholesome dharmas whose intrinsic nature is non-Form and whose
realm is kāmadhātu. The Bhāṣya does not reduce them to one subtype in this
short passage.

Their possession depends on:

```text
wholesome roots remain intact
desire realm remains current
```

**Root-severance versus contrary action**

```text
unwholesome act occurs
    → contrary determination may arise
    → wholesome capacities need not all disappear

wholesome roots severed
    → generative support of wholesome dharmas destroyed
```

The second is a radical causal loss, not an ordinary lapse.

**Realm transition**

Rebirth above does not destroy the wholesome roots. It changes the realm in
which the continuum is presently configured:

```text
Desire Realm dharma possessed
    → rebirth in the Form or Formless Realm
    → Desire Realm possession ceases
```

Past karmic history and present possession remain different questions.

**`upakleśaprakāra`**

The Bhāṣya speaks of each determinate type or species of secondary defilement.
Defilement is not treated as one undifferentiated stain.

**`prahāṇamārga`**

For each defilement-type there is an appropriate Path effecting abandonment:

```text
defilement-type D
    ↔ corresponding abandonment-Path P

P arises
    → D abandoned
```

**`saparivāra`**

The defilement is abandoned together with its associated complex or
“entourage.” The counteragent addresses the determinate formation, not merely
an isolated name abstracted from its connected factors.

## 8. Logical Determination

**Three modes of cessation**

```text
root-loss
    wholesome causal capacity severed

realm-transition
    former realm-bound possession ends

counteragent-arising
    specific defiled determination actively abandoned
```

The shared result “no longer possessed” does not make these processes
identical.

**Specific mediated opposition**

```text
not appearing now
    ≠ abandoned

being externally prevented
    ≠ abandoned

corresponding Path arises
    → abandonment in the strict sense
```

The Bhāṣya states `nānyathā`: not otherwise.

**Type-specific counteragent**

The relation is typed:

```text
for a given upakleśa-prakāra
    its applicable prahāṇamārga abandons it
```

A generic positive state is not automatically the counteragent to every
defilement. The passage does not establish a numerical one-to-one mapping
between defilement types and distinct Path instances.

**Taxonomic boundary**

```text
non-Form by nature
    excludes avijñapti here

formless realm
    is only one possible higher rebirth
```

Correct conceptual analysis therefore depends on maintaining the lexical
difference between `arūpa`, `rūpa`, and `ārūpya`.

A schematic pair of distinct afflictions and Paths tests the qualification that each Path abandons the corresponding type together with its associated factors.

```nltk-sem
wholesome : LostBy(desire_good,severance) & LostBy(desire_good,higher_birth)
defiled : LostBy(defiled,counteragent)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(LostBy(desire_good,severance) & LostBy(desire_good,higher_birth)) & (LostBy(defiled,counteragent))

# THEORY appropriate_path
# EXPECT appropriate_path T
all x.all y.(Abandons(x,y) -> Counters(x,y))

# THEORY any_path
# EXPECT any_path F
Abandons(path_one,fault_two) & Abandons(path_two,fault_one)
```

```nltk-valuation
desire_good => desire_good_d
severance => severance_d
higher_birth => higher_birth_d
defiled => defiled_d
counteragent => counteragent_d
path_one => path_one_d
fault_one => fault_one_d
path_two => path_two_d
fault_two => fault_two_d
LostBy => {(desire_good_d,severance_d), (desire_good_d,higher_birth_d), (defiled_d,counteragent_d)}
Counters => {(path_one_d,fault_one_d), (path_two_d,fault_two_d)}
Abandons => {(path_one_d,fault_one_d), (path_two_d,fault_two_d)}
```

## 9. Interpretive Note

**Translation note.** The specification of the two higher realms and the strict correspondence
between each defilement and its Path of abandonment are supplied by the
Bhāṣya.

**Abandonment is not disappearance**

The second half gives the strongest result:

```text
defilement not currently manifest
    may remain un-abandoned

counteragent Path arises
    → defilement and its complex removed
```

This is why restraint, suppression, and abandonment cannot be collapsed.
Restraint can prevent expression while the underlying afflictive
determination remains available.

**Determinate negation**

The counteragent is not an abstract “not-defilement.” It is a positive Path
determination specifically capable of abandoning this type of defilement:

```text
D is not merely absent
D is negated through P
P is the determinate contrary of D
```

The negation is therefore mediated and productive, not an empty logical
complement.

**Realm is a condition, not a location label**

Birth above changes the conditioning architecture of the continuum. A
Desire Realm-specific wholesome dharma ceases to be presently possessed
because the realm to which it belongs is no longer the current configuration.

This does not turn `dhātu` into a temporal bridge or hidden substance. It
states the realm-index of the determination.

**Correction of the earlier wording**

The earlier association of `arūpa` with avijñapti confused imperceptibility
with non-Form nature. Avijñapti may be imperceptible, but within the
Sarvāstivāda classification it remains `rūpa`. The Bhāṣya’s
`arūpasvabhāva` makes the present boundary explicit.

This is the Organon contact: causal support, realm-compatibility, and
specific mediated opposition. The doctrinal classes and strict counteragent
relation remain Bhāṣya determinations.

**Former Philosophical Translation.**
> A wholesome determination may cease because its generative root is
> destroyed or because the continuum leaves the realm in which that
> determination belongs. A defiled determination requires another logic: it
> is not abandoned through mere absence, distraction, or external prevention,
> but through the arising of the determinate Path that opposes and removes
> that particular form of defilement together with its operative complex.

The verse therefore distinguishes loss of causal support, loss of
realm-compatibility, and mediated abandonment through a specific contrary.

## 10. OWL++ Seed

```text
Class: Dharma
Class: NonFormDharma
Class: WholesomeNonFormDharma
Class: DefiledNonFormDharma
Class: DesireRealm
Class: FormRealm
Class: FormlessRealm
Class: WholesomeRoot
Class: SeveranceOfWholesomeRoots
Class: HigherRealmRebirth
Class: DefilementType
Class: Counteragent
Class: PathOfAbandonment
Class: AssociatedComplex

ObjectProperty: belongsToRealm
ObjectProperty: dependsOn
ObjectProperty: abandonedThrough
ObjectProperty: correspondsTo
ObjectProperty: abandons
ObjectProperty: accompaniedBy

WholesomeNonFormDharma SubClassOf NonFormDharma
DefiledNonFormDharma SubClassOf NonFormDharma
PathOfAbandonment SubClassOf Counteragent

Rule: WholesomeRootSeverance
    WholesomeNonFormDharma(?d)
    and dependsOn(?d, WholesomeRoot)
    and SeveranceOfWholesomeRoots(?s)
    -> abandonedThrough(?d, ?s)

Rule: HigherRealmTransition
    WholesomeNonFormDharma(?d)
    and belongsToRealm(?d, DesireRealm)
    and HigherRealmRebirth(?r)
    -> abandonedThrough(?d, ?r)

Rule: SpecificCounteragentAbandonment
    DefilementType(?d)
    and PathOfAbandonment(?p)
    and correspondsTo(?p, ?d)
    -> abandons(?p, ?d)

Constraint: ArupaIsNotAvijnaptiHere
    NonFormDharma in VAK_4_42
    is not Avijnapti
    because Avijnapti is classified as Rupa

Constraint: CounteragentMustCorrespond
    DefilementType is abandoned
    by its corresponding PathOfAbandonment
    and not otherwise

Constraint: NonAppearanceIsNotAbandonment
    temporary absence or suppression
    does not entail strict abandonment
```

The seed records the corrected category and the exact correspondence between
each defilement-type and its abandoning Path.
