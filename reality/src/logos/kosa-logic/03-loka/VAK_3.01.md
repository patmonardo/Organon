# VAK_3.01 — The Twenty Locations of the Desire Realm

## 1. Sanskrit (Devanāgarī)

```sanskrit
नरकप्रेततिर्यञ्चो मनुष्याः षड् दिवौकसः ।
कामधातुः स नरकद्वीपभेदेन विंशतिः ॥ ३.१ ॥
```

## 2. Sanskrit (IAST)

```text
narakapretatiryañco manuṣyāḥ ṣaḍ divaukasaḥ /
kāmadhātuḥ sa narakadvīpabhedena viṃśatiḥ // 3.1 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| naraka-preta-tiryañcaḥ | compressed coordinative expression, nominative plural | naraka-beings, pretas, and animals |
| manuṣyāḥ | nominative masculine plural | humans |
| ṣaṭ | numeral; surface form `ṣaḍ` before voiced `d` | six |
| divaukasaḥ | nominative masculine plural of `divaukas` (`div` + `okas`) | heaven-dwellers |
| kāma-dhātuḥ | nominative masculine singular compound | Desire Realm |
| saḥ | nominative masculine singular pronoun; metrically `sa` | that, referring to the preceding enumeration |
| naraka-dvīpa-bhedena | instrumental singular compound | by the differentiation of narakas and continents |
| viṃśatiḥ | nominative feminine singular numeral noun | twenty; the Bhāṣya supplies “locations” |

`Naraka` can name a place or, by relation to the other members of the list,
the corresponding being or destiny. `Preta` is retained as a technical term rather than
being reduced to the conventional “hungry ghost.” `Tiryañc`, literally one
that goes across or horizontally, has the established sense “animal.”

**Grammar tokens.** Sandhi is opened and compounds remain intact; `saḥ` restores the nominative ending of metrical `sa`. The Bhāṣya supplies the understood locations in the semantic projection, not as an overt token.

```text
# tokens: naraka-preta-tiryañcaḥ manuṣyāḥ ṣaḍ divaukasaḥ kāmadhātuḥ saḥ naraka-dvīpa-bhedena viṃśatiḥ
```

## 4. Grammar

The nominative enumeration precedes the Realm judgment: naraka-beings, pretas, animals, humans, and six classes of heaven-dwellers constitute the Desire Realm. The second clause resumes that Realm with *saḥ*. The instrumental *naraka-dvīpa-bhedena* specifies the differentiation through which the Realm is counted; *viṃśatiḥ* requires an understood item counted. The Bhāṣya supplies *sthānāni*, locations. The first clause classifies sentient modes; the second counts locations.

The feature grammar preserves verse order. `CASE`, `NUM`, and `REF` constrain the nominative Realm and its resumption; `CASE=ins` marks the means of differentiation. Lexical semantic functions combine the four nondeva modes and the six deva classes with the Realm, then combine the resumed Realm with the location count and differentiation. The group constants represent categories, not individual beings. The six and twenty are represented by predicates on those groups and the Realm; the count of locations is supplied by the Bhāṣya rather than an overt Sanskrit token.

```nltk-fcfg
% start S
# tokens: naraka-preta-tiryañcaḥ manuṣyāḥ ṣaḍ divaukasaḥ kāmadhātuḥ saḥ naraka-dvīpa-bhedena viṃśatiḥ
S[SEM=<(?first & ?second)>] -> FIRST[SEM=?first, REF=?r] SECOND[SEM=?second, REF=?r]
FIRST[SEM=<?list(?realm)>, REF=?r] -> MODES[SEM=?list] REALM[CASE=nom, NUM=sg, REF=?r, SEM=?realm]
MODES[SEM=<\r.(?a(r) & ?b(r) & ?c(r))>] -> THREE[CASE=nom, NUM=pl, SEM=?a] HUMANS[CASE=nom, NUM=pl, SEM=?b] DEVAS[CASE=nom, NUM=pl, SEM=?c]
THREE[CASE=nom, NUM=pl, SEM=<\r.(IncludesMode(r,naraka_beings) & IncludesMode(r,pretas) & IncludesMode(r,animals))>] -> 'naraka-preta-tiryañcaḥ'
HUMANS[CASE=nom, NUM=pl, SEM=<\r.IncludesMode(r,humans)>] -> 'manuṣyāḥ'
DEVAS[CASE=nom, NUM=pl, SEM=<?n(?d)>] -> SIX[SEM=?n] HEAVEN[CASE=nom, NUM=pl, SEM=?d]
SIX[SEM=<\d r.(IncludesMode(r,d) & SixClasses(d))>] -> 'ṣaḍ'
HEAVEN[CASE=nom, NUM=pl, SEM=<devas>] -> 'divaukasaḥ'
REALM[CASE=nom, NUM=sg, REF=kama, SEM=<desire_realm>] -> 'kāmadhātuḥ'
SECOND[REF=?r, SEM=<?count(?pron) & ?means(?pron)>] -> PRON[CASE=nom, NUM=sg, REF=?r, SEM=?pron] MEANS[CASE=ins, SEM=?means] COUNT[SEM=?count, SUPPLIED=prose]
PRON[CASE=nom, NUM=sg, REF=kama, SEM=<desire_realm>] -> 'saḥ'
MEANS[CASE=ins, SEM=<\r.DifferentiatedBy(r,narakas,continents)>] -> 'naraka-dvīpa-bhedena'
COUNT[SUPPLIED=prose, SEM=<\r.TwentyLocations(r)>] -> 'viṃśatiḥ'
```

```nltk-dep
'kāmadhātuḥ' -> 'naraka-preta-tiryañcaḥ' | 'manuṣyāḥ' | 'divaukasaḥ' | 'saḥ'
'divaukasaḥ' -> 'ṣaḍ'
'saḥ' -> 'naraka-dvīpa-bhedena' | 'viṃśatiḥ'
```

**Feature chart checkpoints.** The normalized stream has eight tokens: `MODES` spans [0, 4), `FIRST` [0, 5), `SECOND` [5, 8), and the root [0, 8). The shared `REF` links the Realm and pronoun; `SUPPLIED=prose` records the source of the noun understood with twenty. The dependency block records a chosen dependency analysis and token coverage, not a second semantic derivation. The Realm's identity is fixed by the lexical entries; feature agreement alone does not prove the referent.

## 5. Translation

### Literal Translation
> Narakas, pretas, animals, humans, and six classes of heaven-dwellers:
> that is the Desire Realm, twenty [locations] through the differentiation of
> narakas and continents.

### Bhāṣya-informed study translation

> Narakas, pretas, animals, humans, and the six classes of
> heaven-dwellers constitute the Desire Realm. Through the differentiation
> of its narakas and continents, it comprises twenty locations.

## 6. Philosophical Translation

> The Desire Realm is articulated through modes of sentient existence and
> their locations. Together with the supporting world, it forms an ordered
> world-account: the Bhāṣya counts twenty locations and specifies the limits
> of both the sentient range and, when the supporting world is included, the
> complete extent.

This rendering keeps the Desire Realm (*kāmadhātu*) distinct from the
supporting world (*bhājanaloka*) and from the joined world-account. Capitalized
**World System** and **Cosmic Frame** belong to the Organon register; they do
not replace the close translations “world” and “container-world.”

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| loka | world; World System in the Organon register | the articulated whole of sentient orders, placements, supporting frame, differentiation, and limits; not a ready-made external universe |
| kāmadhātu | Desire Realm | the Realm characterized by desire and containing the listed destinies and deva classes |
| dhātu | Realm here; Principle in the Organon mapping | the local conventional sense is Realm; keep it distinct from the controlled Organon rendering Principle |
| naraka | naraka / naraka-being | realm or destiny; its contextual reference is fixed by the level of classification |
| preta | preta | a deprived mode of sentient existence; retained as a technical name |
| tiryañc | animal | literally “going across”; one of the four destinies in the Bhāṣya |
| divaukas | heaven-dweller | a deva dwelling in heaven; the verse specifies six classes collectively |
| bheda | differentiation | the articulation through which the Realm receives a determinate count |
| gati | destiny | Bhāṣya term for the four principal courses of rebirth named in the first part |
| devanikāya | deva class | Bhāṣya term enumerating the six kinds compressed as `ṣaḍ divaukasaḥ` |
| sthāna | location | Bhāṣya-supplied noun specifying what the number twenty counts |
| bhājanaloka | container-world / supporting world; Cosmic Frame in the Organon register | Bhāṣya term for the supporting order included with its sentient inhabitants; one constitutive moment of the World System, not the whole system by itself |
| vāyumaṇḍala | wind-circle | lower limit when the container-world is included; a Bhāṣya determination |

The Bhāṣya names the six deva classes as Cāturmahārājakāyika, Trāyastriṃśa,
Yāma, Tuṣita, Nirmāṇarati, and Paranirmitavaśavartin. It names the eight great
narakas as Saṃjīva, Kālasūtra, Saṃghāta, Raurava, Mahāraurava, Tapana, Pratāpana,
and Avīci; and the four continents as Jambūdvīpa, Pūrvavideha,
Avaragodānīya, and Uttarakuru.

## 8. Logical Determination

**Kārikā with Bhāṣya-supplied ellipsis.** The root SEM composes the enumeration, the six deva classes, the twenty locations, and the instrumental differentiation. `IncludesMode` relates a Realm to a sentient category; `TwentyLocations` counts locations, not categories. `DifferentiatedBy` preserves the instrumental relation without claiming a more specific causal mechanism. The six and twenty are predicates in this projection: it does not derive cardinality by counting distinct individuals in the model.

```nltk-sem
modes : \r.(IncludesMode(r,naraka_beings) & IncludesMode(r,pretas) & IncludesMode(r,animals) & IncludesMode(r,humans) & IncludesMode(r,devas) & SixClasses(devas))
count : \r.TwentyLocations(r)
means : \r.DifferentiatedBy(r,narakas,continents)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(IncludesMode(desire_realm,naraka_beings) & IncludesMode(desire_realm,pretas) & IncludesMode(desire_realm,animals) & IncludesMode(desire_realm,humans) & (IncludesMode(desire_realm,devas) & SixClasses(devas))) & (TwentyLocations(desire_realm) & DifferentiatedBy(desire_realm,narakas,continents))

