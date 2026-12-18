# VAK_4.78 — Why They Are Courses of Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
व्यापादः सत्त्वविद्वेषो नास्तिदृष्टिः शुभाशुभे ।
मिथ्यादृष्टिस्त्रयो ह्यत्र पन्थानः सप्त कर्म च ॥ ४.७८ ॥
```

## 2. Sanskrit (IAST)

```iast
vyāpādaḥ sattvavidveṣo nāstidṛṣṭiḥ śubhāśubhe /
mithyādṛṣṭistrayo hyatra panthānaḥ sapta karma ca // 4.78 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vyāpādaḥ` | nominative masculine singular | ill will; hostile intention |
| `sattva-vidveṣaḥ` | nominative masculine singular compound | hostility toward living beings |
| `na-asti-dṛṣṭiḥ` | nominative feminine singular compound | the view that there is no such thing; denial-view |
| `śubha-aśubhe` | locative neuter dual | concerning wholesome and unwholesome karma |
| `mithyā-dṛṣṭiḥ` | nominative feminine singular | false view |
| `trayaḥ` | nominative masculine plural | the three mental courses |
| `hi` | explanatory particle | for; indeed |
| `atra` | locative adverb | here; among these ten |
| `panthānaḥ` | nominative masculine plural of `panthan` | routes; courses |
| `sapta` | nominative plural numeral | the seven bodily and verbal courses |
| `karma ca` | nominative neuter singular used collectively | and also karma |

**The three mental courses completed**

```text
abhidhyā          covetousness
vyāpāda           ill will
mithyādṛṣṭi       false view
```

The verse defines the latter two and then explains why all ten are called
`karmapatha` despite an asymmetry between the mental three and the bodily and
verbal seven.

```text
# tokens: vyāpādaḥ sattva-vidveṣaḥ na-asti-dṛṣṭiḥ śubha-aśubhe mithyā-dṛṣṭiḥ trayaḥ hi atra panthānaḥ sapta karma ca
```

## 4. Grammar

**Definition of ill will**

```text
sattveṣu vidveṣaḥ
    vyāpādaḥ [bhavati]
```

> Ill will is hostility toward living beings.

The Bhāṣya adds the decisive specification `parapīḍākāra-pravṛtta`: the
hostility proceeds in the form of harming another.

**Definition of false view**

```text
śubhe ca aśubhe ca karmaṇi
    na asti iti dṛṣṭiḥ
        mithyā-dṛṣṭiḥ [bhavati]
```

> False view is the view that wholesome and unwholesome karma do not exist.

The locative dual states the field concerning which denial is made. The
Bhāṣya explains that this is only the opening example of a wider repudiation.

**Three routes and seven actions**

```text
atra [daśasu karmapatheṣu]
    trayaḥ panthānaḥ [karmaṇaḥ]
    sapta karma ca [panthānaḥ ca]
```

> Here the three are routes of karma, while the seven are both karma and
> routes of karma.

The omitted complements are restored by the Bhāṣya's explicit explanation.
`Hi` marks this as the reasoned clarification of the compound `karmapatha`.

The locative dual identifies the two terms of denial. Then supply *karmaṇaḥ* with
*panthānaḥ*. Carry “routes” forward under *ca* so the seven retain both
predicates. The three resume the series begun in IV.77.

