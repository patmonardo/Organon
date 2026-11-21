# VAK_3.42 — Mental Cognition at Death and Arising

## 1. Sanskrit (Devanāgarī)

```sanskrit
छेदसंधानवैराग्यहानिच्युत्युपपत्तयः ।
मनोविज्ञान एवेष्टाः उपेक्षायां च्युतोद्भवौ ॥ ३.४२ ॥
```

## 2. Sanskrit (IAST)

```text
chedasaṃdhāna vairāgyahānicyutyupapattayaḥ /
manovijñāna eveṣṭāḥ upekṣāyāṃ cyutodbhavau // 3.42 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| cheda | first member of coordinated nominative list | cutting off; specified as cutting wholesome roots |
| saṃdhāna | second member of list | reconnection; specified as reconnecting wholesome roots |
| vairāgya | third member of list | dispassion from a realm or meditative level |
| hāni | fourth member of list | decline / falling away from an attainment |
| cyuti | fifth member of list | death; falling from the present existence |
| upapatti | sixth member of list | rebirth / arising in another existence |
| manovijñāne | locative singular compound | in mental Cognition alone |
| eva | restrictive particle | only |
| iṣṭāḥ | nominative masculine plural past passive participle | accepted / maintained [to occur] |
| upekṣāyām | locative singular | with equanimity; technically neither-painful-nor-pleasant feeling |
| cyutodbhavau | nominative masculine dual | death and arising |

The first line is not a generic sequence of cutting and joining. The Bhāṣya
expands each compact member into a specific doctrinal event.

**Grammar tokens.** Sandhi is opened in verse order: `manovijñāna
eveṣṭāḥ` is represented as `mano-vijñāne eva iṣṭāḥ`. Editorial hyphens
mark the coordinated event compound and the dual `cyutodbhavau`; the
transmitted verse is unchanged.

```text
# tokens: cheda-saṃdhāna-vairāgya-hāni-cyuti-upapattayaḥ mano-vijñāne eva iṣṭāḥ upekṣāyām cyuti-udbhavau
```

## 4. Grammar

The first predication assigns six events to one cognitive locus:

```text
cheda-saṃdhāna-vairāgya-hāni-cyuti-upapattayaḥ
    mano-vijñāne eva
    iṣṭāḥ

cutting, reconnection, dispassion, decline, death, and rebirth
    are accepted
    only in mental Cognition
```

The second predication specifies the feeling accompanying two of those events:

```text
cyuti-udbhavau
    upekṣāyām

death and arising
    [occur] with equanimity
