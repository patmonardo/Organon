# VAK_3.15 — Inverted Cognition at the Place of Rebirth

## 1. Sanskrit (Devanāgarī)

```sanskrit
विपर्यस्तमतिर्याति गतिदेशं रिरंसया ।
गन्धस्थानाभिकामोऽन्यः ऊर्ध्वपादस्तु नारकः ॥ ३.१५ ॥
```

## 2. Sanskrit (IAST)

```text
viparyastamatir yāti gatideśaṃ riraṃsayā /
gandhasthānābhikāmo 'nyaḥ ūrdhvapādas tu nārakaḥ // 3.15 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| viparyasta-matiḥ | nominative masculine singular compound | having inverted or distorted understanding |
| yāti | third-person singular present of √yā | goes; proceeds |
| gati-deśam | accusative masculine singular compound | place belonging to the projected destiny |
| riraṃsayā | instrumental feminine singular | through desire to enjoy; through longing |
| gandha-sthāna | compound members | scent and place, distributed across two birth-modes in the Bhāṣya |
| abhikāmaḥ | nominative masculine singular adjective | strongly desiring; attracted toward |
| anyaḥ | nominative masculine singular | another [intermediate being or birth-case] |
| ūrdhva-pādaḥ | nominative masculine singular compound | with feet upward; inverted in orientation |
| tu | contrastive particle | but; however |
| nārakaḥ | nominative masculine singular | naraka-bound intermediate being |

The subject of `yāti` is the intermediate being carried forward from VAK
3.14. `Riraṃsayā` expresses the affective means of approach, while
`gatideśam` supplies its accusative destination.

**Grammar tokens.** Sandhi is opened in verse order: `viparyastamatir yāti` becomes `viparyasta-matiḥ yāti`, and `abhikāmo ’nyaḥ` becomes `abhikāmaḥ anyaḥ` within the retained compound and following token. Compounds remain single tokens; the Sanskrit witness above remains unchanged. The intermediate being as subject and the birth-mode distinctions follow the Bhāṣya.

```text
# tokens: viparyasta-matiḥ yāti gati-deśam riraṃsayā gandha-sthāna-abhikāmaḥ anyaḥ ūrdhva-pādaḥ tu nārakaḥ
```

## 4. Grammar

The first clause takes its subject from the preceding verses: the intermediate being goes to its place of destiny with inverted understanding and through longing. The Bhāṣya applies its detailed account of attraction and aversion to entry into egg- and womb-birth. The verse names the longing; the parents and the subsequent embryological debate are commentary, not overt words of the Kārikā.

The second clause says that another is drawn toward scent or a place. The Bhāṣya distributes these attractions across modes of birth: scent for moisture-birth and place for spontaneous birth. The final contrast singles out the naraka-bound being, whose feet are upward. These are different determinations within the account; the verse does not say that every intermediate being has the same orientation.

The feature grammar follows normalized verse order. Nominative masculine singular features constrain the expressed adjectives and subjects; the accusative `gati-deśam` is the destination of going, and instrumental `riraṃsayā` marks longing. `SUPPLIED=prose` identifies the carried-forward subject and the contextual types. The semantic expressions represent three selected cases; they do not infer that they are three distinct beings in every reading, or derive the commentary's detailed narratives.

```nltk-fcfg
% start S
# tokens: viparyasta-matiḥ yāti gati-deśam riraṃsayā gandha-sthāna-abhikāmaḥ anyaḥ ūrdhva-pādaḥ tu nārakaḥ
S[SEM=<(?first & ?other & ?naraka)>] -> FIRST[SEM=?first] OTHER[SEM=?other] NARAKA[SEM=?naraka]
FIRST[SUPPLIED=prose, SEM=<(?inversion(approaching_being) & ?go(?place,approaching_being) & ?longing(approaching_being))>] -> INVERSION[CASE=nom, NUM=sg, GENDER=masc, SEM=?inversion] GO[PERS=third, NUM=sg, SEM=?go] DESTINATION[CASE=acc, SEM=?place] LONGING[CASE=ins, SEM=?longing]
INVERSION[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.InvertedUnderstanding(x)>] -> 'viparyasta-matiḥ'
GO[PERS=third, NUM=sg, SEM=<\p x.GoesTo(x,p)>] -> 'yāti'
DESTINATION[CASE=acc, SEM=<destiny_place>] -> 'gati-deśam'
LONGING[CASE=ins, SEM=<\x.MotivatedByLonging(x)>] -> 'riraṃsayā'
OTHER[SUPPLIED=prose, SEM=<?attraction(?being)>] -> ATTRACTION[CASE=nom, NUM=sg, GENDER=masc, SEM=?attraction] OTHER_SUBJECT[CASE=nom, NUM=sg, GENDER=masc, SEM=?being]
ATTRACTION[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.ScentOrPlaceAttraction(x)>] -> 'gandha-sthāna-abhikāmaḥ'
OTHER_SUBJECT[CASE=nom, NUM=sg, GENDER=masc, SEM=<another_being>] -> 'anyaḥ'
NARAKA[SEM=<?orientation(?being)>] -> FEET[CASE=nom, NUM=sg, GENDER=masc, SEM=?orientation] CONTRAST HELL_BOUND[CASE=nom, NUM=sg, GENDER=masc, SEM=?being]
FEET[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.FeetUpward(x)>] -> 'ūrdhva-pādaḥ'
CONTRAST -> 'tu'
HELL_BOUND[CASE=nom, NUM=sg, GENDER=masc, SEM=<naraka_bound>] -> 'nārakaḥ'
```

```nltk-dep
'yāti' -> 'viparyasta-matiḥ' | 'gati-deśam' | 'riraṃsayā' | 'anyaḥ' | 'nārakaḥ'
'anyaḥ' -> 'gandha-sthāna-abhikāmaḥ'
'nārakaḥ' -> 'ūrdhva-pādaḥ' | 'tu'
```

**Feature chart checkpoints.** `FIRST` spans [0, 4), `OTHER` [4, 6), `NARAKA` [6, 9), and the root [0, 9). The masculine singular agreement features constrain the stated clauses. The dependency block records token coverage and a proposed analysis; it does not provide a second semantic derivation.

## 5. Translation

### Literal Translation
> With inverted understanding, it goes to the place of its destiny through
> longing. Another is attracted toward scent or a place; but the naraka-bound
> intermediate being goes with feet upward.

### Bhāṣya-informed study translation

> With inverted understanding, it goes to the place of its destiny through
> longing. Another is drawn toward scent or a place; the naraka-bound,
> however, goes feet upward.

## 6. Philosophical Translation

> A destination can be objectively fixed while appearing subjectively under a
> different aspect. Karma projects the place of rebirth and conditions its
> perception; inverted understanding presents that place as desirable, and
> longing carries the intermediate continuity toward the result already in
> force. Error does not interrupt the World System: it becomes one of the
> modes through which the projected course is completed.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| viparyasta-mati | inverted understanding | distorted cognition under which the destination is approached |
| viparyasta-buddhitva | condition of inverted understanding | Bhāṣya explanation of attraction toward a Naraka-destination |
| gati-deśa | place of destiny | karmically projected destination toward which transit moves |
| upapatti-deśa | place of rebirth | Bhāṣya sharpening of `gati-deśa` |
| riraṃsā | longing to enjoy | affective attraction mediating approach to egg- and womb-birth |
| abhilāṣa | desire / attraction | Bhāṣya's more general term for destination-directed approach |
| gandha-sthāna | scent and place | scent applies to moisture-birth; place to spontaneous birth |
| yoni | mode of birth | determines the proximate mode under which a destination is approached |
| karma-prabhāva-saṃbhūta-cakṣus | eye produced by karmic efficacy | sees its own distant place of rebirth |
| ūrdhva-pāda | feet-upward | orientation assigned to the naraka-bound intermediate being |
| upapatti-saṃvartanīya-karma | karma conducing to a rebirth | Bhāṣya term in the older teachers' representational account |
| pūrvācārya | former teacher | source attribution for the alternative account of karmic re-presentation |

The research Bhāṣya preserves a non-critical e-text. Its natural unit ends
before the new question beginning the analysis associated with VAK 3.16.

## 8. Logical Determination

**Reading the verse formula.** An intermediate being with inverted understanding goes to the destination through longing. Another is attracted toward scent or place; the naraka-bound being has its feet upward. `ScentOrPlaceAttraction` preserves the compressed verse as a single predicate. The Bhāṣya's distribution between two birth-modes is recorded separately below, rather than treating both attractions as properties of the same individual.

```nltk-sem
inversion : \x.InvertedUnderstanding(x)
going : \p x.GoesTo(x,p)
longing : \x.MotivatedByLonging(x)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(InvertedUnderstanding(approaching_being) & GoesTo(approaching_being,destiny_place) & MotivatedByLonging(approaching_being)) & ScentOrPlaceAttraction(another_being) & FeetUpward(naraka_bound)

