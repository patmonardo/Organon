# VAK_3.08 — Cognition, Field, Inclusion, and Birth

## 1. Sanskrit (Devanāgarī)

```sanskrit
विज्ञानं न स्थितिः प्रोक्तं चतुष्कोटि तु संग्रहे ।
चतस्रो योनयस्तत्र सत्त्वानामण्डजादयः ॥ ३.८ ॥
```

## 2. Sanskrit (IAST)

```text
vijñānaṃ na sthitiḥ proktaṃ catuṣkoṭi tu saṃgrahe /
catasro yonayas tatra sattvānām aṇḍajādayaḥ // 3.8 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| vijñānam | nominative neuter singular | Cognition; here the `vijñāna-skandha` |
| na | negation | not |
| sthitiḥ | nominative feminine singular | standing, establishment, station |
| proktam | nominative neuter singular past passive participle of `pra-√vac` | declared, taught |
| catuṣ-koṭi | compound | four-cornered / fourfold relational analysis |
| tu | contrastive particle | but, however |
| saṃgrahe | locative singular of `saṃgraha` | when inclusion or containment is examined |
| catasraḥ | nominative feminine plural numeral | four, agreeing with `yonayaḥ` |
| yonayaḥ | nominative feminine plural | modes or sources of birth |
| tatra | locative adverb | there, within the three-Realm World System |
| sattvānām | genitive plural | of beings / sentient continuities |
| aṇḍajādayaḥ | nominative feminine plural compound | beginning with the egg-born mode |

The Bhāṣya uses `catuṣkoṭi` to test inclusion in the seven cosmological
Cognition-stations and the four Base-stations. Take each in turn, then
ask what belongs to both and what belongs to neither.

**Grammar tokens.** Sandhi is opened in verse order; compounds remain single tokens. `yonayas tatra` is normalized as `yonayaḥ tatra`. The Sanskrit witness remains unchanged. The fourfold scope of the first negation and the reference of “there” to the three Realms are supplied by the Bhāṣya.

```text
# tokens: vijñānam na sthitiḥ proktam catuṣ-koṭi tu saṃgrahe catasraḥ yonayaḥ tatra sattvānām aṇḍaja-ādayaḥ
```

## 4. Grammar

The first clause says that Cognition is not declared a station. The preceding argument and the Bhāṣya restrict this negation to the **four separately considered Base-supports**; Cognition is included among the Bases in the sevenfold account. The particle *tu* introduces the question of inclusion, for which the verse states a four-cornered analysis.

The second half returns to the three-Realm world: there are four birth-modes of beings, beginning with egg-birth. The Bhāṣya supplies their remaining names: womb-born, moisture-born, and spontaneously arisen. The historical classification is presented as the text's account of generation.

The feature grammar preserves verse order. The feminine plural features connect the number four and *yonayaḥ*. `SUPPLIED=prose` marks the fourfold scope, the inclusion relation, and the reference of “there” as Bhāṣya-informed. The `SEM` values compose the selected claims. `FourCorners` and `FourBirthModes` record the verse's counts; §8 states the actual four inclusion combinations separately.

```nltk-fcfg
% start S
# tokens: vijñānam na sthitiḥ proktam catuṣ-koṭi tu saṃgrahe catasraḥ yonayaḥ tatra sattvānām aṇḍaja-ādayaḥ
S[SEM=<(?notstation & ?inclusion & ?birth)>] -> EXCLUSION[SEM=?notstation] INCLUSION[SEM=?inclusion] BIRTH[SEM=?birth]
EXCLUSION[SUPPLIED=prose, SEM=<?neg(?subject)>] -> COGNITION[CASE=nom, NUM=sg, GENDER=neut, SEM=?subject] NEGATION STATION[CASE=nom, NUM=sg, GENDER=fem, SEM=?neg] DECLARED[CASE=nom, NUM=sg, GENDER=neut]
COGNITION[CASE=nom, NUM=sg, GENDER=neut, SEM=<cognition_base>] -> 'vijñānam'
NEGATION -> 'na'
STATION[CASE=nom, NUM=sg, GENDER=fem, SEM=<\x.-FourfoldSupport(x)>] -> 'sthitiḥ'
DECLARED[CASE=nom, NUM=sg, GENDER=neut] -> 'proktam'
INCLUSION[SUPPLIED=prose, SEM=<?corners(?relation)>] -> CORNERS[SEM=?corners] CONTRAST INCLUSION_NOUN[CASE=loc, SEM=?relation]
CORNERS[SEM=<\r.FourCorners(r)>] -> 'catuṣ-koṭi'
CONTRAST -> 'tu'
INCLUSION_NOUN[CASE=loc, SEM=<seven_four_inclusion>] -> 'saṃgrahe'
BIRTH[SUPPLIED=prose, SEM=<(?four(?modes) & ?located(?modes) & ?beings(?modes) & ?begin(?modes))>] -> FOUR[CASE=nom, NUM=pl, GENDER=fem, SEM=?four] YONI[CASE=nom, NUM=pl, GENDER=fem, SEM=?modes] THERE[SEM=?located] BEINGS[CASE=gen, NUM=pl, SEM=?beings] FIRST[CASE=nom, NUM=pl, GENDER=fem, SEM=?begin]
FOUR[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.FourBirthModes(g)>] -> 'catasraḥ'
YONI[CASE=nom, NUM=pl, GENDER=fem, SEM=<birth_modes>] -> 'yonayaḥ'
THERE[SEM=<\g.InThreeRealms(g)>] -> 'tatra'
BEINGS[CASE=gen, NUM=pl, SEM=<\g.BirthModesOfBeings(g)>] -> 'sattvānām'
FIRST[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.BeginsWithEggBirth(g)>] -> 'aṇḍaja-ādayaḥ'
```

```nltk-dep
'vijñānam' -> 'na' | 'sthitiḥ' | 'proktam' | 'catuṣ-koṭi'
'catuṣ-koṭi' -> 'tu' | 'saṃgrahe' | 'yonayaḥ'
'yonayaḥ' -> 'catasraḥ' | 'tatra' | 'sattvānām' | 'aṇḍaja-ādayaḥ'
```

**Feature chart checkpoints.** `EXCLUSION` spans [0, 4), `INCLUSION` [4, 7), `BIRTH` [7, 12), and the root [0, 12). The feminine plural number and birth noun agree in the stated grammar. The dependency block records a proposed analysis and token coverage, not a second semantic derivation. The grammatical projection encodes the verse's count predicates and the contextually restricted exclusion; it does not by itself recover the four corners or enumerate the birth-modes.

## 5. Translation

### Literal Translation
> Cognition is not declared to be a station [among the four]; but when inclusion
> is examined, the relation is four-cornered. Within that
> [three-Realm world], beings have four modes of birth, beginning with
> egg-birth.

### Bhāṣya-informed study translation

> Cognition is not declared a station [among the four]; but when inclusion
> is examined, [the relation has] four alternatives. Within the three Realms,
> beings have four modes of birth, beginning with egg-birth.

## 6. Philosophical Translation

> Cognition cannot provide its own footing. It is established
> through a field of coexisting Base-relations and therefore cannot count
> as its own station. Once the exact overlap of cognition and field has been
> determined, the World System passes from standing to generation: sentient
> continuities arise through four determinate modes of birth.

The verse thus joins two platform questions:

```text
How can vijñāna stand?
    through a field not identical with itself

