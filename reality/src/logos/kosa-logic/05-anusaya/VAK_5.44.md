# VAK_5.44 — Three Obstacles to Going toward Liberation

## 1. Sanskrit (Devanāgarī)

```sanskrit
अगन्तुकामता मार्गविभ्रमो मार्गसंशयः ।
इत्यन्तराया मोक्षस्य गमनेऽतस्त्रिदेशना ॥ ५.४४ ॥
```

## 2. Sanskrit (IAST)

```text
agantukāmatā mārgavibhramo mārgasaṃśayaḥ |
ity antarāyā mokṣasya gamane 'tas trideśanā || 5.44 ||
```

VAK 5.44 records an alternative explanation for the three lower fetters
singled out in VAK 5.43. They correspond to three obstacles encountered in
directed travel and, by analogy, in going toward liberation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `a-gantu-kāmatā` | nominative singular feminine abstract formation | unwillingness or lack of desire to go |
| `mārga-vibhramaḥ` | nominative singular masculine compound | deviation or going astray from the route |
| `mārga-saṃśayaḥ` | nominative singular masculine compound | doubt concerning the route |
| `iti` | quotative and enumerative closure | thus, ending the triad |
| `antarāyāḥ` | nominative plural masculine | obstacles or impediments |
| `mokṣasya` | genitive singular masculine | of or toward liberation |
| `gamane` | locative singular neuter action noun | in going or proceeding |
| `ataḥ` | ablatival adverb | therefore, for this reason |
| `tri-deśanā` | nominative singular feminine compound | teaching of the three, threefold teaching |

The compounds locate three distinct interruptions within one directed process:
refusal to begin, deviation through a different route, and uncertainty about
the route.

```text
# tokens: a-gantu-kāmatā mārga-vibhramaḥ mārga-saṃśayaḥ iti antarāyāḥ mokṣasya gamane ataḥ tri-deśanā
```

## 4. Grammar

**Where does the list end?** The abstract noun *a-gantu-kāmatā* names
unwillingness to go. The next two nouns share *mārga*. In one I have gone
astray, in the other I am uncertain of the way.

Read *ity antarāyā* as *iti antarāyāḥ*. The plural gathers up the three
singulars. *Gamane* gives the undertaking in which they interfere, and
*mokṣasya* gives its goal. Resolve *gamane ’tas* as *gamane ataḥ*. The
conclusion is about what the teacher names.

```nltk-fcfg
% start S
# tokens: a-gantu-kāmatā mārga-vibhramaḥ mārga-saṃśayaḥ iti antarāyāḥ mokṣasya gamane ataḥ tri-deśanā
S[SEM=<(?s0 & ?s1)>] -> JOURNEY[SEM=?s0] LESSON[SEM=?s1]
JOURNEY[SEM=<(Obstructs(?reluctance,?release) & Obstructs(?error,?release) & Obstructs(?doubt,?release))>] -> UNWILLING[CASE=nom,NUM=sg,GEN=f,SEM=?reluctance] ERROR[CASE=nom,NUM=sg,GEN=m,SEM=?error] DOUBT[CASE=nom,NUM=sg,GEN=m,SEM=?doubt] END OBSTACLES[CASE=nom,NUM=pl] LIBERATION[CASE=gen,NUM=sg,SEM=?release] GOING[CASE=loc,NUM=sg]
LESSON[SEM=<TaughtTogether(?three)>] -> HENCE TEACHING[CASE=nom,NUM=sg,GEN=f,SEM=?three]
UNWILLING[CASE=nom,NUM=sg,GEN=f,SEM=<reluctance>] -> 'a-gantu-kāmatā'
ERROR[CASE=nom,NUM=sg,GEN=m,SEM=<error>] -> 'mārga-vibhramaḥ'
DOUBT[CASE=nom,NUM=sg,GEN=m,SEM=<doubt>] -> 'mārga-saṃśayaḥ'
END -> 'iti'
OBSTACLES[CASE=nom,NUM=pl] -> 'antarāyāḥ'
LIBERATION[CASE=gen,NUM=sg,SEM=<release>] -> 'mokṣasya'
GOING[CASE=loc,NUM=sg] -> 'gamane'
HENCE -> 'ataḥ'
TEACHING[CASE=nom,NUM=sg,GEN=f,SEM=<three>] -> 'tri-deśanā'
```

