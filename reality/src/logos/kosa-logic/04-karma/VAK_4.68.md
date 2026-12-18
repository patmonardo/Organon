# VAK_4.68 — Preparation, Completion, and Aftermath

## 1. Sanskrit (Devanāgarī)

```sanskrit
सामन्तकास्तु विज्ञप्तिरविज्ञप्तिर्भवेन्न वा ।
विपर्ययेण पृष्ठानि प्रयोगस्तु त्रिमूलजः ॥ ४.६८ ॥
```

## 2. Sanskrit (IAST)

```iast
sāmantakās tu vijñaptir avijñaptir bhaven na vā /
viparyayeṇa pṛṣṭhāni prayogas tu trimūlajaḥ // 4.68 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sāmantakāḥ` | nominative masculine plural | proximate actions; actions functionally approaching the principal course |
| `tu` | adversative or transitional particle | but; now |
| `vijñaptiḥ` | nominative feminine singular, collective predicate | manifest action |
| `avijñaptiḥ` | nominative feminine singular | non-manifest karmic determination |
| `bhavet` | third-person singular optative of `√bhū` | may occur; may be present |
| `na vā` | negative plus alternative particle | or may not |
| `viparyayeṇa` | instrumental singular used adverbially | conversely; by reversal |
| `pṛṣṭhāni` | nominative neuter plural | subsequent actions; aftermaths |
| `prayogaḥ` | nominative masculine singular | preparatory undertaking |
| `tri-mūla-jaḥ` | nominative masculine singular compound | born from the three roots |

**`Sāmantaka` and `prayoga`**

The Kārikā presents `sāmantaka`, the action proximate to a karmapatha, and
`prayoga`, preparatory undertaking, in the same field. The Bhāṣya treats the
proximate phase as preparation functionally ordered toward principal
completion.

**`Pṛṣṭha`**

Literally associated with what is behind or follows. Here it names the
posterior continuation after the principal karmic course has been completed.

```text
# tokens: sāmantakāḥ tu vijñaptiḥ avijñaptiḥ bhavet na vā viparyayeṇa pṛṣṭhāni prayogaḥ tu tri-mūla-jaḥ
```

## 4. Grammar

**The proximate or preparatory phase**

```text
sāmantakāḥ tu
    vijñaptiḥ [bhavanti]

avijñaptiḥ
    bhavet vā
    na vā
```

> The proximate actions, however, are manifest action; non-manifest
> determination may or may not occur.

The singular predicates classify the plural actions by mode. `Bhavet na vā`
expresses a real conditional alternative, not uncertainty about the doctrine.

**The posterior phase**

```text
pṛṣṭhāni
    viparyayeṇa [veditavyāni]
```

> The subsequent actions are to be understood conversely.

The Bhāṣya supplies the exact reversal:

```text
preparation
    vijñapti necessary
    avijñapti contingent

aftermath
    avijñapti necessary
    vijñapti contingent
```

**The genesis of preparation**

```text
prayogaḥ tu
    tri-mūla-jaḥ [bhavati]
```

> Preparation, however, is born from the three roots.

`Trimūlajaḥ` means that preparation may arise from any of the three
unwholesome roots, not that all three must occur together.

*Bhavet na vā* marks an option. Reverse the distribution of necessity and
possibility at *viparyayeṇa*. The last clause concerns the roots of preparation.

