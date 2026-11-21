# VAK_3.04 — Realms, Destinies, and the Designation Sattva

## 1. Sanskrit (Devanāgarī)

```sanskrit
नरकादिस्वनामोक्ता गतयः पञ्च तेषु ताः ।
अक्लिष्टाव्याकृता एव सत्त्वाख्या नान्तराभवः ॥ ३.४ ॥
```

## 2. Sanskrit (IAST)

```text
narakādisvanāmoktā gatayaḥ pañca teṣu tāḥ /
akliṣṭāvyākṛtā eva sattvākhyā nāntarābhavaḥ // 3.4 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| narakādi-svanāmoktāḥ | nominative feminine plural compound | called by their own names beginning with naraka |
| gatayaḥ | nominative feminine plural of `gati` | destinies, courses of rebirth |
| pañca | numeral | five |
| teṣu | locative plural pronoun | among those, referring to the three Realms |
| tāḥ | nominative feminine plural pronoun | those five destinies |
| akliṣṭa-avyākṛtāḥ | nominative feminine plural compound | unafflicted and indeterminate |
| eva | restrictive particle | only, precisely |
| sattva-ākhyāḥ | nominative feminine plural compound | designated as beings |
| na | negation | not |
| antarā-bhavaḥ | nominative masculine singular compound | intermediate existence / intermediate becoming |

`Narakādi-svanāmoktāḥ` refers back to names already introduced rather than
deriving a new list. The verbal force of `gati`, from √`gam`, remains audible:
a destiny is a course or going, not merely a static place.

**Grammar tokens.** Sandhi is opened in verse order, while compounds remain single tokens. The metrical forms `narakādisvanāmoktā` and `sattvākhyā` are normalized with their nominative plural endings; `nāntarābhavaḥ` is opened as `na antarā-bhavaḥ`. The Sanskrit witness above remains unchanged.

```text
# tokens: narakādi-svanāmoktāḥ gatayaḥ pañca teṣu tāḥ akliṣṭa-avyākṛtāḥ eva sattva-ākhyāḥ na antarā-bhavaḥ
```

## 4. Grammar

The first half names five destinies, beginning with naraka, and locates them among the three Realms already discussed. The Bhāṣya names the five: naraka-being, animal, preta, deva, and human. *Teṣu* refers to those Realms; it does not say that the five destinies exhaust them.

The second half resumes the destinies with *tāḥ*. It predicates unafflicted-indeterminate status and the designation “being” of them. The restrictive *eva* qualifies their status: the verse says that the destinies are exclusively of this status, not that nothing else can have it. The final negation supplies the understood predicate “a destiny”: intermediate existence is not a destiny. It does not deny that intermediate existence exists.

The Bhāṣya specifies the status as non-obscured indeterminate, then reports a contrary account that admits wholesome or afflicted destinies. The grammar derives the verse's assertion; its contested interpretation belongs to the logical and interpretive discussion.

The feature grammar follows the normalized verse order. Nominative feminine plural agreement connects the destiny terms and their predicates. `REF` links the resumed *tāḥ* to that group; `SUPPLIED=prose` records the Bhāṣya's resolution of “those” as the three Realms and the contextual supply of “destiny” in the final clause. The semantic projection uses a predicate for the fivefold group and a universal statement about its members; it does not itself count five distinct members.

```nltk-fcfg
% start S
# tokens: narakādi-svanāmoktāḥ gatayaḥ pañca teṣu tāḥ akliṣṭa-avyākṛtāḥ eva sattva-ākhyāḥ na antarā-bhavaḥ
S[SEM=<(?first & ?second & ?excluded)>] -> FIRST[REF=?r, SEM=?first] SECOND[REF=?r, SEM=?second] EXCLUSION[SEM=?excluded]
FIRST[REF=?r, SEM=<(?names(?group) & ?count(?group) & ?location(?group))>] -> NAMED[CASE=nom, NUM=pl, GENDER=fem, SEM=?names] DESTINIES[CASE=nom, NUM=pl, GENDER=fem, REF=?r, SEM=?group] FIVE[SEM=?count] THERE[SUPPLIED=prose, SEM=?location]
NAMED[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.NamedFromNaraka(g)>] -> 'narakādi-svanāmoktāḥ'
DESTINIES[CASE=nom, NUM=pl, GENDER=fem, REF=destinies, SEM=<destiny_group>] -> 'gatayaḥ'
FIVE[SEM=<\g.FiveDestinies(g)>] -> 'pañca'
THERE[SUPPLIED=prose, SEM=<\g.WithinRealms(g,three_realms)>] -> 'teṣu'
SECOND[REF=?r, SEM=<?status(?group) & ?designation(?group)>] -> RESUME[CASE=nom, NUM=pl, GENDER=fem, REF=?r, SEM=?group] STATUS[CASE=nom, NUM=pl, GENDER=fem, SEM=?status] ONLY DESIGNATION[CASE=nom, NUM=pl, GENDER=fem, SEM=?designation]
RESUME[CASE=nom, NUM=pl, GENDER=fem, REF=destinies, SEM=<destiny_group>] -> 'tāḥ'
STATUS[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.all x.(MemberOf(x,g) -> UnafflictedIndeterminate(x))>] -> 'akliṣṭa-avyākṛtāḥ'
ONLY -> 'eva'
DESIGNATION[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.all x.(MemberOf(x,g) -> DesignatedBeing(x))>] -> 'sattva-ākhyāḥ'
EXCLUSION[SEM=<?neg(?subject)>] -> NOT[SUPPLIED=prose, SEM=?neg] INTERMEDIATE[CASE=nom, NUM=sg, GENDER=masc, SEM=?subject]
NOT[SUPPLIED=prose, SEM=<\x.-Destiny(x)>] -> 'na'
INTERMEDIATE[CASE=nom, NUM=sg, GENDER=masc, SEM=<intermediate_existence>] -> 'antarā-bhavaḥ'
```

```nltk-dep
'gatayaḥ' -> 'narakādi-svanāmoktāḥ' | 'pañca' | 'teṣu' | 'tāḥ' | 'antarā-bhavaḥ'
'tāḥ' -> 'akliṣṭa-avyākṛtāḥ'
'akliṣṭa-avyākṛtāḥ' -> 'eva'
'sattva-ākhyāḥ' -> 'tāḥ'
'antarā-bhavaḥ' -> 'na'
```

**Feature chart checkpoints.** `FIRST` spans [0, 4), `SECOND` [4, 8), `EXCLUSION` [8, 10), and the root [0, 10). The shared reference joins the two mentions of the destinies; the feature values constrain the stated agreement. The grammar gives `eva` a position in the status phrase; the projection expresses the status for every member but does not separately formalize every possible force of exclusivity. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Among those [Realms] are the five destinies, called by their own names
> beginning with naraka. They are exclusively unafflicted-indeterminate and
> designated as beings; intermediate existence is not [a destiny].

### Bhāṣya-informed study translation

> Among those [Realms] are five destinies, named from naraka onward. They
> are exclusively unafflicted-indeterminate and are designated as beings;
> intermediate existence is not one of them.

## 6. Philosophical Translation

> The World System contains five determinate courses of sentient placement.
> These destinies are not themselves moral acts but resultant configurations
> upon which the designation “being” is conferred. The transition between
> destinies is real within the system, yet it is not itself a destination.

This distinguishes the moral cause of placement, the resulting world-position,
the transition between positions, and the designation applied to the result.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| dhātu | Principle generally; Domain in the generic classification | in the specific compounds *kāmadhātu*, *rūpadhātu*, and *ārūpyadhātu*, use Desire Realm, Form Realm, and Formless Realm |
| gati | destiny / course | resultant course of sentient placement within a Realm |
| akliṣṭa | unafflicted | the destiny is not itself an affliction, even when its karmic cause was afflicted |
| avyākṛta | indeterminate | not itself ethically productive as wholesome or unwholesome |
| anivṛtāvyākṛta | non-obscured indeterminate | Bhāṣya precision for the status of a destiny |
| sattva-ākhya | designated as a being | conventional designation applied to a resultant Base-configuration |
| karmabhava | karmic becoming | causal activity producing a destiny; introduced through the Bhāṣya's sūtra citation |
| antarābhava | intermediate existence / intermediate becoming | transition between established destinies; a `bhava` but not a `gati` |
| vipāka | maturation-result | resultant dharmas upon which a destiny-designation is imposed |
| saṃkhyāṃ gacchati | receives a designation | Bhāṣya phrase explaining how “naraka-being” is predicated |

The distribution stated by the Bhāṣya is not symmetrical. The Desire Realm
contains four full destinies and part of the deva destiny; the Form Realm and
Formless Realm contain only portions of the deva destiny. The three Realms are
therefore broader than the five destinies and do not simply map one-to-one
onto them.

## 8. Logical Determination

**Reading the verse formula.** There is a five-destiny group, named from naraka onward, within the three Realms. Each member of that group is unafflicted-indeterminate and designated as a being; intermediate existence is not a destiny. The universal statements say **each destiny has the stated status**. They do not say that only destinies can be unafflicted-indeterminate or designated as beings.

```nltk-sem
status : \g.all x.(MemberOf(x,g) -> UnafflictedIndeterminate(x))
designation : \g.all x.(MemberOf(x,g) -> DesignatedBeing(x))
exclusion : \x.-Destiny(x)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(NamedFromNaraka(destiny_group) & FiveDestinies(destiny_group) & WithinRealms(destiny_group,three_realms)) & ((all x.(MemberOf(x,destiny_group) -> UnafflictedIndeterminate(x))) & (all x.(MemberOf(x,destiny_group) -> DesignatedBeing(x)))) & -Destiny(intermediate_existence)

