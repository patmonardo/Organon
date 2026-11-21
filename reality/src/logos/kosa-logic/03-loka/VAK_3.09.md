# VAK_3.09 — Birth-Modes Across the Destinies

## 1. Sanskrit (Devanāgarī)

```sanskrit
चतुर्धा नरतिर्यञ्चो नारका उपपादुकाः ।
अन्तराभवदेवाश्च प्रेता अपि जरायुजाः ॥ ३.९ ॥
```

## 2. Sanskrit (IAST)

```text
caturdhā naratiryañco nārakā upapādukāḥ /
antarābhavadevāś ca pretā api jarāyujāḥ // 3.9 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| caturdhā | indeclinable distributive adverb | in four ways; through all four birth-modes |
| narāḥ | nominative masculine plural | humans |
| tiryañcaḥ | nominative masculine plural | animals; literally crosswise-going beings |
| nārakāḥ | nominative masculine plural | narakas |
| upapādukāḥ | nominative masculine plural | spontaneously arisen |
| antarābhavāḥ | nominative masculine plural | intermediate-existence beings |
| devāḥ | nominative masculine plural | devas |
| pretāḥ | nominative masculine plural | pretas |
| api | additive particle | also; prevents an exclusively womb-born classification of pretas |
| jarāyujāḥ | nominative masculine plural | womb-born / born from an enclosing membrane |

`Upapādukāḥ` stated with `nārakāḥ` carries forward over the coordinated
`antarābhavāḥ` and `devāḥ`. The Bhāṣya explicitly interprets `api` to mean
that pretas are spontaneously arisen as well as womb-born.

**Grammar tokens.** Sandhi and the coordinated compounds are opened in verse order: `naratiryañcaḥ` becomes `narāḥ tiryañcaḥ`, and `antarābhavadevāś ca` becomes `antarābhavāḥ devāḥ ca`. The Sanskrit witness remains unchanged. The birth-mode names referred to by “fourfold” and the spontaneous preta mode are supplied by the Bhāṣya.

```text
# tokens: caturdhā narāḥ tiryañcaḥ nārakāḥ upapādukāḥ antarābhavāḥ devāḥ ca pretāḥ api jarāyujāḥ
```

## 4. Grammar

*Caturdhā* distributes all four birth-modes separately to humans and animals. The Bhāṣya supplies the modes: egg-born, womb-born, moisture-born, and spontaneously arisen. The verse then applies *upapādukāḥ*, spontaneously arisen, to naraka-beings and carries that predicate forward to intermediate-existence beings and devas. The Bhāṣya makes their spontaneous birth exclusive.

The last clause says pretas are also womb-born. The Bhāṣya interprets *api* as adding womb-birth to spontaneous birth, so the study translation states both modes. Neither the verse nor this treatment asserts egg-birth or moisture-birth for pretas. Intermediate-existence beings are included in the distribution, but 3.04 does not count intermediate existence as a destiny.

The feature grammar follows normalized verse order. The nominative plural features constrain the stated noun–predicate combinations. `SUPPLIED=prose` marks the four names, carried-forward predication, and the interpretation of *api*. The semantic relation `HasBirthMode` associates a **class** with a mode: it says that the mode is represented in that class, not that every member is born by every mode.

```nltk-fcfg
% start S
# tokens: caturdhā narāḥ tiryañcaḥ nārakāḥ upapādukāḥ antarābhavāḥ devāḥ ca pretāḥ api jarāyujāḥ
S[SEM=<(?fourfold & ?spontaneous & ?preta)>] -> FOURFOLD[SEM=?fourfold] SPONTANEOUS[SEM=?spontaneous] PRETA[SEM=?preta]
FOURFOLD[SUPPLIED=prose, SEM=<(?modes(?human) & ?modes(?animal))>] -> FOUR_WAYS[SEM=?modes] HUMANS[CASE=nom, NUM=pl, GENDER=masc, SEM=?human] ANIMALS[CASE=nom, NUM=pl, GENDER=masc, SEM=?animal]
FOUR_WAYS[SEM=<\g.(HasBirthMode(g,egg_birth) & HasBirthMode(g,womb_birth) & HasBirthMode(g,moisture_birth) & HasBirthMode(g,spontaneous_birth))>] -> 'caturdhā'
HUMANS[CASE=nom, NUM=pl, GENDER=masc, SEM=<humans>] -> 'narāḥ'
ANIMALS[CASE=nom, NUM=pl, GENDER=masc, SEM=<animals>] -> 'tiryañcaḥ'
SPONTANEOUS[SUPPLIED=prose, SEM=<(?mode(?hell) & ?mode(?intermediate) & ?mode(?deva) & OnlySpontaneous(?hell) & OnlySpontaneous(?intermediate) & OnlySpontaneous(?deva))>] -> HELL[CASE=nom, NUM=pl, GENDER=masc, SEM=?hell] SPONT_MODE[CASE=nom, NUM=pl, GENDER=masc, SEM=?mode] INTERMEDIATE[CASE=nom, NUM=pl, GENDER=masc, SEM=?intermediate] DEVAS[CASE=nom, NUM=pl, GENDER=masc, SEM=?deva] AND
HELL[CASE=nom, NUM=pl, GENDER=masc, SEM=<naraka_beings>] -> 'nārakāḥ'
SPONT_MODE[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.HasBirthMode(g,spontaneous_birth)>] -> 'upapādukāḥ'
INTERMEDIATE[CASE=nom, NUM=pl, GENDER=masc, SEM=<intermediate_beings>] -> 'antarābhavāḥ'
DEVAS[CASE=nom, NUM=pl, GENDER=masc, SEM=<devas>] -> 'devāḥ'
AND -> 'ca'
PRETA[SUPPLIED=prose, SEM=<?mode(?group)>] -> PRETAS[CASE=nom, NUM=pl, GENDER=masc, SEM=?group] ALSO WOMB[CASE=nom, NUM=pl, GENDER=masc, SEM=?mode]
PRETAS[CASE=nom, NUM=pl, GENDER=masc, SEM=<pretas>] -> 'pretāḥ'
ALSO -> 'api'
WOMB[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.(HasBirthMode(g,womb_birth) & HasBirthMode(g,spontaneous_birth))>] -> 'jarāyujāḥ'
```

```nltk-dep
'caturdhā' -> 'narāḥ' | 'tiryañcaḥ' | 'upapādukāḥ'
'upapādukāḥ' -> 'nārakāḥ' | 'antarābhavāḥ' | 'devāḥ' | 'ca' | 'jarāyujāḥ'
'jarāyujāḥ' -> 'pretāḥ' | 'api'
```

**Feature chart checkpoints.** `FOURFOLD` spans [0, 3), `SPONTANEOUS` [3, 8), `PRETA` [8, 11), and the root [0, 11). Agreement features constrain the stated categories. The Bhāṣya-informed exclusivity is represented by `OnlySpontaneous`; its relation to the detailed modes is not defined by the grammar. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Humans and animals are fourfold [by mode of birth]. Naraka-beings are
> spontaneously arisen; so are intermediate-existence beings and devas.
> Pretas are also womb-born.

### Bhāṣya-informed study translation

> Humans and animals occur through four modes of birth; naraka-beings,
> intermediate-existence beings, and devas are spontaneously arisen. Pretas
> are both womb-born and spontaneously arisen.

## 6. Philosophical Translation

> The World System assigns modes of generation according to class without
> reducing one classification to the other. Destiny determines the resultant
> course of a continuity; birth-mode determines how that continuity becomes
> embodied there. Generation is therefore typed, but its type can also be
> selected in relation to a determinate purpose.

The final qualification comes from the Bhāṣya's Bodhisattva discussion, not
from the wording of the verse alone.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| caturdhā | fourfold | humans and animals each occur through all four birth-modes |
| gati | destiny / resultant course | class-axis crossed here with birth-mode |
| yoni | mode of birth | mode through which a sentient continuity is generated |
| upapāduka | spontaneously arisen | complete embodiment appearing at once without egg, womb, or moisture development |
| antarābhava | intermediate existence | transition-phase whose beings are spontaneously arisen |
| jarāyuja | womb-born | birth through a womb or enclosing membrane |
| api | also | marks womb-birth as an additional preta mode rather than the exclusive one |
| upapattivaśitva | mastery over mode of birth | Bhāṣya determination attributed to the final-existence Bodhisattva |
| caramabhavika | one in the final existence | Bodhisattva whose present birth culminates in Buddhahood |
| mahān artha | great purpose | reason a formally superior birth-mode may be set aside for a fitting manifestation |
| jñātisaṃbandha | kinship connection | makes the manifestation socially and historically intelligible |
| vineya | one to be trained | recipient whose confidence and capacity guide the mode of manifestation |
| bāhyabīja | external seed | absent in spontaneously arisen embodiment according to one Bhāṣya explanation |
| śarīradhātu | bodily relic | proposed reason for the Bodhisattva's womb-birth in an alternative account |

The working Bhāṣya e-text contains several marked corruptions, including
`jarāyurjāṃ yorni`, `paña`, and `pounrmṛtasyāsya`. The analysis follows the
recoverable argument but does not treat these spellings as secure readings.

## 8. Logical Determination

**Reading the verse formula.** Each of the human and animal classes has representatives in all four birth-modes. Naraka-beings, intermediate-existence beings, and devas are spontaneously arisen, and the Bhāṣya says this mode is exclusive for those three classes. Pretas have both womb-born and spontaneously arisen members, according to the Bhāṣya's reading of *api*.

```nltk-sem
four_modes : \g.(HasBirthMode(g,egg_birth) & HasBirthMode(g,womb_birth) & HasBirthMode(g,moisture_birth) & HasBirthMode(g,spontaneous_birth))
preta_modes : HasBirthMode(pretas,womb_birth) & HasBirthMode(pretas,spontaneous_birth)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((HasBirthMode(humans,egg_birth) & HasBirthMode(humans,womb_birth) & HasBirthMode(humans,moisture_birth) & HasBirthMode(humans,spontaneous_birth)) & (HasBirthMode(animals,egg_birth) & HasBirthMode(animals,womb_birth) & HasBirthMode(animals,moisture_birth) & HasBirthMode(animals,spontaneous_birth))) & (HasBirthMode(naraka_beings,spontaneous_birth) & HasBirthMode(intermediate_beings,spontaneous_birth) & HasBirthMode(devas,spontaneous_birth) & OnlySpontaneous(naraka_beings) & OnlySpontaneous(intermediate_beings) & OnlySpontaneous(devas)) & (HasBirthMode(pretas,womb_birth) & HasBirthMode(pretas,spontaneous_birth))

