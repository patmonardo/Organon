# VAK_3.28 — Causal Relation and Ignorance as an Operative Contrary

## 1. Sanskrit (Devanāgarī)

```sanskrit
हेतुरत्र समुत्पादः समुत्पन्नः फलं मतम् ।
विद्याविपक्षो धर्मोऽन्योऽविद्यामित्रानृतादिवत् ॥ ३.२८ ॥
```

The supplied Devanāgarī reads `समुत्पन्नः`. The Bhāṣya's Kārikā citation and
the syntax support neuter `समुत्पन्नं`, corresponding to `फलं मतम्`. The
supplied witness is preserved above; the IAST below follows the
Bhāṣya-supported form.

## 2. Sanskrit (IAST)

```text
hetur atra samutpādaḥ samutpannaṃ phalaṃ matam /
vidyāvipakṣo dharmo 'nyo 'vidyāmitrānṛtādivat // 3.28 //
```

The second half resolves as:

```text
vidyā-vipakṣaḥ dharmaḥ anyaḥ avidyā
amitra-anṛta-ādi-vat
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| hetuḥ | nominative masculine singular | cause / ground; role assigned here to `samutpāda` |
| atra | indeclinable | here; within the sūtra's intended distinction |
| samutpādaḥ | nominative masculine singular | dependent arising considered in its causal role |
| samutpannam | nominative neuter singular | what has arisen dependently; result-role |
| phalam | nominative neuter singular | result / fruit |
| matam | nominative neuter singular past participle | regarded; intended; held |
| vidyāvipakṣaḥ | nominative masculine singular compound | opposed to `vidyā`; contrary to knowledge |
| dharmaḥ | nominative masculine singular | operative determination |
| anyaḥ | nominative masculine singular | another; distinct |
| avidyā | nominative feminine singular | ignorance; distinct factor opposed to `vidyā` |
| amitra | compound member | enemy; a determinate opponent, not merely a non-friend |
| anṛta | compound member | untruth; determinate contrary of truth |
| ādivat | indeclinable comparative suffix | as in these and similar negative compounds |

**Grammar tokens.** Sandhi is opened in verse order: `hetur atra` becomes `hetuḥ atra`, and `dharmo ’nyo ’vidyāmitrānṛtādivat` is divided into its words. `samutpannam` follows the Bhāṣya-supported neuter reading identified in §1–2; the different Devanāgarī witness remains visible above.

```text
# tokens: hetuḥ atra samutpādaḥ samutpannam phalam matam vidyā-vipakṣaḥ dharmaḥ anyaḥ avidyā amitra-anṛta-ādivat
```

## 4. Grammar

The first half gives two nominal determinations: here *samutpāda* is the cause, and *samutpanna* is regarded as the result. The Bhāṣya presents this as the sūtra-intended distinction: one member can be called a result relative to its condition and a cause relative to what it conditions. The relation of reference changes; the commentary compares one person being a son and a father in different relations.

The second half says that Ignorance is another Dharma opposed to Knowledge, with enemy and untruth as examples of an opposed sense. The Bhāṣya argues against two readings: Ignorance as every non-knowledge item, and Ignorance as mere absence of Knowledge. It presents Ignorance as a distinct operative contrary. Those are arguments in the commentary, not conclusions established by the grammar alone.

The feature grammar follows normalized verse order. Nominative masculine singular features constrain the cause and *samutpāda*; nominative neuter singular features constrain the arisen, result, and “regarded.” In the second half, the masculine words describe a *dharma*, while the name *avidyā* is feminine: the grammar keeps their features distinct rather than forcing the two nouns to agree in gender. `SUPPLIED=prose` records the contextual member-role reading and the commentary's construal of the contrary. `SEM` gives the two judgments; the relational illustration and rival interpretation are studied in §8.

```nltk-fcfg
% start S
# tokens: hetuḥ atra samutpādaḥ samutpannam phalam matam vidyā-vipakṣaḥ dharmaḥ anyaḥ avidyā amitra-anṛta-ādivat
S[SEM=<(?roles & ?ignorance)>] -> ROLES[SEM=?roles] IGNORANCE_CLAUSE[SEM=?ignorance]
ROLES[SUPPLIED=prose, SEM=<(?cause(?source) & ?arising(?source) & ?arisen(?result) & ?regarded(?result))>] -> CAUSE[CASE=nom, NUM=sg, GENDER=masc, SEM=?cause] HERE ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=?source, NAME=?arising] ARISEN[CASE=nom, NUM=sg, GENDER=neut, SEM=?result, NAME=?arisen] RESULT[CASE=nom, NUM=sg, GENDER=neut, SEM=?regarded] REGARDED[CASE=nom, NUM=sg, GENDER=neut]
CAUSE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.CauseRole(x)>] -> 'hetuḥ'
HERE -> 'atra'
ARISING[CASE=nom, NUM=sg, GENDER=masc, SEM=<cause_member>, NAME=<\x.DependentArisingRole(x)>] -> 'samutpādaḥ'
ARISEN[CASE=nom, NUM=sg, GENDER=neut, SEM=<result_member>, NAME=<\x.DependentlyArisenRole(x)>] -> 'samutpannam'
RESULT[CASE=nom, NUM=sg, GENDER=neut, SEM=<\x.RegardedAsResult(x)>] -> 'phalam'
REGARDED[CASE=nom, NUM=sg, GENDER=neut] -> 'matam'
IGNORANCE_CLAUSE[SUPPLIED=prose, SEM=<(?opposed(?name) & ?dharma(?name) & ?distinct(?name) & ?kind(?name) & ?analogy(?name))>] -> OPPOSED[CASE=nom, NUM=sg, GENDER=masc, SEM=?opposed] DHARMA[CASE=nom, NUM=sg, GENDER=masc, SEM=?dharma] OTHER[CASE=nom, NUM=sg, GENDER=masc, SEM=?distinct] IGNORANCE[CASE=nom, NUM=sg, GENDER=fem, SEM=?name, KIND=?kind] ANALOGY[SEM=?analogy]
OPPOSED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.OpposedTo(x,knowledge)>] -> 'vidyā-vipakṣaḥ'
DHARMA[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.Dharma(x)>] -> 'dharmaḥ'
OTHER[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.DistinctContrary(x)>] -> 'anyaḥ'
IGNORANCE[CASE=nom, NUM=sg, GENDER=fem, SEM=<ignorance>, KIND=<\x.Ignorance(x)>] -> 'avidyā'
ANALOGY[SEM=<\x.IllustratedByOpposition(x)>] -> 'amitra-anṛta-ādivat'
```

```nltk-dep
'samutpādaḥ' -> 'hetuḥ' | 'atra' | 'samutpannam' | 'avidyā'
'samutpannam' -> 'phalam' | 'matam'
'avidyā' -> 'vidyā-vipakṣaḥ' | 'dharmaḥ' | 'anyaḥ' | 'amitra-anṛta-ādivat'
```

**Feature chart checkpoints.** `ROLES` spans [0, 6), `IGNORANCE_CLAUSE` [6, 11), and the root [0, 11). The two nominal predications have separate masculine and neuter feature values; the second clause preserves the masculine *dharma* and feminine *avidyā*. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Here dependent arising is the cause, while the dependently arisen is
> regarded as the result. Avidyā is another dharma opposed to vidyā, as with
> an enemy, untruth, and similar expressions.

### Bhāṣya-informed study translation

> Here, dependent arising is the cause, and what is dependently arisen is held
> to be the result. Ignorance is a distinct dharma contrary to knowledge, as
> an enemy to a friend, untruth to truth, and the like.

## 6. Philosophical Translation

> Cause and result are not intrinsic labels fixed permanently upon separate
> members. A determination is result relative to what conditions it and cause
> relative to what it conditions. Within this relational process, ignorance
> cannot be an empty absence. It is an operative contrary of knowledge whose
> causal efficacy allows distorted determination to enter the generative law
> of the World System.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| pratītyasamutpāda / samutpāda | dependent arising | a member considered in its cause-role |
| pratītyasamutpanna / samutpanna | dependently arisen | a member considered in its result-role |
| hetu | cause / ground | relational function of conditioning another member |
| phala | result / fruit | relational function of having arisen from conditions |
| sūtrābhiprāya | intention of the sūtra | Bhāṣya's level for the cause/result distinction |
| apekṣā | relation / reference | that relative to which a causal role is assigned |
| apekṣābheda | difference of relation | allows one member to be both result and cause without disorder |
| vidyā | knowledge | positive determination to which avidyā stands opposed |
| avidyā | ignorance | distinct operative factor contrary to knowledge |
| vipakṣa | opponent / contrary | positive opposition rather than mere absence |
| pratidvandvin | adversarial counterpart | Bhāṣya's further specification of opposed determination |
| dharmāntara | another / distinct dharma | excludes both mere absence and every arbitrary non-knowledge factor |
| pratyayabhāva | function as a condition | reason ignorance must possess causal-operational status |
| saṃyojana | fetter | scriptural functional name for avidyā cited by the Bhāṣya |
| bandhana | bond / bondage | scriptural functional name for avidyā |
| anuśaya | latent tendency | scriptural functional name for avidyā |
| ogha | flood | scriptural functional name for avidyā |
| yoga | yoke / bond | scriptural functional name for avidyā in this passage |

The two rejected definitions are:

```text
avidyā = everything that is not vidyā
    rejected as too broad

