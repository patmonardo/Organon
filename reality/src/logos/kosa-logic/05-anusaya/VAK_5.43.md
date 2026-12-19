# VAK_5.43 — The Five Lower Fetters and the Named Three

## 1. Sanskrit (Devanāgarī)

```sanskrit
पञ्चधावरभागीयं द्वाभ्यां कामानतिक्रमः ।
त्रिभिस्तु पुनरावृत्तिर्मुखमूलग्रहात्त्रयम् ॥ ५.४३ ॥
```

## 2. Sanskrit (IAST)

```text
pañcadhāvarabhāgīyaṃ dvābhyāṃ kāmānatikramaḥ |
tribhis tu punarāvṛttir mukha-mūla-grahāt trayam || 5.43 ||
```

VAK 5.43 presents the five lower-part fetters, divides them functionally into
two and three, and explains why scripture names a triad although six
afflictions are abandoned at stream-entry.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `pañcadhā` | indeclinable adverb | fivefold, in five ways |
| `avara-bhāgīyam` | nominative singular neuter collective adjective | belonging or conducive to the lower part |
| `dvābhyām` | instrumental dual | through the two fetters |
| `kāma-anatikramaḥ` | nominative singular masculine compound | failure to pass beyond the Desire Realm |
| `tribhiḥ tu` | instrumental plural with adversative particle | through the three, however |
| `punaḥ-āvṛttiḥ` | nominative singular feminine compound | return again |
| `mukha-mūla-grahāt` | ablative singular compound | because the entrances and roots are included by naming them |
| `trayam` | nominative singular neuter collective | the triad, the group of three |

The Bhāṣya fixes `avara-bhāga` primarily as the Desire Realm. Its alternative
explanation also distinguishes a lower condition of being—ordinary-person
status—from the lower cosmological domain.

```text
# tokens: pañcadhā avara-bhāgīyam dvābhyām kāma-anatikramaḥ tribhiḥ tu punaḥ-āvṛttiḥ mukha-mūla-grahāt trayam
```

## 4. Grammar

**Follow the three numbers.** Supply *saṃyojanam* with *avara-bhāgīyam*. The
adverb *pañcadhā* divides this group. The instrumentals *dvābhyām* and
*tribhiḥ* answer “through which fetters?” Pair them respectively with
*anatikramaḥ* and *āvṛttiḥ*.

Why say “three” again? *Trayam* is a nominative singular collective. Supply
“is taught.” The ablative *mukha-mūla-grahāt* now explains the choice of
names. The question has changed.

```nltk-fcfg
% start S
# tokens: pañcadhā avara-bhāgīyam dvābhyām kāma-anatikramaḥ tribhiḥ tu punaḥ-āvṛttiḥ mukha-mūla-grahāt trayam
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> LOWER[SEM=?s0] STAY[SEM=?s1] RETURNING[SEM=?s2] TEACHING[SEM=?s3]
LOWER[SEM=<Count(?lower,?five)>] -> FIVEFOLD[SEM=?five] LOWERCLASS[CASE=nom,NUM=sg,GEN=n,SEM=?lower]
STAY[SEM=<PreventsExit(?pair,desire)>] -> TWO[CASE=ins,NUM=du,SEM=?pair] NONPASSAGE[CASE=nom,NUM=sg,GEN=m]
RETURNING[SEM=<BringsBack(?three,desire)>] -> THREE[CASE=ins,NUM=pl,SEM=?three] BUT RETURN[CASE=nom,NUM=sg,GEN=f]
TEACHING[SEM=<(RepresentsKinds(?three) & NamesRoots(?three))>] -> GROUNDS[CASE=abl,NUM=sg] TRIAD[CASE=nom,NUM=sg,GEN=n,SEM=?three]
FIVEFOLD[SEM=<five>] -> 'pañcadhā'
LOWERCLASS[CASE=nom,NUM=sg,GEN=n,SEM=<lower>] -> 'avara-bhāgīyam'
TWO[CASE=ins,NUM=du,SEM=<pair>] -> 'dvābhyām'
NONPASSAGE[CASE=nom,NUM=sg,GEN=m] -> 'kāma-anatikramaḥ'
THREE[CASE=ins,NUM=pl,SEM=<three>] -> 'tribhiḥ'
BUT -> 'tu'
RETURN[CASE=nom,NUM=sg,GEN=f] -> 'punaḥ-āvṛttiḥ'
GROUNDS[CASE=abl,NUM=sg] -> 'mukha-mūla-grahāt'
TRIAD[CASE=nom,NUM=sg,GEN=n,SEM=<three>] -> 'trayam'
```

