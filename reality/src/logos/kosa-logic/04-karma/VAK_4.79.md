# VAK_4.79 — Severance of the Wholesome Roots

## 1. Sanskrit (Devanāgarī)

```sanskrit
मूलच्छेदस्त्वसद्दृष्ट्या कामाप्तोत्पत्तिलाभिनाम् ।
फलहेत्वपवादिन्या सर्वथा क्रमशो नृषु ॥ ४.७९ ॥
```

## 2. Sanskrit (IAST)

```iast
mūlacchedastvasaddṛṣṭyā kāmāptotpattilābhinām /
phalahetvapavādinyā sarvathā kramaśo nṛṣu // 4.79 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `mūla-cchedaḥ` | nominative masculine singular compound | severance of the wholesome roots |
| `tu` | adversative or transitional particle | but; now |
| `asat-dṛṣṭyā` | instrumental feminine singular | by false or invalid view |
| `kāma-āpta` | compound member | belonging to the Desire Realm |
| `utpatti-lābhinām` | genitive plural compound | of those acquired by birth |
| `phala-hetu-apavādinyā` | instrumental feminine singular compound | by that which denies result and ground |
| `sarvathā` | indeclinable | completely; in every respect |
| `kramaśaḥ` | indeclinable | successively; in graded order |
| `nṛṣu` | locative masculine plural | among humans |

**What the genitive qualifies**

The Bhāṣya resolves the compressed `kāmāptotpatti-lābhinām` as a qualification
of the wholesome roots:

```text
Desire Realm wholesome roots
    acquired by birth
```

It does not mean merely “persons who have acquired a Desire Realm birth.”
`Kuśala-mūlānām` is understood as the object of `cheda`.

```text
# tokens: mūla-cchedaḥ tu asat-dṛṣṭyā kāma-āpta-utpatti-lābhinām phala-hetu-apavādinyā sarvathā kramaśaḥ nṛṣu
```

## 4. Grammar

**Instrument of severance**

```text
asat-dṛṣṭyā
    phala-hetu-apavādinyā
    [kuśala-]mūla-cchedaḥ [bhavati]
```

> Severance of the wholesome roots occurs through false view that repudiates
> result and ground.

The two instrumentals agree. The second specifies the content of the false
view that can perform the severance.

**The roots severed**

```text
kāma-āptānām
utpatti-pratilābhikānām
kuśala-mūlānām
    chedaḥ
```

> The wholesome roots belonging to the Desire Realm and acquired by birth
> are severed.

The fuller phrase `utpatti-pratilābhika` is supplied by the Bhāṣya. Cultivated
or practice-produced roots are not the direct object at the final moment
because they have already fallen away.

**Scope, manner, and locus**

```text
sarvathā
    complete scope

kramaśaḥ
    successive manner

nṛṣu
    human locus
