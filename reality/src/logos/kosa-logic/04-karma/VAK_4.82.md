# VAK_4.82 — Endowment and Manifestation by Destiny

## 1. Sanskrit (Devanāgarī)

```sanskrit
भिन्नप्रलापपारुष्यव्यापादा नरके द्विधा ।
समन्वागमतोऽभिध्यामिथ्यादृष्टी कुरौ त्रयः ॥ ४.८२ ॥
```

## 2. Sanskrit (IAST)

```iast
bhinna-pralāpa-pāruṣya-vyāpādā narake dvidhā /
samanvāgamato 'bhidhyā-mithyā-dṛṣṭī kurau trayaḥ // 4.82 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `bhinna-pralāpa` | compound member | disordered or frivolous afflicted speech |
| `pāruṣya` | compound member | harsh speech |
| `vyāpādāḥ` | nominative masculine plural, governing the compound list | ill will, together with the preceding two Courses of Action |
| `narake` | locative masculine singular | in hell |
| `dvidhā` | indeclinable | in two ways; under both modes |
| `samanvāgamataḥ` | ablative used adverbially | by way of endowment |
| `abhidhyā` | compound member | covetousness |
| `mithyā-dṛṣṭī` | dual form completing the pair | covetousness and false view |
| `kurau` | locative masculine singular | in Kuru; specifically Uttarakuru |
| `trayaḥ` | nominative masculine plural | the three mental Courses of Action |

**Two modes of occurrence**

The Bhāṣya states the governing question explicitly:

```text
saṃmukhībhāvataḥ
    by present manifestation

samanvāgamataḥ
    by endowment
```

`Dvidhā` means that the first three Courses of Action occur in hell under both
modes.

```text
# tokens: bhinna-pralāpa-pāruṣya-vyāpādāḥ narake dvidhā samanvāgamataḥ abhidhyā-mithyā-dṛṣṭī kurau trayaḥ
```

## 4. Grammar

**The three twofold Courses of Action in hell**

```text
bhinna-pralāpaḥ
pāruṣyam
vyāpādaḥ
    narake
    dvidhā [santi]
```

> In hell, disordered speech, harsh speech, and ill will occur in both ways.

The prose supplies the exact two ways: each is both an endowment of the
continuum and capable of present manifestation.

**Two endowed-only Courses of Action in hell**

```text
abhidhyā
mithyā-dṛṣṭiḥ
    [narake]
    samanvāgamataḥ [staḥ]
```

> Covetousness and false view occur there by way of endowment.

The Bhāṣya explicitly adds `na saṃmukhībhāvataḥ`: not through present
manifestation.

**The three mental Courses of Action in Uttarakuru**

```text
kurau
    trayaḥ [mānasāḥ karmapathāḥ]
    samanvāgamataḥ [santi]
