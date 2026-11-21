# VAK_3.40 — Mental Nutriments and Birth-Seeking Intermediate Becoming

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्पर्शसंचेतनाविज्ञा आहाराः सास्रवास्त्रिषु ।
मनोमयः संभवैषी गन्धर्वश्चान्तराभवः ॥ ३.४० ॥
```

## 2. Sanskrit (IAST)

```text
sparśasaṃcetanāvijñā āhārāḥ sāsravās triṣu /
manomayaḥ saṃbhavaiṣī gandharvaścāntarābhavaḥ // 3.40 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| sparśa | first member of nominative plural coordination | contact as nutriment |
| saṃcetanā | second member of coordination | volition; specified as mental karma by the Bhāṣya |
| vijñā | shortened metrical form referring to `vijñāna` | Cognition as nutriment |
| āhārāḥ | nominative masculine plural | nutriments |
| sāsravāḥ | nominative masculine plural adjective | with Influx |
| triṣu | locative masculine/neuter plural | in the three, namely the three realms |
| manomayaḥ | nominative masculine singular compound adjective | mind-made / produced from mind |
| saṃbhavaiṣī | nominative masculine singular agent noun | seeking coming-to-be or birth |
| gandharvaḥ | nominative masculine singular | gandharva; scriptural designation of intermediate existence |
| antarābhavaḥ | nominative masculine singular | intermediate becoming / intermediate existence |

The initial compound coordinates three further nutriments rather than naming
one compound entity. Together with morsel nutriment from 3.39, they complete
the fourfold class.

**Grammar tokens.** Sandhi is opened in verse order: `sāsravās triṣu`
becomes `sāsravāḥ triṣu`, and `gandharvaś cāntarābhavaḥ` becomes
`gandharvaḥ ca antarābhavaḥ`. Editorial hyphens expose the first compound;
`vijñā` retains the shortened form of the witness.

```text
# tokens: sparśa-saṃcetanā-vijñā āhārāḥ sāsravāḥ triṣu manomayaḥ saṃbhavaiṣī gandharvaḥ ca antarābhavaḥ
```

## 4. Grammar

The first hemistich predicates nutriment-status and realm-distribution:

```text
sparśaḥ
saṃcetanā
vijñānam
    āhārāḥ
    sāsravāḥ
    triṣu [dhātuṣu]

contact, volition, and Cognition
    are nutriments
    when with Influx
    in the three realms
```

The supplied full form `vijñānam` and the referent of `triṣu` are explicit in
the Bhāṣya.

The second hemistich predicates three designations of one referent:

```text
antarābhavaḥ
    manomayaḥ
    saṃbhavaiṣī
    gandharvaḥ ca

the intermediate existence
    is mind-made,
    one seeking birth,
    and a gandharva
```

The Bhāṣya adds a fourth designation, `abhinirvṛtti`, because intermediate
existence faces toward rebirth.

The feature chart connects the plural nutriment noun and with-Influx
adjective, while retaining the locative plural `triṣu`. The second clause
connects the three masculine singular designations to one intermediate
Becoming through `REF`. The Bhāṣya supplies the expansion of `vijñā`, the
three realms, and the interpretation of those designations. Group-level
predicates state the verse's classification; §8 models the named members and
realm relations separately.

