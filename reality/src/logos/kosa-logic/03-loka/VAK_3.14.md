# VAK_3.14 — The Operating Conditions of Intermediate Existence

## 1. Sanskrit (Devanāgarī)

```sanskrit
सजातिशुद्धदिव्याक्षिदृश्यः कर्मर्द्धिवेगवान् ।
सकलाक्षः अप्रतिघवान् अनिवर्त्यः स गन्धभुक् ॥ ३.१४ ॥
```

## 2. Sanskrit (IAST)

```text
sajātiśuddhadivyākṣidṛśyaḥ karmarddhivegavān /
sakalākṣaḥ apratighavān anivartyaḥ sa gandhabhuk // 3.14 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| sajāti | compound member | of the same class or kind |
| śuddha-divyākṣi | compound member | purified divine eye |
| dṛśyaḥ | nominative masculine singular gerundive/adjectival form | visible; capable of being seen |
| karmarddhi | compound member | extraordinary power produced by karma |
| vega-vān | nominative masculine singular possessive adjective | possessing speed or force |
| sakalākṣaḥ | nominative masculine singular compound | complete in its Faculties |
| apratighavān | nominative masculine singular possessive adjective | unobstructed; not subject to impact |
| anivartyaḥ | nominative masculine singular gerundive with privative prefix | unable to be turned back |
| saḥ | nominative masculine singular pronoun | that intermediate being |
| gandhabhuk | nominative masculine singular agent compound | scent-eater; one sustained by scent |

The Bhāṣya construes the first compound distributively: visible to
intermediate beings of the same class and visible to a purified divine eye.
It does not make `sajāti` qualify the eye.

**Grammar tokens.** The normalized stream keeps each compound as one token and restores the final visarga of the pronoun `saḥ`. The Sanskrit witness above remains unchanged. The subject is identified as intermediate existence from the preceding context; the two kinds of observer and destination-fixity follow the Bhāṣya.

```text
# tokens: sajāti-śuddha-divyākṣi-dṛśyaḥ karmarddhi-vegavān sakalākṣaḥ apratighavān anivartyaḥ saḥ gandhabhuk
```

## 4. Grammar

A sequence of predicates describes `saḥ`, “that one”: the intermediate being introduced in the preceding verses. It is visible to intermediate beings of the same class and to those with a purified divine eye; it has the speed of karmic power, complete Faculties, and no ordinary material obstruction; it cannot be turned back; and it feeds on scent.

The first compound has two kinds of observer. The Bhāṣya does not make “same class” an adjective of the divine eye. It explains *anivartya* as not changing the destiny toward which this intermediate existence is projected, rather than a simple inability to reverse direction. Its explanation of scent as subtle nutriment concerns a Desire Realm intermediate being.

The feature grammar follows the normalized verse order. The common nominative masculine singular features connect the predicates to the resumed subject. `REF` fixes the subject supplied from context; `SUPPLIED=prose` marks the Bhāṣya-informed meanings of the compounds. `SEM` combines the six descriptions around the same referent. The visibility predicates summarize the two kinds of access; they do not claim that every possible observer has been exhaustively classified.

```nltk-fcfg
% start S
# tokens: sajāti-śuddha-divyākṣi-dṛśyaḥ karmarddhi-vegavān sakalākṣaḥ apratighavān anivartyaḥ saḥ gandhabhuk
S[SEM=<?profile(?subject) & ?food(?subject)>] -> PROFILE[CASE=?c, NUM=?n, GENDER=?g, REF=?r, SEM=?profile] SUBJECT[CASE=?c, NUM=?n, GENDER=?g, REF=?r, SEM=?subject] FOOD[CASE=?c, NUM=?n, GENDER=?g, SEM=?food]
PROFILE[CASE=?c, NUM=?n, GENDER=?g, REF=intermediate, SUPPLIED=prose, SEM=<\x.(?visibility(x) & ?speed(x) & ?faculties(x) & ?unobstructed(x) & ?fixed(x))>] -> VISIBILITY[CASE=?c, NUM=?n, GENDER=?g, SEM=?visibility] SPEED[CASE=?c, NUM=?n, GENDER=?g, SEM=?speed] FACULTIES[CASE=?c, NUM=?n, GENDER=?g, SEM=?faculties] PASSAGE[CASE=?c, NUM=?n, GENDER=?g, SEM=?unobstructed] FIXED[CASE=?c, NUM=?n, GENDER=?g, SEM=?fixed]
VISIBILITY[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.(VisibleToSameClass(x) & VisibleToPurifiedDivineEye(x))>] -> 'sajāti-śuddha-divyākṣi-dṛśyaḥ'
SPEED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.HasKarmicSpeed(x)>] -> 'karmarddhi-vegavān'
FACULTIES[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.CompleteFaculties(x)>] -> 'sakalākṣaḥ'
PASSAGE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.Unobstructed(x)>] -> 'apratighavān'
FIXED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.FixedDestiny(x)>] -> 'anivartyaḥ'
SUBJECT[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<intermediate_being>] -> 'saḥ'
FOOD[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.FeedsOnScent(x)>] -> 'gandhabhuk'
```

```nltk-dep
'saḥ' -> 'sajāti-śuddha-divyākṣi-dṛśyaḥ' | 'karmarddhi-vegavān' | 'sakalākṣaḥ' | 'apratighavān' | 'anivartyaḥ' | 'gandhabhuk'
```

**Feature chart checkpoints.** `PROFILE` spans [0, 5), `SUBJECT` [5, 6), `FOOD` [6, 7), and the root [0, 7). Agreement features constrain the shared subject and predicates. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Visible to those of the same class and to the purified divine eye,
> possessing the speed of karmic power, complete in its Faculties,
> unobstructed, and unable to be turned back—that intermediate being feeds on
> scent.

### Bhāṣya-informed study translation

> Visible to those of its own class and to the purified divine eye, it
> travels with karmic speed, complete in its Faculties, unobstructed and
> unable to turn back: this intermediate being feeds on scent.

## 6. Philosophical Translation

> The World System gives its transition-phase a determinate operating profile.
> Perception of it requires an appropriate class-position or purified Faculty;
> its motion is driven by karmic power; its Faculties are complete; ordinary
> material resistance does not stop it; and its course remains fixed upon the
> projected destiny until the conditions for rebirth are complete.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| sajāti | of the same class | first condition under which intermediate existence is visible |
| śuddha-divyākṣus | purified divine eye | refined perceptual Faculty able to see intermediate beings |
| abhijñāmaya | produced through `abhijñā` | Bhāṣya qualification of the purified divine eye |
| upapatti-cakṣus | eye obtained at birth | said by the Bhāṣya not to perceive the subtle intermediate form |
| karmarddhi | karmically produced extraordinary power | movement through space generated by karma |
| vega | speed / force | rapidity of that karmic movement |
| sakalākṣa | complete in Faculties | glossed as possession of the complete five Faculties |
| apratigha | unobstructed | not stopped by ordinary material impact or resistance |
| anivartya | fixed to its projected course | cannot exchange one projected destiny for another |
| gandhabhuk | scent-eater | Desire Realm intermediate being sustained by subtle scent |
| kavaḍīkārāhāra | morsel-food | nutriment accepted only in a non-gross mode here |
| upapatti-sāmagrī | complete conditions for rebirth | Bhāṣya stopping-condition for intermediate existence |
| pṛthag-ākṣepa | separate projection | denied of an independent intermediate lifespan |
| ekanikāyasabhāgatva | belonging to one class-continuity | ground for coordinating intermediate duration with the coming rebirth-series |

The working Bhāṣya e-text is non-critical. In particular,
`upapatticakṣuṣā` is preserved as transmitted; no silent normalization is
made in the official study.

## 8. Logical Determination

**Reading the verse formula.** One intermediate being is visible to its own class and to the purified divine eye; has karmic speed and complete Faculties; is unobstructed and fixed to its projected destiny; and feeds on scent. The visibility conditions are separate: same-class visibility does not mean the divine eye must belong to the same class. The Bhāṣya glosses the Faculties here as five and discusses scent specifically for the Desire Realm.

```nltk-sem
visibility : \x.(VisibleToSameClass(x) & VisibleToPurifiedDivineEye(x))
transit : \x.(HasKarmicSpeed(x) & Unobstructed(x) & FixedDestiny(x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(VisibleToSameClass(intermediate_being) & VisibleToPurifiedDivineEye(intermediate_being) & HasKarmicSpeed(intermediate_being) & CompleteFaculties(intermediate_being) & Unobstructed(intermediate_being) & FixedDestiny(intermediate_being)) & FeedsOnScent(intermediate_being)

# THEORY two_visibility_routes
# EXPECT two_visibility_routes T
SameIntermediateClass(class_observer,intermediate_being) & Sees(class_observer,intermediate_being) & HasPurifiedDivineEye(divine_observer) & -SameIntermediateClass(divine_observer,intermediate_being) & Sees(divine_observer,intermediate_being)

# THEORY rejected_eye_requires_same_class
# EXPECT rejected_eye_requires_same_class F
all x.(HasPurifiedDivineEye(x) -> SameIntermediateClass(x,intermediate_being))

# THEORY duration_positions_reported
# EXPECT duration_positions_reported T
ReportsDuration(venerable_teachers,until_conditions) & ReportsDuration(vasumitra,seven_days_renewable) & ReportsDuration(other_teachers,seven_weeks) & ReportsDuration(vaibhashikas,short_time)
```

```nltk-valuation
intermediate_being => transition_being
class_observer => same_class_viewer
divine_observer => divine_eye_viewer
venerable_teachers => venerable_group
vasumitra => vasumitra_teacher
other_teachers => other_group
vaibhashikas => vaibhashika_group
until_conditions => condition_bound
seven_days_renewable => renewable_week
seven_weeks => seven_week_account
short_time => short_account
VisibleToSameClass => {transition_being}
VisibleToPurifiedDivineEye => {transition_being}
HasKarmicSpeed => {transition_being}
CompleteFaculties => {transition_being}
Unobstructed => {transition_being}
FixedDestiny => {transition_being}
FeedsOnScent => {transition_being}
SameIntermediateClass => {(same_class_viewer,transition_being)}
Sees => {(same_class_viewer,transition_being),(divine_eye_viewer,transition_being)}
HasPurifiedDivineEye => {divine_eye_viewer}
ReportsDuration => {(venerable_group,condition_bound),(vasumitra_teacher,renewable_week),(other_group,seven_week_account),(vaibhashika_group,short_account)}
```

**What the checks say.** The model includes one observer of the same class and one purified-divine-eye observer who is not in that class; both see the intermediate being. The false universal catches a reading that requires every purified-divine-eye observer to be of the same class. The two unary visibility predicates in the verse formula and the relational examples are stipulated separately: the model does not define one in terms of the other or prove a universal visibility rule.

`CompleteFaculties`, `Unobstructed`, and `FixedDestiny` are compact predicates, not an enumeration of the five Faculties, a physical theory of passage, or a proof of karmic determinism. The formula uses a contextual individual; it does not assert that all intermediate beings in every Realm eat scent. Model satisfaction checks this representation, not the historical or empirical truth of the account.

The Bhāṣya's duration question receives several attributed answers: no fixed rule until conditions are complete, seven renewable days, seven weeks, and a short time. The reports are all present as reports in the model, not asserted as a single compatible duration. The following arguments about seasonal rebirth and possible substitution of similar classes remain in the paired Bhāṣya study; the final objection appeals to one karmic projection.

## 9. Interpretive Note

**Translation note.** The restriction to five Faculties, production of the divine eye through
`abhijñā`, destination-fixity, Desire Realm qualification, and contrast with
gross food are Bhāṣya determinations.

VAK 3.14 is the World System at its most psychedelic and most technical. The
gandharva is not left as cinematic ornament. The Kārikā assigns it an access
policy, a propulsion system, a complete Faculty-profile, a material-passage
rule, a fixed destination, and a subtle nutriment.

```text
visibility rule
motion rule
Faculty schema
obstruction rule
destination constraint
support mode
reported duration conditions
```

This is Transcendental Technē as our project characterization. The subtle
process hidden from ordinarily stationed Agents now appears as a disciplined
transition platform. What looks from ordinary perception like disappearance
and reappearance is internally articulated as karmically driven transit.

The reference to the purified divine eye is our first local contact with
`abhijñā`. We record only its textual function here: it produces the perceptual
capacity by which intermediate beings can be seen. The stronger Organon sense
of **Idea** belongs to the dedicated `abhijñā` investigation and is not
projected backward into this Kārikā.

The remarkable claim that a Buddha cannot interrupt this motion shows the
severity of manifestation once projection has become operative. Rudra does
not arbitrarily cancel the lawful determination from inside the Tāmasic World
System. In our higher synthesis, Rudra comprehends the appearance as `jagan
mithyā`; within the World System, however, the projected result executes until
its completion-conditions are met.

That is also why `anivartya` matters more than speed. The transition-form does
not browse possible embodiments. Its next platform is already selected by the
operative projection:

```text
projected destiny
    configures transition
    directs movement
    excludes destination-switching
    completes in rebirth
```

The Kārikā thus gives us conditioned body-deployment in remarkable detail,
while the **Siva Trademark** mastery of manifestation and withdrawal remains
the higher project horizon.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_14 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:IntermediateOperatingProfile .

loka:IntermediateOperatingProfile a organon:TransitionProfile ;
    organon:hasAccessRule loka:ClassOrPurifiedVisionAccess ;
    organon:hasPropulsion loka:KarmicPowerSpeed ;
    organon:hasFacultyProfile loka:CompleteFiveFaculties ;
    organon:hasPassageRule loka:OrdinaryMatterNonObstruction ;
    organon:hasDestinationRule loka:ProjectedDestinyFixity ;
    organon:hasNutriment loka:SubtleScent .

loka:ClassOrPurifiedVisionAccess a organon:VisibilityRule ;
    organon:permitsObserver loka:SameClassIntermediateBeing,
        loka:PurifiedDivineEyeObserver .

loka:ProjectedDestinyFixity a organon:TransitionConstraint ;
    organon:projects loka:OneDestiny ;
    organon:allowsDestinationSwitching false .

loka:UnfixedDurationAccount a organon:ConditionBoundDuration ;
    organon:attributedTo loka:UnnamedVenerableTeachers ;
    organon:endsWhen loka:CompleteRebirthConditions ;
    organon:hasSeparateLifespanProjection false .
```
