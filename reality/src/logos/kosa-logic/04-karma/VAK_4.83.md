# VAK_4.83 — Courses of Action in Uttarakuru and the Desire Realm

## 1. Sanskrit (Devanāgarī)

```sanskrit
सप्तमः स्वयमप्यत्र कामेऽन्यत्र दशाशुभाः ।
शुभास्त्रयस्तु सर्वत्र संमुखीभावलाभतः ॥ ४.८३ ॥
```

## 2. Sanskrit (IAST)

```iast
saptamaḥ svayam apy atra kāme 'nyatra daśāśubhāḥ /
śubhās trayas tu sarvatra saṃmukhībhāva-lābhataḥ // 4.83 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `saptamaḥ` | nominative masculine singular ordinal | the seventh Course of Action |
| `svayam api` | adverb plus particle | also in actual manifestation; not merely as endowment |
| `atra` | locative adverb | here, in Uttarakuru |
| `kāme` | locative masculine singular | in the Desire Realm |
| `anyatra` | indeclinable | elsewhere; outside the preceding exceptional cases |
| `daśa` | nominative plural numeral | ten |
| `aśubhāḥ` | nominative masculine plural | unwholesome Courses of Action |
| `śubhāḥ trayaḥ` | nominative masculine plural | the three wholesome mental Courses of Action |
| `tu` | contrastive particle | but; whereas |
| `sarvatra` | indeclinable | everywhere |
| `saṃmukhībhāva-lābhataḥ` | ablatival compound used adverbially | by present manifestation and by acquisition |

**The seventh Course of Action**

In the standard sequence, the seventh is:

```text
1–3    bodily Courses of Action
4–7    verbal Courses of Action

7      saṃbhinnapralāpa
       disordered or frivolous afflicted speech
```

**The three wholesome mental Courses of Action**

The Bhāṣya names them explicitly:

```text
anabhidhyā       non-covetousness
avyāpāda         non-hostility
samyagdṛṣṭi      right view
```

```text
# tokens: saptamaḥ svayam api atra kāme anyatra daśa aśubhāḥ śubhāḥ trayaḥ tu sarvatra saṃmukhībhāva-lābhataḥ
```

## 4. Grammar

**Present manifestation in Uttarakuru**

```text
atra [kurau]
    saptamaḥ
    svayam api [asti]
```

> Here in Uttarakuru, the seventh Course of Action also occurs by present
> manifestation.

The Bhāṣya resolves the compressed `svayam api` as
`saṃmukhībhāvato 'py asti`: it exists there also by present manifestation,
not only by endowment.

**All ten elsewhere in the Desire Realm**

```text
kāme
    anyatra
    daśa aśubhāḥ
    [saṃmukhībhāvataḥ api vidyante]
```

> Elsewhere in the Desire Realm, all ten unwholesome Courses of Action also
> occur by present manifestation.

`Anyatra` is fixed by the Bhāṣya as outside hell and Uttarakuru.

**Universal wholesome distribution**

```text
śubhāḥ trayaḥ tu
    sarvatra
    saṃmukhībhāvataḥ
    lābhataḥ ca [vidyante]
```

> But the three wholesome mental Courses of Action occur everywhere by present
> manifestation and acquisition.

The compound coordinates event-level occurrence and continuum-level
endowment. The Bhāṣya expands `sarvatra` to all five destinies throughout all
three realms.

Resolve *atra* from the end of IV.82 and *saptamaḥ* from the ordered list of ten.
The last compound gives both modes for the three wholesome mental courses.