avidyā = mere absence of vidyā
    rejected as incapable of the conditioned functions assigned to it
```

## 8. Logical Determination

**Reading the verse formula.** In the sūtra-intended distinction, a member as cause is called dependent arising, while a member as result is regarded as dependently arisen. Ignorance is a distinct Dharma opposed to Knowledge, illustrated by the relation of an enemy to a friend and untruth to truth. The first formula uses `cause_member` and `result_member` as contextual role labels; it does not say that the two must be numerically different members.

```nltk-sem
cause : CauseRole(cause_member) & DependentArisingRole(cause_member)
result : DependentlyArisenRole(result_member) & RegardedAsResult(result_member)
ignorance : OpposedTo(ignorance,knowledge) & Dharma(ignorance) & DistinctContrary(ignorance) & Ignorance(ignorance)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CauseRole(cause_member) & DependentArisingRole(cause_member) & DependentlyArisenRole(result_member) & RegardedAsResult(result_member)) & (OpposedTo(ignorance,knowledge) & Dharma(ignorance) & DistinctContrary(ignorance) & Ignorance(ignorance) & IllustratedByOpposition(ignorance))

# THEORY bhashya_relative_roles
# EXPECT bhashya_relative_roles T
Conditions(prior_member,middle_member) & Conditions(middle_member,later_member) & ResultRelativeTo(middle_member,prior_member) & CauseRelativeTo(middle_member,later_member)

