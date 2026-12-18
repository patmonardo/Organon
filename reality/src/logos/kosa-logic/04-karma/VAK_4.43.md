# VAK_4.43 — Who Can Bear a Standing Restraint?

## 1. Sanskrit (Devanāgarī)

```sanskrit
नॄणामसंवरो हित्वा षण्ढपण्डद्विधाकृतीन् ।
कुरूंश्च संवरोऽप्येवं देवानां च नॄणां त्रयः ॥ ४.४३ ॥
```

## 2. Sanskrit (IAST)

```iast
nṛṇām asaṃvaro hitvā śaṇḍhapaṇḍadvidhākṛtīn /
kurūṃś ca saṃvaro 'py evaṃ devānāṃ ca nṛṇāṃ trayaḥ // 4.43 //
```

Padapāṭha-style separation:

```iast
nṛṇām asaṃvaraḥ hitvā śaṇḍha-paṇḍa-dvidhākṛtīn /
kurūn ca saṃvaraḥ api evam devānām ca nṛṇām trayaḥ //
```

The verse uses inherited Abhidharma and Vinaya classifications of bodily
supports. They are retained as textual categories and are not silently mapped
onto modern identities.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `nṛṇām` | genitive masculine plural | among humans |
| `asaṃvaraḥ` | nominative masculine singular | acquired non-restraint |
| `hitvā` | absolutive from `√hā` | having excluded; excepting |
| `śaṇḍha` | compound member | an inherited bodily classification |
| `paṇḍa` | compound member | paṇḍaka; an inherited Vinaya classification |
| `dvidhākṛtīn` | accusative plural compound | persons of twofold bodily constitution |
| `kurūn` | accusative masculine plural | the inhabitants of Uttarakuru |
| `saṃvaraḥ` | nominative masculine singular | acquired restraint |
| `api evam` | particles | likewise; under the corresponding restriction |
| `devānām` | genitive masculine plural | among gods |
| `trayaḥ` | nominative masculine plural | the three [restraints] |

**`asaṃvara`**

Non-restraint is not mere absence of restraint. It is an acquired standing
unwholesome form. The question is therefore not which beings can perform an
unwholesome act, but which supports can acquire this persistent determination.

**`saṃvara`**

The three forms already established are:

```text
prātimokṣa-saṃvara
dhyānaja-saṃvara
anāsrava-saṃvara
```

The final `trayaḥ` refers to these three.

**`dvidhākṛti`**

```text
dvidhā
    twofold

kṛti
    formation or constitution
```

The Bhāṣya uses `ubhayavyañjana`, possessing both sexual characteristics, as
the corresponding technical category.

**`Kuru`**

The Kurus are the inhabitants of Uttarakuru. Their exclusion is based on the
Kośa’s account of that world: the required undertaking, meditative discipline,
and harmful practical intention are absent there.

```text
# tokens: nṛṇām asaṃvaraḥ hitvā śaṇḍha-paṇḍa-dvidhākṛtīn kurūn ca saṃvaraḥ api evam devānām ca nṛṇām trayaḥ
```

## 4. Grammar

**Distribution of non-restraint**

```text
nṛṇām asaṃvaraḥ [asti]
śaṇḍha-paṇḍa-dvidhākṛtīn kurūn ca hitvā
```

> Non-restraint occurs among humans, excluding the listed bodily categories
> and the inhabitants of Uttarakuru.

The existential verb is understood. `Hitvā` governs both the compound
enumeration and `kurūn`.

**Distribution of restraint**

```text
saṃvaraḥ api evam [nṛṇām asti]
devānām ca [asti]
```

> Restraint occurs likewise among eligible humans and also among gods.

`Evam` carries the human restriction from the preceding clause. The precise
forms available among gods are stated in VAK 4.44.

**The three among humans**

```text
nṛṇām trayaḥ [saṃvarāḥ santi]
```

> Among humans are the three restraints.

The Bhāṣya makes this distribution explicit. The phrase should not be joined
with `devānām` so as to attribute all three indiscriminately to both modes of
existence.

Read *hitvā* with the accusative exclusions. *Evam* carries that restriction into the next genitive. The added gods belong to the restraint clause. The last numeral counts kinds among humans.