```

> In Uttarakuru, the three mental Courses of Action occur by way of endowment.

`Samanvāgamataḥ` carries forward syntactically. The Bhāṣya again denies their
present manifestation there.

Read *dvidhā* as both modes of presence. Carry *samanvāgamataḥ* across the change
of location to Kuru. The final three are the mental courses, a different set from
the opening three.

```nltk-fcfg
% start S
# tokens: bhinna-pralāpa-pāruṣya-vyāpādāḥ narake dvidhā samanvāgamataḥ abhidhyā-mithyā-dṛṣṭī kurau trayaḥ
S[SEM=<(?both & ?pair & ?north)>] -> BOTH[SEM=?both] PAIR[SEM=?pair] NORTH[SEM=?north]
BOTH[SEM=<(Both(?hell,?disordered) & Both(?hell,?harsh) & Both(?hell,?hostility))>] -> TRIAD[CASE=nom, NUM=pl, SEM=?disordered, SECOND=?harsh, THIRD=?hostility] LOCUS[CASE=loc, NUM=sg, SEM=?hell] MODES[FORM=adverb]
TRIAD[CASE=nom, NUM=pl, SEM=<disordered>, SECOND=<harsh>, THIRD=<hostility>] -> 'bhinna-pralāpa-pāruṣya-vyāpādāḥ'
LOCUS[CASE=loc, NUM=sg, SEM=<hell>] -> 'narake'
MODES[FORM=adverb] -> 'dvidhā'
PAIR[SEM=<(Endowed(hell,?coveting) & Endowed(hell,?false_view) & -Manifest(hell,?coveting) & -Manifest(hell,?false_view))>] -> ENDOWMENT[FORM=adverb] TWO[CASE=nom, NUM=dual, SEM=?coveting, SECOND=?false_view]
ENDOWMENT[FORM=adverb] -> 'samanvāgamataḥ'
TWO[CASE=nom, NUM=dual, SEM=<coveting>, SECOND=<false_view>] -> 'abhidhyā-mithyā-dṛṣṭī'
NORTH[SEM=<(Endowed(?kuru,?coveting) & Endowed(?kuru,?hostility) & Endowed(?kuru,?false_view))>] -> WHERE[CASE=loc, NUM=sg, SEM=?kuru] THREE[CASE=nom, NUM=pl, SEM=?coveting, SECOND=?hostility, THIRD=?false_view]
WHERE[CASE=loc, NUM=sg, SEM=<kuru>] -> 'kurau'
THREE[CASE=nom, NUM=pl, SEM=<coveting>, SECOND=<hostility>, THIRD=<false_view>] -> 'trayaḥ'
```

```nltk-dep
'dvidhā' -> 'bhinna-pralāpa-pāruṣya-vyāpādāḥ' | 'narake' | 'samanvāgamataḥ' | 'trayaḥ'
'samanvāgamataḥ' -> 'abhidhyā-mithyā-dṛṣṭī'
'trayaḥ' -> 'kurau'
```

## 5. Translation

### Literal Translation
> In hell, disordered speech, harsh speech, and ill will [are present] in two
> ways; covetousness and false view [are present] by endowment. In Kuru, the
> three [are present by endowment].

### Bhāṣya-informed study translation

> In hell, disordered or frivolous speech, harsh speech, and ill will occur in
> both modes; covetousness and false view occur by endowment. In Kuru, the
> three occur by endowment.

## 6. Philosophical Translation

> In hell, disordered or frivolous speech, harsh speech, and ill will occur in both modes; covetousness and false view occur by endowment. In Kuru, the three occur by endowment.

## 7. Technical Vocabulary

**`Samanvāgama` — endowment**

The operative relation by which a karmic determination belongs to a causal
continuum. It is not possession by a permanent self or ownership of a detached
object.

**`Saṃmukhībhāva` — present manifestation**

The determination's actual coming into presence in a current event. It is the
event-level counterpart to continuing endowment.

**`Dvidhā` — in both modes**

Strictly:

```text
endowed
    + presently manifest
```

It does not mean that each Course of Action has two different ethical natures.

**`Naraka` — hell destiny**

A hell setting whose conditions allow some unwholesome Courses of Action to
manifest while making others impossible or purposeless.

**`Paridevanā` — lamentation**

The Bhāṣya's explanation of how `saṃbhinnapralāpa` manifests in hell. This
confirms again that the Course of Action cannot be reduced to syntactic
incoherence.

**`Rukṣa-saṃtānatā` — harshness of the continuum**

The condition associated with mutual torment and manifestation of harsh
speech.

**`Rañjanīya-vastu` — attractive Thing**

The Bhāṣya denies such a Thing in hell when explaining why covetousness
does not become manifest there. The same `vastu` appears in
`āghāta-vastu`, a Thing occasioning hostility.

**`Karmaphala-pratyakṣatva` — direct evidence of karmic result**

The reason false view does not manifest in hell. The lived result is too
directly present for denial of karmic efficacy to become manifest under this
analysis.

**`Uttarakuru` — northern Kuru**

The northern human continent in the Kośa cosmology, characterized here by
conditions blocking manifestation of the three mental unwholesome Courses of
Action.

**`Amama-aparigrahatva` — absence of possessiveness and appropriation**

The Bhāṣya's reason covetousness does not manifest in Uttarakuru.

**`Snigdha-saṃtānatva` and `āghāta-vastvabhāva`**

Gentleness of the continuum and absence of a Thing occasioning hostility.
Together they block the present manifestation of ill will.

**`Apāpāśayatva` — absence of corrupt practical disposition**

The reason false view does not become manifest in Uttarakuru.

## 8. Logical Determination

**The two-axis distribution**

```text
AXIS 1
    Is the continuum endowed with the Course of Action?

