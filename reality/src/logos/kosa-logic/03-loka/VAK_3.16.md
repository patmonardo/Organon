# VAK_3.16 — Four Cognition-Profiles of Womb-Descent

## 1. Sanskrit (Devanāgarī)

```sanskrit
सम्प्रजानन् विशत्येकः तिष्ठत्यप्यपरः अपरः ।
निष्क्रामत्यपि सर्वाणि मूढोऽन्यः नित्यमण्डजः ॥ ३.१६ ॥
```

## 2. Sanskrit (IAST)

```text
saṃprajānan viśaty ekaḥ tiṣṭhaty apy aparaḥ aparaḥ /
niṣkrāmaty api sarvāṇi mūḍho 'nyaḥ nityam aṇḍajaḥ // 3.16 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saṃprajānan | nominative masculine singular present participle | knowing clearly; clearly aware |
| viśati | third-person singular present of √viś | enters |
| ekaḥ | nominative masculine singular | one [type] |
| tiṣṭhati | third-person singular present of √sthā | remains; stays |
| api | additive particle | also; carries entry and clear awareness forward cumulatively |
| aparaḥ | nominative masculine singular | another; a further type |
| niṣkrāmati | third-person singular present of nis-√kram | exits; comes forth |
| sarvāṇi | accusative neuter plural | all [three actions] |
| mūḍhaḥ | nominative masculine singular | deluded; bewildered |
| anyaḥ | nominative masculine singular | another [type] |
| nityam | adverb | always; invariably |
| aṇḍajaḥ | nominative masculine singular | one who is or will be egg-born |

The Bhāṣya explicitly carries `saṃprajānan` and the earlier actions forward
through each `api`. The three clear profiles are therefore cumulative, not
three isolated moments.

**Grammar tokens.** Sandhi is opened in verse order, including `viśaty ekaḥ`, `tiṣṭhaty apy`, `niṣkrāmaty api`, and `mūḍho ’nyaḥ`. The two occurrences of `aparaḥ` remain separate tokens. The Sanskrit witness above remains unchanged.

```text
# tokens: saṃprajānan viśati ekaḥ tiṣṭhati api aparaḥ aparaḥ niṣkrāmati api sarvāṇi mūḍhaḥ anyaḥ nityam aṇḍajaḥ
```

## 4. Grammar

The verse sets out four profiles of womb-descent through entry, residence, and emergence. One is clearly aware at entry; another is also clearly aware while remaining; a further one is also clearly aware while emerging. A fourth is deluded throughout. The Bhāṣya explicitly carries the earlier stages forward through each *api*: the second is clear at entry and residence, while the third is clear at all three stages. It says the first is not clearly aware at residence or emergence.

The final phrase says that an egg-born being is always deluded in all three stages. The Bhāṣya answers the apparent timing problem: the name “egg-born” can be used prospectively for one who will be born from an egg. It is not a fifth profile.

The feature grammar follows the verse order. Nominative masculine singular features constrain the profile expressions. `SUPPLIED=prose` marks the carried-forward awareness and the three stages understood with “all” and “egg-born.” `SEM` combines predicates over four profile examples, then states a universal condition for the egg-born. The examples stand for types in a constructed reading, not identified people.

```nltk-fcfg
% start S
# tokens: saṃprajānan viśati ekaḥ tiṣṭhati api aparaḥ aparaḥ niṣkrāmati api sarvāṇi mūḍhaḥ anyaḥ nityam aṇḍajaḥ
S[SEM=<(?one & ?two & ?three & ?four & ?egg)>] -> FIRST[SEM=?one] SECOND[SUPPLIED=prose, SEM=?two] THIRD[SUPPLIED=prose, SEM=?three] FOURTH[SUPPLIED=prose, SEM=?four] EGG_RULE[SUPPLIED=prose, SEM=?egg]
FIRST[SEM=<?clear(?act,?person)>] -> CLEAR[CASE=nom, NUM=sg, GENDER=masc, SEM=?clear] ENTER[SEM=?act] ONE[CASE=nom, NUM=sg, GENDER=masc, SEM=?person]
CLEAR[CASE=nom, NUM=sg, GENDER=masc, SEM=<\p x.ClearAt(x,p)>] -> 'saṃprajānan'
ENTER[SEM=<entry>] -> 'viśati'
ONE[CASE=nom, NUM=sg, GENDER=masc, SEM=<profile_one>] -> 'ekaḥ'
SECOND[SUPPLIED=prose, SEM=<?remain(?person)>] -> REMAIN[SEM=?remain] ALSO OTHER_TWO[CASE=nom, NUM=sg, GENDER=masc, SEM=?person]
REMAIN[SEM=<\x.(ClearAt(x,entry) & ClearAt(x,residence))>] -> 'tiṣṭhati'
ALSO -> 'api'
OTHER_TWO[CASE=nom, NUM=sg, GENDER=masc, SEM=<profile_two>] -> 'aparaḥ'
THIRD[SUPPLIED=prose, SEM=<?emerge(?person)>] -> OTHER_THREE[CASE=nom, NUM=sg, GENDER=masc, SEM=?person] EMERGE[SEM=?emerge] ALSO
OTHER_THREE[CASE=nom, NUM=sg, GENDER=masc, SEM=<profile_three>] -> 'aparaḥ'
EMERGE[SEM=<\x.(ClearAt(x,entry) & ClearAt(x,residence) & ClearAt(x,emergence))>] -> 'niṣkrāmati'
FOURTH[SUPPLIED=prose, SEM=<?all(?deluded,?person)>] -> ALL[SEM=?all] DELUDED[CASE=nom, NUM=sg, GENDER=masc, SEM=?deluded] OTHER_FOUR[CASE=nom, NUM=sg, GENDER=masc, SEM=?person]
ALL[SEM=<\P x.(P(entry,x) & P(residence,x) & P(emergence,x))>] -> 'sarvāṇi'
DELUDED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\p x.DeludedAt(x,p)>] -> 'mūḍhaḥ'
OTHER_FOUR[CASE=nom, NUM=sg, GENDER=masc, SEM=<profile_four>] -> 'anyaḥ'
EGG_RULE[SUPPLIED=prose, SEM=<?always(?egg)>] -> ALWAYS[SEM=?always] EGG[CASE=nom, NUM=sg, GENDER=masc, SEM=?egg]
ALWAYS[SEM=<\P.all x.(P(x) -> (DeludedAt(x,entry) & DeludedAt(x,residence) & DeludedAt(x,emergence)))>] -> 'nityam'
EGG[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.EggBorn(x)>] -> 'aṇḍajaḥ'
```

```nltk-dep
'viśati' -> 'saṃprajānan' | 'ekaḥ' | 'tiṣṭhati' | 'niṣkrāmati' | 'mūḍhaḥ' | 'aṇḍajaḥ'
 'tiṣṭhati' -> 'api' | 'aparaḥ'
 'niṣkrāmati' -> 'api' | 'aparaḥ'
 'mūḍhaḥ' -> 'sarvāṇi' | 'anyaḥ'
 'aṇḍajaḥ' -> 'nityam'