```nltk-fcfg
% start S
# tokens: vyāpādaḥ sattva-vidveṣaḥ na-asti-dṛṣṭiḥ śubha-aśubhe mithyā-dṛṣṭiḥ trayaḥ hi atra panthānaḥ sapta karma ca
S[SEM=<(?hostility & ?denial & ?three & ?seven)>] -> HOSTILITY[SEM=?hostility, HOSTILITY=?ref_hostility] DENIAL[SEM=?denial, FALSE_VIEW=?ref_false_view] THREE[SEM=?three, HOSTILITY=?ref_hostility, FALSE_VIEW=?ref_false_view, VOLITION=?ref_volition] SEVEN[SEM=?seven, VOLITION=?ref_volition]
HOSTILITY[SEM=<(HatredOf(?hostility,?beings))>, HOSTILITY=?hostility] -> COURSE[CASE=nom, NUM=sg, SEM=?hostility] HATRED[CASE=nom, NUM=sg, SEM=?beings]
COURSE[CASE=nom, NUM=sg, SEM=<hostility>] -> 'vyāpādaḥ'
HATRED[CASE=nom, NUM=sg, SEM=<beings>] -> 'sattva-vidveṣaḥ'
DENIAL[SEM=<(Denies(?false_view,?good) & Denies(?false_view,?bad))>, FALSE_VIEW=?false_view] -> NEGATION[CASE=nom, NUM=sg] FIELD[CASE=loc, NUM=dual, SEM=?good, SECOND=?bad] VIEWPOINT[CASE=nom, NUM=sg, SEM=?false_view]
NEGATION[CASE=nom, NUM=sg] -> 'na-asti-dṛṣṭiḥ'
FIELD[CASE=loc, NUM=dual, SEM=<good>, SECOND=<bad>] -> 'śubha-aśubhe'
VIEWPOINT[CASE=nom, NUM=sg, SEM=<false_view>] -> 'mithyā-dṛṣṭiḥ'
THREE[SEM=<(RouteFor(?coveting,?volition) & RouteFor(?hostility,?volition) & RouteFor(?false_view,?volition))>, HOSTILITY=?hostility, FALSE_VIEW=?false_view, VOLITION=?volition] -> MENTAL[CASE=nom, NUM=pl, SEM=?coveting, SECOND=?hostility, THIRD=?false_view] REASON[FORM=particle] HERE[FORM=adverb] ROUTES[CASE=nom, NUM=pl, GENITIVE=?volition]
MENTAL[CASE=nom, NUM=pl, SEM=<coveting>, SECOND=<hostility>, THIRD=<false_view>] -> 'trayaḥ'
REASON[FORM=particle] -> 'hi'
HERE[FORM=adverb] -> 'atra'
ROUTES[CASE=nom, NUM=pl, GENITIVE=<volition>] -> 'panthānaḥ'
SEVEN[SEM=<(all x.(Member(x,?seven) -> (Action(x) & RouteFor(x,?volition))))>, VOLITION=?volition] -> BODYSPEECH[CASE=nom, NUM=pl, SEM=?seven] ACT[CASE=nom, NUM=sg] ALSO[FORM=particle]
BODYSPEECH[CASE=nom, NUM=pl, SEM=<seven>] -> 'sapta'
ACT[CASE=nom, NUM=sg] -> 'karma'
ALSO[FORM=particle] -> 'ca'
```

```nltk-dep
'sattva-vidveṣaḥ' -> 'vyāpādaḥ' | 'mithyā-dṛṣṭiḥ' | 'panthānaḥ' | 'karma'
'mithyā-dṛṣṭiḥ' -> 'na-asti-dṛṣṭiḥ'
'na-asti-dṛṣṭiḥ' -> 'śubha-aśubhe'
'panthānaḥ' -> 'trayaḥ' | 'hi' | 'atra'
'karma' -> 'sapta' | 'ca'
```

## 5. Translation

### Literal Translation
> Hostility is hatred of living beings. False view is the view that
> wholesome and unwholesome karma do not exist. Here the three are
> paths [of karma], and the seven are karma too.

### Bhāṣya-informed study translation

> Hostility is hatred of living beings. False view is the view that wholesome
> and unwholesome karma do not exist. Here the three are routes of karma,
> while the seven are both karma and routes of karma.

## 6. Philosophical Translation

> Hostility is hatred of living beings. False view is the view that wholesome and unwholesome karma do not exist. Here the three are routes of karma, while the seven are both karma and routes of karma.

## 7. Technical Vocabulary

**`Vyāpāda` — ill will**

Hatred determined toward the harm of a living being. It is more specific than
`dveṣa`, the general unwholesome root.

**`Sattva-vidveṣa` — hostility toward living beings**

The objective basis is a sentient being. The Bhāṣya's
`parapīḍākāra-pravṛtta` makes the practical direction explicit:

```text
another living being
    → hostility takes the form of harming
    → vyāpāda
```

Momentary irritation or dislike is not thereby the completed mental
karmapatha.

**`Nāsti-dṛṣṭi` — denial-view**

The principial position “there is no” with respect to the practical realities
named by the doctrine. Here the verse begins with denial of wholesome and
unwholesome karma.

**`Mithyādṛṣṭi` — false view**

Not ordinary error but a determinate repudiation of the moral-causal order.
The Bhāṣya cites denials such as:

```text
there is no giving
there is no offering or sacrifice
there is no good conduct
there is no bad conduct
```

and says the full class repudiates:

```text
karma
karma-phala       karmic result
ārya              the noble ones
```

The Kārikā gives only `ādimātra`, an initial sample of this extension.

**`Karmapatha` — Course of Action**

The Bhāṣya explains the compound dynamically. Its route carries, channels,
and gives direction to volition; it is not merely a static moral category
or the liberative Path (*mārga*).

**`Vāha` — conveyance**

The Bhāṣya's metaphor for how volition associated with the three mental
courses is carried by them and goes according to their course.

**The Vaibhāṣika asymmetry**

