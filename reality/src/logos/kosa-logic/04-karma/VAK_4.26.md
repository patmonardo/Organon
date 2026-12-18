# VAK_4.26 — How the Three Restraints Are Acquired

## 1. Sanskrit (Devanāgarī)

```sanskrit
ध्यानजो ध्यानभूम्यैव लभ्यतेऽनास्रवस्तया ।
आर्यया प्रातिमोक्षाख्यः परविज्ञापनादिभिः ॥ ४.२६ ॥
```

## 2. Sanskrit (IAST)

```iast
dhyānajo dhyānabhūmyaiva labhyate 'nāsravas tayā /
āryayā prātimokṣākhyaḥ paravijñāpanādibhiḥ // 4.26 //
```



The verb `labhyate`, “is acquired,” governs all three restraints. The particle
`ādi`, “and the others,” is doctrinally important: the ordinary interpersonal
procedure is not the only recognized acquisition of prātimokṣa restraint.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dhyānajaḥ` | nominative masculine singular compound | meditation-born [restraint] |
| `dhyānabhūmyā` | instrumental feminine singular | through a dhyāna ground or level |
| `eva` | restrictive particle | only; precisely |
| `labhyate` | third-person singular present passive of `labh` | is obtained; is acquired |
| `anāsravaḥ` | nominative masculine singular | uncontaminated [restraint] |
| `tayā` | instrumental feminine singular pronoun | through that same [ground] |
| `āryayā` | instrumental feminine singular | through it as noble |
| `prātimokṣākhyaḥ` | nominative masculine singular compound | the restraint called prātimokṣa |
| `paravijñāpanādibhiḥ` | instrumental plural compound | through notification by another and the other recognized means |


**Word division (verse order).** `dhyāna-jaḥ dhyāna-bhūmyā eva labhyate / anāsravaḥ tayā āryayā / prātimokṣa-ākhyaḥ para-vijñāpana-ādibhiḥ //`

**`dhyānaja`**

```text
dhyāna + ja
    born from dhyāna
```

The Bhāṣya specifies that this restraint is acquired together with a
dhyāna-level consciousness because the two are co-arising.

**`dhyānabhūmi`**

`Bhūmi` is a ground or level. Here it includes both:

```text
maulīya
    belonging to the fundamental dhyāna

sāmantakīya
    neighboring or preparatory
```

For meditation-born restraint, the relevant consciousness is contaminated
(`sāsrava`) yet belongs to the dhyāna level.

**`ārya`**

The same meditative ground, when uncontaminated and noble, is the acquisition
ground for uncontaminated restraint. `Ārya` therefore qualifies the ground,
not merely the social status of a bearer.

**`paravijñāpana`**

```text
para
    another person

vijñāpana
    notification
    formal communication
    making known
```

The ordinary procedure involves formal notification between persons or by the
Saṃgha. It is an efficacious disciplinary act, not mere information transfer.

```text
# tokens: dhyāna-jaḥ dhyāna-bhūmyā eva labhyate anāsravaḥ tayā āryayā prātimokṣa-ākhyaḥ para-vijñāpana-ādibhiḥ
```

## 4. Grammar

**Meditation-born restraint**

```text
dhyāna-jaḥ [saṃvaraḥ]
dhyāna-bhūmyā eva
labhyate
```

> Meditation-born restraint is acquired only through a dhyāna ground.

The Bhāṣya sharpens “through”: when dhyāna-level consciousness is acquired,
the restraint is acquired simultaneously because it is `sahabhū`, co-arising.

**Uncontaminated restraint**

```text
anāsravaḥ [saṃvaraḥ]
tayā [dhyāna-bhūmyā]
āryayā
[labhyate]
```

> Uncontaminated restraint is acquired through that same ground when noble.

The prior noun `dhyānabhūmi` and verb `labhyate` are carried forward
elliptically.

**Prātimokṣa restraint**

```text
prātimokṣa-ākhyaḥ [saṃvaraḥ]
para-vijñāpana-ādibhiḥ
[labhyate]
```

> The restraint called prātimokṣa is acquired through notification by another
> and the other recognized means.

The instrumental plural prevents reduction to a single universal ceremony.

The passive is understood in all three clauses. The instrumental *tayā* resumes the ground, now qualified by *āryayā*. The last plural leaves room for means beyond communication.