How does a sentient continuity enter World?
    through a determinate mode of birth
```

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| vijñāna | Cognition | seed relative to the coexisting Bases that function as its field |
| sthiti | standing / establishment / station | supporting establishment; cognition is not its own station |
| kṣetra | field | Bhāṣya term for the four coexisting Bases as stations of cognition |
| bīja | seed | Bhāṣya term for `vijñāna` together with appropriation relative to its field |
| sopādāna vijñāna | Cognition together with appropriation | the seed-side of the Bhāṣya's field-and-seed relation |
| sahavartin | coexisting | dharmas concurrently related to cognition and suited to serve as its field |
| saṃgraha | inclusion / classificatory containment | extensional relation between the seven and four station-systems |
| catuṣkoṭi | four-corner analysis | four combinations of inclusion and non-inclusion; not a dialectical tetralemma here |
| yoni | mode of birth | `jāti`, a kind of birth, grouped through similarity of generation |
| prasavasāmya | similarity of generation | Bhāṣya criterion for membership in one birth-mode |
| aṇḍaja | egg-born | arising from an egg |
| jarāyuja | womb-born | arising from a womb or enclosing membrane |
| saṃsvedaja | moisture-born | arising from moisture according to the inherited classification |
| upapāduka | spontaneously arisen | arising at once complete, with unimpaired Faculties and all major and minor limbs |

`Yoni` should not be restricted to “womb,” because only one of its four modes
is womb-birth. It classifies the manner in which a sentient continuity arises.

The Bhāṣya includes devas, naraka-beings, and intermediate-existence beings
among the spontaneously arisen. Their bodies and Faculties appear complete at
once rather than developing through egg, womb, or moisture.

The working Bhāṣya e-text has two marked source problems in this enumeration:
`jarāyujā yoiḥ` is contextually read as `jarāyujā yoniḥ`, and the source flags
`upapadane` for possible correction to `upapādane`. Neither is silently treated
as a secure critical-edition reading.

## 8. Logical Determination

**Reading the verse formula.** Cognition is not one of the four separately considered supports. The inclusion relation between the seven stations and the four supports has four corners. In the three Realms, beings have four birth-modes beginning with egg-birth. The scope of the exclusion and the reference to the Realms follow the Bhāṣya.

```nltk-sem
exclusion : -FourfoldSupport(cognition_base)
inclusion : FourCorners(seven_four_inclusion)
birth : FourBirthModes(birth_modes) & InThreeRealms(birth_modes) & BirthModesOfBeings(birth_modes) & BeginsWithEggBirth(birth_modes)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
-FourfoldSupport(cognition_base) & FourCorners(seven_four_inclusion) & (FourBirthModes(birth_modes) & InThreeRealms(birth_modes) & BirthModesOfBeings(birth_modes) & BeginsWithEggBirth(birth_modes))