# THEORY rejected_same_reference_for_roles
# EXPECT rejected_same_reference_for_roles F
ResultRelativeTo(middle_member,prior_member) & CauseRelativeTo(middle_member,prior_member)

# THEORY eye_is_not_ignorance
# EXPECT eye_is_not_ignorance T
NotKnowledge(eye_faculty) & -Ignorance(eye_faculty)

# THEORY rejected_all_nonknowledge_is_ignorance
# EXPECT rejected_all_nonknowledge_is_ignorance F
all x.(NotKnowledge(x) -> Ignorance(x))

# THEORY ignorance_as_condition
# EXPECT ignorance_as_condition T
Ignorance(ignorance) & FunctionsAsCondition(ignorance) & -MereAbsence(ignorance)

# THEORY competing_explanation_reported
# EXPECT competing_explanation_reported T
ReportsLawfulnessReading(sautrantikas,dependent_arising) & ChallengesStageAccount(sautrantikas,stage_account)
```

```nltk-valuation
cause_member => causal_member
result_member => resultant_member
ignorance => ignorance_dharma
knowledge => knowledge_term
prior_member => prior_dharma
middle_member => middle_dharma
later_member => later_dharma
eye_faculty => eye_dharma
sautrantikas => sautrantika_school
dependent_arising => dependent_arising_term
stage_account => stage_presentation
CauseRole => {causal_member}
DependentArisingRole => {causal_member}
DependentlyArisenRole => {resultant_member}
RegardedAsResult => {resultant_member}
OpposedTo => {(ignorance_dharma,knowledge_term)}
Dharma => {ignorance_dharma}
DistinctContrary => {ignorance_dharma}
Ignorance => {ignorance_dharma}
IllustratedByOpposition => {ignorance_dharma}
Conditions => {(prior_dharma,middle_dharma),(middle_dharma,later_dharma)}
ResultRelativeTo => {(middle_dharma,prior_dharma)}
CauseRelativeTo => {(middle_dharma,later_dharma)}
NotKnowledge => {eye_dharma,ignorance_dharma}
FunctionsAsCondition => {ignorance_dharma}
MereAbsence => {}
ReportsLawfulnessReading => {(sautrantika_school,dependent_arising_term)}
ChallengesStageAccount => {(sautrantika_school,stage_presentation)}
```

**What the checks say.** The model gives one middle member a result-role relative to an earlier member and a cause-role relative to a later one. Those relationships are stipulated together; the formula does not derive the role names from `Conditions` by a general axiom. Its false example checks the commentary's warning that the two roles are not assigned relative to the same reference in this illustration.

The eye-Faculty example is the Bhāṣya's counterexample to defining Ignorance as everything that is not Knowledge: the eye is not Knowledge but is not thereby Ignorance. The model also records the commentary's view that Ignorance functions as a condition and is not a mere absence. It does not prove that an absence can never function causally, or independently establish the doctrine through finite satisfaction.

The Sautrāntika reading and its challenge to the stage account are represented as **reported positions**. In the long Bhāṣya, the Sautrāntikas press the explicit sūtra definitions and understand dependent arising as lawfulness; other proponents discuss whether the law is unconditioned. The prose also debates the grammar of *pratītyasamutpāda*, the double causal formula, and the full sequence. Those arguments are not settled by this verse formula. The second half's further question—whether Ignorance is defective *prajñā*—begins in 3.29.

## 9. Interpretive Note

**Translation note.** The Bhāṣya applies the cause/result distinction relationally:
a member may be result in one relation and cause in another, without changing its
identity. It treats Ignorance as a distinct operative dharma, not merely everything
other than knowledge or the bare absence of knowledge. Relational role, the
rejection of two alternative definitions of ignorance, and its status as an
operative condition are Bhāṣya determinations.

The project-level reading takes cause and result as relational functions and
avidyā as an operative contrary to vidyā, not a mere absence of information.
The Bhāṣya's direct claims remain specific: a Dharma's causal role varies by
relation, and ignorance is a conditioned affliction distinct from knowledge.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_28
    a vak:Karika ;
    vak:continues vak:VAK_3_27 ;
    vak:distinguishesRole vak:CauseRole, vak:ResultRole ;
    vak:defines vak:AvidyaAsOperativeContrary .

vak:CauseRole
    a organon:RelationalFunction ;
    vak:hasDesignation vak:Pratityasamutpada ;
    organon:relativeTo vak:ConditionedConsequence .

vak:ResultRole
    a organon:RelationalFunction ;
    vak:hasDesignation vak:Pratityasamutpanna ;
    organon:relativeTo vak:CausalGround .

vak:ApeksaBheda
    a organon:RelationDifference ;
    organon:allows vak:OneMember ;
    organon:toBear vak:CauseRole, vak:ResultRole .

vak:AvidyaAsOperativeContrary
    a vak:AfflictiveDharma ;
    vak:opposes vak:Vidya ;
    vak:functionsAs vak:Condition ;
    vak:isNot vak:MereAbsenceOfVidya .

organon:TransformativeCounteraction
    a organon:ProjectResearchDirection ;
    organon:opposes vak:AvidyaAsOperativeContrary ;
    organon:requires organon:MoreThanInformationAddition .
```