```nltk-fcfg
% start S
# tokens: dhyāna-jaḥ dhyāna-bhūmyā eva labhyate anāsravaḥ tayā āryayā prātimokṣa-ākhyaḥ para-vijñāpana-ādibhiḥ
S[SEM=<(?meditation & ?pure & ?discipline)>] -> MEDITATION[SEM=?meditation] PURE[SEM=?pure] DISCIPLINE[SEM=?discipline]
MEDITATION[SEM=<(AcquiredThrough(?meditative,?dhyana_ground))>] -> BORN[CASE=nom, NUM=sg, SEM=?meditative] LEVEL[CASE=ins, NUM=sg, SEM=?dhyana_ground] ONLY[FORM=particle] ACQUIRED[FORM=passive]
BORN[CASE=nom, NUM=sg, SEM=<meditative>] -> 'dhyāna-jaḥ'
LEVEL[CASE=ins, NUM=sg, SEM=<dhyana_ground>] -> 'dhyāna-bhūmyā'
ONLY[FORM=particle] -> 'eva'
ACQUIRED[FORM=passive] -> 'labhyate'
PURE[SEM=<(AcquiredThrough(?pure,?noble_ground))>] -> WITHOUT[CASE=nom, NUM=sg, SEM=?pure] THAT[CASE=ins, NUM=sg] NOBLE[CASE=ins, NUM=sg, SEM=?noble_ground]
WITHOUT[CASE=nom, NUM=sg, SEM=<pure>] -> 'anāsravaḥ'
THAT[CASE=ins, NUM=sg] -> 'tayā'
NOBLE[CASE=ins, NUM=sg, SEM=<noble_ground>] -> 'āryayā'
DISCIPLINE[SEM=<(AcquiredThrough(?discipline,?communication))>] -> NAMED[CASE=nom, NUM=sg, SEM=?discipline] MEANS[CASE=ins, NUM=pl, SEM=?communication]
NAMED[CASE=nom, NUM=sg, SEM=<discipline>] -> 'prātimokṣa-ākhyaḥ'
MEANS[CASE=ins, NUM=pl, SEM=<communication>] -> 'para-vijñāpana-ādibhiḥ'
```

```nltk-dep
'labhyate' -> 'dhyāna-jaḥ' | 'dhyāna-bhūmyā' | 'eva' | 'anāsravaḥ' | 'prātimokṣa-ākhyaḥ'
'anāsravaḥ' -> 'tayā' | 'āryayā'
'prātimokṣa-ākhyaḥ' -> 'para-vijñāpana-ādibhiḥ'
```

## 5. Translation

### Literal Translation
> Meditation-born restraint is acquired only through a dhyāna ground;
> uncontaminated restraint is acquired through that same ground in its noble
> form; the restraint called prātimokṣa is acquired through notification by
> another and related means.

### Bhāṣya-informed study translation

> Meditation-born restraint is acquired only through a dhyāna ground;
> uncontaminated restraint through that ground when noble; and prātimokṣa
> restraint through notification by another and related means.

## 6. Philosophical Translation

> Meditation-born restraint is acquired only through a dhyāna ground; uncontaminated restraint is acquired through that same ground in its noble form; the restraint called prātimokṣa is acquired through notification by another and related means.

## 7. Technical Vocabulary

**`sahabhū`**

`Sahabhū`, co-arising, explains the acquisition of meditation-born restraint:

```text
acquisition of dhyāna-level consciousness
    ↔ simultaneous acquisition of dhyāna restraint
```

The relation is co-presence and causal coordination, not identity of
consciousness and restraint.

**Contaminated and uncontaminated grounds**

```text
sāsrava dhyāna ground
    → meditation-born restraint

anāsrava ārya dhyāna ground
    → uncontaminated restraint
```

The same general domain of meditative ground is differently determined by its
contamination-status and relation to the noble Path.

**Six uncontaminated dhyāna grounds**

The Bhāṣya notes that six dhyāna grounds can be uncontaminated: the four
dhyānas, the `anāgamya`, and the intermediate attainment. Their detailed
treatment is explicitly postponed and need not be imported into this verse.

**Acquisition from Saṃgha or individual**

The Bhāṣya distinguishes:

```text
from the Saṃgha
    restraints of monk, nun, and probationer

from an individual
    the other prātimokṣa restraints
```

This is a Vinaya determination of valid acquisition, not merely a sociological
description.

**Ten modes of ordination**

The Vinayavibhāṣikas recognize ten modes of `upasaṃpad`. The Bhāṣya’s long
enumeration includes self-arising acquisition for Buddhas and solitary
Buddhas, entry into certainty, the “come, monk” formula, acceptance of a
teacher, satisfaction through answers, acceptance of the weighty rules,
ordination by messenger, procedures involving a Vinaya-holder and a reduced
quorum in frontier regions, the full quorum in central regions, and a
threefold-refuge procedure.