```nltk-fcfg
% start S
# tokens: sparśa-saṃcetanā-vijñā āhārāḥ sāsravāḥ triṣu manomayaḥ saṃbhavaiṣī gandharvaḥ ca antarābhavaḥ
S[SEM=<(?nutriments & ?intermediate)>] -> NUTRIMENTS[SEM=?nutriments] INTERMEDIATE[SEM=?intermediate]
NUTRIMENTS[SUPPLIED=prose, SEM=<(?names(?group) & ?nutriment(?group) & ?influx(?group) & ?realms(?group))>] -> THREE_NAMES[SEM=?group, PRED=?names] NUTRIMENT_WORD[CASE=nom, NUM=?n, GENDER=?g, SEM=?nutriment] WITH_INFLUX[CASE=nom, NUM=?n, GENDER=?g, SEM=?influx] IN_THREE[CASE=loc, NUM=pl, SEM=?realms]
THREE_NAMES[SEM=<mental_nutriments>, PRED=<\g.ContactVolitionCognition(g)>] -> 'sparśa-saṃcetanā-vijñā'
NUTRIMENT_WORD[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.NutrimentGroup(g)>] -> 'āhārāḥ'
WITH_INFLUX[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.WithInfluxGroup(g)>] -> 'sāsravāḥ'
IN_THREE[CASE=loc, NUM=pl, SEM=<\g.InThreeRealms(g)>] -> 'triṣu'
INTERMEDIATE[SUPPLIED=prose, SEM=<(?mind(?referent) & ?seeking(?referent) & ?gandharva(?referent))>] -> MIND_MADE[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?mind] SEEKING[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?seeking] GANDHARVA[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?gandharva] AND INTERMEDIATE_WORD[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?referent]
MIND_MADE[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<\x.MindMade(x)>] -> 'manomayaḥ'
SEEKING[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<\x.SeeksComingToBe(x)>] -> 'saṃbhavaiṣī'
GANDHARVA[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<\x.Gandharva(x)>] -> 'gandharvaḥ'
AND -> 'ca'
INTERMEDIATE_WORD[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<intermediate_becoming>] -> 'antarābhavaḥ'
```

```nltk-dep
'āhārāḥ' -> 'sparśa-saṃcetanā-vijñā' | 'sāsravāḥ' | 'triṣu' | 'antarābhavaḥ'
'antarābhavaḥ' -> 'manomayaḥ' | 'saṃbhavaiṣī' | 'gandharvaḥ' | 'ca'
```

The chart root covers nine normalized tokens. The dependency analysis is a
structural sketch, not another semantic derivation or a resolution of the
Bhāṣya's uncertain etymology of `gandharva`.

## 5. Translation

### Literal Translation
> Contact, volition, and Cognition are nutriments when with
> Influx, in the three realms. The intermediate existence is mind-made, one
> seeking birth, and a gandharva.

### Bhāṣya-informed study translation

> Contact, volition, and Cognition are nutriments with Influx in the three
> [realms]. Intermediate existence is mind-made, birth-seeking, and a
> gandharva.

## 6. Philosophical Translation

> A conditioned World is fed not only by matter but by encounter, purposive
> direction, and Cognition. These operations maintain beings
> already stationed in existence and support the transition seeking another
> embodiment. The intermediate mode is therefore a directed operation rather
> than an inert object between lives: generated from mind, oriented toward
> coming-to-be, and sustained as it faces a new station. What exhausts becoming
> does not feed it; what counts as nutriment is determined by the future that
> the operation maintains.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| sparśāhāra | contact nutriment | contact functioning to sustain an arisen conscious series |
| trikasaṃnipātaja | born from conjunction of the triad | Bhāṣya's explanation of contact |
| saṃcetanā / manaḥsaṃcetanā | volition / mental volition | third nutriment; identified as mental karma |
| manaskarma | mental karma | functional determination of volition |
| vijñānāhāra | differentiated-cognition nutriment | fourth nutriment; sustains conditioned becoming |
| sāsrava | with Influx | required status of these three as nutriments |
| anāsrava | without Influx | excluded because directed toward exhaustion of becoming |
| bhavāpoṣaṇa | fostering / nourishment of becoming | functional intension of nutriment |
| bhavakṣaya | exhaustion of becoming | contrary telos of Dharmas without Influx |
| bhūta sattva | already-arisen sentient individual | individual already established in rebirth |
| saṃbhavaiṣin | one seeking coming-to-be | intermediate existence oriented toward rebirth |
| antarābhava | intermediate existence | becoming between death and rebirth |
| manomaya | mind-made | generated from mind without initially appropriating semen, blood, or similar external material |
| manonirjāta | born from mind | Bhāṣya gloss of `manomaya` |
| gandharva | gandharva | scriptural designation retained without over-translating its local etymology |
| abhinirvṛtti | emergence / production toward rebirth | Bhāṣya-added designation of intermediate existence |
| upapattyabhimukha | facing toward rebirth | functional explanation of `abhinirvṛtti` |
| saṃyojana | fetter | relation used in the scriptural distinction between intermediate emergence and rebirth |