# THEORY prose_birth_mode_distribution
# EXPECT prose_birth_mode_distribution T
MoistureBornApproach(moisture_case) & DrawnTo(moisture_case,scent) & SpontaneousApproach(spontaneous_case) & DrawnTo(spontaneous_case,place)

# THEORY cold_and_heat_examples
# EXPECT cold_and_heat_examples T
AfflictedBy(cold_case,cold) & Seeks(cold_case,warmth) & AfflictedBy(heat_case,heat) & Seeks(heat_case,coolness)

# THEORY rejected_reversed_cold_example
# EXPECT rejected_reversed_cold_example F
AfflictedBy(cold_case,cold) & Seeks(cold_case,coolness)

# THEORY former_teachers_reported
# EXPECT former_teachers_reported T
ReportsPastKarmaAppearance(former_teachers,rebirth_approach) & InvertedUnderstanding(approaching_being)
```

```nltk-valuation
approaching_being => approaching_phase
destiny_place => projected_place
another_being => another_phase
naraka_bound => naraka_phase
moisture_case => moisture_phase
spontaneous_case => spontaneous_phase
scent => scent_object
place => place_object
cold_case => cold_afflicted
heat_case => heat_afflicted
cold => cold_condition
heat => heat_condition
warmth => warm_relief
coolness => cool_relief
former_teachers => former_teacher_group
rebirth_approach => approach_account
InvertedUnderstanding => {approaching_phase}
GoesTo => {(approaching_phase,projected_place)}
MotivatedByLonging => {approaching_phase}
ScentOrPlaceAttraction => {another_phase}
FeetUpward => {naraka_phase}
MoistureBornApproach => {moisture_phase}
SpontaneousApproach => {spontaneous_phase}
DrawnTo => {(moisture_phase,scent_object),(spontaneous_phase,place_object)}
AfflictedBy => {(cold_afflicted,cold_condition),(heat_afflicted,heat_condition)}
Seeks => {(cold_afflicted,warm_relief),(heat_afflicted,cool_relief)}
ReportsPastKarmaAppearance => {(former_teacher_group,approach_account)}
```

**What the checks say.** The model records the verse's three compressed determinations and separately illustrates the Bhāṣya's distribution and its cold–heat examples. The false reversed example checks the chosen representation of the cold-afflicted being seeking warmth; it does not establish a general law about cold, suffering, or all beings. The former teachers' account is represented as an attributed report.

The predicates in the verse formula do not derive going from longing, or explain why the understanding is inverted. Nor does the model identify the three verse cases as necessarily distinct; distinct values in this valuation are illustrative. The Bhāṣya's account of how the destination appears attractive, the egg- and womb-entry narrative, and the two attributed embryological theories must be read in the paired commentary. Their inherited biological claims are not tested by this finite model.

For the Organon interpretation, the passage offers a distinction between a destination and its appearance to the approaching being. That project-level reading remains in §9; the formula itself records the text's selected determinations.

## 9. Interpretive Note

**Translation note.** The distribution across womb, moisture, and spontaneous birth and the pure or
impure character of scent are Bhāṣya determinations.

VAK 3.15 reveals the World System as an appearance-driven transition engine.
The projected result does not need to appear truthfully in order to operate.
It needs an appearance capable of mobilizing the appropriate attraction.

```text
Karma fixes the course.
Viparyaya makes the course appear otherwise.
Desire carries the continuity into the fixed result.
```

This is Transcendental Technē as project architecture. The machinery joins
objective determination, perceptual presentation, affective attraction, and
embodied movement without collapsing them into one event.

The result is more unsettling than a simple punishment story. The Agent runs
toward relief, but the sought relief is the appearance-form under which its
destiny becomes approachable. In Tāmasic World, misrecognition can be the
interface through which a lawful result installs itself.

For our NLP Pipeline of Meaning:

```text
projected destination
    → generates a presentation
    → presentation is evaluated under current distress
    → attraction becomes action
    → action completes transition