```nltk-fcfg
% start S
# tokens: saptamaḥ svayam api atra kāme anyatra daśa aśubhāḥ śubhāḥ trayaḥ tu sarvatra saṃmukhībhāva-lābhataḥ
S[SEM=<(?seventh & ?elsewhere & ?three)>] -> SEVENTH[SEM=?seventh] ELSEWHERE[SEM=?elsewhere] THREE[SEM=?three]
SEVENTH[SEM=<(Manifest(?kuru,?disordered))>] -> ORDINAL[CASE=nom, NUM=sg, SEM=?disordered] ACTUAL[FORM=adverb] ALSO[FORM=particle] HERE[FORM=adverb, SEM=?kuru]
ORDINAL[CASE=nom, NUM=sg, SEM=<disordered>] -> 'saptamaḥ'
ACTUAL[FORM=adverb] -> 'svayam'
ALSO[FORM=particle] -> 'api'
HERE[FORM=adverb, SEM=<kuru>] -> 'atra'
ELSEWHERE[SEM=<(ManifestCount(?elsewhere,?bad,?ten))>] -> REALM[CASE=loc, NUM=sg] ELSE[FORM=adverb, SEM=?elsewhere] NUMBER[CASE=nom, NUM=pl, SEM=?ten] BAD[CASE=nom, NUM=pl, SEM=?bad]
REALM[CASE=loc, NUM=sg] -> 'kāme'
ELSE[FORM=adverb, SEM=<elsewhere>] -> 'anyatra'
NUMBER[CASE=nom, NUM=pl, SEM=<ten>] -> 'daśa'
BAD[CASE=nom, NUM=pl, SEM=<bad>] -> 'aśubhāḥ'
THREE[SEM=<(Count(?good_mental,?three) & Mode(?everywhere,?good_mental,?manifest) & Mode(?everywhere,?good_mental,?endowed))>] -> GOOD[CASE=nom, NUM=pl, SEM=?good_mental] NUMBER[CASE=nom, NUM=pl, SEM=?three] TURN[FORM=particle] EVERYWHERE[FORM=adverb, SEM=?everywhere] MODES[FORM=adverb, SEM=?manifest, SECOND=?endowed]
GOOD[CASE=nom, NUM=pl, SEM=<good_mental>] -> 'śubhāḥ'
NUMBER[CASE=nom, NUM=pl, SEM=<three>] -> 'trayaḥ'
TURN[FORM=particle] -> 'tu'
EVERYWHERE[FORM=adverb, SEM=<everywhere>] -> 'sarvatra'
MODES[FORM=adverb, SEM=<manifest>, SECOND=<endowed>] -> 'saṃmukhībhāva-lābhataḥ'
```

```nltk-dep
'svayam' -> 'saptamaḥ' | 'api' | 'atra' | 'daśa' | 'saṃmukhībhāva-lābhataḥ'
'daśa' -> 'kāme' | 'anyatra' | 'aśubhāḥ'
'saṃmukhībhāva-lābhataḥ' -> 'śubhāḥ' | 'trayaḥ' | 'tu' | 'sarvatra'
```

## 5. Translation

### Literal Translation
> Here [in Uttarakuru], the seventh [Course of Action] also occurs directly.
> Elsewhere in the Desire Realm, ten unwholesome [Courses of Action]
> [occur]. But the three wholesome [Courses of Action] occur everywhere by
> present manifestation and acquisition.

### Bhāṣya-informed study translation

> Here in Uttarakuru, the seventh Course of Action also occurs by present
> manifestation. Elsewhere in the Desire Realm, all ten unwholesome Courses of
> Action also occur by present manifestation. But the three wholesome mental
> Courses of Action occur everywhere by present manifestation and endowment.

## 6. Philosophical Translation

> Here in Uttarakuru, the seventh Course of Action also occurs by present manifestation. Elsewhere in the Desire Realm, all ten unwholesome Courses of Action also occur by present manifestation. But the three wholesome mental Courses of Action occur everywhere by present manifestation and endowment.

## 7. Technical Vocabulary

**`Saptama` — the seventh Course of Action**

`Saṃbhinnapralāpa`, disordered or frivolous afflicted speech. Its appearance
in Uttarakuru confirms that favorable external and social conditions do not
guarantee the impossibility of every unwholesome manifestation.

**`Svayam api` — also in present manifestation**

The Bhāṣya does not leave `svayam` as the vague “by itself.” It specifies that
the Course of Action exists through `saṃmukhībhāva`, actual present occurrence.

**Why the seventh can manifest**

The inhabitants sometimes sing with afflicted Consciousness. The same
surface form, song, was already shown in VAK 4.76–4.77 to vary in ethical
status according to its orientation.

**`Apāpāśaya` — absence of corrupt disposition**

The Bhāṣya's general reason that killing and the other major unwholesome
Courses of Action do not arise in Uttarakuru.

**`Niyatāyuṣkatva` — fixed lifespan**

Blocks the ordinary completion-condition for killing in that setting.

**Absence of ordinary possessive relations**