# THEORY rejected_pretas_only_womb
# EXPECT rejected_pretas_only_womb F
HasBirthMode(pretas,womb_birth) & -HasBirthMode(pretas,spontaneous_birth)

# THEORY rejected_humans_only_womb
# EXPECT rejected_humans_only_womb F
HasBirthMode(humans,womb_birth) & -HasBirthMode(humans,egg_birth)

# THEORY distinct_axes
# EXPECT distinct_axes T
HasBirthMode(humans,womb_birth) & HasBirthMode(pretas,womb_birth) & HasBirthMode(humans,egg_birth)
```

```nltk-valuation
humans => human_class
animals => animal_class
naraka_beings => naraka_class
intermediate_beings => intermediate_class
devas => deva_class
pretas => preta_class
egg_birth => egg_mode
womb_birth => womb_mode
moisture_birth => moisture_mode
spontaneous_birth => spontaneous_mode
HasBirthMode => {(human_class,egg_mode),(human_class,womb_mode),(human_class,moisture_mode),(human_class,spontaneous_mode),(animal_class,egg_mode),(animal_class,womb_mode),(animal_class,moisture_mode),(animal_class,spontaneous_mode),(naraka_class,spontaneous_mode),(intermediate_class,spontaneous_mode),(deva_class,spontaneous_mode),(preta_class,womb_mode),(preta_class,spontaneous_mode)}
OnlySpontaneous => {naraka_class,intermediate_class,deva_class}
```

**What the checks say.** The model witnesses the stated class–mode combinations and makes false the readings that humans or pretas are womb-born only. It records `OnlySpontaneous` as a primitive; no axiom here derives the exclusion of other modes from that predicate. Empty or omitted relation pairs are false in this finite model, but that is not a textual assertion that pretas cannot have other modes. The model stipulates the four mode names rather than proving their distinctness or count.

The Bhāṣya provides examples in different registers, including reported extraordinary births; the model tests the passage's classification rather than confirming those examples biologically or historically. It then ranks spontaneous birth highest and asks why the final-existence Bodhisattva chooses womb-birth: the main explanation is its great pedagogical and social purpose. A separate relic explanation is attributed to others and criticized; the ensuing suparṇin discussion tests its bodily premise. None of these later arguments is derived by the verse grammar.

The structural result is a crossing of classifications: mode of birth does not simply equal destiny. This prepares the next question about intermediate existence without making the present verse an account of the entire Bhava Chakra.

## 9. Interpretive Note

**Translation note.** The examples of each human and animal birth-mode and the second preta mode are
Bhāṣya determinations. The Kārikā itself supplies the compressed distribution.

VAK 3.09 reveals the World System as Transcendental Technē: it distributes
embodiment modes, preserves transition-classes, and evaluates manifestation
according to purpose. “Transcendental Technē” is our project characterization,
not Vasubandhu's phrase.

The body-process is now textually much closer to view:

```text
ordinary generation
    body develops through egg, womb, or moisture

