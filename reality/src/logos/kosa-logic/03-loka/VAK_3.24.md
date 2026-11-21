# VAK_3.24 — Becoming as Renewal-Producing Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
स भविष्यत् भवफलं कुरुते कर्म तद् भवः ।
प्रतिसंधिः पुनर्जातिः जरामरणमा विदः ॥ ३.२४ ॥
```

The Devanāgarī preserves the supplied witness. Its final `मा विदः` is
textually uncertain; the Bhāṣya unambiguously interprets the phrase as “up to
the feeling-stage.”

## 2. Sanskrit (IAST)

```text
sa bhaviṣyat bhavaphalaṃ kurute karma tad bhavaḥ /
pratisaṃdhiḥ punar jātiḥ jarāmaraṇam ā vidaḥ // 3.24 //
```

The transmitted `ā vidaḥ` is likely corrupt. The prose gloss
`yāvad vedanāvasthā` strongly suggests a form meaning “up to feeling,” perhaps
related to the preceding Kārikā's `vitti`; no silent emendation is adopted in
the Sanskrit witness.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saḥ | nominative masculine singular pronoun | the one pursuing Conditions in 3.23 |
| bhaviṣyat | future active participial form used in compound relation | future; forthcoming |
| bhavaphalam | accusative neuter singular compound | renewed existence as result |
| kurute | third-person singular middle present of √kṛ | makes; performs; produces |
| karma | accusative neuter singular | karmic action accumulated through pursuit |
| tat | nominative neuter singular pronoun | that karma |
| bhavaḥ | nominative masculine singular | becoming; here, karma productive of renewed existence |
| pratisaṃdhiḥ | nominative masculine singular | rebirth-junction; renewed conjunction |
| punaḥ | indeclinable | again; in turn |
| jātiḥ | nominative feminine singular | birth; future rebirth-junction viewed as result |
| jarāmaraṇam | nominative neuter singular compound | aging-and-death; subsequent future-life development through feeling |
| ā vidaḥ | uncertain transmitted expression | interpreted by the Bhāṣya as “up to the feeling-stage” |

`Bhaviṣyad-bhava-phala` is the result produced by the karma, while the Bhāṣya
identifies the `bhava` member with the renewal-producing karma itself.

**Grammar tokens.** The normalized stream restores `saḥ`, separates `punaḥ` from `jātiḥ`, and opens the compounds indicated below. The uncertain transmitted `ā vidaḥ` remains two tokens exactly as in the working IAST; its meaning is supplied from the Bhāṣya, not silently repaired. The Sanskrit witness above remains unchanged.

```text
# tokens: saḥ bhaviṣyat bhava-phalam kurute karma tat bhavaḥ pratisaṃdhiḥ punaḥ jātiḥ jarāmaraṇam ā vidaḥ
```

## 4. Grammar

The first clause resumes the pursuer from 3.23: that one performs karma whose result is future existence. `Tat`, “that,” refers back to this karma, which is called **Becoming**. The Bhāṣya specifies it as karma productive of renewed existence, accumulated while pursuing Conditions. The karma and its future result are therefore related but are not interchangeable.

The second clause calls the future rebirth-junction **Birth**. The Bhāṣya compares this with the junction named **Discriminative Cognition** in the present middle: the designation changes with the birth and explanatory position. The final expression assigns **Aging-and-Death** to the future range following Birth through the Feeling-stage. Its transmitted words `ā vidaḥ` are uncertain; the immediate prose supplies the boundary without establishing a critical emendation.

The feature grammar follows normalized verse order. `CASE=acc` marks the karma performed, and `REF` links the neuter `tat` back to that karma. `SUPPLIED=prose` identifies the continuing pursuer, the renewal-producing sense of the karma, and the uncertain final boundary. `SEM` composes three selected judgments: karma and its future result, the Birth designation, and the Aging-and-Death designation with its prose-supplied limit. It does not turn different contextual designations into an unrestricted identity of terms.

```nltk-fcfg
% start S
# tokens: saḥ bhaviṣyat bhava-phalam kurute karma tat bhavaḥ pratisaṃdhiḥ punaḥ jātiḥ jarāmaraṇam ā vidaḥ
S[SEM=<(?karma & ?birth & ?aging)>] -> KARMA_CLAUSE[SEM=?karma] BIRTH_CLAUSE[SEM=?birth] AGING_CLAUSE[SEM=?aging]
KARMA_CLAUSE[SUPPLIED=prose, SEM=<(?doing(?person,?karma) & ?result(?karma) & ?becoming(?same))>] -> PURSUER[CASE=nom, NUM=sg, GENDER=masc, SEM=?person] FUTURE RESULT[SEM=?result] DO[PERS=third, NUM=sg, SEM=?doing] KARMA[CASE=acc, NUM=sg, GENDER=neut, REF=?r, SEM=?karma] THAT[CASE=nom, NUM=sg, GENDER=neut, REF=?r, SEM=?same] BECOMING[CASE=nom, NUM=sg, GENDER=masc, SEM=?becoming]
PURSUER[CASE=nom, NUM=sg, GENDER=masc, SEM=<pursuer>] -> 'saḥ'
FUTURE -> 'bhaviṣyat'
RESULT[SEM=<\k.HasResult(k,future_existence)>] -> 'bhava-phalam'
DO[PERS=third, NUM=sg, SEM=<\x k.Performs(x,k)>] -> 'kurute'
KARMA[CASE=acc, NUM=sg, GENDER=neut, REF=renewal, SEM=<renewal_karma>] -> 'karma'
THAT[CASE=nom, NUM=sg, GENDER=neut, REF=renewal, SEM=<renewal_karma>] -> 'tat'
BECOMING[CASE=nom, NUM=sg, GENDER=masc, SEM=<\k.DesignatedAs(k,becoming)>] -> 'bhavaḥ'
BIRTH_CLAUSE[SUPPLIED=prose, SEM=<?designation(?junction)>] -> JUNCTION[CASE=nom, NUM=sg, GENDER=fem, SEM=?junction] AGAIN BIRTH[CASE=nom, NUM=sg, GENDER=fem, SEM=?designation]
JUNCTION[CASE=nom, NUM=sg, GENDER=fem, SEM=<future_junction>] -> 'pratisaṃdhiḥ'
AGAIN -> 'punaḥ'
BIRTH[CASE=nom, NUM=sg, GENDER=fem, SEM=<\x.DesignatedAs(x,birth)>] -> 'jātiḥ'
AGING_CLAUSE[SUPPLIED=prose, SEM=<(?designation(?range) & ?limit(?range))>] -> AGING[CASE=nom, NUM=sg, GENDER=neut, SEM=?range, NAME=?designation] LIMIT[SEM=?limit]
AGING[CASE=nom, NUM=sg, GENDER=neut, SEM=<future_development>, NAME=<\x.DesignatedAs(x,aging_death)>] -> 'jarāmaraṇam'
LIMIT[SUPPLIED=prose, SEM=<\x.ExtendsThrough(x,future_feeling_stage)>] -> 'ā' 'vidaḥ'
```

```nltk-dep
'kurute' -> 'saḥ' | 'bhaviṣyat' | 'bhava-phalam' | 'karma' | 'bhavaḥ'
'bhavaḥ' -> 'tat' | 'pratisaṃdhiḥ'
'pratisaṃdhiḥ' -> 'punaḥ' | 'jātiḥ' | 'jarāmaraṇam'
'jarāmaraṇam' -> 'ā' | 'vidaḥ'
```

**Feature chart checkpoints.** `KARMA_CLAUSE` spans [0, 7), `BIRTH_CLAUSE` [7, 10), `AGING_CLAUSE` [10, 13), and the root [0, 13). Shared `REF` links `tat` to the karma; the lexical entries fix their common semantic referent. The dependency block records token coverage and a proposed analysis, not a second semantic derivation. The parser accepts the transmitted final tokens under the stated Bhāṣya interpretation; it does not establish their Sanskrit reading.

## 5. Translation

### Literal Translation
> He produces karma whose result is future existence; that is becoming.
> Rebirth-junction, in turn, is birth; aging-and-death [extends] up to the
> feeling-stage.

### Bhāṣya-informed study translation

> One produces karma whose result is future existence; that karma is
> Becoming. Rebirth-junction is Birth, and Aging-and-Death extends to the
> Feeling-stage.

## 6. Philosophical Translation

> Appropriative pursuit does not terminate in possession. It accumulates a
> projective power whose result is another embodied course. What the present
> analysis calls becoming becomes the condition of a future junction; what is
> called Cognition at the junction of this life is called
> birth when the same structural position is viewed as the future result; and
> the developing stages of that future embodiment are gathered as
> aging-and-death. The middle thereby produces the subsequent limit.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| bhaviṣyad-bhava-phala | future-existence result | renewed existence produced as the maturation of present karma |
| paunarbhavika karma | karma productive of renewed existence | Bhāṣya's precise determination of the `bhava` member |
| karma-upacaya | accumulation of karma | practical mediation from appropriation to becoming |
| bhava | becoming | renewal-producing karma, not primarily the future existence-result itself |
| pracyuti | falling away / death from here | departure from the present life before future junction |
| āyati | future time | temporal field in which reconnection occurs |
| pratisaṃdhi | rebirth-junction | renewed conjunction produced by karmic projection |
| jāti | birth | future junction viewed from the present causal series |
| vijñānāṅga | Cognition member | name of the corresponding junction-stage when analyzed as present |
| jarāmaraṇa | aging-and-death | prospective gathering of post-birth development through feeling |
| vedanāvasthā | feeling-stage | endpoint of the development gathered here under aging-and-death |

The crucial equivalences supplied by the Bhāṣya are:

```text
present-life analysis:
    junction = vijñāna