The list explains `ādi`; its purpose here is not to reconstruct every Vinaya
case but to establish procedural plurality.

**Not universally `vijñaptyadhīna`**

Vasubandhu concludes:

```text
prātimokṣa restraint
    is not necessarily dependent
    upon vijñapti
```

Ordinary declaration remains important, but the validity of the restraint is
not universally reducible to that one manifest event.

## 8. Logical Determination

**One genus, three adequate grounds**

```text
saṃvara
    ├── dhyānaja
    │     acquired with dhyāna-level consciousness
    ├── anāsrava
    │     acquired with noble uncontaminated ground
    └── prātimokṣa
          acquired through valid disciplinary procedure
```

Shared classification as restraint does not entail identical genesis.

**State and restraint co-arise**

```text
meditative consciousness acquired
    → meditation restraint acquired simultaneously

noble uncontaminated ground acquired
    → uncontaminated restraint acquired simultaneously
```

The state does not first exist as a complete acquisition and then manufacture
restraint in an externally subsequent moment.

**Procedure is causally efficacious**

```text
valid notification or recognized alternative procedure
    → acquisition of prātimokṣa restraint
```

Convention here is practical form with causal consequences. It neither merely
describes an already acquired vow nor creates it through arbitrary words.

**The `ādi` prevents a false universal**

```text
ordinary prātimokṣa acquisition
    often depends on interpersonal notification

all prātimokṣa acquisition
    does not universally depend on vijñapti
```

The exceptional cases belong to the definition of the acquisition field.

The Vinayavibhāṣika list includes self-arising. Another’s notification describes one route. A universal requirement of manifestation would exclude a case the prose includes.

```nltk-sem
meditation : AcquiredThrough(meditative,dhyana_ground)
pure : AcquiredThrough(pure,noble_ground)
discipline : AcquiredThrough(discipline,communication)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AcquiredThrough(meditative,dhyana_ground)) & (AcquiredThrough(pure,noble_ground)) & (AcquiredThrough(discipline,communication))

# THEORY additional_mode
# EXPECT additional_mode T
Ordination(self_arising) & -RequiresDisclosure(self_arising)

# THEORY all_require_disclosure
# EXPECT all_require_disclosure F
all x.(Ordination(x) -> RequiresDisclosure(x))
```

```nltk-valuation
meditative => meditative_d
dhyana_ground => dhyana_ground_d
pure => pure_d
noble_ground => noble_ground_d
discipline => discipline_d
communication => communication_d
ordinary => ordinary_d
self_arising => self_arising_d
AcquiredThrough => {(meditative_d,dhyana_ground_d), (pure_d,noble_ground_d), (discipline_d,communication_d)}
Ordination => {ordinary_d, self_arising_d}
RequiresDisclosure => {ordinary_d}
```

## 9. Interpretive Note

**Translation note.** The types of meditative consciousness, co-arising relation, Saṃgha/individual
distinction, and procedural plurality are Bhāṣya determinations.

**From possession to genesis**

VAK 4.19–4.25 asked which determinations are possessed, in what temporal mode,
and whether vijñapti and avijñapti can separate. VAK 4.26 changes the question:

```text
not merely:
    who possesses restraint?

but:
    how does restraint first become possessed?
```

The result is a practical science of genesis. A durable determination cannot
be explained only by pointing to its later persistence; its adequate ground of
acquisition must be specified.

**Does cetanā divide into vijñapti and avijñapti?**

The proposal remains powerful but requires qualification. VAK 4.25 showed
that weak cetanā may produce vijñapti without avijñapti, so cetanā certainly
mediates the division. VAK 4.26 now shows that acquisition is not exhausted by
one abstract volitional mechanism:

```text
cetanā
    determines and directs action

but restraint is acquired through
    a meditative consciousness-ground,
    a noble Path-ground,
    or a valid undertaking procedure
```

The provisional architecture should therefore remain layered:

```text
Karma
    encompassing Concept of practical determination

cetanā
    determining and genetic mediation

vijñapti / avijñapti
    differentiated modes of bodily-verbal karma

specific acquisition-ground
    condition adequate to the kind of restraint established
```

This preserves the user’s insight without prematurely forcing every
acquisition into a single derivation.

**The vow is more than a prohibition**

The contrast with conventional yama commentary is now especially clear. This
sequence does not merely enumerate prohibited acts or praise ethical ideals.
It asks:

```text
what determination is acquired?
through what ground?
at what moment?
with what temporal range?
under what conditions does it persist or cease?
```

That is why this section exceeds a simple yama–niyama comparison. It supplies
the missing ontology of discipline: how a rule becomes an actual form of the
continuum.

**Institution as practical causality**

Prātimokṣa acquisition is philosophically striking because formal procedure
can institute real karmic form. A declaration does not merely report an inward
intention; when validly situated, it changes what the practitioner possesses.

Yet the `ādi` prevents us from identifying institution with one outward
formula. The essence lies in valid acquisition, whose recognized modes can
include exceptional cases without ordinary interpersonal notification.

At the Organon level:

```text
manifest declaration
    can mediate persistent form

persistent form
    is not reducible to the sound of declaration

valid practical institution
    is the Copula joining procedure and acquired status
```

This is an Organon reconstruction. Vasubandhu explicitly teaches the three
acquisition grounds, co-arising with meditative consciousness, and the Vinaya
plurality included by `ādi`.

**Former Philosophical Translation.**
> Each restraint becomes actual through a ground adequate to its nature.
> Meditation restraint co-arises with attained meditative consciousness;
> uncontaminated restraint co-arises with that ground transformed into noble
> Path-attainment; prātimokṣa restraint arises through a valid practical
> procedure, ordinarily interpersonal and declarative but not reducible to one
> outward speech-event. The unity of restraint therefore contains distinct
> modes of genesis: state-acquisition, Path-acquisition, and institutionally
> valid undertaking.

“Modes of genesis” and “institutionally valid” are interpretive expressions.
The source specifies the acquisition grounds and recognized procedures.

## 10. OWL++ Seed

```text
Class: Restraint
Class: MeditationBornRestraint
Class: UncontaminatedRestraint
Class: PratimokshaRestraint
Class: Consciousness
Class: DhyanaLevelConsciousness
Class: FundamentalDhyanaConsciousness
Class: PreparatoryDhyanaConsciousness
Class: ContaminatedGround
Class: UncontaminatedGround
Class: NobleGround
Class: NoblePath
Class: FormalNotification
Class: RecognizedVinayaProcedure
Class: SanghaProcedure
Class: IndividualProcedure
Class: Ordination
Class: Acquisition
Class: Cetana
Class: Vijnapti
Class: Avijnapti

ObjectProperty: acquiredThrough
ObjectProperty: coArisesWith
ObjectProperty: hasGround
ObjectProperty: notifiedBy
ObjectProperty: recognizedAs
ObjectProperty: dependsUpon
ObjectProperty: ordinarilyMediatedBy

DhyanaLevelConsciousness SubClassOf Consciousness
FundamentalDhyanaConsciousness SubClassOf DhyanaLevelConsciousness
PreparatoryDhyanaConsciousness SubClassOf DhyanaLevelConsciousness

MeditationBornRestraint SubClassOf Restraint
MeditationBornRestraint SubClassOf
    acquiredThrough some DhyanaLevelConsciousness
MeditationBornRestraint SubClassOf
    coArisesWith some DhyanaLevelConsciousness

UncontaminatedRestraint SubClassOf Restraint
UncontaminatedRestraint SubClassOf
    acquiredThrough some NobleGround
UncontaminatedRestraint SubClassOf
    coArisesWith some UncontaminatedGround

PratimokshaRestraint SubClassOf Restraint
PratimokshaRestraint SubClassOf
    acquiredThrough some RecognizedVinayaProcedure
PratimokshaRestraint SubClassOf
    ordinarilyMediatedBy some FormalNotification

SanghaProcedure SubClassOf RecognizedVinayaProcedure
IndividualProcedure SubClassOf RecognizedVinayaProcedure

Constraint: AcquisitionGroundMatchesRestraintKind
    MeditationBornRestraint requires DhyanaLevelConsciousness
    UncontaminatedRestraint requires NobleGround
    PratimokshaRestraint requires RecognizedVinayaProcedure

Constraint: PratimokshaNotUniversallyDependentOnVijnapti
    PratimokshaRestraint
    does not universally depend upon
    Vijnapti

Constraint: CoArisingDoesNotMeanIdentity
    coArisesWith(Restraint, Consciousness)
    does not imply
    Restraint = Consciousness

Constraint: CetanaDoesNotExhaustAcquisitionGround
    Cetana may mediate action
    but the acquisition of each Restraint
    requires its adequate specific ground
```

The formal seed distinguishes the general genetic role of cetanā from the
specific ground through which each kind of restraint is acquired.