```nltk-fcfg
% start S
# tokens: nṛṇām asaṃvaraḥ hitvā śaṇḍha-paṇḍa-dvidhākṛtīn kurūn ca saṃvaraḥ api evam devānām ca nṛṇām trayaḥ
S[SEM=<(?limit & ?extension & ?count)>] -> LIMIT[SEM=?limit] EXTENSION[SEM=?extension] COUNT[SEM=?count]
LIMIT[SEM=<(Range(?nonrestraint,?humans) & Excludes(?nonrestraint,?listed_groups) & Excludes(?nonrestraint,?kurus))>] -> HUMANS[CASE=gen, NUM=pl, SEM=?humans] OPPOSITE[CASE=nom, NUM=sg, SEM=?nonrestraint] EXCEPT[FORM=absolutive] LIST[CASE=acc, NUM=pl, SEM=?listed_groups] REGION[CASE=acc, NUM=pl, SEM=?kurus] AND[FORM=particle]
HUMANS[CASE=gen, NUM=pl, SEM=<humans>] -> 'nṛṇām'
OPPOSITE[CASE=nom, NUM=sg, SEM=<nonrestraint>] -> 'asaṃvaraḥ'
EXCEPT[FORM=absolutive] -> 'hitvā'
LIST[CASE=acc, NUM=pl, SEM=<listed_groups>] -> 'śaṇḍha-paṇḍa-dvidhākṛtīn'
REGION[CASE=acc, NUM=pl, SEM=<kurus>] -> 'kurūn'
AND[FORM=particle] -> 'ca'
EXTENSION[SEM=<(Range(?restraint,humans) & Excludes(?restraint,listed_groups) & Excludes(?restraint,kurus) & Range(?restraint,?gods))>] -> VOW[CASE=nom, NUM=sg, SEM=?restraint] ALSO[FORM=particle] THUS[FORM=adverb] GODS[CASE=gen, NUM=pl, SEM=?gods] AND[FORM=particle]
VOW[CASE=nom, NUM=sg, SEM=<restraint>] -> 'saṃvaraḥ'
ALSO[FORM=particle] -> 'api'
THUS[FORM=adverb] -> 'evam'
GODS[CASE=gen, NUM=pl, SEM=<gods>] -> 'devānām'
AND[FORM=particle] -> 'ca'
COUNT[SEM=<(ThreeKindsAmong(?humans))>] -> PEOPLE[CASE=gen, NUM=pl, SEM=?humans] THREE[CASE=nom, NUM=pl]
PEOPLE[CASE=gen, NUM=pl, SEM=<humans>] -> 'nṛṇām'
THREE[CASE=nom, NUM=pl] -> 'trayaḥ'
```

```nltk-dep
'asaṃvaraḥ' -> 'nṛṇām' | 'hitvā' | 'śaṇḍha-paṇḍa-dvidhākṛtīn' | 'kurūn' | 'ca' | 'saṃvaraḥ' | 'trayaḥ'
'saṃvaraḥ' -> 'api' | 'evam' | 'devānām' | 'ca'
'trayaḥ' -> 'nṛṇām'
```

## 5. Translation

### Literal Translation
> Non-restraint occurs among humans, excluding the śaṇḍhas, paṇḍakas, persons
> of twofold constitution, and the Kurus. Restraint occurs likewise and also
> among gods. Among humans are the three [restraints].

### Bhāṣya-informed study translation

> Non-restraint occurs among humans, except the śaṇḍhas, paṇḍakas, persons of
> twofold bodily constitution, and the Kurus. Restraint occurs likewise and also
> among gods. Among humans, all three [forms of restraint] are found.
## 6. Philosophical Translation

> Non-restraint occurs among humans, excluding the śaṇḍhas, paṇḍakas, persons of twofold constitution, and the Kurus. Restraint occurs likewise and also among gods. Among humans are the three [restraints].

## 7. Technical Vocabulary

**Act and standing form**

```text
wholesome action
    ≠ necessarily acquired saṃvara

unwholesome action
    ≠ necessarily acquired asaṃvara
```

Both standing forms require a suitable support and sufficiently stable
conditions of acquisition.

**Bhāṣya account of excluded supports**

For the inherited human categories, the text invokes strong affliction,
incapacity for the required discriminative reflection, and absence of intense
`hrī` and `vyapatrāpya`. It then explains absence of non-restraint through
instability of harmful intention.