```

The Bhāṣya equates `udbhava` here with `upapatti` and determines `upekṣā` as
neither-painful-nor-pleasant feeling.

The chart keeps the sixfold plural event compound and the death–arising
dual distinct. The locative of Mind-Cognition governs the first predication;
the locative of equanimity governs the dual. `SCOPE` keeps that affective
qualification on death and arising rather than extending it to all six
events. The Bhāṣya supplies the six expansions, the inclusion of intermediate
linking, and the interpretation of `upekṣā` as neither-painful-nor-pleasant
Feeling. Its discussion of concentrated and mindless states begins in 3.43.

```nltk-fcfg
% start S
# tokens: cheda-saṃdhāna-vairāgya-hāni-cyuti-upapattayaḥ mano-vijñāne eva iṣṭāḥ upekṣāyām cyuti-udbhavau
S[SEM=<(?six & ?transition)>] -> SIX_EVENTS[SEM=?six] TRANSITION[SEM=?transition]
SIX_EVENTS[SUPPLIED=prose, SEM=<(?events(?group) & ?locus(?group))>] -> EVENT_LIST[NUM=pl, SEM=?group, PRED=?events] MIND_COGNITION[CASE=loc, NUM=sg, SEM=?locus] ONLY ACCEPTED[NUM=pl]
EVENT_LIST[NUM=pl, SEM=<six_events>, PRED=<\g.SixTransformations(g)>] -> 'cheda-saṃdhāna-vairāgya-hāni-cyuti-upapattayaḥ'
MIND_COGNITION[CASE=loc, NUM=sg, SEM=<\g.OnlyMindCognition(g)>] -> 'mano-vijñāne'
ONLY -> 'eva'
ACCEPTED[NUM=pl] -> 'iṣṭāḥ'
TRANSITION[SCOPE=death_arising, SUPPLIED=prose, SEM=<?feeling(?pair)>] -> EQUANIMITY[CASE=loc, NUM=sg, SEM=?feeling] DEATH_ARISING[CASE=nom, NUM=dual, GENDER=masc, SEM=?pair]
EQUANIMITY[CASE=loc, NUM=sg, SEM=<\p.WithNeutralFeeling(p)>] -> 'upekṣāyām'
DEATH_ARISING[CASE=nom, NUM=dual, GENDER=masc, SEM=<death_arising_pair>] -> 'cyuti-udbhavau'
```

```nltk-dep
'cheda-saṃdhāna-vairāgya-hāni-cyuti-upapattayaḥ' -> 'mano-vijñāne' | 'iṣṭāḥ' | 'cyuti-udbhavau'
'mano-vijñāne' -> 'eva'
'cyuti-udbhavau' -> 'upekṣāyām'
```

The chart root covers six normalized tokens. The dependency analysis is a
structural proposal, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Cutting, reconnection, dispassion, decline, death, and rebirth are accepted
> only in mental Cognition. Death and arising occur with
> equanimity.

### Bhāṣya-informed study translation

> Cutting off, reconnection, dispassion, decline, death, and rebirth are held
> to occur only in mental Cognition. Death and arising occur with equanimity.

## 6. Philosophical Translation

The verse places six transformations in Mind-Cognition, while the Bhāṣya
specifies that death and arising occur with neither-painful-nor-pleasant
Feeling. These are different scopes of determination: the Feeling
qualification belongs to the final two events, not automatically to all six.
The terminal moment is distinguished from the experiences that may precede
it; the statement does not say that the whole process of dying is painless.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| kuśalamūlasamuccheda | cutting off wholesome roots | Bhāṣya's expansion of `cheda` |
| kuśalamūlapratisaṃdhāna | reconnection of wholesome roots | Bhāṣya's expansion of `saṃdhāna` |
| dhātubhūmivairāgya | dispassion from a realm or level | exact scope of `vairāgya` |
| parihāṇi | decline / falling away | Bhāṣya's expansion of `hāni` |
| cyuti | death / falling away | departure from present becoming |
| upapatti | rebirth / arising | establishment in renewed becoming |
| antarābhavapratisaṃdhi | linking of intermediate existence | included under rebirth according to the Bhāṣya |
| manovijñāna | mental Cognition | exclusive cognitive locus of the six events |
| upekṣā | equanimity / neutral feeling | neither-painful-nor-pleasant feeling accompanying death and arising |
| aduḥkhāsukhavedanā | neither-painful-nor-pleasant feeling | precise affective class of the transition |
| paṭu | acute / forceful | character of pleasant and painful feeling excluded at transition |
| apaṭu | non-acute | character of neutral feeling suited to transition |


The determinations in this unit are:

```text
six transformations: Mind-Cognition
only death and arising: neither-painful-nor-pleasant Feeling
```

The restrictions on concentrated and mindless states are discussed in the
next unit, 3.43.

## 8. Logical Determination

**Reading the verse formula.** Six transformations are accepted only in
Mind-Cognition. Death and arising occur with equanimity, glossed by the
Bhāṣya as neither-painful-nor-pleasant Feeling. The group-level predicates
register these two claims at their different scopes.

```nltk-sem
six : SixTransformations(six_events) & OnlyMindCognition(six_events)
transition : WithNeutralFeeling(death_arising_pair)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SixTransformations(six_events) & OnlyMindCognition(six_events)) & WithNeutralFeeling(death_arising_pair)

# THEORY six_named_events
# EXPECT six_named_events T
all x.(Transformation(x) <-> (x = cutting | x = reconnection | x = dispassion | x = decline | x = death | x = rebirth))

# THEORY mind_locus
# EXPECT mind_locus T
all x.(Transformation(x) -> (OccursIn(x,mind_cognition) & all y.(OccursIn(x,y) -> y = mind_cognition)))

# THEORY transition_feeling
# EXPECT transition_feeling T
all x.(DeathOrArising(x) -> FeelingAt(x,neutral_feeling)) & DeathOrArising(death) & DeathOrArising(rebirth)