The Bhāṣya invokes the absence of ordinary property and possessive sexual
relations, together with absence of practical occasion, to explain why theft,
sexual misconduct, and related Courses of Action do not manifest. Its mythic and social
details remain historically attributed rather than generalized as modern
norms.

**`Kāma-dhātu` — Desire Realm**

One realm containing locally different settings of practical possibility.
The phrase “elsewhere” shows that membership in the Desire Realm does not make
its manifestation profile homogeneous.

**`Asaṃvara` — non-restraint**

Formalized unwholesome discipline or state opposed to restraint. The Bhāṣya
distinguishes animals, pretas, and gods, where unwholesome Courses of Action occur apart
from formal non-restraint, from humans, where they may also be included within
it.

**`Anabhidhyā` — non-covetousness**

The wholesome mental Course of Action opposed to wrongful appropriative longing.

**`Avyāpāda` — non-hostility**

The wholesome mental Course of Action opposed to ill will and directed harm.

**`Samyagdṛṣṭi` — right view**

The wholesome mental Course of Action affirming the practical and causal order denied
by false view.

**`Lābha` — acquisition or endowment**

The continuum-level relation through which a Course of Action belongs
operatively to a continuum. Here the Bhāṣya explains `lābhataḥ` as `samanvāgamataḥ`,
endowment, and pairs it with present manifestation.

## 8. Logical Determination

**Uttarakuru profile continued**

From VAK 4.82:

```text
ENDOWED, NOT MANIFEST
    covetousness
    ill will
    false view
```

VAK 4.83 adds:

```text
PRESENTLY MANIFESTABLE
    disordered / frivolous afflicted speech
```

The Bhāṣya explains the absence of other major unwholesome Courses of Action through
fixed lifespan, absence of ordinary possessive relations, absence of practical
occasion, and lack of a corrupt governing disposition.

**Other Desire Realm settings**

```text
Desire Realm
    minus hell
    minus Uttarakuru
        → all ten unwholesome Courses of Action
          can presently manifest
```

This is a manifestation claim. It does not say that every being in those
locations continuously manifests all ten.

**Universal wholesome mental scope**

```text
all five destinies
    × all three realms
        → anabhidhyā
        → avyāpāda
        → samyagdṛṣṭi

each available as:
    endowment
    + present manifestation
```

Universality means no setting excludes these modes in principle; it does not
mean constant actuality in every continuum.

**Four logical levels**

```text
Course-of-Action type
    universal determination

world-setting support
    local possibility of realization

continuum-endowment
    acquired operative determination

event-manifestation
    current actuality
```

These levels must not be collapsed.

**World-setting support is internally determined**

Manifestability depends upon a structured set of conditions:

```text
lifespan structure
relational basis
property relation
social relation
practical motive
dispositional orientation
completion condition
```

A world-setting profile is therefore an explanatory configuration, not a bare list
of permissions.

The example of singing with afflicted Consciousness identifies the seventh as
disordered speech. Compare it with the mental group carried over from IV.82.

```nltk-sem
seventh : Manifest(kuru,disordered)
elsewhere : ManifestCount(elsewhere,bad,ten)
three : Count(good_mental,three) & Mode(everywhere,good_mental,manifest) & Mode(everywhere,good_mental,endowed)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Manifest(kuru,disordered)) & (ManifestCount(elsewhere,bad,ten)) & (Count(good_mental,three) & Mode(everywhere,good_mental,manifest) & Mode(everywhere,good_mental,endowed))

# THEORY song
# EXPECT song T
Example(afflicted_song,disordered) & Manifest(kuru,disordered)

# THEORY all_four
# EXPECT all_four F
Endowed(kuru,hostility) & Manifest(kuru,hostility)
```

```nltk-valuation
kuru => kuru_d
disordered => disordered_d
elsewhere => elsewhere_d
bad => bad_d
ten => ten_d
good_mental => good_mental_d
three => three_d
everywhere => everywhere_d
manifest => manifest_d
endowed => endowed_d
afflicted_song => afflicted_song_d
hostility => hostility_d
Manifest => {(kuru_d,disordered_d)}
ManifestCount => {(elsewhere_d,bad_d,ten_d)}
Count => {(good_mental_d,three_d)}
Mode => {(everywhere_d,good_mental_d,manifest_d), (everywhere_d,good_mental_d,endowed_d)}
Example => {(afflicted_song_d,disordered_d)}
Endowed => {(kuru_d,hostility_d)}
```