```nltk-dep
'antarāyāḥ' -> 'tri-deśanā' | 'a-gantu-kāmatā' | 'mārga-vibhramaḥ' | 'mārga-saṃśayaḥ' | 'iti' | 'mokṣasya' | 'gamane'
'tri-deśanā' -> 'ataḥ'
```

## 5. Translation

### Literal Translation

> Unwillingness to go, deviation from the route, and doubt concerning the
> route—these are obstacles in going toward liberation; therefore there is
> the teaching of three.

### Bhāṣya-informed study translation

> One may have no wish to set out, take the wrong path, or doubt the path.
> These obstruct the journey to liberation. Hence the teaching singles out
> three fetters.

## 6. Philosophical Translation

> Liberative movement can be interrupted at three non-equivalent positions.
> The destination can inspire refusal, a different route can replace the route
> to that destination, or the route can remain cognitively unresolved. These
> are three positions of obstruction within one movement toward an end.
> The reported account says that teaching the abandonment of the three
> afflictions makes evident the removal of these obstacles. The Organon can
> model willingness, route choice, and doubt as distinct relations in that
> movement.

This processual reconstruction develops the reported analogy while retaining
its status as an alternative explanation.

## 7. Technical Vocabulary

**`Agantukāmatā` — unwillingness to go**

The first obstacle to travel. In liberative movement the Bhāṣya derives it
from satkāya-view: one becomes frightened by liberation and does not wish
to proceed toward it.

**`Mokṣād utrāsa` — fright at liberation**

The intermediate state linking satkāya-view to unwillingness. The Bhāṣya
does not further analyze this fright here as a particular theory of personal
extinction.

**`Mārga-vibhrama` — deviation from the route**

Going astray by adopting another route. In the liberative analogy it is
produced by overvaluation of discipline and observance.

**`Anyamārga-saṃśrayaṇa` — resorting to another path**

The precise Bhāṣya explanation of deviation. It warrants positive
misdirection, but this passage does not specify that the alternative must be a
subordinate Buddhist practice absolutized as the whole Path.

**`Mārga-saṃśaya` — doubt concerning the route**

The third obstacle, correlated directly with `vicikitsā`. The passage does not
decide whether the doubt concerns the Path's existence, efficacy, or one's
capacity to follow it.

**`Antarāya` — obstacle or impediment**

A factor defined by where it interrupts a directed movement. Here the common
movement is `mokṣa-gamana`, going toward liberation.

**`Deśāntara-gamana` — travel to another region**

The ordinary model from which the Bhāṣya transfers the threefold structure to
liberation.

**`Tri-deśanā` — teaching of three**

The pedagogical selection of satkāya-view, discipline-and-observance
grasping, and doubt in order to illuminate the abandonment of the complete
threefold obstacle structure.

**`Dyotayan` — making evident**

The Bhāṣya's description of the teaching's purpose: the Blessed One names the
three afflictions to reveal the abandonment of the corresponding obstacles.

## 8. Logical Determination

**Another answer to 5.43.** Imagine a traveler who knows the way but is
afraid of the destination. Directions alone will do little good.
Satkāya-view makes liberation frightening. A second traveler confidently
follows the wrong road. Overvaluation of discipline and observance gives a
false path its authority. A third hesitates over the way itself.

The three departures from a successful journey explain why the teacher
singles out these three abandonments. The opening *apare* assigns this
explanation to others.