```

The result is total, but the preferred explanation makes its realization
graded rather than instantaneous.

Read the separated instrumentals together. The second specifies what the false
view denies. The genitive limits the roots, the locative the persons. Completeness
and succession answer different questions.

```nltk-fcfg
% start S
# tokens: mūla-cchedaḥ tu asat-dṛṣṭyā kāma-āpta-utpatti-lābhinām phala-hetu-apavādinyā sarvathā kramaśaḥ nṛṣu
S[SEM=<(?severance & ?specification)>] -> SEVERANCE[SEM=?severance, SEVERANCE=?ref_severance, FALSE_VIEW=?ref_false_view] SPECIFICATION[SEM=?specification, SEVERANCE=?ref_severance, FALSE_VIEW=?ref_false_view]
SEVERANCE[SEM=<(Instrument(?severance,?false_view) & Target(?severance,?birth_roots))>, SEVERANCE=?severance, FALSE_VIEW=?false_view] -> CUT[CASE=nom, NUM=sg, SEM=?severance] TURN[FORM=particle] MEANS[CASE=ins, NUM=sg, SEM=?false_view] ROOTS[CASE=gen, NUM=pl, SEM=?birth_roots]
CUT[CASE=nom, NUM=sg, SEM=<severance>] -> 'mūla-cchedaḥ'
TURN[FORM=particle] -> 'tu'
MEANS[CASE=ins, NUM=sg, SEM=<false_view>] -> 'asat-dṛṣṭyā'
ROOTS[CASE=gen, NUM=pl, SEM=<birth_roots>] -> 'kāma-āpta-utpatti-lābhinām'
SPECIFICATION[SEM=<(Denies(?false_view,?result) & Denies(?false_view,?cause) & Extent(?severance,?complete) & Order(?severance,?successive) & Among(?severance,?humans))>, SEVERANCE=?severance, FALSE_VIEW=?false_view] -> DENYING[CASE=ins, NUM=sg, SEM=?result, SECOND=?cause] EXTENT[FORM=adverb, SEM=?complete] ORDER[FORM=adverb, SEM=?successive] PERSONS[CASE=loc, NUM=pl, SEM=?humans]
DENYING[CASE=ins, NUM=sg, SEM=<result>, SECOND=<cause>] -> 'phala-hetu-apavādinyā'
EXTENT[FORM=adverb, SEM=<complete>] -> 'sarvathā'
ORDER[FORM=adverb, SEM=<successive>] -> 'kramaśaḥ'
PERSONS[CASE=loc, NUM=pl, SEM=<humans>] -> 'nṛṣu'
```

```nltk-dep
'mūla-cchedaḥ' -> 'tu' | 'asat-dṛṣṭyā' | 'kāma-āpta-utpatti-lābhinām' | 'phala-hetu-apavādinyā'
'phala-hetu-apavādinyā' -> 'sarvathā' | 'kramaśaḥ' | 'nṛṣu'
```

## 5. Translation

### Literal Translation
> Severance of the wholesome roots occurs through false view. It concerns
> Desire Realm roots acquired by birth, through a view denying result and
> ground; completely, successively, among humans.

### Bhāṣya-informed study translation

> Among humans, false view denying causal ground and result severs the Desire-
> Realm wholesome roots acquired by birth, completely and in sequence.

## 6. Philosophical Translation

> Severance of the wholesome roots occurs through false view. It concerns Desire Realm roots acquired by birth, through a view denying result and ground; completely, successively, among humans.

## 7. Technical Vocabulary

**`Kuśala-mūla` — wholesome root**

The generative basis of wholesome activity. In the established threefold
classification:

```text
alobha       non-greed
adveṣa       non-hatred
amoha        non-delusion
```

The verse concerns operative possession and generative capacity within a
continuum, not annihilation of eternal substances.

**`Mūlaccheda` / `samuccheda` — root-severance**

Loss of the relevant wholesome roots such that the continuum no longer
possesses them and is rendered an unsuitable receptacle for corresponding higher
wholesome acquisitions.

**`Adhimātra-paripūrṇā mithyādṛṣṭi` — fully intensified false view**

The Bhāṣya's restriction on the direct cause. False view in general does not
sever roots; it must reach a fully developed intense degree.

**Causal attribution to the unwholesome roots**

Scripture may say that the unwholesome roots perform the severance. The
Bhāṣya explains this indirectly:

```text
unwholesome roots
    bring forth and support false view

fully intensified false view
    directly severs wholesome roots
```

Its analogy is that thieves may be said to burn a village although fire is
the immediate burner and the thieves supplied it.

**`Upapatti-pratilābhika` — acquired by birth**

Wholesome roots possessed through the mode of birth. These Desire Realm roots
are directly severed.

**`Prāyogika` — produced through practice**

Wholesome roots generated through deliberate application or cultivation.
According to the Bhāṣya, they have already fallen away before the final act of
root-severance.

**`Phala` and `hetu` — result and ground**

The two poles denied by the operative false view:

```text
hetu-apavāda
    there is no good conduct and no bad conduct

phala-apavāda
    good and bad karma have no fruit or maturation