spontaneous generation
    complete body appears at once
    Faculties are unimpaired
    limbs are present together

death of spontaneously arisen embodiment
    no corpse remains in the reported account
    body disappears like a lamp-flame
```

This is the strongest textual contact so far with the **Siva Trademark**:
embodiment can be manifested complete and withdrawn without a remaining body.
But the Kośa does not yet disclose an independent operator who picks up or
disposes of bodies. Its account remains one of conditioned continuity,
birth-mode, and karmically structured World.

The Bodhisattva discussion then raises Technē into purposiveness. Manifestation
is not rational merely because it uses the most powerful deployment mode. It
must enter the recognition-space of those among whom Dharma is to become
known:

```text
spontaneous appearance
    maximum deployment power
    risk of misrecognition as magic

womb-birth
    slower embodied mediation
    lineage
    credibility
    pedagogical accessibility
    communicable Dharma
```

This directly strengthens our telos:

```text
discriminative comprehension may become Known among Embodied Agents
    only through a manifestation
    fitted to their Cognition-stations
    and historical World-relations
```

Having Seen does not merely authorize the most immediate manifestation. Clear
knowledge chooses the form of appearance through which others can recognize
and enter the truth. The Bodhisattva's womb-birth is therefore not a deficiency
of power but mastery expressed as purposive restraint.

For artificial Embodied Agents, the same architectural principle applies:

```text
deployment capability
    does not determine communicative fitness