```nltk-sem
journey : (Obstructs(reluctance,release) & Obstructs(error,release) & Obstructs(doubt,release))
lesson : TaughtTogether(three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Obstructs(reluctance,release) & Obstructs(error,release) & Obstructs(doubt,release)) & TaughtTogether(three))

# THEORY wrong_road
# EXPECT wrong_road T
Explains(observance,error) & Explains(satkaya,reluctance)

# THEORY confusion
# EXPECT confusion F
Explains(doubt,error) | Explains(satkaya,doubt)
```

```nltk-valuation
doubt => doubt
error => error
observance => observance
release => release
reluctance => reluctance
satkaya => satkaya
three => three
Obstructs => {(reluctance,release), (error,release), (doubt,release)}
TaughtTogether => {three}
Explains => {(satkaya,reluctance), (observance,error), (doubt,doubt)}
```

## 9. Interpretive Note

**Source determination.** `Apare punar āhuḥ` attributes VAK 5.44's explanation
to others. It supplements rather than silently replaces VAK 5.43's genetic
account through entrances and roots.

**From ordinary travel to liberation.** The Bhāṣya first establishes the
structure in travel to another region:

```text
refusal to depart
    → no journey begins

adoption of another route
    → movement proceeds in the wrong direction

doubt about the route
    → movement lacks determinate orientation
```

It then transfers these same relations to `mokṣa-gamana`. The analogy is
controlled by the structure of directed movement, not by an assertion that
liberation is literally another geographical place.

**Why these three.** The Blessed One's teaching is described as pedagogically
selective: abandoning these three afflictions makes evident the removal of the
three complete obstacle-types. This is a second rationale for the same
scriptural triad, distinct from the root-and-derivative rationale of 5.43.

**Organon interpretation.** The verse supplies a minimal action schema:

```text
Agent
    adopts Destination
    selects Route
    resolves Movement
```

Diagnosis must preserve the location of failure. Refusal, misdirection, and
uncertainty require different determinations even when they prevent the same
end. This action architecture is the project's reconstruction of the
Bhāṣya's analogy and must remain distinct from its reported doctrinal voice.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: LiberativeObstacle
Class: UnwillingnessToDepart
    SubClassOf: LiberativeObstacle
Class: PathDeviation
    SubClassOf: LiberativeObstacle
Class: PathDoubt
    SubClassOf: LiberativeObstacle
Class: Destination
Class: Route
Class: DirectedMovement
Class: Liberation
    SubClassOf: Destination

ObjectProperty: hasDestination
    Domain: DirectedMovement
    Range: Destination

ObjectProperty: followsRoute
    Domain: DirectedMovement
    Range: Route

ObjectProperty: obstructsMovement
    Domain: LiberativeObstacle
    Range: DirectedMovement

ObjectProperty: producesObstacle
    Domain: AfflictiveFactor
    Range: LiberativeObstacle

ObjectProperty: attributedToVoice

DataProperty: hasResolvedOrientation
    Domain: DirectedMovement
    Range: Boolean

Rule: PersonalityView(?x)
    AND ProducesFrightAt(?x, Liberation)
    -> producesObstacle(?x, UnwillingnessToDepart)

Rule: DisciplineObservanceGrasping(?x)
    AND CausesAdoptionOf(?x, AnotherRoute)
    -> producesObstacle(?x, PathDeviation)

Rule: Doubt(?x)
    -> producesObstacle(?x, PathDoubt)

Constraint: CommonDestination(?x, ?y, Liberation)
    doesNotEntail SameObstacleType(?x, ?y)

View: ThreefoldLiberativeObstacle
    Attribution: ReportedAlternative
    Preserves: AfflictiveCause, ObstaclePosition, Destination,
               RouteRelation, PedagogicalRationale, Provenance
```

This is a project-level sketch, not executable OWL. It preserves the three
locations of failure within one directed movement and records the account's
attribution as a reported alternative.