```

`Hetu` is retained as ground in the project vocabulary while its causal
function remains explicit.

**`Navaprakāra` — nine grades**

The Bhāṣya's expansion of the complete field of wholesome roots and the graded
false view that severs them.

**`Bhājana` / `abhājana` — suitable or unsuitable receptacle**

The continuum becomes unsuitable for acquiring higher-realm wholesome roots.
This explains how direct severance of Desire Realm roots also places those
higher acquisitions far away.

**`Ālambana` — Support**

The Bhāṣya asks which Support the severing false view takes. It specifies a
Support with influx rather than one without influx, and a Support in a
corresponding Realm rather than a different Realm. This is a restriction on
the view's Support, distinct from the `hetu` it denies.

## 8. Logical Determination

**Direct and indirect causes**

```text
unwholesome roots
    → generate and support root-severing false view

fully intensified false view
    → directly performs severance
```

Causal responsibility and immediate operation remain distinct without being
unrelated.

**What is directly severed**

```text
Desire Realm birth-acquired wholesome roots
    → directly severed

practice-produced wholesome roots
    → already lost before final severance

higher-realm wholesome roots
    → not directly cut here;
      their acquisition is rendered remote
      because the continuum is unsuitable
```

**Complete scope through successive realization**

```text
sarvathā
    all nine grades are finally absent

kramaśaḥ
    graded false view removes them successively
```

Preferred Bhāṣya account:

```text
nine grades of false view
    progressively sever
nine grades of wholesome roots

final strongest false view
    severs final weakest wholesome grade
        ↓
no residual grade remains
        ↓
complete root-severance
```

A surviving grade could ground re-arising of the whole set; completed
severance therefore requires that none remain.

**Attributed alternative**

```text
all nine grades
    severed at once
    like what is abandoned by the path of seeing
```

The Bhāṣya preserves this account but favors the sequence that gives full
force to `kramaśaḥ`.

**Why among humans**

The Bhāṣya explains:

```text
lower destinies
    afflicted and unafflicted prajñā lack sufficient firmness

gods
    karmic result is directly evident

humans
    root-severing false view can become firmly established
```

It also records disagreement about geographical restriction among human
continents and rejects an overly narrow Jambūdvīpa-only account.

The fire burns the village and the thieves supplied the fire. This analogy
explains why one may attribute severance to the unwholesome roots that produced
the view.

```nltk-sem
severance : Instrument(severance,false_view) & Target(severance,birth_roots)
specification : Denies(false_view,result) & Denies(false_view,cause) & Extent(severance,complete) & Order(severance,successive) & Among(severance,humans)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Instrument(severance,false_view) & Target(severance,birth_roots)) & (Denies(false_view,result) & Denies(false_view,cause) & Extent(severance,complete) & Order(severance,successive) & Among(severance,humans))

# THEORY attribution
# EXPECT attribution T
Supplies(thieves,fire) & Burns(fire,village) & Produces(bad_roots,false_view)

# THEORY direct_instrument
# EXPECT direct_instrument F
Produces(bad_roots,false_view) & Instrument(severance,bad_roots)
```

```nltk-valuation
severance => severance_d
false_view => false_view_d
birth_roots => birth_roots_d
result => result_d
cause => cause_d
complete => complete_d
successive => successive_d
humans => humans_d
thieves => thieves_d
fire => fire_d
village => village_d
bad_roots => bad_roots_d
Instrument => {(severance_d,false_view_d)}
Target => {(severance_d,birth_roots_d)}
Denies => {(false_view_d,result_d), (false_view_d,cause_d)}
Extent => {(severance_d,complete_d)}
Order => {(severance_d,successive_d)}
Among => {(severance_d,humans_d)}
Supplies => {(thieves_d,fire_d)}
Burns => {(fire_d,village_d)}
Produces => {(bad_roots_d,false_view_d)}
```

## 9. Interpretive Note

**Translation note.** Full intensification, the birth-acquired/practice-
produced distinction, the nine-grade mechanism, and the competing temporal
accounts are supplied by the Bhāṣya. The Bhāṣya specifies that the view must
be fully intensified and that its full extension repudiates karma, result, and
the noble ones. Only Desire Realm roots acquired by birth are directly
severed; practice- produced roots have already fallen away, while higher-realm
roots are rendered remote through the continuum's unsuitability for acquiring
them. The preferred account has nine grades of false view successively sever
nine grades of roots; an alternative holds that all nine are severed at once.

**Error within a system and denial of the system**

An ordinary unwholesome course violates a determinate practical relation
while still operating within the field of karma and result. Root-severing
false view denies the structure that gives such distinctions efficacy:

```text
ordinary violation
    acts wrongly within practical order