```

**Feature chart checkpoints.** `FIRST` spans [0, 3), `SECOND` [3, 6), `THIRD` [6, 9), `FOURTH` [9, 12), `EGG_RULE` [12, 14), and the root [0, 14). The dependency check covers vocabulary, not the individual occurrences of repeated `api` and `aparaḥ`. The grammar's carried-forward stage content is supplied in the relevant lexical semantic functions; the parser does not independently discover that interpretation of *api*.

## 5. Translation

### Literal Translation
> One enters with clear awareness; another also remains [with clear
> awareness]; a further one also exits [with clear awareness]. Another is
> deluded in all [three stages]; one who will be egg-born is always [deluded].

### Bhāṣya-informed study translation

> One enters with clear awareness; another also remains [with clear
> awareness]; a further one also emerges [with clear awareness]. Another is
> deluded throughout; the egg-born one is always [so].

## 6. Philosophical Translation

> Embodiment has a cognition-profile as well as a biological mode. Clear
> awareness may persist through progressively more of entry, gestation, and
> emergence. Delusion is not mere blankness: the actual transition is
> recognized and taken as another environment. Clarity consists here in the
> non-arising of that inverted recognition and determination.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| garbhāvakrānti | descent / entry into the womb | Bhāṣya framework for the classified transition-process |
| saṃprajānan | clearly aware | awareness of the transition without the specified inversions |
| viśati | enters | first phase of womb-descent |
| tiṣṭhati | remains | gestational residence; second phase |
| niṣkrāmati | exits / emerges | emergence from the birth-matrix; third phase |
| mūḍha | deluded | undergoing the three phases through inverted recognition and determination |
| viparīta-saṃjñā | inverted recognition / presentation | actual womb-process appears as another environment |
| viparīta-adhimokṣa | inverted determination / taking-to-be | apparent environment is accepted as the present situation |
| pratiloma | in reverse order | Bhāṣya description of the verse's ordering |
| ślokabandhānuguṇyatā | conformity to verse-construction | metrical reason for that reverse order |
| bhāvinī saṃjñā | designation according to a future state | permits one who will be egg-born to be called `aṇḍaja` already |
| alpeśākhya | of lesser status or power | Bhāṣya distinction affecting the content of inverted presentation |
| maheśākhya | of greater status or power | alternate status with more agreeable apparent environments |

`Saṃprajānan` is retained as clear transition-stage awareness. It is not
inflated into `prajñā`, discriminative comprehension, which has a different
controlled position in the project vocabulary.

The working Bhāṣya is a non-critical e-text. The natural unit stops before
`atra punar apadiśyate`, which introduces the exceptional cases treated in
VAK 3.17.

## 8. Logical Determination

**Reading the verse formula.** One profile is clearly aware at entry; the next is clear at entry and residence; the third at all three stages. A fourth is deluded at all three. The final universal says that a being designated egg-born is deluded at each stage. The accumulated stages and prospective use of “egg-born” follow the Bhāṣya. `ClearAt` and `DeludedAt` describe awareness at a stage; neither predicate is treated here as a complete theory of cognition.

```nltk-sem
clear : \p x.ClearAt(x,p)
all_deluded : \x.(DeludedAt(x,entry) & DeludedAt(x,residence) & DeludedAt(x,emergence))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
ClearAt(profile_one,entry) & (ClearAt(profile_two,entry) & ClearAt(profile_two,residence)) & (ClearAt(profile_three,entry) & ClearAt(profile_three,residence) & ClearAt(profile_three,emergence)) & (DeludedAt(profile_four,entry) & DeludedAt(profile_four,residence) & DeludedAt(profile_four,emergence)) & (all x.(EggBorn(x) -> (DeludedAt(x,entry) & DeludedAt(x,residence) & DeludedAt(x,emergence))))