```nltk-fcfg
% start S
# tokens: sāmantakāḥ tu vijñaptiḥ avijñaptiḥ bhavet na vā viparyayeṇa pṛṣṭhāni prayogaḥ tu tri-mūla-jaḥ
S[SEM=<(?approach & ?option & ?after & ?origin)>] -> APPROACH[SEM=?approach, PREPARATION=?ref_preparation, DISCLOSURE=?ref_disclosure] OPTION[SEM=?option, PREPARATION=?ref_preparation, CONTINUITY=?ref_continuity] AFTER[SEM=?after, DISCLOSURE=?ref_disclosure, CONTINUITY=?ref_continuity] ORIGIN[SEM=?origin, PREPARATION=?ref_preparation]
APPROACH[SEM=<(Required(?preparation,?disclosure))>, PREPARATION=?preparation, DISCLOSURE=?disclosure] -> NEAR[CASE=nom, NUM=pl, SEM=?preparation] TURN[FORM=particle] MODE[CASE=nom, NUM=sg, SEM=?disclosure]
NEAR[CASE=nom, NUM=pl, SEM=<preparation>] -> 'sāmantakāḥ'
TURN[FORM=particle] -> 'tu'
MODE[CASE=nom, NUM=sg, SEM=<disclosure>] -> 'vijñaptiḥ'
OPTION[SEM=<(Optional(?preparation,?continuity))>, PREPARATION=?preparation, CONTINUITY=?continuity] -> OTHER[CASE=nom, NUM=sg, SEM=?continuity] MAY[FORM=optative] NEG[FORM=particle] OR[FORM=particle]
OTHER[CASE=nom, NUM=sg, SEM=<continuity>] -> 'avijñaptiḥ'
MAY[FORM=optative] -> 'bhavet'
NEG[FORM=particle] -> 'na'
OR[FORM=particle] -> 'vā'
AFTER[SEM=<(Required(?aftermath,?continuity) & Optional(?aftermath,?disclosure))>, DISCLOSURE=?disclosure, CONTINUITY=?continuity] -> CONVERSE[CASE=ins, NUM=sg] SUBSEQUENT[CASE=nom, NUM=pl, SEM=?aftermath]
CONVERSE[CASE=ins, NUM=sg] -> 'viparyayeṇa'
SUBSEQUENT[CASE=nom, NUM=pl, SEM=<aftermath>] -> 'pṛṣṭhāni'
ORIGIN[SEM=<(MayStart(?preparation,?greed) & MayStart(?preparation,?hatred) & MayStart(?preparation,?delusion))>, PREPARATION=?preparation] -> ATTEMPT[CASE=nom, NUM=sg, SEM=?preparation] CHANGE[FORM=particle] ROOTS[CASE=nom, NUM=sg, SEM=?greed, SECOND=?hatred, THIRD=?delusion]
ATTEMPT[CASE=nom, NUM=sg, SEM=<preparation>] -> 'prayogaḥ'
CHANGE[FORM=particle] -> 'tu'
ROOTS[CASE=nom, NUM=sg, SEM=<greed>, SECOND=<hatred>, THIRD=<delusion>] -> 'tri-mūla-jaḥ'
```

```nltk-dep
'vijñaptiḥ' -> 'sāmantakāḥ' | 'tu' | 'bhavet' | 'viparyayeṇa' | 'tri-mūla-jaḥ'
'bhavet' -> 'avijñaptiḥ' | 'na' | 'vā'
'viparyayeṇa' -> 'pṛṣṭhāni'
'tri-mūla-jaḥ' -> 'prayogaḥ' | 'tu'
```

## 5. Translation

### Literal Translation
> The proximate actions, however, are manifest action; non-manifest
> determination may or may not occur. The subsequent actions are conversely.
> Preparation, however, is born from the three roots.

### Bhāṣya-informed study translation

> The proximate actions are manifest action; non-manifest action may or may
> not arise. The subsequent actions are the converse. Preparation, however,
> is born from the three roots.

## 6. Philosophical Translation

> The proximate actions, however, are manifest action; non-manifest determination may or may not occur. The subsequent actions are conversely. Preparation, however, is born from the three roots.

## 7. Technical Vocabulary

**`Prayoga` — preparatory undertaking**

Action already directed toward the fulfillment of a karmapatha but not yet
constituting its principal completion. It is a functional determination, not
merely anything that happens earlier in time.

**`Sāmantaka` — proximate action**

The bodily or verbal action adjoining and approaching the principal course.
In the Bhāṣya's analysis it substantially designates the preparatory phase.

**`Maula karmapatha` — principal karmic course**

Bhāṣya vocabulary for the phase in which the defining result of a course is
fulfilled. `Maula` does not occur in the Kārikā but is indispensable to the
commentary's three-phase analysis.

**`Pṛṣṭha` — aftermath**

The posterior continuation after principal completion. Moments of
`avijñapti` necessarily belong to it; further manifest actions belong to it
when the agent continues conduct conforming to the completed course.

**`Anudharma` — conforming continuation**

Bhāṣya terminology for behavior that follows in the character of the
completed course. It explains the optional presence of `vijñapti` in the
aftermath.

**`Paryavasthāna` — afflictive domination**

An intense enveloping afflictive condition. The Bhāṣya invokes its force,
together with strongly concentrated heedlessness, to explain when preparation
also produces `avijñapti`.