root-severing false view
    denies ground, consequence,
    and the objective difference of conduct
```

This is why its effect reaches generative capacity rather than one isolated
act.

**A view becomes causally formative**

The passage is not describing a merely verbal opinion. Through intensification,
view determines the continuum's future capacity:

```text
view
    → governing orientation
    → repeated graded exclusion
    → incapacity for wholesome generation
```

**Totality is an achieved result**

`Sarvathā kramaśaḥ` distinguishes complete extension from successive mode.
The whole negation is not an abstract nothing applied at once in the preferred
account; it is the outcome of determinate graded severances.

This is the Organon contact. The object of severance, intensification rule,
causal attribution, nine-grade dispute, human restriction, and realm
distinctions belong to the Bhāṣya; the contrast between internal violation and
destruction of generative capacity is the project synthesis.

**Former Philosophical Translation.**
> False view becomes root-severing not through error alone but when its denial
> of karmic ground and consequence becomes fully formative for the continuum.
> It progressively removes the generative capacities through which wholesome
> action could arise until no residual grade remains. The outcome is complete,
> yet its preferred explanation is mediated and sequential: total ethical
> incapacity is produced through a determinate series of negations.

The view attacks the practical field at both ends:

```text
ground
    → action
    → result

denial of ground
    + denial of result
    → severance of wholesome generation
```

## 10. OWL++ Seed

```text
Class: WholesomeRoot
Class: BirthAcquiredWholesomeRoot
Class: PracticeProducedWholesomeRoot
Class: HigherRealmWholesomeRoot
Class: FalseView
Class: FullyIntensifiedFalseView
Class: GroundDenial
Class: ResultDenial
Class: RootSeverance
Class: HumanContinuum
Class: GradeOfFalseView
Class: GradeOfWholesomeRoot

ObjectProperty: directlySevers
ObjectProperty: indirectlySupports
ObjectProperty: acquiredBy
ObjectProperty: belongsToRealm
ObjectProperty: progressivelyRemoves
ObjectProperty: rendersUnsuitableFor
ObjectProperty: denies

BirthAcquiredWholesomeRoot SubClassOf WholesomeRoot
PracticeProducedWholesomeRoot SubClassOf WholesomeRoot
FullyIntensifiedFalseView SubClassOf FalseView

Rule: FullyIntensifiedFalseViewSeversRoots
    FullyIntensifiedFalseView(?view)
    and denies(?view, KarmicGround)
    and denies(?view, KarmicResult)
    and BirthAcquiredWholesomeRoot(?root)
    and belongsToRealm(?root, DesireRealm)
    and HumanContinuum(?continuum)
    -> directlySevers(?view, ?root)

Rule: UnwholesomeRootsIndirectlySupportSeverance
    UnwholesomeRoot(?root)
    and Generates(?root, ?view)
    and FullyIntensifiedFalseView(?view)
    -> indirectlySupports(?root, RootSeverance)

Rule: SequentialNineGradeSeverance
    GradeOfFalseView(?viewGrade)
    and GradeOfWholesomeRoot(?rootGrade)
    and CorrespondingSeveranceOrder(?viewGrade, ?rootGrade)
    -> progressivelyRemoves(?viewGrade, ?rootGrade)

Constraint: DirectObjectOfSeverance
    RootSeverance directly targets
    Desire Realm birth-acquired wholesome roots

Constraint: CompleteScopeAndSuccessiveModeRemainDistinct
    complete absence of all nine grades
    is achieved through
    successive graded severance
    under the preferred account

Constraint: RootSeveranceIsNotSubstanceAnnihilation
    loss of possession and generative capacity
    does not imply
    annihilation of an eternal entity
```