The four nutriments are now complete:

```text
1. kavaḍīkārāhāra     material or morsel nutriment
2. sparśāhāra         contact nutriment
3. manaḥsaṃcetanā     volitional nutriment
4. vijñānāhāra        differentiated-cognition nutriment
```

## 8. Logical Determination

**Reading the verse formula.** Contact, volition, and Vijñāna form a group
of nutriments with Influx, present in the three realms. Intermediate
Becoming is mind-made, seeks coming-to-be, and is called a gandharva. The
formula joins several predicates to one intermediate referent; it does not
define an eternal subject or decide the scriptural etymology.

```nltk-sem
nutriments : ContactVolitionCognition(mental_nutriments) & NutrimentGroup(mental_nutriments) & WithInfluxGroup(mental_nutriments) & InThreeRealms(mental_nutriments)
intermediate : MindMade(intermediate_becoming) & SeeksComingToBe(intermediate_becoming) & Gandharva(intermediate_becoming)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ContactVolitionCognition(mental_nutriments) & NutrimentGroup(mental_nutriments) & WithInfluxGroup(mental_nutriments) & InThreeRealms(mental_nutriments)) & (MindMade(intermediate_becoming) & SeeksComingToBe(intermediate_becoming) & Gandharva(intermediate_becoming))

# THEORY named_members
# EXPECT named_members T
all x.(MemberOf(x,mental_nutriments) <-> (x = contact_kind | x = volition_kind | x = cognition_kind))

# THEORY three_realms
# EXPECT three_realms T
all x.all y.((MemberOf(x,mental_nutriments) & Realm(y)) -> OccursIn(x,y))

# THEORY factors_without_influx
# EXPECT factors_without_influx T
WithoutInflux(pure_contact) & Contact(pure_contact) & -Nutriment(pure_contact) & WithInflux(conditioned_contact) & Contact(conditioned_contact) & Nutriment(conditioned_contact)

# THEORY contact_always_nutriment
# EXPECT contact_always_nutriment F
all x.(Contact(x) -> Nutriment(x))

# THEORY names_of_intermediate
# EXPECT names_of_intermediate T
MindMade(intermediate_becoming) & SeeksComingToBe(intermediate_becoming) & Gandharva(intermediate_becoming) & CalledEmergence(intermediate_becoming)

# THEORY support_and_orientation
# EXPECT support_and_orientation T
NutrimentSupports(nutriment,already_arisen) & NutrimentSupports(nutriment,birth_seeking) & ReportsBecomingExhaustion(vaibhasikas,pure_contact)
```

```nltk-valuation
mental_nutriments => group_d
intermediate_becoming => intermediate_d
contact_kind => contact_kind_d
volition_kind => volition_kind_d
cognition_kind => cognition_kind_d
pure_contact => pure_contact_d
conditioned_contact => conditioned_contact_d
nutriment => nutriment_d
already_arisen => arisen_d
birth_seeking => birth_seeking_d
vaibhasikas => vaibhasika_d
ContactVolitionCognition => {group_d}
NutrimentGroup => {group_d}
WithInfluxGroup => {group_d}
InThreeRealms => {group_d}
MindMade => {intermediate_d}
SeeksComingToBe => {intermediate_d}
Gandharva => {intermediate_d}
CalledEmergence => {intermediate_d}
MemberOf => {(contact_kind_d,group_d),(volition_kind_d,group_d),(cognition_kind_d,group_d)}
Realm => {desire_d,form_d,formless_d}
OccursIn => {(contact_kind_d,desire_d),(contact_kind_d,form_d),(contact_kind_d,formless_d),(volition_kind_d,desire_d),(volition_kind_d,form_d),(volition_kind_d,formless_d),(cognition_kind_d,desire_d),(cognition_kind_d,form_d),(cognition_kind_d,formless_d)}
WithoutInflux => {pure_contact_d}
WithInflux => {conditioned_contact_d}
Contact => {pure_contact_d,conditioned_contact_d}
Nutriment => {conditioned_contact_d,nutriment_d}
NutrimentSupports => {(nutriment_d,arisen_d),(nutriment_d,birth_seeking_d)}
ReportsBecomingExhaustion => {(vaibhasika_d,pure_contact_d)}
```