AXIS 2
    Do conditions in the present setting support manifestation?
```

The axes generate at least three distinguishable states:

```text
not endowed

endowed but unmanifest

endowed and manifest
```

**Hell distribution**

```text
ENDOWED + MANIFEST
    disordered / frivolous speech
    harsh speech
    ill will

ENDOWED, NOT MANIFEST
    covetousness
    false view

ABSENT FROM MANIFESTATION AND NOT LISTED AS ENDOWMENTS HERE
    killing
    taking what is not given
    sexual misconduct
    false speech
    divisive speech
```

The Bhāṣya supplies constitutive reasons for the last group:

```text
killing
    death occurs only when the relevant karma is exhausted

taking / sexual misconduct
    required possession and sexual-relation conditions are absent

false speech
    no deceptive purpose

divisive speech
    no purpose and beings are already divided
```

The received social formulation concerning possession and sexual relations is
historically attributed to the Bhāṣya rather than generalized beyond its
cosmological argument.

**Uttarakuru distribution begun**

```text
ENDOWED, NOT MANIFEST
    covetousness
    ill will
    false view
```

VAK 4.83 continues the Uttarakuru and destiny distribution, so VAK 4.82 should
not be treated as a complete independent inventory of that setting.

**Conditional manifestation rule**

```text
EndowedWith(continuum, CourseOfAction)
    + SettingSupports(CourseOfAction)
    + RelationalBasisPresent(CourseOfAction)
    + DispositionalConditionPresent(CourseOfAction)
        → CourseOfAction may manifest
```

Conversely:

```text
endowed
    + constitutive condition absent
        → Course of Action remains unmanifest
```

Therefore neither inference is valid:

```text
not presently manifest
    → not endowed

endowed
    → presently manifest
```

Hold hostility fixed and change the location. The account allows endowment in both
places. Only one of the two admits present hostility.

```nltk-sem
both : Both(hell,disordered) & Both(hell,harsh) & Both(hell,hostility)
pair : Endowed(hell,coveting) & Endowed(hell,false_view) & -Manifest(hell,coveting) & -Manifest(hell,false_view)
north : Endowed(kuru,coveting) & Endowed(kuru,hostility) & Endowed(kuru,false_view)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Both(hell,disordered) & Both(hell,harsh) & Both(hell,hostility)) & (Endowed(hell,coveting) & Endowed(hell,false_view) & -Manifest(hell,coveting) & -Manifest(hell,false_view)) & (Endowed(kuru,coveting) & Endowed(kuru,hostility) & Endowed(kuru,false_view))

# THEORY two_modes
# EXPECT two_modes T
all x.(Both(hell,x) <-> (Endowed(hell,x) & Manifest(hell,x)))

# THEORY endowment_suffices
# EXPECT endowment_suffices F
all x.(Endowed(x,hostility) -> Manifest(x,hostility))
```

```nltk-valuation
hell => hell_d
disordered => disordered_d
harsh => harsh_d
hostility => hostility_d
coveting => coveting_d
false_view => false_view_d
kuru => kuru_d
Both => {(hell_d,disordered_d), (hell_d,harsh_d), (hell_d,hostility_d)}
Endowed => {(hell_d,disordered_d), (hell_d,harsh_d), (hell_d,hostility_d), (hell_d,coveting_d), (hell_d,false_view_d), (kuru_d,coveting_d), (kuru_d,hostility_d), (kuru_d,false_view_d)}
Manifest => {(hell_d,disordered_d), (hell_d,harsh_d), (hell_d,hostility_d)}
```

## 9. Interpretive Note

**Translation note.** The two modes, the manifestation examples, and the
explanations of absence are supplied by the Bhāṣya. The Bhāṣya explains that
the first three Courses of Action are both endowments and presently manifest:
lamentation manifests disordered speech, mutual torment harsh speech, and
mutual hatred ill will. Covetousness and false view remain endowed but do not
manifest in hell, where there is no attractive Thing and karmic result is
directly evident. In Uttarakuru, covetousness, ill will, and false view remain
endowed but unmanifest because possessiveness, a Thing occasioning
hostility, and an unwholesome disposition are absent.

**Endowment, possibility, and actuality**

The text requires three levels:

```text
endowment
    a determination belongs to the continuum