**`Saṃmukhībhāva` — immediate presence**

The coming into direct presence of covetousness, hostility, or false view.
For these three mental courses, the Bhāṣya says immediate presence itself is
the karmapatha.

**`Trimūlaja` — born from the three roots**

Preparation may be generated by:

```text
lobha     greed
dveṣa    hatred
moha      delusion
```

The claim concerns genetic arising. It does not say that the principal
completion of every unwholesome course is equally determined by each root.

## 8. Logical Determination

**The three-phase form**

```text
prayoga
    action ordered toward fulfillment
        ↓
maula
    fulfillment of the defining result
        ↓
pṛṣṭha
    persistence and possible conforming manifestation
```

This is more exact than a simple before/during/after chronology. The phases
are determined by their relation to fulfillment.

**Converse modal distributions**

```text
PREPARATION
    vijñapti       necessary
    avijñapti      conditional

AFTERMATH
    avijñapti      necessary
    vijñapti       conditional
```

Thus visible activity predominates in approach to completion, while
non-manifest continuity is structurally secured after completion.

**Three irreducible dimensions**

```text
phase
    prayoga / maula / pṛṣṭha

mode
    vijñapti / avijñapti

root
    lobha / dveṣa / moha
```

No dimension substitutes for another. An action's position in the process,
mode of existence, and afflictive genesis must each be determined.

**One course can function within another**

The Bhāṣya says that even another karmapatha can serve as preparation or
aftermath for a given course; in a constructed example, all ten can prepare a
killing. Therefore:

```text
identity of course A
    ≠
functional role of A within the process of course B
```

The ten courses form a relational field rather than ten isolated containers.

**The mental-course exception**

```text
bodily and verbal course
    prayoga → maula → pṛṣṭha

covetousness / hostility / false view
    immediate presence = karmapatha
    no distinct prayoga or pṛṣṭha
```

The process form is therefore differentiated according to the kind of course;
it is not imposed uniformly upon all ten.

The Bhāṣya puts purchase before the principal course and recounting the deed after
it. Keep this sequence local to the example. The three mental courses have no such
flanking phases.

```nltk-sem
approach : Required(preparation,disclosure)
option : Optional(preparation,continuity)
after : Required(aftermath,continuity) & Optional(aftermath,disclosure)
origin : MayStart(preparation,greed) & MayStart(preparation,hatred) & MayStart(preparation,delusion)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Required(preparation,disclosure)) & (Optional(preparation,continuity)) & (Required(aftermath,continuity) & Optional(aftermath,disclosure)) & (MayStart(preparation,greed) & MayStart(preparation,hatred) & MayStart(preparation,delusion))

# THEORY reverse
# EXPECT reverse T
Phase(purchase,preparation) & Phase(recounting,aftermath) & Required(preparation,disclosure) & Optional(aftermath,disclosure)

# THEORY universal_sequence
# EXPECT universal_sequence F
all x.(Course(x) -> HasPreparation(x))
```

```nltk-valuation
preparation => preparation_d
disclosure => disclosure_d
continuity => continuity_d
aftermath => aftermath_d
greed => greed_d
hatred => hatred_d
delusion => delusion_d
purchase => purchase_d
recounting => recounting_d
killing => killing_d
coveting => coveting_d
Required => {(preparation_d,disclosure_d), (aftermath_d,continuity_d)}
Optional => {(preparation_d,continuity_d), (aftermath_d,disclosure_d)}
MayStart => {(preparation_d,greed_d), (preparation_d,hatred_d), (preparation_d,delusion_d)}
Phase => {(purchase_d,preparation_d), (recounting_d,aftermath_d)}
Course => {killing_d, coveting_d}
HasPreparation => {killing_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains that preparation for a bodily or verbal course is
necessarily manifest; it generates non-manifest determination only under
conditions of sufficiently intense afflictive force. After principal
completion, non-manifest determination necessarily continues, while further
manifest action occurs only if the agent continues to act in conformity with
the completed course. Preparation for an unwholesome course may arise from
greed, hatred, or delusion.

The conditions for `avijñapti`, the exact converse distribution, and the
restriction of the three-root claim to preparatory genesis are supplied by the
Bhāṣya.

**The course as a process of determination**

The ten courses of action now cease to look like a static moral list. A course
has internal articulation:

```text
rooted genesis
    → preparation
    → manifestation
    → result-fulfillment
    → principal completion
    → persistent aftermath