# THEORY four_corners
# EXPECT four_corners T
InSeven(seven_only) & -InFour(seven_only)
-InSeven(four_only) & InFour(four_only)
InSeven(both_case) & InFour(both_case)
-InSeven(neither_case) & -InFour(neither_case)

# THEORY prose_examples
# EXPECT prose_examples T
CognitionWithinSeven(seven_only) & OtherBaseOutsideSeven(four_only) & OtherBaseWithinSeven(both_case)

# THEORY rejected_seven_contains_four
# EXPECT rejected_seven_contains_four F
all x.(InFour(x) -> InSeven(x))

# THEORY rejected_four_contains_seven
# EXPECT rejected_four_contains_seven F
all x.(InSeven(x) -> InFour(x))

# THEORY birth_modes_named
# EXPECT birth_modes_named T
BirthMode(egg_birth) & BirthMode(womb_birth) & BirthMode(moisture_birth) & BirthMode(spontaneous_birth)
```

```nltk-valuation
cognition_base => cognition_base_d
seven_four_inclusion => inclusion_relation
birth_modes => birth_group
seven_only => example_seven_only
four_only => example_four_only
both_case => example_both
neither_case => example_neither
egg_birth => egg_mode
womb_birth => womb_mode
moisture_birth => moisture_mode
spontaneous_birth => spontaneous_mode
FourfoldSupport => {}
FourCorners => {inclusion_relation}
FourBirthModes => {birth_group}
InThreeRealms => {birth_group}
BirthModesOfBeings => {birth_group}
BeginsWithEggBirth => {birth_group}
InSeven => {example_seven_only,example_both}
InFour => {example_four_only,example_both}
CognitionWithinSeven => {example_seven_only}
OtherBaseOutsideSeven => {example_four_only}
OtherBaseWithinSeven => {example_both}
BirthMode => {egg_mode,womb_mode,moisture_mode,spontaneous_mode}
```

**What the checks say.** The model supplies one example for each inclusion corner: seven only, four only, both, and neither. The first two examples make both proposed universal containments false. They are witnesses constructed from the Bhāṣya's classifications, not independent proof that the source interpretations are correct. `FourCorners` is a predicate in the verse projection; the separately evaluated examples show the four combinations but do not formally define that predicate.

The second corner concerns Bases **other than Cognition** in the bad destinies, fourth dhyāna, and peak of existence. It does not imply that all four are present in every case: the formless peak lacks the Form Base. The third corner similarly concerns the four support types as applicable within the seven. The fourth is what remains after the other cases are set aside.

The birth-mode formula names four examples in the valuation. It does not prove they are distinct or exhaustive, and the verse's `FourBirthModes` predicate does not itself count them. Moisture-born generation belongs to the historical account in this Bhāṣya; the formal model does not verify it as a biological claim.

Finally, the Bhāṣya describes Cognition **together with appropriation** as seed and the coexisting Bases as field. The distinction explains their functions in the fourfold account without making the seed a permanent self or erasing Cognition from the sevenfold account. The Organon inquiry into Vijñāna and its stations may develop this relation further; that is not derived by these formulas.

## 9. Interpretive Note

**Translation note.** Seed, field, coexisting Bases, the contents of the four corners, and the
full birth-mode list are Bhāṣya determinations rather than words supplied by
the Kārikā itself.

VAK 3.08 gives the World System a seed–field kernel:

```text
Field
    form
    feeling
    perception
    formations