```

The Bhāṣya's claim is local: the intermediate being mistakes its own
karmically determined destination for relief or another attractive
presentation. This identifies an inversion in this transition; it does not
establish that the Realms themselves are merely appearances or that
perceptions of other Realms are false.

Rudra's higher comprehension does not belong to the primary doctrine here.
Within the Kārikā, the painful wonder is sufficient: destiny is fixed,
perception is inverted, desire is sincere, and the Agent moves.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_15 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:AppearanceDrivenTransition .

loka:AppearanceDrivenTransition a organon:TransitionSchema ;
    organon:hasObjectiveDetermination loka:ProjectedDestiny ;
    organon:hasPresentationMode loka:InvertedUnderstanding ;
    organon:hasAffectiveMediator loka:Longing ;
    organon:hasOperation loka:MovementTowardDestination .

loka:ProjectedDestiny
    organon:presentedAs loka:ApparentRelief ;
    organon:reachedThrough loka:Longing .

loka:BirthModeApproachSchema a organon:TypedTransitionSchema ;
    organon:maps loka:WombBirth to loka:LongingUnderDistortion ;
    organon:maps loka:MoistureBirth to loka:ScentPlaceAttraction ;
    organon:maps loka:SpontaneousBirth to loka:PlaceAttraction .

loka:NarakaBoundTransition a organon:DestinyOrientedTransition ;
    organon:hasOrientation loka:FeetUpward ;
    organon:approaches loka:NarakaDestinationUnderApparentRelief .
```