```

Its Meaning emerges through these relations. The terminal event alone does
not disclose what generated it, which activities prepared it, when it became
complete, or what determination continued afterward.

**Delusion can generate organized action**

The Bhāṣya's examples make `moha` philosophically important. Delusion need not
appear as mere confusion or absence of information. A false normative view can
organize deliberate preparation so that harmful action appears righteous,
authoritative, or meritorious.

**Appearance and completion**

The Bhāṣya raises a technical pressure concerning killing: the bodily blow and
the victim's death need not be simultaneous, yet the principal course is
fixed through fulfillment of the result. Its reported Vaibhāṣika resolution
places strain on the exact allocation of `vijñapti` and `avijñapti`. The safe
determination here is limited:

```text
visible execution
    may precede
result-completion
```

The passage should not be forced into a more final harmonization than the
commentarial discussion warrants.

**Organon contact**

```text
Genesis ≠ Appearance ≠ Completion ≠ Persistence
```

These distinctions do not fragment the action. They articulate the mediation
through which it becomes one determinate karmic course. The three-phase model,
modal distribution, mental-course exception, examples, and completion problem
belong to the Bhāṣya; the formulation as a mediated Practical Form is the
project synthesis.

**Former Philosophical Translation.**
> A bodily or verbal course of action is a differentiated practical process.
> Before fulfillment, it exists through action directed toward completion;
> at fulfillment, it becomes the principal karmic course; after fulfillment,
> its determination persists and may again become manifest in conduct that
> conforms to it. Genesis, appearance, completion, and persistence are thus
> related moments, but none is identical with the others.

The three mental courses mark the limit of this temporal schema: according to
the Bhāṣya, their immediate presence itself constitutes the karmapatha, so
they have no separately articulated preparation or aftermath.

## 10. OWL++ Seed

```text
Class: KarmicCourse
Class: BodilyKarmicCourse
Class: VerbalKarmicCourse
Class: MentalKarmicCourse
Class: KarmicProcess
Class: PreparatoryPhase
Class: PrincipalPhase
Class: SubsequentPhase
Class: ManifestAction
Class: NonManifestKarmicDetermination
Class: AfflictiveRoot
Class: Greed
Class: Hatred
Class: Delusion
Class: ResultFulfillment
Class: ConformingContinuation

ObjectProperty: hasPhase
ObjectProperty: precedes
ObjectProperty: orderedToward
ObjectProperty: fulfilledBy
ObjectProperty: necessarilyHasMode
ObjectProperty: conditionallyHasMode
ObjectProperty: generatedBy
ObjectProperty: functionsAsPhaseOf
ObjectProperty: continuesInConformityWith

PreparatoryPhase SubClassOf KarmicProcess
PrincipalPhase SubClassOf KarmicProcess
SubsequentPhase SubClassOf KarmicProcess
Greed SubClassOf AfflictiveRoot
Hatred SubClassOf AfflictiveRoot
Delusion SubClassOf AfflictiveRoot

Rule: PreparationModeDistribution
    PreparatoryPhase(?p)
    -> necessarilyHasMode(?p, ManifestAction)
       and conditionallyHasMode(?p, NonManifestKarmicDetermination)

Rule: AftermathModeDistribution
    SubsequentPhase(?p)
    -> necessarilyHasMode(?p, NonManifestKarmicDetermination)
       and conditionallyHasMode(?p, ManifestAction)

Rule: PreparationCanHaveAnyUnwholesomeRoot
    PreparatoryPhase(?p)
    -> generatedBy(?p, Greed)
       or generatedBy(?p, Hatred)
       or generatedBy(?p, Delusion)

Rule: MentalCourseImmediatePresence
    MentalKarmicCourse(?c)
    and ImmediatelyPresent(?c)
    -> PrincipalPhase(?c)

Constraint: MentalCoursesLackSeparatePeripheralPhases
    MentalKarmicCourse
    has no distinct PreparatoryPhase or SubsequentPhase

Constraint: CourseIdentityDiffersFromProcessRole
    a KarmicCourse may functionsAsPhaseOf another KarmicCourse
    without losing its own course identity

Constraint: PhaseModeAndRootRemainDistinct
    phase position,
    realization mode,
    and genetic root
    are separately represented determinations
```
