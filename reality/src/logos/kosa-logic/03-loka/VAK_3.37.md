# VAK_3.37 — Karma and Maturation-result Thing

## 1. Sanskrit (Devanāgarī)


```sanskrit
तुषितण्डुलवत् कर्म तथैवौषधिपुष्पवत् ।
सिद्धान्नपानवद्वस्तु तस्मिन् भवचतुष्टये ॥ ३.३७ ॥
```

## 2. Sanskrit (IAST)


```text
tuṣitaṇḍulavat karma tathaivauṣadhipuṣpavat /
siddhānnapānavad vastu tasmin bhavacatuṣṭaye // 3.37 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| tuṣitaṇḍulavat | indeclinable comparative compound | like a rice grain enclosed in its husk |
| karma | nominative neuter singular | Karma as productive activity and subject of the first analogies |
| tathaiva | adverbial combination | just so; likewise |
| auṣadhipuṣpavat | coordinated comparative compound | like a fruit-ripening plant and like a flower |
| siddhānnapānavat | indeclinable comparative compound | like prepared food and drink |
| vastu | nominative neuter singular | Thing (Vastu), here specifically the maturation-result |
| tasmin | locative neuter singular pronoun | in that |
| bhavacatuṣṭaye | locative neuter singular compound | in the fourfold Becoming |

`Tuṣitaṇḍula` is not a loose pair, “husk and grain.” The Bhāṣya parses it as
the grain that possesses or is enclosed by a husk: Karma joined with the
Affliction-enclosure established in 3.36.

**Grammar tokens.** Sandhi is opened in verse order: `tathaivauṣadhi-`
becomes `tathā eva auṣadhi-`, and `siddhānna-` becomes `siddha-anna-`.
Editorial hyphens expose the principal compounds. The verse above remains
unchanged.

```text
# tokens: tuṣi-taṇḍula-vat karma tathā eva auṣadhi-puṣpa-vat siddha-anna-pāna-vat vastu tasmin bhava-catuṣṭaye
```

## 4. Grammar


The first hemistich predicates three analogical determinations of `karma`:

```text
Karma
    tuṣi-taṇḍula-vat
    tathā eva auṣadhi-vat
    puṣpa-vat

Karma is
    like a husked grain,
    likewise like a plant,
    and like a flower
```

The compound `auṣadhipuṣpavat` is unpacked by the Bhāṣya into two comparisons
with different causal functions.

The second hemistich predicates the result analogy and locates the process:

```text
vastu
    siddha-anna-pāna-vat

Thing (Vastu) is
    like prepared food and drink

tasmin bhava-catuṣṭaye
    = in that fourfold Becoming