future-result analysis:
    corresponding junction = jāti

present-life detailed analysis:
    nāmarūpa + ṣaḍāyatana + sparśa + vedanā

future-result compression:
    the corresponding developmental stretch = jarāmaraṇa
```

## 8. Logical Determination

**Reading the verse formula.** The pursuer performs karma whose result is future existence, and that karma is designated Becoming. The future rebirth-junction is designated Birth. The future developmental range is designated Aging-and-Death and extends through the Feeling-stage, according to the Bhāṣya's gloss of the uncertain final words.

```nltk-sem
karma : Performs(pursuer,renewal_karma) & HasResult(renewal_karma,future_existence) & DesignatedAs(renewal_karma,becoming)
birth : DesignatedAs(future_junction,birth)
aging_death : DesignatedAs(future_development,aging_death) & ExtendsThrough(future_development,future_feeling_stage)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Performs(pursuer,renewal_karma) & HasResult(renewal_karma,future_existence) & DesignatedAs(renewal_karma,becoming)) & DesignatedAs(future_junction,birth) & (DesignatedAs(future_development,aging_death) & ExtendsThrough(future_development,future_feeling_stage))

# THEORY bhashya_pursuit_and_projection
# EXPECT bhashya_pursuit_and_projection T
Pursues(pursuer,condition) & Accumulates(pursuer,renewal_karma) & Conditions(renewal_karma,future_junction)