```text
three mental courses
    Courses of Action as routes for karma
    but not themselves karma in this strict account

seven bodily and verbal courses
    themselves karma
    and Courses of Action
```

The larger Bhāṣya unit also reports a Dārṣṭāntika alternative treating the
mental three themselves as mental karma. The official determination here
preserves the operative Vaibhāṣika explanation stated directly around the
Kārikā and marks the alternative without collapsing it into that account.

The Bhāṣya also calls preparatory and subsequent acts `karmapathāḥ` because
they are directed toward or rooted in a principal course. It then recalls
the restriction to gross or salient forms. The exact reach of the name in
that wider process remains a question; these acts do not add types to the
canonical list of ten.

## 8. Logical Determination

**Root, mental course, and volition**

```text
lobha
    → abhidhyā
    → associated cetanā moves as appropriation

dveṣa
    → vyāpāda
    → associated cetanā moves as harm

moha
    → mithyādṛṣṭi
    → associated cetanā moves under denial
```

The arrows do not state identity. They distinguish general afflictive ground,
determinate mental Course of Action, and volition formed along its direction.

**Why the mental three are Courses of Action**

```text
mental Course of Action
    supplies determinate orientation
        ↓
cetanā associated with it
    is carried along that orientation
        ↓
karma is formed accordingly
```

This is a genuine mediating function: the Course of Action determines how volition
proceeds.

**Why the external seven are both**

```text
cetanā
    → produces bodily or verbal course

bodily or verbal course
    = karma as realized activity
    + route along which the producing cetanā proceeds
```

The realized course is both product and pathway.

**Three mental corruptions**

```text
abhidhyā
    negates another's possessive relation
    through projected appropriation

vyāpāda
    negates another's well-being
    through projected harm

mithyādṛṣṭi
    negates the practical order itself
    through principial denial
```

False view is therefore meta-level in scope, although the verse defines it
through concrete doctrinal denials rather than an abstract theory of
second-order judgment.