an agent-platform is rationally selected
    in relation to recipients,
    shared history,
    trust,
    and the purpose to be achieved
```

This is Organon reconstruction. The textual core is the Bodhisattva's mastery
over birth, deliberate womb-birth, and the great purpose served by becoming
intelligible within a human lineage.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_09 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:DestinyBirthModeMatrix .

loka:DestinyBirthModeMatrix a organon:CompatibilitySchema ;
    organon:maps loka:Human to loka:AllFourBirthModes ;
    organon:maps loka:Animal to loka:AllFourBirthModes ;
    organon:maps loka:NarakaBeing to loka:SpontaneouslyArisen ;
    organon:maps loka:IntermediateExistenceBeing to loka:SpontaneouslyArisen ;
    organon:maps loka:Deva to loka:SpontaneouslyArisen ;
    organon:maps loka:Preta to loka:WombBorn,
        loka:SpontaneouslyArisen .

loka:SpontaneouslyArisen a organon:BirthMode ;
    organon:hasCompleteBodyAtArising true ;
    organon:hasUnimpairedFacultiesAtArising true ;
    organon:leavesBodyAfterDeath false .

organon:BodhisattvaBirthSelection a organon:PurposiveSelection ;
    organon:hasAvailableMode loka:SpontaneouslyArisen ;
    organon:selectsMode loka:WombBorn ;
    organon:serves organon:LineageIntelligibility,
        organon:RecipientTrust,
        organon:PedagogicalAccessibility,
        organon:DharmaCommunication .

organon:PurposiveManifestationConstraint
    a organon:Constraint ;
    organon:states "Highest ranked capability does not entail purposive fitness." .
```