These are reported doctrinal claims, not neutral modern descriptions of the
persons to whom the categories might be applied.

**`pratisaṃkhyānākṣamatva`**

This means incapacity for the discriminative reflection the system regards as
necessary for undertaking restraint. It concerns the conditions of technical
acquisition, not the mere ability to perform an outwardly wholesome action.

**`hrī` and `vyapatrāpya`**

```text
hrī
    moral shame or inward ethical concern

vyapatrāpya
    moral apprehension regarding blame or consequence
```

The Bhāṣya treats their intensity as part of the causal field in which
restraint can become stable.

**`asthirāśayatva`**

Instability of practical intention is invoked to explain why non-restraint
also fails to take root. A harmful act-token is insufficient without the
stable practical orientation required for the standing form.

**Uttarakuru**

```text
no relevant samādāna
no relevant samādhi
no intention toward harmful activity
    → neither saṃvara nor asaṃvara
```

The reason differs from that assigned to the bodily categories.

**Barren-field analogy**

The Bhāṣya compares the excluded supports to a barren or saline field
(`ūṣarakṣetra`) in which neither crop grows properly:

```text
causal seed
    + unsuitable field
    → no standing determination
```

The analogy concerns capacity to sustain technical restraint or non-restraint.

**Nāga observing upavāsa**

An objection cites a nāga who observes the eight-limbed upavāsa. Vasubandhu
classifies this as `sucaritamātra`, good conduct only, rather than technical
restraint.

```text
outward conduct matches the observance
    but
technical saṃvara is not acquired
```

## 8. Logical Determination

**Eligibility structure**

```text
act-token
    requires occasion and intention

standing karmic form
    requires eligible support
    + stable causal disposition
    + appropriate acquisition condition
```

The second cannot be inferred merely from the first.

**Contrary standing forms share a field**

The Bhāṣya reasons that restraint and non-restraint are direct contraries
(`pratidvandva`) and arise in the same general field of eligible supports.

```text
support capable of stable practical determination
    → may bear restraint or non-restraint

support judged incapable of such stability
    → bears neither technical form
```

**Three restraints among humans**

```text
eligible human support
    → possible prātimokṣa restraint
    → possible dhyāna-born restraint
    → possible uncontaminated restraint
```

This is a possibility-distribution, not the claim that every eligible human
possesses all three.

**Gods require the next verse**

```text
restraint occurs among gods
    but
which restraint occurs where
    → VAK 4.44
```

The syntactic compression must not anticipate the missing distribution.

These are historical eligibility claims in a particular disciplinary account. Range indicates occurrence within a class. It does not ascribe a moral capacity or incapacity to a present-day person.

```nltk-sem
limit : Range(nonrestraint,humans) & Excludes(nonrestraint,listed_groups) & Excludes(nonrestraint,kurus)
extension : Range(restraint,humans) & Excludes(restraint,listed_groups) & Excludes(restraint,kurus) & Range(restraint,gods)
count : ThreeKindsAmong(humans)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Range(nonrestraint,humans) & Excludes(nonrestraint,listed_groups) & Excludes(nonrestraint,kurus)) & (Range(restraint,humans) & Excludes(restraint,listed_groups) & Excludes(restraint,kurus) & Range(restraint,gods)) & (ThreeKindsAmong(humans))

# THEORY shared_exclusions
# EXPECT shared_exclusions T
Excludes(restraint,kurus) & Excludes(nonrestraint,kurus)

# THEORY extend_both
# EXPECT extend_both F
Range(restraint,gods) & Range(nonrestraint,gods)
```

```nltk-valuation
nonrestraint => nonrestraint_d
humans => humans_d
listed_groups => listed_groups_d
kurus => kurus_d
restraint => restraint_d
gods => gods_d
Range => {(nonrestraint_d,humans_d), (restraint_d,humans_d), (restraint_d,gods_d)}
Excludes => {(nonrestraint_d,listed_groups_d), (nonrestraint_d,kurus_d), (restraint_d,listed_groups_d), (restraint_d,kurus_d)}
ThreeKindsAmong => {humans_d}
```

## 9. Interpretive Note