## 9. Interpretive Note

**Translation note.** The identification of the seventh, its mode of
occurrence, the exact scope of `anyatra`, and the universal expansion of
`sarvatra` are supplied by the Bhāṣya. The seventh is disordered or frivolous
afflicted speech: its inhabitants sometimes sing with afflicted Consciousness,
although the three unwholesome mental Courses of Action remain merely endowed
there. “Elsewhere” excludes hell and Uttarakuru. The three wholesome Courses
of Action are non-covetousness, non-hostility, and right view; each can belong
to a continuum and become presently manifest in all five destinies throughout
all three realms.

**Universal determination and local realizability**

The Course of Action is not created by the world-setting, but its manifestation is locally
conditioned:

```text
universal determination
    does not guarantee
local instantiability
```

This preserves the universality of the ten-Course-of-Action taxonomy while explaining
why its members are unequally distributed.

**Favorable environment is not perfected agency**

Uttarakuru removes many occasions and supports for wrongdoing, but an
afflicted Consciousness can still generate the seventh verbal Course of
Action. External configuration can constrain action without completing the internal
transformation of every continuum.

**Wholesome portability**

The three wholesome mental Courses of Action are not tied to bodily
equipment, property relations, deceptive occasions, or one cosmological
realm. Their universality
is nevertheless modal rather than continuous: they can be acquired and
manifest everywhere, not that they are always actual.

The Bhāṣya's distribution across the Desire Realm, the seventh-Course
example, absence-reasons, restraint distinction, and universal wholesome
scope ground the four-level modal articulation.

**Former Philosophical Translation.**
> A favorable world-setting does not mechanically eliminate every
> unwholesome event: a specific verbal Course of Action can still become
> actual when its immediate afflictive condition is present. Conversely,
> unwholesome manifestation is not distributed uniformly throughout the
> Desire Realm; each local setting permits or blocks Courses of Action through
> determinate lifespan, relational, dispositional, and practical conditions.
> The three wholesome mental Courses of Action have the widest modal scope:
> no destiny or setting excludes their acquisition
> or manifestation in principle.

The relation is:

```text
universal Course-of-Action form
    → world-setting conditions
    → continuum endowment
    → present manifestation
```

## 10. OWL++ Seed

```text
Class: CourseOfActionType
Class: WorldSettingSupport
Class: CourseOfActionEndowment
Class: PresentManifestation
Class: DesireRealm
Class: HellSetting
Class: UttarakuruSetting
Class: OtherDesireRealmSetting
Class: DisorderedAfflictedSpeech
Class: WholesomeMentalCourseOfAction
Class: NonCovetousness
Class: NonHostility
Class: RightView

ObjectProperty: supportedIn
ObjectProperty: endowedWith
ObjectProperty: presentlyManifests
ObjectProperty: availableAcross
ObjectProperty: conditionedBy

NonCovetousness SubClassOf WholesomeMentalCourseOfAction
NonHostility SubClassOf WholesomeMentalCourseOfAction
RightView SubClassOf WholesomeMentalCourseOfAction

Rule: SeventhCourseOfActionManifestsInUttarakuru
    LocatedIn(?continuum, UttarakuruSetting)
    and AfflictedConsciousness(?consciousness)
    and GeneratesAfflictedSong(?consciousness, ?speech)
    -> presentlyManifests(?continuum, DisorderedAfflictedSpeech)

Rule: AllTenManifestElsewhereInDesireRealm
    LocatedIn(?continuum, DesireRealm)
    and not LocatedIn(?continuum, HellSetting)
    and not LocatedIn(?continuum, UttarakuruSetting)
    and UnwholesomeCourseOfAction(?course)
    -> MayPresentlyManifest(?continuum, ?course)

Rule: WholesomeMentalCoursesUniversallyAvailable
    WholesomeMentalCourseOfAction(?course)
    -> availableAcross(?course, FiveDestinies)
       and availableAcross(?course, ThreeRealms)
       and MayBeEndowed(?course)
       and MayPresentlyManifest(?course)

Constraint: UniversalAvailabilityIsNotConstantActuality
    availability across all destinies and realms
    does not imply
    continuous manifestation in every continuum

Constraint: SettingDoesNotCreateCourseOfActionType
    world-setting support conditions manifestation
    without generating
    the universal Course of Action determination
```
