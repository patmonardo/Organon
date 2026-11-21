# VAK_3.25 — Stage-Naming and the Removal of Temporal Confusion

## 1. Sanskrit (Devanāgarī)

```sanskrit
आवस्थिकः किलेष्टोऽयं प्राधान्यात्त्वङ्गकीर्तनम् ।
पूर्वापरान्तमध्येषु संमोहविनिवृत्तये ॥ ३.२५ ॥
```

## 2. Sanskrit (IAST)

```text
āvasthikaḥ kileṣṭo 'yaṃ prādhānyāt tv aṅgakīrtanam /
pūrvāparāntamadhyeṣu saṃmohavinivṛttaye // 3.25 //
```

The compact sandhi resolves as:

```text
kila + iṣṭaḥ          → kileṣṭaḥ
prādhānyāt + tu       → prādhānyāt tv
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| āvasthikaḥ | nominative masculine singular adjective | stage-based; consisting in complex five-Base stages |
| kila | reportive particle | it is said; according to the received determination |
| iṣṭaḥ | nominative masculine singular past participle | intended; accepted |
| ayam | nominative masculine singular pronoun | this presentation of dependent origination |
| prādhānyāt | ablative neuter singular | because of predominance |
| tu | adversative/explanatory particle | but; however; introduces the naming rule |
| aṅgakīrtanam | nominative neuter singular compound | naming or designation of a member |
| pūrvāparāntamadhyeṣu | locative plural compound | concerning the prior limit, subsequent limit, and middle |
| saṃmoha | compound member | confusion; failure to comprehend temporal continuity correctly |
| vinivṛttaye | dative feminine singular action noun | for removal; gives the intended purpose |

`Kila` matters: the verse reports the stage-based presentation as the one
intended in the sūtra; it need not assert that this is the sole exhaustive
form of dependent origination.

**Grammar tokens.** Sandhi is opened in verse order: `kileṣṭo ’yaṃ` becomes `kila iṣṭaḥ ayam`, and `prādhānyāt tv aṅga-` becomes `prādhānyāt tu aṅga-`. Compounds remain single tokens; the Sanskrit witness above is unchanged. The presentation resumed by `ayam` and the three temporal references are interpreted with the Bhāṣya.

```text
# tokens: āvasthikaḥ kila iṣṭaḥ ayam prādhānyāt tu aṅga-kīrtanam pūrva-apara-anta-madhyeṣu saṃmoha-vinivṛttaye
```

## 4. Grammar

The verse makes three connected determinations. First, **this** presentation of dependent arising is said to be intended as stage-based. `Kila` marks the formulation as reported. The Bhāṣya contrasts several analyses and identifies the stage-based account as the one intended in the sūtra under discussion; the verse does not thereby say that no other analysis exists.

Second, the naming of a member is because of **predominance**. The commentary asks why one name, such as Ignorance, is used if a member is a five-Base stage. Its answer is that the predominant determination names the whole stage. Naming a stage is therefore not the same as saying that its other constituents are absent or identical to the name.

Third, the presentation is directed toward removing confusion about the prior limit, subsequent limit, and middle. The locative phrase names what the confusion concerns; the dative states the purpose. The Bhāṣya gives concrete questions about past, future, and present and cites right seeing through *prajñā*.

The feature grammar follows normalized verse order. Nominative masculine singular features link “stage-based,” “intended,” and “this.” `CASE=abl` marks predominance as the stated reason for naming; `CASE=loc` marks the temporal references, and `CASE=dat` the purpose. `VOICE=reported` records *kila*. `SUPPLIED=prose` identifies the resumed presentation and expands the temporal references. The `SEM` projection records the intended mode, naming principle, and purpose; it does not prove that a particular use of the model has removed confusion.

```nltk-fcfg
% start S
# tokens: āvasthikaḥ kila iṣṭaḥ ayam prādhānyāt tu aṅga-kīrtanam pūrva-apara-anta-madhyeṣu saṃmoha-vinivṛttaye
S[SEM=<(?mode & ?naming & ?purpose)>] -> MODE[SEM=?mode] NAMING[SEM=?naming] PURPOSE[SEM=?purpose]
MODE[SUPPLIED=prose, VOICE=reported, SEM=<(?stage(?account) & ?intended(?account))>] -> STAGE_BASED[CASE=nom, NUM=sg, GENDER=masc, SEM=?stage] REPORT[VOICE=reported] INTENDED[CASE=nom, NUM=sg, GENDER=masc, SEM=?intended] THIS[CASE=nom, NUM=sg, GENDER=masc, SEM=?account]
STAGE_BASED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.StageBased(x)>] -> 'āvasthikaḥ'
REPORT[VOICE=reported] -> 'kila'
INTENDED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.ReportedIntended(x)>] -> 'iṣṭaḥ'
THIS[CASE=nom, NUM=sg, GENDER=masc, SEM=<stage_account>] -> 'ayam'
NAMING[SUPPLIED=prose, SEM=<?rule(stage_account)>] -> PREDOMINANCE[CASE=abl, SEM=?rule] CONTRAST NAMING_NOUN[CASE=nom, NUM=sg, GENDER=neut]
PREDOMINANCE[CASE=abl, SEM=<\x.MembersNamedByPredominance(x)>] -> 'prādhānyāt'
CONTRAST -> 'tu'
NAMING_NOUN[CASE=nom, NUM=sg, GENDER=neut] -> 'aṅga-kīrtanam'
PURPOSE[SUPPLIED=prose, SEM=<(?purpose(stage_account) & ?scope(temporal_confusion))>] -> TEMPORAL_LIMITS[CASE=loc, NUM=pl, SEM=?scope] REMOVAL[CASE=dat, SEM=?purpose]
TEMPORAL_LIMITS[CASE=loc, NUM=pl, SEM=<\c.(Concerns(c,prior_limit) & Concerns(c,subsequent_limit) & Concerns(c,middle))>] -> 'pūrva-apara-anta-madhyeṣu'
REMOVAL[CASE=dat, SEM=<\x.HasPurpose(x,removal_of_confusion)>] -> 'saṃmoha-vinivṛttaye'
```

```nltk-dep
'ayam' -> 'āvasthikaḥ' | 'kila' | 'iṣṭaḥ' | 'aṅga-kīrtanam'
'aṅga-kīrtanam' -> 'prādhānyāt' | 'tu' | 'saṃmoha-vinivṛttaye'
'saṃmoha-vinivṛttaye' -> 'pūrva-apara-anta-madhyeṣu'
```

**Feature chart checkpoints.** `MODE` spans [0, 4), `NAMING` [4, 7), `PURPOSE` [7, 9), and the root [0, 9). The reported-voice feature records *kila*; the FOL projection treats `ReportedIntended` as a predicate and does not model a speaker's speech act. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> This is said to be intended as stage-based; the naming of a member, however,
> is due to predominance—for the removal of confusion concerning the prior
> limit, subsequent limit, and middle.

### Bhāṣya-informed study translation

> This is said to be intended as a stage-based [account]; members are named
> according to predominance to remove confusion about the prior limit, the
> later limit, and the middle.

## 6. Philosophical Translation

> The Base sequence now reflects into its governing principle. A stage
> is a complex whole; its name expresses the determination governing that
> whole, not an isolated component extracted from it. The twelve-member,
> three-section model is selected because its form answers a determinate
> cognitive need: it renders past inheritance, present mediation, and future
> result intelligible as one conditioned World System.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| āvasthika | stage-based | twelve complex five-Base stages connected through three births |
| avasthā | stage / state | concrete composite phase of the Base-continuum |
| pañcaskandhikā avasthā | five-Base stage | Bhāṣya's constitution of each member in the intended model |
| kila | it is said | reportive qualification of the received interpretation |
| iṣṭa | intended / accepted | identifies the model selected for the sūtra passage |
| prādhānya | predominance | governing determination according to which a stage is named |
| aṅga | member | named functional stage within the presentation |
| aṅgakīrtana | member-designation | naming a whole stage through its predominant determination |
| abhiprāyika | according to intention / purport | Bhāṣya's characterization of the sūtra presentation |
| lākṣaṇika | according to characteristic determination | Bhāṣya's characterization of Abhidharma analysis |
| sattvākhya | designated in terms of a sentient life | the mode selected by the sūtra here |
| asattvākhya | not designated in terms of a sentient life | contrasting analytic possibility mentioned by the Bhāṣya |
| pūrvānta | prior limit | past section and its causal conditions |
| aparānta | subsequent limit | future section and its projected result |
| madhya | middle | present embodied course and productive mediation |
| saṃmoha | confusion | temporal miscomprehension addressed by the teaching |
| vinivṛtti | removal | practical-cognitive purpose of the selected model |
| yathābhūta | according to actuality | scriptural qualification of right seeing cited by the Bhāṣya |
| prajñā | discriminative comprehension in the inner-instrument Techne | in this passage, the means of rightly seeing conditioned structure |

The Bhāṣya distinguishes several possible articulations of dependent
origination, including momentary, extended, connected, and stage-based forms.
The twelve-stage sequence is therefore a selected model, not the exhaustive
meaning of dependent origination in every context.

## 8. Logical Determination

**Reading the verse formula.** The account is stage-based and said to be intended; its members are named by predominance. Its purpose is the removal of confusion concerning the prior limit, subsequent limit, and middle. `HasPurpose` records an intended purpose—it does not assert that every reader has already achieved it.

```nltk-sem
mode : StageBased(stage_account) & ReportedIntended(stage_account)
naming : MembersNamedByPredominance(stage_account)
purpose : HasPurpose(stage_account,removal_of_confusion) & Concerns(temporal_confusion,prior_limit) & Concerns(temporal_confusion,subsequent_limit) & Concerns(temporal_confusion,middle)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(StageBased(stage_account) & ReportedIntended(stage_account)) & MembersNamedByPredominance(stage_account) & (HasPurpose(stage_account,removal_of_confusion) & (Concerns(temporal_confusion,prior_limit) & Concerns(temporal_confusion,subsequent_limit) & Concerns(temporal_confusion,middle)))