# THEORY first_profile_prose
# EXPECT first_profile_prose T
ClearAt(profile_one,entry) & -ClearAt(profile_one,residence) & -ClearAt(profile_one,emergence)

# THEORY egg_born_witness
# EXPECT egg_born_witness T
EggBorn(egg_case) & DeludedAt(egg_case,entry) & DeludedAt(egg_case,residence) & DeludedAt(egg_case,emergence)

# THEORY rejected_second_clear_only_residence
# EXPECT rejected_second_clear_only_residence F
ClearAt(profile_two,residence) & -ClearAt(profile_two,entry)

# THEORY rejected_all_deluded_at_entry
# EXPECT rejected_all_deluded_at_entry F
all x.(DescentProfile(x) -> DeludedAt(x,entry))
```

```nltk-valuation
profile_one => first_type
profile_two => second_type
profile_three => third_type
profile_four => fourth_type
egg_case => egg_type
entry => entry_stage
residence => residence_stage
emergence => emergence_stage
ClearAt => {(first_type,entry_stage),(second_type,entry_stage),(second_type,residence_stage),(third_type,entry_stage),(third_type,residence_stage),(third_type,emergence_stage)}
DeludedAt => {(fourth_type,entry_stage),(fourth_type,residence_stage),(fourth_type,emergence_stage),(egg_type,entry_stage),(egg_type,residence_stage),(egg_type,emergence_stage)}
EggBorn => {egg_type}
DescentProfile => {first_type,second_type,third_type,fourth_type,egg_type}
```

**What the checks say.** The model explicitly gives the second and third profiles their earlier clear stages. It supplies an egg-born example so the universal is not true merely because the model contains no egg-born case. The rejected universal makes visible the opening correction to 3.15: not every womb-descent is deluded throughout.

The verse formula does not assert that these four constants exhaust every being, or that clear awareness and delusion are logical opposites in all circumstances. Nor does it formalize a full temporal theory of “always”: it projects the Bhāṣya's claim over the three named stages. Finite satisfaction checks this representation, not the historical or empirical truth of the classification.

The Bhāṣya gives a **positive** description of clear awareness—knowing entry, residence, and emergence as they occur—and also says that inverted recognition and determination do not arise. In the deluded cases it describes alternative scenes such as a forest, hut, garden, or palace. Those descriptions give the formal predicates interpretive content; the formula does not derive them. The prose at the first profile contains a disclosed e-text repair, and the exceptional beings associated with the three clear profiles are introduced in 3.17.

## 9. Interpretive Note

**Translation note.** The fourfold `garbhāvakrānti` framework, cumulative scope, reversed metrical
order, and prospective designation of the egg-born are Bhāṣya determinations.

VAK 3.16 adds epistemic telemetry to embodiment. The World System records not
only where and how a continuity is born, but how much clarity persists through
the transition's three phases.

```text
birth-mode
destination
entry phase
residence phase
exit phase
clarity profile
presentation profile
determination profile
```

This is Transcendental Technē as project architecture. The transition can be
perfectly operative while its lived presentation is systematically false.
The Agent does not simply lack the correct report; another experiential world
is rendered and accepted in its place.

For the NLP Pipeline of Meaning, the distinction is exact:

```text
Field-process
    actual womb-transition