# THEORY junction_by_perspective
# EXPECT junction_by_perspective T
DesignatedAs(present_junction,cognition) & CorrespondsTo(present_junction,future_junction) & DesignatedAs(future_junction,birth)

# THEORY future_range
# EXPECT future_range T
GatheredUnder(future_name_form,future_development) & GatheredUnder(future_six_essences,future_development) & GatheredUnder(future_contact,future_development) & GatheredUnder(future_feeling_stage,future_development)

# THEORY rejected_karma_already_result
# EXPECT rejected_karma_already_result F
renewal_karma = future_existence

# THEORY rejected_unrestricted_junction_name
# EXPECT rejected_unrestricted_junction_name F
all x.(DesignatedAs(x,cognition) -> DesignatedAs(x,birth))
```

```nltk-valuation
pursuer => seeking_being
renewal_karma => accumulated_karma
future_existence => future_life
becoming => becoming_name
future_junction => later_junction
birth => birth_name
future_development => later_development
aging_death => aging_death_name
future_feeling_stage => later_feeling
condition => sought_condition
present_junction => current_junction
cognition => cognition_name
future_name_form => later_name_form
future_six_essences => later_six_essences
future_contact => later_contact
Performs => {(seeking_being,accumulated_karma)}
HasResult => {(accumulated_karma,future_life)}
DesignatedAs => {(accumulated_karma,becoming_name),(later_junction,birth_name),(later_development,aging_death_name),(current_junction,cognition_name)}
ExtendsThrough => {(later_development,later_feeling)}
Pursues => {(seeking_being,sought_condition)}
Accumulates => {(seeking_being,accumulated_karma)}
Conditions => {(accumulated_karma,later_junction)}
CorrespondsTo => {(current_junction,later_junction)}
GatheredUnder => {(later_name_form,later_development),(later_six_essences,later_development),(later_contact,later_development),(later_feeling,later_development)}
```

**What the checks say.** The model keeps the karma distinct from its future result and records the Bhāṣya's two descriptions of corresponding junctions. The false universal catches an overgeneralization: the passage does not say that everything designated Cognition is therefore designated Birth. `CorrespondsTo` is stipulated for this three-birth analysis; the model does not equate all meanings of *vijñāna* and *jāti*.

The `future_range` formula records the four stages that the Bhāṣya gathers under Aging-and-Death in the future perspective. It does not establish their boundaries or their causal links. `ExtendsThrough` reflects the prose's reading of the textually uncertain `ā vidaḥ`; the formal check cannot adjudicate that Sanskrit reading.

For our proposed **Appropriation : Becoming** dyad, the source gives a precise movement: while the pursuit described in 3.23 is underway, renewal-producing karma is accumulated and named Becoming. The dyad as **Concept** remains our interpretation; the Bhāṣya's local statement does not by itself decide the whole philosophical relation. The following unit examines the principle of naming stages by predominance.

## 9. Interpretive Note

**Translation note.** Renewal-producing karma, the perspectival equivalence of rebirth-junction and
birth, and the range gathered under aging-and-death are Bhāṣya determinations. The final phrase is translated through the Bhāṣya because the transmitted Kārikā reading is not independently secure.

In the Organon's project-level reading, the members designate a conditioned
course by temporal position and analytic scale: the present junction is
Discriminative Cognition, while the future result is Birth; four developed
stages are compressed under Aging-and-Death. The Bhāṣya grounds these
designations in its three-life presentation; the broader Yogācāra assimilation
remains a project interpretation.

VAK 3.24 completes the condensed member-list. The Bhāṣya then turns to the
principle of stage-designation, which receives its own treatment in 3.25.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_24
    a vak:Karika ;
    vak:continues vak:VAK_3_23 ;
    vak:completes vak:TwelveMemberStageSequence ;
    vak:definesStage vak:BhavaStage, vak:JatiStage,
        vak:JaramaranaStage .

vak:BhavaStage
    a vak:DependentOriginationStage, loka:ProjectiveKarma ;
    vak:consistsIn vak:RenewalProducingKarma ;
    vak:produces vak:FutureRebirthJunction .

vak:JatiStage
    a vak:DependentOriginationStage, vak:FutureRebirthJunction ;
    organon:structurallyCorrespondsTo vak:VijnanaStage .

vak:JaramaranaStage
    a vak:DependentOriginationStage ;
    vak:prospectivelyGathers vak:NamarupaStage, vak:SixEssenceStage,
        vak:ContactStage, vak:FeelingStage .

organon:IndexicalMemberDesignation
    a organon:SemanticOperation ;
    organon:names vak:ConditionedStage ;
    organon:accordingTo organon:TemporalPosition,
        organon:ExplanatoryFunction .

organon:ConditionBecomesDestiny
    a organon:ProjectInterpretation ;
    organon:mediatedBy vak:AcquisitionSearch, vak:KarmaAccumulation ;
    organon:projects vak:FutureEmbodiedWorld .
```