```

The Bhāṣya enumerates the four modes as Intermediate Becoming, Rebirth
Becoming, Life-course Becoming, and Death Becoming.

The feature chart keeps `karma` and `vastu` as distinct neuter singular
subjects. `TOPIC` connects each to its own similes; the locative agreement
of `tasmin` with `bhava-catuṣṭaye` situates the causal process in the fourfold
Becoming; that process is supplied by the Bhāṣya context. `SUPPLIED=prose` marks the Bhāṣya's unpacking of plant and flower
and the determination of Vastu as maturation-result. The semantic predicates
record comparisons, not identities or a causal theory derived by grammar.

```nltk-fcfg
% start S
# tokens: tuṣi-taṇḍula-vat karma tathā eva auṣadhi-puṣpa-vat siddha-anna-pāna-vat vastu tasmin bhava-catuṣṭaye
S[SEM=<(?karma & ?thing & ?location)>] -> KARMA_CLAUSE[TOPIC=?k, SEM=?karma] THING_CLAUSE[TOPIC=?v, SEM=?thing] LOCATION[TOPIC=?v, SEM=?location]
KARMA_CLAUSE[TOPIC=?k, SUPPLIED=prose, SEM=<(?grain(?subject) & ?plant_flower(?subject))>] -> GRAIN[SEM=?grain] KARMA[CASE=nom, NUM=sg, GENDER=neut, TOPIC=?k, SEM=?subject] THUS INDEED PLANT_FLOWER[SEM=?plant_flower]
GRAIN[SEM=<\x.LikeHuskedGrain(x)>] -> 'tuṣi-taṇḍula-vat'
KARMA[CASE=nom, NUM=sg, GENDER=neut, TOPIC=karma, SEM=<karma>] -> 'karma'
THUS -> 'tathā'
INDEED -> 'eva'
PLANT_FLOWER[SEM=<\x.(LikePlant(x) & LikeFlower(x))>] -> 'auṣadhi-puṣpa-vat'
THING_CLAUSE[TOPIC=?v, SUPPLIED=prose, SEM=<?food(?subject)>] -> FOOD_DRINK[SEM=?food] THING[CASE=nom, NUM=sg, GENDER=neut, TOPIC=?v, SEM=?subject]
FOOD_DRINK[SEM=<\x.LikePreparedFoodDrink(x)>] -> 'siddha-anna-pāna-vat'
THING[CASE=nom, NUM=sg, GENDER=neut, TOPIC=vastu, SEM=<vastu>] -> 'vastu'
LOCATION[TOPIC=vastu, SUPPLIED=prose, SEM=<(FourfoldBecoming(?becoming) & LocatedIn(causal_process,?becoming))>] -> THAT[CASE=loc, NUM=?n, GENDER=?g] BECOMING[CASE=loc, NUM=?n, GENDER=?g, SEM=?becoming]
THAT[CASE=loc, NUM=sg, GENDER=neut] -> 'tasmin'
BECOMING[CASE=loc, NUM=sg, GENDER=neut, SEM=<becoming_group>] -> 'bhava-catuṣṭaye'
```

```nltk-dep
'karma' -> 'tuṣi-taṇḍula-vat' | 'auṣadhi-puṣpa-vat' | 'vastu'
'auṣadhi-puṣpa-vat' -> 'tathā' | 'eva'
'vastu' -> 'siddha-anna-pāna-vat' | 'bhava-catuṣṭaye'
'bhava-catuṣṭaye' -> 'tasmin'
```

The root spans nine normalized tokens. The proposed dependency analysis is
a structural sketch; `TOPIC` identifies which comparison is attached to
which subject, not a causal connection proven by the parser.

## 5. Translation


### Literal Translation
> Karma is like a grain enclosed in its husk, and likewise like a plant and a
> flower. Thing (Vastu) is like prepared food and drink, within that fourfold
> Becoming.

### Bhāṣya-informed study translation

> Karma is like a rice grain in its husk, and likewise like a medicinal plant
> and a flower. Vastu is like prepared food and drink, within those four modes
> of becoming.

## 6. Philosophical Translation


The verse separates three causal determinations: Karma enclosed by Affliction
retains germinative capacity; Karma ripens and is proximate to maturation;
the Thing called maturation-result is available for experience but does not,
merely as result, produce another maturation-result. This distinction
supports the Bhāṣya's argument that liberation is possible.

The prepared food and drink are similes for the experienced result. The next
unit's account of food as sustaining beings is a separate inquiry, not a
meaning to import into this comparison. The four modes—Intermediate,
Rebirth, Life-course, and Death Becoming—locate the causal process without
turning them into a self-driving bearer.

At the project level, the four modes locate a conditioned causal process;
they do not constitute a self-driving bearer. This distinction is essential
to the verse's account of Karma, maturation-result, and release.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| tuṣin / tuṣī | possessing a husk | Bhāṣya's grammatical explanation of the compound |
| taṇḍula | rice grain | analogue of Karma enclosed by Affliction |
| karma | Karma / productive efficacy | cause that matures into result rather than result itself |
| auṣadhi | plant / herb | analogy for a process terminating in fruit-ripening |
| phalapāka | ripening of fruit | terminus of the plant and Karma's maturation process |
| vipac | ripen | verbal process underlying `vipāka` |
| puṣpa | flower | proximate causal condition for the arising of fruit |
| phalotpatti-āsanna-kāraṇa | cause proximate to fruit-arising | Bhāṣya's exact force of the flower analogy |
| vastu | Thing (Vastu) | real basis represented by the Affliction–Karma–Thing triad |
| vipākākhya vastu | Thing called maturation-result | precise Bhāṣya determination of `vastu` here |
| siddhānna | prepared food | maturation-result ready for experience, not germination |
| pāna | drink | companion analogy for consumable result |
| paribhoga | experience / consumption | function of prepared food and drink |
| virohaṇa | germination | reproductive capacity denied to result merely as result |
| janmasaṃtāna | continuum of births | dependent series articulated by the four modes of Becoming |
| bhavacatuṣṭaya | fourfold Becoming | Intermediate, Rebirth, Life-course, and Death modes |
| antarābhava | Intermediate Becoming | transition between death and arising in another destination |
| upapattibhava | Rebirth Becoming | moment or mode of arising in a destination |
| pūrvakālabhava | Life-course Becoming | existence from arising until the death moment |
| maraṇabhava | Death Becoming | terminal moment of a life-course |

The causal categories remain sharply divided:

```text
kleśa  → enables and renews productive capacity
Karma  → matures and produces the Thing called maturation-result
Vastu  → names the matured Thing available for experience
```

## 8. Logical Determination

**Reading the verse formula.** Karma is compared with a husked grain, a
plant, and a flower; Vastu with prepared food and drink, within the
fourfold Becoming. The chart names those comparisons without deriving the
Bhāṣya's explanatory claims from them.

```nltk-sem
karma : LikeHuskedGrain(karma) & (LikePlant(karma) & LikeFlower(karma))
thing : LikePreparedFoodDrink(vastu)
location : FourfoldBecoming(becoming_group) & LocatedIn(causal_process,becoming_group)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(LikeHuskedGrain(karma) & (LikePlant(karma) & LikeFlower(karma))) & LikePreparedFoodDrink(vastu) & (FourfoldBecoming(becoming_group) & LocatedIn(causal_process,becoming_group))

