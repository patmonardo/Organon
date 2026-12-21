# VAK_6.39 — Nine Form-Going Types and Three Conditions

## 1. Sanskrit (Devanāgarī)

```sanskrit
पुनस्त्रींस्त्रिविधान्कृत्वा नव रूपोपगाः स्मृताः ।
तद्विशेषः पुनः कर्मक्लेशेन्द्रियविशेषतः ॥ ६.३९ ॥
```

## 2. Sanskrit (IAST)

```text
punas trīṃs trividhān kṛtvā nava rūpopagāḥ smṛtāḥ |
tad-viśeṣaḥ punaḥ karma-kleśendriya-viśeṣataḥ || 6.39 ||
```

The question changes from how far a practitioner can go to how distinctions
within the Form-going class arise.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1082–1083.
Compare [Pradhan, pp. 360–361](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=190) and [Gokhale, p. 94, VI.40](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **punaḥ** | indeclinable | again; introduces the further subdivision |
| **trīn / trīṃs** | masculine accusative plural | three non-returner types being subdivided |
| **trividhān** | masculine accusative plural | made threefold, each of three kinds |
| **kṛtvā** | absolutive of √kṛ | having made or classified |
| **nava** | numeral | nine resulting form-going types |
| **rūpopagāḥ** | masculine nominative plural | those going to the form realm |
| **smṛtāḥ** | masculine nominative plural past participle | are reckoned or held to be |
| **tat-viśeṣaḥ** | masculine nominative singular compound | the differentiation of those previously classified non-returners |
| **karma-** | neuter compound member | karma and the temporal disposition of its result |
| **kleśa-** | masculine compound member | residual affliction in active manifestation |
| **indriya-** | neuter compound member | faculty and its degree of strength |
| **viśeṣataḥ** | ablatival adverb | because of differentiation, owing to specific difference |

```text
# tokens: punaḥ trīn trividhān kṛtvā nava rūpopagāḥ smṛtāḥ tad-viśeṣaḥ punaḥ karma-kleśa-indriya-viśeṣataḥ
```

## 4. Grammar

Undo the sandhi of *trīṃs trividhān*. *Trīn* is the object of *kṛtvā*,
*trividhān* its agreeing predicate. The result shifts to nominative plural with
*smṛtāḥ*. The second *punaḥ* reopens the question at the level of explanation.
The singular *tad-viśeṣaḥ* asks what differentiates the cases.

```nltk-fcfg
% start S
# tokens: punaḥ trīn trividhān kṛtvā nava rūpopagāḥ smṛtāḥ tad-viśeṣaḥ punaḥ karma-kleśa-indriya-viśeṣataḥ
S[SEM=<(?division & ?count & ?ground)>] -> DIVISION[SEM=?division] COUNT[SEM=?count] GROUND[SEM=?ground]
DIVISION[SEM=<?triple(?three)>] -> AGAIN THREE[CASE=acc,NUM=?n,SEM=?three] TRIPLE[CASE=acc,NUM=?n,SEM=?triple] MAKE[FORM=abs]
COUNT[SEM=<?nine(?form)>] -> NINE[SEM=?nine] FORM[CASE=nom,NUM=?p,SEM=?form] HELD[CASE=nom,NUM=?p]
GROUND[SEM=<?why(?difference)>] -> DIFFERENCE[CASE=nom,NUM=sg,SEM=?difference] AGAIN WHY[FORM=tas,SEM=?why]
AGAIN -> 'punaḥ'
THREE[CASE=acc,NUM=pl,SEM=<groups>] -> 'trīn'
TRIPLE[CASE=acc,NUM=pl,SEM=<\x.Tripled(x)>] -> 'trividhān'
MAKE[FORM=abs] -> 'kṛtvā'
NINE[SEM=<\x.Nine(x)>] -> 'nava'
FORM[CASE=nom,NUM=pl,SEM=<formgoing>] -> 'rūpopagāḥ'
HELD[CASE=nom,NUM=pl] -> 'smṛtāḥ'
DIFFERENCE[CASE=nom,NUM=sg,SEM=<distinction>] -> 'tad-viśeṣaḥ'
WHY[FORM=tas,SEM=<\x.(By(x,karma) & By(x,fault) & By(x,faculty))>] -> 'karma-kleśa-indriya-viśeṣataḥ'
```

```nltk-dep
'kṛtvā' -> 'punaḥ' | 'trīn'
'trīn' -> 'trividhān'
'smṛtāḥ' -> 'kṛtvā' | 'rūpopagāḥ' | 'tad-viśeṣaḥ'
'rūpopagāḥ' -> 'nava'
'tad-viśeṣaḥ' -> 'punaḥ' | 'karma-kleśa-indriya-viśeṣataḥ'
```

## 5. Translation

### Literal Translation

> Again, having made the three threefold, nine who go to Form are reckoned.
> Their distinction in turn comes from distinctions in action, affliction and
> faculty.

### Bhāṣya-informed study translation

> Subdivide each of three groups into three and nine Form-going non-returners
> are reckoned. Differences in karma, active affliction and faculty account in
> turn for their differentiation.

## 6. Philosophical Translation

A count can be stable under a change in the way one distinguishes its members.
Vasubandhu gives both a division by the manner of completion and an alternative
by relative speed. The causal question still has to be asked.

## 7. Technical Vocabulary

**`Trīn trividhān / nava rūpopagāḥ` — three types made nine**

The Bhāṣya first reorganizes the preceding taxonomy. Three principal types are
each differentiated threefold:

```text
intermediate-state completion:
    rapid
    non-rapid
    delayed

post-rebirth completion:
    immediately after arising
    with renewed exertion
    without renewed exertion

upward-streamer:
    leaper
    half-leaper
    complete traverser
```

This yields nine Form Realm non-returners. The nine are refinements of
trajectories within one fruit, not nine additional fruits.

**`Karma` — temporal disposition of results**

The Bhāṣya distinguishes three forms of karma according to when their result is experienced:

```text
abhinirvṛtti-vedanīya-karman
    result connected with the relevant initial coming-to-be

upapadya-vedanīya-karman
    result experienced upon rebirth

aparaparyāya-vedanīya-karman
    result experienced in a later subsequent existence
```

These terms should remain in Sanskrit because forced modern equivalents can
obscure their technical scope. Their local function is clear: accumulated karma
temporally distributes the possible course of completion.

**`Kleśa-samudācāra` — manifestation of affliction**

The relevant **kleśa** is not merely an affliction possessed abstractly. The
Bhāṣya grades its **samudācāra**, active manifestation or occurrence, as mild,
medium, or strong. This remaining activity helps determine how quickly and by
what route completion occurs.

**`Indriya` — operative faculty**

**Indriya** is the strength of the operative faculty. The Bhāṣya orders it
inversely to afflictive manifestation:

| Afflictive manifestation | Faculty |
|---|---|
| mild | strong |
| medium | medium |
| strong | mild |

Faculty is therefore not an inert possession. It is the capacity by which the
continuum can enact and sustain its Path under the remaining conditions.

**`Karma-kleśendriya-viśeṣa` — three determining differences**

The three variables function together:

```text
temporal disposition of karma
    + degree of active kleśa
    + strength of indriya
    → determinate completion-trajectory
```

The prose pairs them in the stated order across the three base types:

| Base type | Karma result | Affliction | Faculty |
|---|---|---|---|
| Intermediate completer | At coming-to-be | Mild | Strong |
| After-arising completer | At rebirth | Medium | Medium |
| Upward-streamer | In a later existence | Strong | Mild |

For the first two triads, the Bhāṣya emphasizes differentiation by affliction
and faculty. For the three upward-streamers, the route-difference is tied
especially to karma bearing fruit in a later subsequent existence.

**`Nava-prakāra` — recurrence of the ninefold scale**

The conclusion returns to VAK 6.33: because afflictions and faculties admit
ninefold differentiation, nine non-returners can be distinguished. The same
formal morphology that graded removal now grades the remaining modes of
completion.

## 8. Logical Determination

The initial triad is ordered by intermediate completion, completion after
arising, and ascent. The valuation tests the inverse ordering of active
affliction and faculty across these three. Karma is a further distinction.

```nltk-sem
division : Tripled(groups)
count : Nine(formgoing)
ground : (By(distinction,karma) & By(distinction,fault) & By(distinction,faculty))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Tripled(groups) & Nine(formgoing) & (By(distinction,karma) & By(distinction,fault) & By(distinction,faculty)))
# THEORY inverse
# EXPECT inverse T
(Fault(intermediate,mild) & Faculty(intermediate,strong) & Fault(upward,strong) & Faculty(upward,mild))
# THEORY parallel
# EXPECT parallel F
(Fault(upward,strong) & Faculty(upward,strong))
```

```nltk-valuation
groups => groups
formgoing => formgoing
distinction => distinction
karma => karma
fault => fault
faculty => faculty
intermediate => intermediate
mild => mild
strong => strong
upward => upward
Tripled => {groups}
Nine => {formgoing}
By => {(distinction,karma),(distinction,fault),(distinction,faculty)}
Fault => {(intermediate,mild),(reborn,medium),(upward,strong)}
Faculty => {(intermediate,strong),(reborn,medium),(upward,mild)}
```

## 9. Interpretive Note

In 6.33 fault was set against opposing Path. Here the second scale is faculty.
The two inverse orders are comparable, but no identification of the scales
follows.

## 10. OWL++ Seed

```text
Class: NonReturnerType
Class: CompletionTrajectory
Class: KarmaDifference
Class: KlesaDifference
Class: IndriyaDifference
Class: TemporalResultDisposition
Class: AfflictiveManifestation
  SanskritLabel: kleśasamudācāra
Class: FacultyStrength
Class: ImmediateFormationResultKarma
  SanskritLabel: abhinirvṛttivedanīyakarman
Class: RebirthResultKarma
  SanskritLabel: upapadyavedanīyakarman
Class: LaterResultKarma
  SanskritLabel: aparaparyāyavedanīyakarman

ObjectProperty: differentiatedBy
ObjectProperty: temporallyDisposes
ObjectProperty: manifestsAs
ObjectProperty: hasFacultyStrength
ObjectProperty: inverselyVariesWith
ObjectProperty: generatesTrajectory
ObjectProperty: determinesType

NonReturnerType differentiatedBy KarmaDifference
NonReturnerType differentiatedBy KlesaDifference
NonReturnerType differentiatedBy IndriyaDifference
KarmaDifference temporallyDisposes TemporalResultDisposition
KlesaDifference manifestsAs AfflictiveManifestation
IndriyaDifference hasFacultyStrength FacultyStrength
FacultyStrength inverselyVariesWith AfflictiveManifestation
PathConfiguration generatesTrajectory CompletionTrajectory
CompletionTrajectory determinesType NonReturnerType

KārikāRule: Practitioner differentiation arises from differences in karma, kleśa, and indriya.
KārikāRule: Three form-going types each subdivided threefold yield nine.
BhāṣyaRule: Mild affliction correlates with strong faculty, and strong affliction with mild faculty.
BhāṣyaRule: The three principal non-returner types are each differentiated threefold.
```