```nltk-dep
'avara-bhāgīyam' -> 'kāma-anatikramaḥ' | 'punaḥ-āvṛttiḥ' | 'trayam' | 'pañcadhā'
'kāma-anatikramaḥ' -> 'dvābhyām'
'punaḥ-āvṛttiḥ' -> 'tribhiḥ' | 'tu'
'trayam' -> 'mukha-mūla-grahāt'
```

## 5. Translation

### Literal Translation

> The lower [group] is fivefold. Through two there is no passing beyond
> desire, through three a return. Three are named because the entrances and
> roots are included.

### Bhāṣya-informed study translation

> Five fetters bind one to the lower part. Two prevent passage beyond the
> Desire Realm. Three bring one back. The teaching names just three because
> they represent the kinds of affliction and give their roots.

## 6. Philosophical Translation

> In the first explanation, desire and ill will prevent passage beyond the
> Desire Realm, while the other three bring return even after passage beyond
> it. An attributed alternative reads “lower” along two axes: ordinary-person
> status for the three and the Desire Realm for the two. The later question
> asks why the teaching names only three when six afflictions are abandoned.
> Its answer selects representative entrances and roots, then names three
> omitted views as set in motion by those roots. The Organon can preserve both
> the abbreviated list and the stated relations to what it omits.

This rendering develops the Bhāṣya's explicit root-relations. The compressed
account of the numerical “entrances” remains provisional and is not expanded
beyond the source's claim.

## 7. Technical Vocabulary

**`Avarabhāgīya` — belonging or conducive to the lower part**

The Bhāṣya's primary explanation identifies the lower part with the desire-
domain and calls the five fetters conformable (`anuguṇa`) to it.

**The five lower-part fetters**

```text
satkāya-dṛṣṭi             personality-view
śīlavrata-parāmarśa       grasping at discipline and observance
vicikitsā                  doubt
kāma-cchanda               desire for sense-objects
vyāpāda                    hostility
```

The first three form the named triad; the last two directly prevent passage
beyond the Desire Realm.

**`Kāmānatikrama` — failure to transcend the Desire Realm**

The retentive function of desire for sense-objects and ill will. The Bhāṣya
states explicitly: through these two one does not pass beyond `kāmadhātu`.

**`Punarāvṛtti` — return again**

The function of the triad under the primary explanation. Even after passage
beyond the Desire Realm, these fetters bring about return.

**`Dauvārika-anucara-sādharmya` — likeness to a gatekeeper and attendants**

The Bhāṣya's simile for the differentiated functions of the lower fetters. It
figures the architecture of blocked passage and return without making the
image itself an additional doctrinal entity.

**`Sattvāvaratā` — lower condition of being**

Identified by the alternative account with ordinary-person status
(`pṛthagjanatva`). On this reading, the three prevent transcendence of this
status.

**`Dhātvavaratā` — lower status of the domain**

Identified with the Desire Realm. On the alternative account, the two prevent
transcendence of this cosmological level.

**`Mukha-graha` — inclusion of the entrance or leading representative**

The three selected fetters stand at the entrances to wider numerical
groupings of affliction. The Bhāṣya's enumerative background is compressed;
the secure determination is representative selection, not “entrance into the
Path.”

**`Mūla-graha` — inclusion through the root**

The Bhāṣya gives three explicit pairs of named factors and views they set in
motion. The stream-entry question supplies the local abandonment context.

**`Pravartita` — set in motion**

The relation of each omitted view to its named root. “Set in motion” follows
the Bhāṣya's wording without specifying a complete causal mechanism.

## 8. Logical Determination

**Which way is the traveler going?** Desire and ill will guard the exit.
Satkāya-view, overvaluation of discipline and observance, and doubt can
bring someone back. A second account assigns the three to ordinary being and
the two to the lower Realm.

**Why name three when six are abandoned at stream-entry?** Count divisions
of Seeing as in 5.04. The three named factors occur in one, two and four
divisions respectively. Then ask what each sets in motion. In the same order
we get extreme-grasping view, overvaluation of views and false view.
Representation and derivation answer the question in different ways.