# THEORY causal_roles
# EXPECT causal_roles T
Karma(producing_karma) & MaturationResult(result_case) & ProximateCauseOf(producing_karma,result_case) & AvailableForExperience(result_case)

# THEORY no_result_as_direct_maturation_cause
# EXPECT no_result_as_direct_maturation_cause T
all x.all y.((MaturationResult(x) & MaturationResult(y)) -> -DirectMaturationCause(x,y))

# THEORY result_can_cause_result_by_itself
# EXPECT result_can_cause_result_by_itself F
exists x.exists y.(MaturationResult(x) & MaturationResult(y) & DirectMaturationCause(x,y))

# THEORY liberation_argument
# EXPECT liberation_argument T
all x.(EveryResultGeneratesResult(x) -> LiberationImpossible(x))

# THEORY becoming_members
# EXPECT becoming_members T
BecomingMember(becoming_group,intermediate) & BecomingMember(becoming_group,rebirth) & BecomingMember(becoming_group,life_course) & BecomingMember(becoming_group,death)
```

```nltk-valuation
karma => karma_kind_d
vastu => vastu_kind_d
causal_process => causal_process_d
becoming_group => becoming_group_d
producing_karma => karma_d
result_case => result_d
intermediate => intermediate_d
rebirth => rebirth_d
life_course => life_course_d
death => death_d
LikeHuskedGrain => {karma_kind_d}
LikePlant => {karma_kind_d}
LikeFlower => {karma_kind_d}
LikePreparedFoodDrink => {vastu_kind_d}
FourfoldBecoming => {becoming_group_d}
LocatedIn => {(causal_process_d,becoming_group_d)}
Karma => {karma_d}
MaturationResult => {result_d}
ProximateCauseOf => {(karma_d,result_d)}
AvailableForExperience => {result_d}
DirectMaturationCause => {(karma_d,result_d)}
EveryResultGeneratesResult => {hypothetical_system_d}
LiberationImpossible => {hypothetical_system_d}
BecomingMember => {(becoming_group_d,intermediate_d),(becoming_group_d,rebirth_d),(becoming_group_d,life_course_d),(becoming_group_d,death_d)}
```

**What the checks say.** The Bhāṣya compares Karma with a husked grain,
a plant, and a flower to distinguish enclosure by Affliction, maturation,
and proximity to result. The plant passage's negative is **conjecturally
supplied** in the paired study; the model does not use that uncertain reading
as a settled universal rule.

The prepared-food comparison concerns Vastu specifically as
maturation-result: it is available for experience, whereas a
maturation-result does not itself produce another maturation-result in later
births. The model's `DirectMaturationCause` represents this limited causal
relation. Its negative does not say that a matured situation cannot become an
occasion for new Affliction and Karma under further conditions.

The liberation formula renders the Bhāṣya's conditional argument in a
finite illustration: if a system necessarily produced one result from every
result, liberation would be impossible. It is not an independent proof of
liberation or a formal treatment of necessity. The four members in the
valuation correspond to Intermediate, Rebirth, Life-course, and Death
Becoming. `FourfoldBecoming` is stipulated; the FOL formula lists the four
without itself proving an exhaustive count.

## 9. Interpretive Note


**Translation note.** Karma joined with Affliction is like grain in a husk,
retaining the capacity to germinate; it is also like a plant whose process ends in
ripened fruit, and like a flower near the arising of fruit. On the provisionally
supplied negative, Karma does not continue producing maturation-results after
ripening. Vastu is the maturation-result, available for experience but unable to
germinate another result. The four modes of Becoming are Intermediate, Rebirth,
Life-course, and Death. The distinct forces of the plant and flower comparisons, the
determination of `vastu` as maturation-result, and the enumeration of the four modes
of Becoming are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_37
    a vak:Karika ;
    vak:continues vak:VAK_3_36 ;
    vak:determines vak:KarmaByThreeAnalogies ;
    vak:determines vak:MaturationResultThingByPreparedFoodAnalogy ;
    vak:locatesProcessIn vak:FourfoldBecoming .

vak:KarmaAsHuskedGrain
    vak:hasEnablingCondition vak:AfflictiveEnclosure ;
    vak:hasCapacity vak:GerminationIntoAnotherBirth .

vak:KarmaAsPlant
    vak:hasTerminus vak:MaturationResult .

vak:KarmaAsFlower
    vak:hasCausalRole vak:ProximateCauseOfMaturationResult .

vak:MaturationResultThingAsPreparedFood
    vak:hasFunction vak:ExperienceOrConsumption ;
    vak:lacksFunction vak:AutomaticGermination ;
    vak:isNecessaryForIntelligibilityOf organon:Liberation .

vak:FourfoldBecoming
    vak:hasPhase vak:IntermediateBecoming,
        vak:RebirthBecoming, vak:LifeCourseBecoming,
        vak:DeathBecoming .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
