# VAK_3.20 — Samutpāda Across Three Births

## 1. Sanskrit (Devanāgarī)

```sanskrit
स प्रतीत्यसमुत्पादो द्वादशाङ्गस्त्रिकाण्डकः ।
पूर्वापरान्तयोर्द्वे द्वे मध्येऽष्टौ परिपूरिणः ॥ ३.२० ॥
```

## 2. Sanskrit (IAST)

```text
sa pratītyasamutpādo dvādaśāṅgas trikāṇḍakaḥ /
pūrvāparāntayor dve dve madhye 'ṣṭau paripūriṇaḥ // 3.20 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saḥ | nominative masculine singular pronoun | that; the Bhāṣya supplies the previously described Base-continuum as its antecedent |
| pratītya-samutpādaḥ | nominative masculine singular compound | the named samutpāda, specified by relation and articulated below |
| dvādaśa-aṅgaḥ | nominative masculine singular compound | twelve-membered |
| tri-kāṇḍakaḥ | nominative masculine singular compound | three-sectioned |
| pūrva-apara-antayoḥ | locative dual compound | at the prior and subsequent limits |
| dve dve | distributive numeral | two at each of the two limits |
| madhye | locative singular | in the middle section |
| aṣṭau | cardinal numeral | eight members |
| paripūriṇaḥ | genitive singular of *paripūrin* | for one who completes all the successive states, as the Bhāṣya explains |

**Grammar tokens.** Sandhi is opened in verse order: `sa` is normalized as `saḥ`, `dvādaśāṅgaḥ` as `dvādaśa-aṅgaḥ`, and `madhye ’ṣṭau` as `madhye aṣṭau`. The two occurrences of `dve` remain separate tokens. The Sanskrit witness above is unchanged. The antecedent and the scope of the completed course follow the Bhāṣya.

```text
# tokens: saḥ pratītya-samutpādaḥ dvādaśa-aṅgaḥ tri-kāṇḍakaḥ pūrva-apara-antayoḥ dve dve madhye aṣṭau paripūriṇaḥ
```

## 4. Grammar

The Bhāṣya takes *saḥ*, “that,” to refer back to the Base-continuum just described across three births. The first line identifies it as *pratītyasamutpāda*, twelve-membered and three-sectioned. The three adjectives and the named subject agree in nominative masculine singular.

The second line distributes the members: *dve dve* means two **at each** of the prior and subsequent limits; *aṣṭau* means eight in the middle. The final genitive, *paripūriṇaḥ*, qualifies the completed course. The Bhāṣya explains that the complete eight-member middle is for one who traverses all the successive states; it explicitly excludes certain cases. We should not silently generalize that scope to every birth.

The feature grammar preserves verse order. `REF` connects the resumed continuum with the distribution; `CASE=loc, NUM=dual` marks the two limits, while `CASE=gen` marks the one completing the course. `SEM` composes the first line's claims, the two-at-each-limit reading, and a conditional statement about the eight-member middle. `SUPPLIED=prose` records the Bhāṣya-informed antecedent and scope. The grammar records counts as predicates; the individual members and the alternative seven/five arrangement are supplied by the Bhāṣya and studied in §8.

```nltk-fcfg
% start S
# tokens: saḥ pratītya-samutpādaḥ dvādaśa-aṅgaḥ tri-kāṇḍakaḥ pūrva-apara-antayoḥ dve dve madhye aṣṭau paripūriṇaḥ
S[SEM=<(?identity & ?distribution)>] -> IDENTITY[REF=?r, SEM=?identity] DISTRIBUTION[REF=?r, SEM=?distribution]
IDENTITY[SUPPLIED=prose, REF=?r, SEM=<(ThreeBirthBaseContinuum(?subject) & ?name(?subject) & ?twelve(?subject) & ?three(?subject))>] -> THAT[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?subject] ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=?name] TWELVE[CASE=nom, NUM=sg, GENDER=masc, SEM=?twelve] THREE[CASE=nom, NUM=sg, GENDER=masc, SEM=?three]
THAT[CASE=nom, NUM=sg, GENDER=masc, REF=course, SEM=<samutpada>] -> 'saḥ'
ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.DependentArising(x)>] -> 'pratītya-samutpādaḥ'
TWELVE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.TwelveMembers(x)>] -> 'dvādaśa-aṅgaḥ'
THREE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.ThreeSections(x)>] -> 'tri-kāṇḍakaḥ'
DISTRIBUTION[SUPPLIED=prose, REF=course, SEM=<(?limits(samutpada) & all x.(?complete(x) -> ?middle(samutpada,x)))>] -> LIMITS[CASE=loc, NUM=dual, SEM=?limits] TWO TWO MIDDLE[CASE=loc, SEM=?middle] EIGHT COMPLETER[CASE=gen, SEM=?complete]
LIMITS[CASE=loc, NUM=dual, SEM=<\x.TwoAtEachLimit(x)>] -> 'pūrva-apara-antayoḥ'
TWO -> 'dve'
MIDDLE[CASE=loc, SEM=<\s x.EightMiddleFor(s,x)>] -> 'madhye'
EIGHT -> 'aṣṭau'
COMPLETER[CASE=gen, SEM=<\x.CompletesCourse(x)>] -> 'paripūriṇaḥ'
```

```nltk-dep
'pratītya-samutpādaḥ' -> 'saḥ' | 'dvādaśa-aṅgaḥ' | 'tri-kāṇḍakaḥ' | 'pūrva-apara-antayoḥ' | 'madhye'
'pūrva-apara-antayoḥ' -> 'dve'
'madhye' -> 'aṣṭau' | 'paripūriṇaḥ'
```

**Feature chart checkpoints.** `IDENTITY` spans [0, 4), `DISTRIBUTION` [4, 10), and the root [0, 10). The `IDENTITY` rule records the Bhāṣya's antecedent without adding a Sanskrit token. The grammar's shared reference connects the named course and its distribution. Dependency checking covers vocabulary, not both individual occurrences of `dve`, and does not derive the semantics.

## 5. Translation

### Literal Translation
> That conditioned arising is twelve-membered and three-sectioned: two at
> each of the prior and subsequent limits, and eight in the middle for one
> who completes the course.

### Bhāṣya-informed study translation

> That conditioned arising is twelve-membered and three-sectioned: two
> members at each of the prior and later limits, and eight in the middle for
> one who completes [the course].

## 6. Philosophical Translation

> The Base-continuum already described across three births is conditioned
> arising, articulated into twelve members and three temporal sections. Two
> members mark the prior limit, eight occupy the present middle of a
> complete course, and two mark the subsequent limit.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this passage |
|---|---|---|
| `pratītya-samutpāda` | conditioned arising | the twelve-member course under its conditions |
| `dvādaśāṅga` | twelve-membered | the count of members in the arrangement |
| `trikāṇḍaka` | three-sectioned | past, present, and future births, as specified by the Bhāṣya |
| `pūrvāparāntayoḥ` | at the prior and subsequent limits | two members at each temporal boundary |
| `paripūriṇaḥ` | for one who completes the course | limits the complete eight-member middle; the Bhāṣya excludes one who dies in the interval and those in the Form or Formless Realms |
| `vijñāna` | Discriminative Cognition | one of the eight members in the present middle |

## 8. Logical Determination

**Reading the verse formula.** The previously described three-birth Base-continuum is dependent arising: it has twelve members and three sections, with two members at each limit. For anyone completing the course, eight members are in the middle. The last clause is conditional: it does not assert that the full eight-member middle occurs in every birth.

```nltk-sem
identity : ThreeBirthBaseContinuum(samutpada) & DependentArising(samutpada) & TwelveMembers(samutpada) & ThreeSections(samutpada)
limits : TwoAtEachLimit(samutpada)
middle : all x.(CompletesCourse(x) -> EightMiddleFor(samutpada,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ThreeBirthBaseContinuum(samutpada) & DependentArising(samutpada) & TwelveMembers(samutpada) & ThreeSections(samutpada)) & (TwoAtEachLimit(samutpada) & all x.(CompletesCourse(x) -> EightMiddleFor(samutpada,x)))

# THEORY complete_course_witness
# EXPECT complete_course_witness T
CompletesCourse(complete_case) & DesireRealmCourse(complete_case) & EightMiddleFor(samutpada,complete_case)

# THEORY excluded_examples
# EXPECT excluded_examples T
DiesInInterval(interval_case) & -CompletesCourse(interval_case) & FormRealmCourse(form_case) & -CompletesCourse(form_case) & FormlessRealmCourse(formless_case) & -CompletesCourse(formless_case)

# THEORY three_section_partition
# EXPECT three_section_partition T
all x.(Member(x) <-> (PastPart(x) | MiddlePart(x) | FuturePart(x)))
all x.-((PastPart(x) & MiddlePart(x)) | (PastPart(x) & FuturePart(x)) | (MiddlePart(x) & FuturePart(x)))

# THEORY alternate_two_section_partition
# EXPECT alternate_two_section_partition T
all x.(Member(x) <-> (FormerPart(x) | LatterPart(x)))
all x.-(FormerPart(x) & LatterPart(x))

# THEORY bhashya_limits
# EXPECT bhashya_limits T
PastPart(ignorance) & PastPart(formations) & FuturePart(birth) & FuturePart(aging_death) & MiddlePart(cognition) & MiddlePart(name_form) & MiddlePart(six_essences) & MiddlePart(contact) & MiddlePart(feeling) & MiddlePart(craving) & MiddlePart(appropriation) & MiddlePart(becoming)

# THEORY two_section_hinge
# EXPECT two_section_hinge T
FormerPart(feeling) & -LatterPart(feeling) & LatterPart(craving) & -FormerPart(craving)

# THEORY rejected_every_case_completes
# EXPECT rejected_every_case_completes F
all x.((DesireRealmCourse(x) | FormRealmCourse(x) | FormlessRealmCourse(x) | DiesInInterval(x)) -> CompletesCourse(x))
```

```nltk-valuation
samutpada => dependent_course
complete_case => completed_person
interval_case => interval_person
form_case => form_person
formless_case => formless_person
ignorance => ignorance_member
formations => formations_member
cognition => cognition_member
name_form => name_form_member
six_essences => six_essences_member
contact => contact_member
feeling => feeling_member
craving => craving_member
appropriation => appropriation_member
becoming => becoming_member
birth => birth_member
aging_death => aging_death_member
ThreeBirthBaseContinuum => {dependent_course}
DependentArising => {dependent_course}
TwelveMembers => {dependent_course}
ThreeSections => {dependent_course}
TwoAtEachLimit => {dependent_course}
CompletesCourse => {completed_person}
EightMiddleFor => {(dependent_course,completed_person)}
DesireRealmCourse => {completed_person}
DiesInInterval => {interval_person}
FormRealmCourse => {form_person}
FormlessRealmCourse => {formless_person}
Member => {ignorance_member,formations_member,cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,craving_member,appropriation_member,becoming_member,birth_member,aging_death_member}
PastPart => {ignorance_member,formations_member}
MiddlePart => {cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,craving_member,appropriation_member,becoming_member}
FuturePart => {birth_member,aging_death_member}
FormerPart => {ignorance_member,formations_member,cognition_member,name_form_member,six_essences_member,contact_member,feeling_member}
LatterPart => {craving_member,appropriation_member,becoming_member,birth_member,aging_death_member}
```

**What the checks say.** The first partition divides the modeled members into past, middle, and future; the second divides the same members into the former seven, through Feeling, and latter five, beginning with Craving. Separate extension-count checks verify the finite valuation's 2 / 8 / 2 and 7 / 5 sizes. The FOL partition formulas check coverage and non-overlap, but do not themselves state exact cardinalities. `TwelveMembers`, `ThreeSections`, `TwoAtEachLimit`, and `EightMiddleFor` are stipulated predicates in the verse projection, not counts derived by the parse.

The model includes a completed Desire Realm course and examples of the cases the Bhāṣya excludes from the **complete eight-member middle**. This does not deny dependent arising to an excluded case, or establish the nature of its entire course. The witness also prevents the conditional from being true only because no one in the model completes the course.

The prose names the members and specifies the two alternative arrangements; it leaves the precise assignment of “cause” and “result” to the two limits insufficiently explicit for a further formal mapping here. The formulas classify members; they do not yet formalize all twelve causal links or prove that the three births exhaust other ways of analyzing dependent arising. The following verse begins the detailed definition of the members.

## 9. Interpretive Note

**Translation note.** The past, present, and future sections are temporal divisions, not the
three BEP projections. The Bhāṣya's “person” marks the scope of the complete
course, not a separate traveler. It excludes one who dies in the interval
and those in the Form or Formless Realms. The Bhāṣya names Discriminative
Cognition as one member; the Kośa's wider account of Vijñāna joining and
governing Perception and Conception is not expanded here. Keep it distinct
from consciousness (*citta*) and Mind (*manas*).

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .

vak:VAK_3_20
    a vak:Karika ;
    vak:hasTopic vak:Samutpada ;
    vak:hasMemberCount 12 ;
    vak:hasSectionCount 3 ;
    vak:hasDistribution "2/8/2" ;
    vak:hasPriorSection vak:PastBirth ;
    vak:hasMiddleSection vak:PresentBirth ;
    vak:hasSubsequentSection vak:FutureBirth ;
    vak:hasScope vak:CompletedMiddleCourse .

vak:Samutpada
    a loka:ThreeSectionArticulation ;
    vak:articulates vak:ThreeBirthBaseContinuum .

vak:PastBirth
    a vak:TemporalSection ;
    vak:hasMemberCount 2 ;
    vak:hasMember vak:Avidya, vak:Samskara .

vak:PresentBirth
    a vak:TemporalSection ;
    vak:hasMemberCount 8 ;
    vak:hasMember vak:Vijnana, vak:Namarupa, vak:SixEssences,
        vak:Sparsa, vak:Vedana, vak:Trsna, vak:Upadana, vak:Bhava .

vak:FutureBirth
    a vak:TemporalSection ;
    vak:hasMemberCount 2 ;
    vak:hasMember vak:Jati, vak:Jaramarana .

vak:CompletedMiddleCourse
    a vak:ScopeCondition ;
    vak:qualifies vak:PresentBirth .
```