# THEORY prose_distinction
# EXPECT prose_distinction T
SentientMode(humans) & Location(continent) & Locates(continent,humans) & -Location(humans)

# THEORY rejected_humans_as_extra_location
# EXPECT rejected_humans_as_extra_location F
Location(humans) & SentientMode(humans)

# THEORY rejected_reversed_instrumental
# EXPECT rejected_reversed_instrumental F
DifferentiatedBy(desire_realm,continents,narakas) & TwentyLocations(desire_realm)
```

```nltk-valuation
desire_realm => kama
naraka_beings => hell_beings
pretas => preta_group
animals => animal_group
humans => human_group
devas => deva_group
narakas => hells
continents => continents_group
continent => continent_place
IncludesMode => {(kama,hell_beings),(kama,preta_group),(kama,animal_group),(kama,human_group),(kama,deva_group)}
SixClasses => {deva_group}
TwentyLocations => {kama}
DifferentiatedBy => {(kama,hells,continents_group)}
SentientMode => {human_group}
Location => {continent_place}
Locates => {(continent_place,human_group)}
```

The Bhāṣya resolves the twenty as eight great narakas, four continents, six deva classes, one animal location, and one preta location. The model does not enumerate those twenty locations or establish their distinctness: `TwentyLocations` records the reading as a primitive. Its single continent witnesses the distinction between a human category and a location; it does not assert that humans are absent from locations. The false `Location(humans)` is a type check on the chosen representation, not a proof that human beings are never called locations. The two arguments of `DifferentiatedBy` are ordered here only to keep the naraka and continent terms distinguishable; the verse does not assert a directional relation between them.

The Bhāṣya also joins the Realm with the container-world and states its limits. Those claims are not generated by the verse grammar. The reflective movement from a previously used classifier to its determination, and the Organon account of World System and Cosmic Frame, remain interpretive work developed in §9.

## 9. Interpretive Note

**Translation note.** The bracketed “locations” in the close construe is supplied from the Bhāṣya.
The six deva classes, the eight great narakas, and the four continents are also
commentarial explications of the compressed verse.

Loka-nirdeśa does not open with cosmogony or abstract space. It
opens by taking a distinction that the preceding analysis already used and
making that distinction itself explicit. The classifier becomes the object of
determination.

The verse moves between forms of existence and places of existence.
Narakas, pretas, animals, humans, and devas first articulate the Realm as
inhabited. The twenty locations then articulate it as a differentiated order
of placement. Finally, the Bhāṣya's
`saha bhājanalokena` prevents either side from standing alone: the desire-world
includes its supporting world.

For the Organon project, the Bhāṣya's joined account contributes to the
systematic determination of World. VAK 3.01 gives its first Realm-level
articulation:

```text
WorldSystem {
    sentientOrders,
    determinatePlaces,
    cosmicFrame,
    orderedLimits,
    lawOfDifferentiation
}
```

`Bhājanaloka` is the textual basis for **Cosmic Frame**, but the terms remain
at different levels:

```text
bhājanaloka
    close doctrinal rendering: container-world / supporting world
    Organon determination: Cosmic Frame