# THEORY bhashya_stage_examples
# EXPECT bhashya_stage_examples T
StageOf(ignorance_stage,stage_account) & FiveBaseStage(ignorance_stage) & PredominatesAt(ignorance,ignorance_stage) & DesignatedAs(ignorance_stage,ignorance) & StageOf(junction_stage,stage_account) & FiveBaseStage(junction_stage) & DesignatedAs(junction_stage,cognition)

# THEORY momentary_analysis
# EXPECT momentary_analysis T
MomentaryAnalysis(momentary_account) & TwelveMembersInOneMoment(momentary_account) & CoArisesWith(four_base_configuration,cognition) & DesignatedAs(four_base_configuration,name_form)

# THEORY bhashya_comparison
# EXPECT bhashya_comparison T
SutraByIntention(stage_account) & CharacteristicAnalysis(abhidharma_account) & ScopeIncludes(abhidharma_account,conditioned_dharmas)

# THEORY rejected_stage_name_means_only_factor
# EXPECT rejected_stage_name_means_only_factor F
DesignatedAs(junction_stage,cognition) & OnlyOneBase(junction_stage)
```

```nltk-valuation
stage_account => stage_presentation
removal_of_confusion => removal_purpose
temporal_confusion => confusion_about_time
prior_limit => past_limit
subsequent_limit => future_limit
middle => present_middle
ignorance_stage => past_ignorance_stage
junction_stage => junction_configuration
ignorance => ignorance_name
cognition => cognition_term
name_form => name_form_name
momentary_account => momentary_presentation
four_base_configuration => four_coarising_bases
abhidharma_account => abhidharma_presentation
conditioned_dharmas => conditioned_field
StageBased => {stage_presentation}
ReportedIntended => {stage_presentation}
MembersNamedByPredominance => {stage_presentation}
HasPurpose => {(stage_presentation,removal_purpose)}
Concerns => {(confusion_about_time,past_limit),(confusion_about_time,future_limit),(confusion_about_time,present_middle)}
StageOf => {(past_ignorance_stage,stage_presentation),(junction_configuration,stage_presentation)}
FiveBaseStage => {past_ignorance_stage,junction_configuration}
PredominatesAt => {(ignorance_name,past_ignorance_stage)}
DesignatedAs => {(past_ignorance_stage,ignorance_name),(junction_configuration,cognition_term),(four_coarising_bases,name_form_name)}
MomentaryAnalysis => {momentary_presentation}
TwelveMembersInOneMoment => {momentary_presentation}
CoArisesWith => {(four_coarising_bases,cognition_term)}
SutraByIntention => {stage_presentation}
CharacteristicAnalysis => {abhidharma_presentation}
ScopeIncludes => {(abhidharma_presentation,conditioned_field)}
OnlyOneBase => {}
```

**What the checks say.** The stage-based examples record an Ignorance-named five-Base state and the junctional five-Base state called Cognition, following 3.21 and this Bhāṣya. The false reading shows that the name “Cognition” does not mean the junction contains only one Base. `FiveBaseStage` and `OnlyOneBase` are stipulated predicates: the model does not enumerate five Bases or derive the naming rule from their composition.

The **momentary** analysis is separate. In its example all twelve members are distinguished within one moment; the Bhāṣya calls the four Bases co-arising with Vijñāna Nāmarūpa. The formula records that stated relation without deciding our wider inquiry into Vijñāna : Nāmarūpa or equating the momentary and stage-based uses. The verse grammar itself states the naming principle; the two detailed analyses are supplied by the commentary.

The Bhāṣya also contrasts the sūtra's presentation according to its intended work with Abhidharma's characteristic account of all conditioned Dharmas. It describes several modes and attributes a further future-oriented reading to others. The model records selected claims, not a proof that the models are exhaustive, equivalent, or successful in every case. Its mention of a purpose does not establish that confusion has been removed.

For our proposed **Idea : Concept** reading, this unit supplies a discipline for interpretation: ask which analysis is being used and how a name relates to its complex state. The proposed dyads are project work, not a classification assigned to these members by the kārikā.

## 9. Interpretive Note

**Translation note.** Five-Base composition, the sūtra's selective intention, the concrete
forms of temporal confusion, and the role of Prajñā are Bhāṣya determinations.

The Organon's project-level reading treats stage-designation as
purpose-governed but answerable to the conditioned field: the three-life
presentation is a valid instrument for removing temporal confusion, not an
exhaustive account of every possible articulation. This methodological
extension is distinct from Vasubandhu's direct explanation of the sūtra's
intended presentation.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_25
    a vak:Karika ;
    vak:continues vak:VAK_3_24 ;
    vak:statesPrinciple vak:StageBasedDesignation ;
    vak:hasPurpose vak:RemovalOfTemporalConfusion .

vak:StageBasedDesignation
    a organon:SemanticOperation ;
    organon:hasInput vak:FiveBaseStage ;
    organon:selects vak:PredominantDetermination ;
    organon:produces vak:MemberName .

vak:SutraPresentation
    a organon:IntentionGovernedView ;
    vak:hasMode vak:StageBased, vak:SentientLifeDesignated ;
    vak:hasTemporalSection vak:PriorLimit, vak:Middle,
        vak:SubsequentLimit ;
    vak:hasPurpose vak:RemovalOfTemporalConfusion .

vak:AbhidharmaAnalysis
    a organon:CharacteristicAnalysis ;
    vak:hasDomain vak:AllConditionedDharmas .

vak:RemovalOfTemporalConfusion
    a organon:PracticalCognitiveEnd ;
    organon:realizedBy vak:DiscriminativeComprehension ;
    organon:through vak:RightSeeingOfDependentOrigination .

organon:PurposeGovernedViewSelection
    a organon:ProjectInterpretation ;
    organon:selects organon:Representation ;
    organon:accordingTo organon:DeterminateCognitiveTask ;
    organon:remainsAnswerableTo organon:ConditionedField .
```