manifestability
    the setting supplies its constitutive conditions

manifestation
    the determination becomes actual in an event
```

This is more exact than calling a Course of Action simply present or absent.

**Setting does not mechanically cause conduct**

Hell is not described as uniformly producing every unwholesome Course of
Action, nor is Uttarakuru described as erasing every unwholesome endowment.
Each Course of Action is tested against its own requirements: an attractive
Thing for covetousness, purpose for deception, an undivided relation for
divisive speech, or a Thing occasioning hostility for ill will.

**Favorable conditions can inhibit without curing**

Uttarakuru's gentleness and lack of possessiveness prevent manifestation, but
the three mental Courses of Action remain endowments. Environmental support and
transformation of the continuum are therefore different determinations.

The Bhāṣya's destiny-specific examples ground the three-level modal model:
endowment, manifestability, and manifestation remain distinct, with each
Course of Action tested against its own constitutive conditions.

**Former Philosophical Translation.**
> A karmic determination can belong operatively to a continuum without being
> actual in the present event. Manifestation requires more than endowment: the
> destiny-setting must supply the relevant relational basis, motive, practical
> purpose, and disposition. Hell permits the active expression of lamenting,
> harsh, and hostile Courses of Action while blocking appropriation and denial
> for lack of their specific conditions. Uttarakuru blocks the manifestation
> of all three mental Courses of Action through favorable relational and dispositional
> conditions without thereby erasing their endowment.

The governing distinction is:

```text
what belongs to a continuum
    ≠
what is presently manifest
```

## 10. OWL++ Seed

```text
Class: CausalContinuum
Class: CourseOfActionEndowment
Class: CourseOfActionManifestability
Class: PresentManifestation
Class: WorldSetting
Class: HellSetting
Class: UttarakuruSetting
Class: RelationalBasis
Class: DispositionalCondition

ObjectProperty: endowedWith
ObjectProperty: presentlyManifests
ObjectProperty: supportsManifestationOf
ObjectProperty: lacksRelationalBasisFor
ObjectProperty: lacksDispositionFor
ObjectProperty: conditionedBy

HellSetting SubClassOf WorldSetting
UttarakuruSetting SubClassOf WorldSetting

Rule: EndowmentPlusConditionsPermitsManifestation
    endowedWith(?continuum, ?course)
    and supportsManifestationOf(?setting, ?course)
    and RelationalBasisPresent(?setting, ?course)
    and DispositionalConditionPresent(?continuum, ?course)
    -> MayPresentlyManifest(?continuum, ?course)

Rule: MissingBasisBlocksManifestation
    endowedWith(?continuum, ?course)
    and lacksRelationalBasisFor(?setting, ?course)
    -> not presentlyManifests(?continuum, ?course)

Rule: HellTwofoldCourses
    LocatedIn(?continuum, HellSetting)
    -> endowedWith(?continuum, DisorderedAfflictedSpeech)
       and presentlyManifests(?continuum, DisorderedAfflictedSpeech)
       and endowedWith(?continuum, HarshSpeech)
       and presentlyManifests(?continuum, HarshSpeech)
       and endowedWith(?continuum, IllWill)
       and presentlyManifests(?continuum, IllWill)

Rule: UttarakuruMentalCoursesRemainUnmanifest
    LocatedIn(?continuum, UttarakuruSetting)
    -> endowedWith(?continuum, Covetousness)
       and endowedWith(?continuum, IllWill)
       and endowedWith(?continuum, FalseView)
       and not presentlyManifests(?continuum, Covetousness)
       and not presentlyManifests(?continuum, IllWill)
       and not presentlyManifests(?continuum, FalseView)

Constraint: EndowmentIsNotManifestation
    endowedWith
    is not identical with
    presentlyManifests

Constraint: NonManifestationDoesNotImplyNonEndowment
    absence of present manifestation
    does not establish
    absence of continuum-endowment
```