# THEORY bhashya_outside_destiny
# EXPECT bhashya_outside_destiny T
InRealms(intermediate_existence,three_realms) & -Destiny(intermediate_existence)

# THEORY rejected_intermediate_destiny
# EXPECT rejected_intermediate_destiny F
Destiny(intermediate_existence) & InRealms(intermediate_existence,three_realms)

# THEORY alternative_reported
# EXPECT alternative_reported T
ReportsAlternative(others,wholesome_afflicted_destinies) & ReportsExclusiveStatus(vaibhashikas,destiny_group)

# THEORY rejected_only_destinies_indeterminate
# EXPECT rejected_only_destinies_indeterminate F
all x.(UnafflictedIndeterminate(x) -> MemberOf(x,destiny_group))
```

```nltk-valuation
destiny_group => destiny_set
three_realms => realm_group
intermediate_existence => intermediate
others => other_school
vaibhashikas => vaibhashika_school
wholesome_afflicted_destinies => alternative_view
NamedFromNaraka => {destiny_set}
FiveDestinies => {destiny_set}
WithinRealms => {(destiny_set,realm_group)}
MemberOf => {(hell_destiny,destiny_set),(animal_destiny,destiny_set),(preta_destiny,destiny_set),(deva_destiny,destiny_set),(human_destiny,destiny_set)}
UnafflictedIndeterminate => {hell_destiny,animal_destiny,preta_destiny,deva_destiny,human_destiny,other_indeterminate}
DesignatedBeing => {hell_destiny,animal_destiny,preta_destiny,deva_destiny,human_destiny}
Destiny => {hell_destiny,animal_destiny,preta_destiny,deva_destiny,human_destiny}
InRealms => {(intermediate,realm_group)}
ReportsAlternative => {(other_school,alternative_view)}
ReportsExclusiveStatus => {(vaibhashika_school,destiny_set)}
```

**What the checks say.** The model makes the verse's reading true, includes intermediate existence in the Realms while excluding it from destiny, and supplies an indeterminate item outside the destiny group to expose the overbroad “only destinies” reading. The final two school positions are represented as **reports**; the verse formula states the verse's position, not a resolution of their dispute.

The five members are present in the valuation, but `FiveDestinies` is a primitive predicate: the formula does not itself establish their distinctness, exhaustiveness, or cardinality. The universal statements alone could be vacuously true of an empty group; this particular model supplies members, while the fivefold claim remains stipulated. `DesignatedBeing` is a compact predicate for the verse's designation and does not model the whole Śāriputra discussion of Bases and designation.

The Bhāṣya distinguishes Realm, destiny, karmic becoming, and intermediate existence, and reports disagreement about whether separate mention of a cause proves exclusion. Those arguments are not derived from the grammar or settled by this finite model. The Organon transit interpretation remains in §9.

## 9. Interpretive Note

**Translation note.** The explicit five-member enumeration, “resultant,” and “non-obscured” are
Bhāṣya determinations. “Resultant configuration” anticipates the cited account
in which karmically matured Bases receive the designation of a being; it
does not translate a single word of the Kārikā.

The World System now acquires transit logic. A sentient continuity is not only
placed in a domain and destiny; it can pass between resultant configurations.
VAK 3.04 does not yet explain the mechanics of taking up or relinquishing a
body. It makes that later inquiry possible by separating destination from
transition and both from their karmic cause.

```text
settled embodiment and world-position
    gati