```nltk-sem
lower : Count(lower,five)
stay : PreventsExit(pair,desire)
returning : BringsBack(three,desire)
teaching : (RepresentsKinds(three) & NamesRoots(three))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(lower,five) & PreventsExit(pair,desire) & BringsBack(three,desire) & (RepresentsKinds(three) & NamesRoots(three)))

# THEORY coverage
# EXPECT coverage T
all x.(Abandoned(x) -> (Named(x) | exists y.(Named(y) & Root(y,x))))

# THEORY only_named
# EXPECT only_named F
all x.(Abandoned(x) -> Named(x))
```

```nltk-valuation
desire => desire
five => five
lower => lower
pair => pair
three => three
Count => {(lower,five)}
PreventsExit => {(pair,desire)}
BringsBack => {(three,desire)}
RepresentsKinds => {three}
NamesRoots => {three}
Root => {(satkaya,extreme), (observance,overviews), (doubt,denial)}
Named => {satkaya, observance, doubt}
Abandoned => {satkaya, observance, doubt, extreme, overviews, denial}
```

## 9. Interpretive Note

**Source determination.** The Blessed One is reported elsewhere to have taught
five lower-part fetters. The Bhāṣya identifies the lower part as the desire-
domain, explains the dyad and triad, records another interpretation, and then
answers why only three of six abandoned afflictions are named.

**Retention and return.** The dyad and triad do not represent merely weaker
and stronger versions of one bondage:

```text
desire and hostility
    → retain within the Desire Realm

personality-view, discipline-and-observance grasping, and doubt
    → produce return after passage beyond
```

The alternative account recasts the difference as domain-status versus path-
status. Both readings are retained because the Bhāṣya reports rather than
eliminates the alternative.

**Correction of `mukha-mūla-graha`.** The selected three do not “grasp the
entrance and root” as afflictive objects. The compound explains scriptural
selection. By naming the leading representatives and generative roots, the
teaching includes wider groups and their derivative views.

**Organon interpretation.** The passage requires distinct typed relations:

```text
bindsToDomain
preventsStatusTranscendence
causesReturn
representsGroupEntrance
setsDerivativeInMotion
isAbandonedInStreamEntryContext
```

A Dataset that retains only list-membership loses the reason why three names
can account for six abandonments. The root graph supplies a genetic mode of
completeness, while provenance preserves which relations are explicit in the
Bhāṣya and which formal structures belong to the Organon reconstruction.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Fetter
Class: LowerPartFetter
    SubClassOf: Fetter
Class: DomainRetainingFetter
    SubClassOf: LowerPartFetter
Class: ReturnProducingFetter
    SubClassOf: LowerPartFetter
Class: AfflictiveView
    SubClassOf: AfflictiveFactor
Class: DesireDomain
Class: OrdinaryPersonStatus
Class: AfflictiveGrouping

ObjectProperty: preventsTranscendenceOf
    Domain: Fetter

ObjectProperty: producesReturnTo
    Domain: Fetter

ObjectProperty: representsEntranceTo
    Domain: Fetter
    Range: AfflictiveGrouping

ObjectProperty: setsInMotion
    Domain: AfflictiveFactor
    Range: AfflictiveView

ObjectProperty: abandonedWithNamedTriadAtStreamEntry
    Domain: AfflictiveView
    Range: LowerPartFetter

Rule: KamaDesireFetter(?x)
    OR HostilityFetter(?x)
    -> preventsTranscendenceOf(?x, DesireDomain)

Rule: SatkayaView(?x)
    -> setsInMotion(?x, ExtremeView)

Rule: DisciplineObservanceGrasping(?x)
    -> setsInMotion(?x, ViewGrasping)

Rule: Doubt(?x)
    -> setsInMotion(?x, FalseView)

Assertion: At stream entry, abandoning the named three fetters
    accompanies abandonment of six afflictions.

View: LowerFetterClassification
    Preserves: FetterIdentity, DomainAxis, StatusAxis, RetentionFunction,
               ReturnFunction, RootDerivativeRelation, ScripturalProvenance
```

This is a project-level sketch, not executable OWL. It keeps the two accounts
of lower bondage distinct and records the three stated root relations without
generalizing stream-entry abandonment into a universal causal rule.