# THEORY neutral_feeling_for_all_six
# EXPECT neutral_feeling_for_all_six F
all x.(Transformation(x) -> FeelingAt(x,neutral_feeling))

# THEORY intermediate_linking
# EXPECT intermediate_linking T
IncludedUnderRebirth(intermediate_linking) & OccursIn(intermediate_linking,mind_cognition)

# THEORY bhashya_intensity
# EXPECT bhashya_intensity T
NonAcute(neutral_feeling) & Acute(pleasant_feeling) & Acute(painful_feeling)
```

```nltk-valuation
six_events => six_group_d
death_arising_pair => transition_pair_d
cutting => cutting_d
reconnection => reconnection_d
dispassion => dispassion_d
decline => decline_d
death => death_d
rebirth => rebirth_d
intermediate_linking => intermediate_link_d
mind_cognition => mind_cognition_d
neutral_feeling => neutral_d
pleasant_feeling => pleasant_d
painful_feeling => painful_d
SixTransformations => {six_group_d}
OnlyMindCognition => {six_group_d}
WithNeutralFeeling => {transition_pair_d}
Transformation => {cutting_d,reconnection_d,dispassion_d,decline_d,death_d,rebirth_d}
OccursIn => {(cutting_d,mind_cognition_d),(reconnection_d,mind_cognition_d),(dispassion_d,mind_cognition_d),(decline_d,mind_cognition_d),(death_d,mind_cognition_d),(rebirth_d,mind_cognition_d),(intermediate_link_d,mind_cognition_d)}
DeathOrArising => {death_d,rebirth_d}
FeelingAt => {(death_d,neutral_d),(rebirth_d,neutral_d),(reconnection_d,pleasant_d)}
IncludedUnderRebirth => {intermediate_link_d}
NonAcute => {neutral_d}
Acute => {pleasant_d,painful_d}
```

**What the checks say.** In this finite interpretation the six named
transformations occur in Mind-Cognition and no other assigned locus. The
Bhāṣya also includes the linking of intermediate Becoming under the rebirth
rule. These are stipulated instances illustrating the classification; the
model does not derive a general ontology of Cognition from the verse.

The neutral-Feeling restriction is limited to death and arising. The
reconnection example has a pleasant Feeling solely to demonstrate that the
verse does not impose neutral Feeling on every event; it is not a source
claim that reconnection occurs with pleasure. Likewise, the Bhāṣya's
acute/non-acute explanation is represented as its own distinction, not as an
empirical claim about every experience of dying.

The group predicates `SixTransformations` and `WithNeutralFeeling` summarize
the verse. The named-event biconditional makes the valuation's six members
explicit, but the predicates themselves do not derive a cardinality. The next
unit adds restrictions concerning concentrated and mindless states; those are
not asserted here.

## 9. Interpretive Note

**Translation note.** The six events are cutting off wholesome roots, their
reconnection, dispassion from a realm or level, decline from an attainment,
death, and rebirth, including the linking of Intermediate Becoming. Each is
assigned to Mind-Cognition. Death and arising are associated with
neither-painful-nor-pleasant Feeling. The six expansions, intermediate
linking, and the technical reading of equanimity are Bhāṣya determinations.
The exclusions of concentrated and mindless states belong to 3.43.


## 10. OWL++ Seed
```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_42
    a vak:Karika ;
    vak:continues vak:VAK_3_41 ;
    vak:assignsLocus vak:MentalDifferentiatedCognition ;
    vak:assignsFeeling vak:NeutralFeeling ;
    vak:classifies vak:SystemTransitionEvents .

vak:SystemTransitionEvents
    vak:hasMember vak:CuttingWholesomeRoots,
        vak:ReconnectingWholesomeRoots, vak:RealmLevelDispassion,
        vak:Decline, vak:Death, vak:Rebirth ;
    vak:occursOnlyIn vak:MentalDifferentiatedCognition .

vak:Death,
vak:Rebirth
    vak:hasFeeling vak:NeitherPainfulNorPleasant .

organon:EmbodimentTransition
    a organon:ProjectInterpretation ;
    organon:hasController organon:MentalDifferentiatedCognition ;
    organon:hasAffectiveCondition organon:NonAcuteNeutralFeeling ;
    organon:requires organon:ActiveConsciousness .
```