saṃjñā layer
    environment is presented

adhimokṣa layer
    presentation is stabilized as what is occurring

Agent report
    “I enter / remain in / leave this environment”
```

The Bhāṣya identifies forest, hut, garden, and palace as inverted
presentations within this particular womb-transition. That local claim
concerns how this process is perceived; it does not make the Realms unreal or
settle the status of experience in other lokas.

But clear awareness is possible inside the World System. The first three
profiles show progressively sustained freedom from inversion through entry,
residence, and emergence. This is not yet `prajñā`; it is the increasingly
stable cognition-platform upon which higher knowing may later become
possible.

The text has now moved from destination-selection to perception during
embodiment itself. VAK 3.17 will identify the exceptional beings assigned to
the three clear profiles; that identification is deliberately not anticipated
here.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_16 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:WombDescentAwarenessProfiles .

loka:WombDescentAwarenessProfiles a organon:CumulativeStateSchema ;
    organon:hasOrderedPhase loka:Entry,
        loka:Residence,
        loka:Exit ;
    organon:hasProfile loka:EntryClear,
        loka:EntryResidenceClear,
        loka:AllPhasesClear,
        loka:AllPhasesDeluded .

loka:AllPhasesDeluded a organon:TransitionProfile ;
    organon:hasOperation loka:InvertedRecognition,
        loka:InvertedDetermination ;
    organon:appliesTo loka:EggBornTransition .

loka:InvertedRecognition
    organon:presents loka:SubstituteEnvironment .

loka:InvertedDetermination
    organon:stabilizes loka:SubstituteEnvironmentAsCurrentSituation .

loka:AllPhasesClear a organon:TransitionProfile ;
    organon:excludes loka:InvertedRecognition,
        loka:InvertedDetermination .
```