**Translation note.** The phrase “only in the human mode,” the identification of the
three, and the enjambment into VAK 4.44 are supplied by the Bhāṣya. The Bhāṣya reads
the human range as human birth only, identifies the Kurus as the inhabitants of
Uttarakuru, and explains the three restraints as prātimokṣa, meditation-born, and
uncontaminated. The excluded terms reflect inherited bodily and Vinaya
classifications, not modern identities; the distribution among gods continues in
4.44.

**The bearer is a condition of actuality**

The verse moves from the internal structure of karmic forms to their concrete
bearers:

```text
definition of restraint
    insufficient by itself

conditions under which it can become actual
    require determinate support
```

A universal form is not therefore a free-floating abstraction. It becomes
actual only through a support capable of acquiring and sustaining it.

**Doctrinal support-theory and inherited exclusion**

The barren-field analogy gives a real causal model, but it is applied through
inherited anthropological classifications that must remain visible as such.
We should neither erase what Vasubandhu says nor convert it directly into a
timeless judgment about modern persons.

The reusable determination is narrower:

```text
persistent practical form
    requires more than matching behavior
```

**Good conduct without technical restraint**

The nāga example prevents technical ontology from swallowing ethical
appearance:

```text
good conduct is genuinely good conduct

yet

it need not instantiate the specific acquired form
called prātimokṣa-saṃvara
```

Different predicates can apply without contamination or cancellation.

**From genesis to distribution**

The chapter has now moved through:

```text
what restraint is
how it is acquired
how it persists
how it is lost
which supports can bear it
```

VAK 4.44 completes the realm-distribution of the three restraints.

This is the Organon contact. The inherited categories, causal explanations,
barren-field analogy, and nāga case belong to the Bhāṣya.

**Former Philosophical Translation.**
> A wholesome or harmful act may occur without producing the technical
> standing form called restraint or non-restraint. Acquisition requires a
> support held by this doctrine to possess the stability, discrimination, and
> affective conditions necessary for the determination to take root. The
> verse therefore distributes not moral worth but eligibility for specific
> persistent karmic forms across modes of embodied existence.

The inherited eligibility claims belong to Vasubandhu’s doctrinal framework;
their support-logic can be analyzed without generalizing those classifications
beyond the text.

## 10. OWL++ Seed

```text
Class: Being
Class: HumanBeing
Class: God
Class: UttarakuruBeing
Class: InheritedExcludedSupport
Class: Restraint
Class: NonRestraint
Class: PratimoksaRestraint
Class: DhyanaBornRestraint
Class: UncontaminatedRestraint
Class: GoodConduct
Class: UnwholesomeAction
Class: StablePracticalIntention
Class: EligibleSupport
Class: IneligibleSupportAccordingToText

ObjectProperty: possibleFor
ObjectProperty: excludedFor
ObjectProperty: requiresSupport
ObjectProperty: hasPracticalIntention
ObjectProperty: classifiedAs

HumanBeing SubClassOf Being
God SubClassOf Being
UttarakuruBeing SubClassOf HumanBeing
PratimoksaRestraint SubClassOf Restraint
DhyanaBornRestraint SubClassOf Restraint
UncontaminatedRestraint SubClassOf Restraint

Rule: ThreeRestraintsPossibleForEligibleHumans
    HumanBeing(?p)
    and EligibleSupport(?p)
    -> possibleFor(PratimoksaRestraint, ?p)
    and possibleFor(DhyanaBornRestraint, ?p)
    and possibleFor(UncontaminatedRestraint, ?p)

Rule: StandingFormRequiresEligibleSupport
    Restraint(?r)
    and EligibleSupport(?s)
    -> requiresSupport(?r, ?s)

Rule: GoodConductWithoutTechnicalRestraint
    GoodConduct(?a)
    and IneligibleSupportAccordingToText(?s)
    -> not classifiedAs(?a, Restraint)

Constraint: InheritedCategoriesRemainTextBound
    InheritedExcludedSupport
    records an AbhidharmaVinaya classification
    and is not silently mapped to modern identities

Constraint: ConductIsNotStandingForm
    GoodConduct does not by itself entail Restraint
    UnwholesomeAction does not by itself entail NonRestraint

Constraint: DivineDistributionContinues
    VAK_4_43 states Restraint among gods
    VAK_4_44 specifies which forms occur in which realms
```

The seed records eligibility as a condition of acquisition while keeping the
text’s inherited exclusions explicitly bounded to their doctrinal source.