loka
    close doctrinal rendering: world
    Organon determination: World System
```

The Cosmic Frame is not an empty cosmic box. It is the supporting order within
which sentient modes receive position, relation, and extent. Nor is it the
whole World System: the complete system is the articulated unity of sentient
orders, determinate places, supporting frame, and limits.

The Realm is not yet explained genetically. VAK 3.01 determines its
differentiated articulation; the later declaration `karmajaṃ lokavaicitryam`
will ask for the karmic genesis of world-variety. That later relation should
not be imported into this verse as though `karma` were part of its wording.

Likewise, “worldling consciousness” may become an Organon contact point, but
the primary result here is narrower: a Realm previously used to classify
dharmas is now examined through its inhabitants, locations, supporting world,
differentiation, and bounds.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

vak:VAK_3_01 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:KamaDhatu .

loka:KamaDhatu a organon:Realm ;
    organon:hasSentientArticulation loka:FourDestinies,
        loka:SixDesireDevaClasses ;
    organon:hasLocationCount "20"^^xsd:integer ;
    organon:hasUpperLimit loka:Paranirmitavasavartin ;
    organon:hasSentientLowerLimit loka:Avici ;
    organon:hasContainerLowerLimit loka:Vayumandala .

loka:Bhajanaloka a organon:CosmicFrame ;
    organon:isConstitutiveMomentOf organon:KamaWorldAccount .

organon:KamaWorldAccount a organon:WorldSystem ;
    organon:hasDomain loka:KamaDhatu ;
    organon:hasCosmicFrame loka:Bhajanaloka .

loka:TwentyLocations a organon:LocationSystem ;
    organon:hasPartition loka:EightGreatNarakas,
        loka:FourContinents,
        loka:SixDesireDevaClasses,
        loka:AnimalLocation,
        loka:PretaLocation .

organon:WorldSystemSchema a organon:Schema ;
    organon:requires organon:SentientOrders,
        organon:DeterminateLocations,
        organon:CosmicFrame,
        organon:OrderedLimits,
        organon:LawOfDifferentiation .
```