transition between embodied positions
    antarābhava

causal determination of the next position
    karmabhava
```

This gives a disciplined form to the project's live hypothesis:

```text
Rational Moral Agent
    acts within the World System
    generates determinate moral consequences
    undergoes transitions between embodied configurations

Subtle Transition Process
    mediates relinquishment and acquisition of embodiment
    is ordinarily hidden from the empirical agent
```

These capitalized terms are Organon constructions, not claims made by VAK
3.04. At this point the text has earned only the more modest structure:
`karmabhava`, `antarābhava`, `gati`, and the designation of a resultant being
are distinct. The subsequent verses must show whether and how intermediate
existence carries the continuity that takes up a new body.

The Śāriputra citation determines “being” as a designation upon the functioning
resultant complex. For the Rational Moral Agent, the relevant question is how
that role functions within morally generated placement and transition.

The large transition is therefore:

```text
World System as static map
    ↓
World System as moral-transitional process

placement
    requires a cause

change of placement
    requires a transition

designation of the resultant configuration
    requires a determinate resultant configuration
```

This is the internal bridge from Loka toward Karma. The World System is not
only Cosmic Frame; it is an ordered economy of morally generated placements
and transitions.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

vak:VAK_3_04 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:FiveDestinies .

loka:FiveDestinies a organon:DestinySystem ;
    organon:hasMember loka:NarakaGati,
        loka:TiryancGati,
        loka:PretaGati,
        loka:DevaGati,
        loka:ManusyaGati ;
    organon:hasMemberCount "5"^^xsd:integer ;
    organon:hasEthicalStatus organon:UnobscuredIndeterminate .

loka:Gati a organon:ResultPosition .
karma:Karmabhava a organon:GeneratingCause .
loka:Antarabhava a organon:TransitionalExistence .
loka:SattvaDesignation a organon:DesignationRule .

karma:Karmabhava organon:generates loka:Gati .
loka:Antarabhava organon:isNotA loka:Gati .

organon:WorldTransitSchema a organon:Schema ;
    organon:requires organon:Field,
        organon:GeneratingCause,
        organon:Transition,
        organon:ResultPosition,
        organon:ResultantConfigurationDesignation .

organon:RationalMoralAgent
    a organon:ProjectLevelRole ;
    organon:actsWithin organon:TamasicWorldSystem ;
    organon:undergoesTransition loka:Antarabhava .
```