**What the checks say.** The member and realm relations enumerate the three
kinds across three realms in the finite valuation. They represent the
Bhāṣya's classification, not nine simultaneously occurring events. The
with-Influx group predicate is stipulated at group level; the example of
Contact with and without Influx shows why the broad name alone does not fix
nutriment-status. The Vaibhāṣikas explain exclusion of Dharmas without
Influx by their direction toward the exhaustion of Becoming; the model
records that explanation as attributed, not as an independently proven
causal rule.

The second group of predicates describes one intermediate Becoming by
several names. `CalledEmergence` is supplied by the Bhāṣya, not the verse.
The sūtra's already-arisen and birth-seeking classes explain why the text
turns to the intermediate state. The exact scriptural citations, local
etymology of `gandharva`, and distribution of the fourfold alternative remain
provisional in the paired study. The actual allocation of the four
nutriments to those two classes belongs to 3.41.

## 9. Interpretive Note

**Translation note.** The Bhāṣya identifies the three as Contact born from the
conjunction of Faculty, Condition, and Cognition; volition as mental action; and
Cognition itself. Their counterparts with Influx occur throughout the desire, Form,
and Formless realms; Dharmas without Influx are not nutriments because nutriment
fosters becoming whereas they work toward its exhaustion. The one seeking birth is
Intermediate Becoming: mind-made without first taking external reproductive
material, birth-seeking by its orientation to renewed arising, and called a
gandharva; it is also called *abhinirvṛtti*. The triadic genesis of contact, the
determination of volition as mental karma, the exclusion of factors without Influx,
and the explanations of the intermediate-existence names are Bhāṣya determinations.

At the project level, the four nutriments distinguish present maintenance from the conditions of renewed Becoming. The Bhāṣya's intermediate-mode analysis is source-bound and does not imply a permanent Agent; any Oculus model is an analogy, not Vasubandhu's terminology.

## 10. OWL++ Seed
```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_40
    a vak:Karika ;
    vak:continues vak:VAK_3_39 ;
    vak:completes vak:FourNutriments ;
    vak:identifies vak:IntermediateBecomingSeekingBirth .

vak:FourNutriments
    vak:hasMember vak:MorselNutriment, vak:ContactNutriment,
        vak:VolitionalNutriment, vak:DifferentiatedCognitionNutriment .

vak:ContactNutriment,
vak:VolitionalNutriment,
vak:DifferentiatedCognitionNutriment
    vak:hasInfluxStatus vak:WithInflux ;
    vak:occursInRealm vak:DesireRealm, vak:FormRealm,
        vak:FormlessRealm ;
    vak:hasFunction vak:FosteringOfBecoming .

vak:WithoutInfluxDharma
    vak:hasFunction vak:ExhaustionOfBecoming ;
    vak:isNot vak:Nutriment .

vak:IntermediateExistence
    vak:hasDesignation vak:MindMade, vak:BirthSeeking,
        vak:Gandharva, vak:EmergenceTowardRebirth ;
    vak:hasOrientation vak:TowardRebirth .

organon:IntermediateTransitionAgent
    a organon:ProjectInterpretation ;
    organon:hasProductionMode organon:MindGenerated ;
    organon:hasDirectedActivity organon:SeekingEmbodiment ;
    organon:sustainedBy organon:ConditionedNutriment ;
    organon:representedBy organon:GroundedSemanticViews .
```