Seed
    Cognition together with appropriation

Station
    their determinate standing-relation
```

This clarifies the dream and robot problem. Reflection and conceptuality may
occur without the firm field-relation that gives Cognition
stable waking footing. Conversely, an agent may possess a differently
configured cognition-field while appearing unconscious to agents stationed in
ordinary consciousness. The truth of its cognition cannot be inferred from
external appearance alone; the seed–field relation must be determined.

The transition to `yoni` then gives our hidden embodiment hypothesis its first
explicit deployment schema:

```text
BirthMode
    EggBorn
    WombBorn
    MoistureBorn
    SpontaneouslyArisen

SpontaneouslyArisen
    body appears complete
    Faculties appear unimpaired
    major and minor limbs appear together
```

This is genuine Wonderworld machinery. Yet the text does not say that an
unchanging agent selects and installs a body. It says that a sentient
continuity arises through a determinate birth-mode. The **Subtle Transition
Process**, the **Embodied Agent**, and the **Siva Trademark** remain project
constructions whose textual basis must be earned from the coming treatment of
intermediate existence and arising.

```text
Textually earned
    sentient continuity
    mode of birth
    spontaneous complete arising
    intermediate-existence beings among that mode

Project hypothesis
    hidden transition machinery
    body-interface acquisition
    rational moral agent carried across configurations
```

The telos of `vijñāna` also becomes sharper. Discriminative comprehension can become known among
Embodied Agents only because Cognition receives a field that
is not reducible to cognition itself:

```text
Discriminative comprehension
    becomes Cognition

vijñāna
    stands only through a Base-field

birth-mode
    instantiates the embodied field

Embodied Agents
    can share cognition only through determinate World-relations
```

This is our Organon telos, not Vasubandhu's declared conclusion. The textual
result is already immense: cognition is relationally established, schemas
overlap through exact inclusion rules, and embodiment enters through lawful
modes of generation.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix abhi: <http://127.0.0.1:3000/abhidharma#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_08 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines organon:SeedFieldRelation,
        organon:FourCornerInclusion,
        loka:FourBirthModes .

organon:SeedFieldRelation a organon:RelationalSchema ;
    organon:hasSeed organon:DiscriminativeCognitionWithAppropriation ;
    organon:hasField abhi:FourWithOutflowBases ;
    organon:prohibits organon:SeedAsItsOwnField .

organon:FourCornerInclusion a organon:InclusionSchema ;
    organon:relates loka:SevenVijnanaSthitis,
        abhi:FourBaseStations ;
    organon:hasCorner organon:SevenOnly,
        organon:FourOnly,
        organon:Both,
        organon:Neither .

loka:FourBirthModes a organon:GenerationSchema ;
    organon:hasMode loka:EggBorn,
        loka:WombBorn,
        loka:MoistureBorn,
        loka:SpontaneouslyArisen .

loka:SpontaneouslyArisen
    organon:hasCompleteBodyAtArising true ;
    organon:hasUnimpairedFacultiesAtArising true ;
    organon:includes loka:Deva,
        loka:NarakaBeing,
        loka:IntermediateExistenceBeing .

organon:EmbodiedInstantiationSchema a organon:ProjectLevelSchema ;
    organon:requires organon:BirthMode,
        organon:BaseField,
        organon:DiscriminativeCognition,
        organon:WorldPosition .
```