Return to [IV.1](VAK_4.01.md#8-logical-determination) by way of the
omission in [IV.66](VAK_4.66_bhasya.md#3-continuous-translation).
Volition is mental action. Coveting gives associated volition a direction.
False speech is itself verbal action and a route for its originating volition.
Test the two predicates separately.

```nltk-sem
hostility : HatredOf(hostility,beings)
denial : Denies(false_view,good) & Denies(false_view,bad)
three : RouteFor(coveting,volition) & RouteFor(hostility,volition) & RouteFor(false_view,volition)
seven : all x.(Member(x,seven) -> (Action(x) & RouteFor(x,volition)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(HatredOf(hostility,beings)) & (Denies(false_view,good) & Denies(false_view,bad)) & (RouteFor(coveting,volition) & RouteFor(hostility,volition) & RouteFor(false_view,volition)) & (all x.(Member(x,seven) -> (Action(x) & RouteFor(x,volition))))

# THEORY association
# EXPECT association T
all x.(Associated(volition,x) -> (RouteFor(x,volition) & -Action(x)))

# THEORY product
# EXPECT product T
all x.(Member(x,seven) <-> Produces(volition,x))

# THEORY mental_three
# EXPECT mental_three T
Action(volition) & -Action(coveting) & -Action(hostility) & -Action(false_view)

# THEORY verbal_course
# EXPECT verbal_course T
Action(false_speech) & RouteFor(false_speech,volition)

# THEORY all_routes_are_actions
# EXPECT all_routes_are_actions F
all x.(RouteFor(x,volition) -> Action(x))
```

```nltk-valuation
hostility => hostility_d
beings => beings_d
false_view => false_view_d
good => good_d
bad => bad_d
coveting => coveting_d
volition => volition_d
killing => killing_d
seven => seven_d
theft => theft_d
misconduct => misconduct_d
false_speech => false_speech_d
divisive => divisive_d
harsh => harsh_d
disordered => disordered_d
HatredOf => {(hostility_d,beings_d)}
Denies => {(false_view_d,good_d), (false_view_d,bad_d)}
RouteFor => {(coveting_d,volition_d), (hostility_d,volition_d), (false_view_d,volition_d), (killing_d,volition_d), (theft_d,volition_d), (misconduct_d,volition_d), (false_speech_d,volition_d), (divisive_d,volition_d), (harsh_d,volition_d), (disordered_d,volition_d)}
Member => {(killing_d,seven_d), (theft_d,seven_d), (misconduct_d,seven_d), (false_speech_d,seven_d), (divisive_d,seven_d), (harsh_d,seven_d), (disordered_d,seven_d)}
Action => {volition_d, killing_d, theft_d, misconduct_d, false_speech_d, divisive_d, harsh_d, disordered_d}
Associated => {(volition_d,coveting_d), (volition_d,hostility_d), (volition_d,false_view_d)}
Produces => {(volition_d,killing_d), (volition_d,theft_d), (volition_d,misconduct_d), (volition_d,false_speech_d), (volition_d,divisive_d), (volition_d,harsh_d), (volition_d,disordered_d)}
```

## 9. Interpretive Note

**Translation note.** The harmful orientation, full range of false view, and
dynamic explanation of `karmapatha` are supplied by the Bhāṣya. The Bhāṣya
specifies that hostility proceeds as harming another. It expands false view
beyond the verse's initial example to repudiation of karma, result, and the
noble ones. Covetousness, ill will, and false view are Courses of Action
because associated volition is carried along their direction and formed under
their influence. The bodily and verbal courses are themselves karma and also
routes along which their originating volition proceeds.

**Determination as channeling**

The strongest result is the Bhāṣya's own genetic image:

```text
root
    supplies general afflictive ground

mental Course of Action
    specifies the direction

cetanā
    travels and is formed along that direction

bodily or verbal Course of Action
    realizes the process as activity
```

A Course of Action has genetic force through the movement it conducts.
Detached from volition and realized action, it would be a mere list-item; in
the system it is the route of practical formation.

**False view attacks the condition of practical intelligibility**

Covetousness and ill will distort determinate relations to possessions and
living beings. False view denies the efficacy of the field within which those
relations are judged. This explains its special completion through intensified
delusion without reducing it to ignorance generally.

**No premature identification with manifestation modes**

The mental Course-of-Action / bodily-verbal-action distinction is not identical
with `avijñapti` / `vijñapti`. VAK 4.78 is explaining the strict status of the
ten as karma and Course of Action; its own categorial asymmetry should be
preserved.

This is the Organon contact. The definitions, expanded false-view range,
conveyance account, and Vaibhāṣika asymmetry belong to the Bhāṣya; the explicit
root-orientation-volition-realization sequence is the project synthesis.

**Former Philosophical Translation.**
> The three mental courses are determinate orientations through which
> volition becomes karmically formed. Covetousness projects appropriation;
> ill will projects harm to a living being; false view repudiates the
> moral-causal order that makes wholesome and unwholesome activity
> intelligible. They are Courses of Action because volition moves according
> to their direction. The seven bodily and verbal courses are realized
> activity and also routes through which originating volition proceeds
> toward consequence.

The route metaphor explains their genetic force; it does not equate a Course
of Action with the liberative Path (*mārga*).

## 10. OWL++ Seed

```text
Class: UnwholesomeRoot
Class: CourseOfAction
Class: MentalKarmicCourse
Class: BodilyVerbalKarmicCourse
Class: Volition
Class: Covetousness
Class: IllWill
Class: FalseView
Class: Greed
Class: Hatred
Class: Delusion
Class: HarmfulOrientation
Class: MoralCausalRepudiation

ObjectProperty: specifiesOrientationOf
ObjectProperty: channels
ObjectProperty: formedUnderInfluenceOf
ObjectProperty: realizedAs
ObjectProperty: isKarma
ObjectProperty: repudiates

Covetousness SubClassOf MentalKarmicCourse
IllWill SubClassOf MentalKarmicCourse
FalseView SubClassOf MentalKarmicCourse

Rule: IllWillIsDirectedHarm
    Hostility(?h)
    and TargetsLivingBeing(?h, ?being)
    and HarmfulOrientation(?h)
    -> IllWill(?h)

Rule: FalseViewRepudiatesMoralCausalOrder
    FalseView(?v)
    -> repudiates(?v, Karma)
       and repudiates(?v, KarmicResult)
       and repudiates(?v, NobleOnes)

MentalKarmicCourse SubClassOf CourseOfAction
BodilyVerbalKarmicCourse SubClassOf CourseOfAction

Rule: MentalCourseChannelsVolition
    MentalKarmicCourse(?course)
    and AssociatedWith(?volition, ?course)
    -> channels(?course, ?volition)
       and formedUnderInfluenceOf(?volition, ?course)

Rule: BodilyVerbalCourseIsKarmaAndCourseOfAction
    BodilyVerbalKarmicCourse(?course)
    -> isKarma(?course, true)

Constraint: RootMentalCourseAndVolitionRemainDistinct
    UnwholesomeRoot,
    MentalKarmicCourse,
    and Volition
    are separately represented determinations

Constraint: MentalCourseDistinctionIsNotManifestationDistinction
    mental versus bodily-verbal Courses of Action
    is not identical with
    avijñapti versus vijñapti
```
