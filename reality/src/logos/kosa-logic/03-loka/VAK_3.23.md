# VAK_3.23 — From Feeling to Appropriation

## 1. Sanskrit (Devanāgarī)

```sanskrit
वित्तिः प्राक् मैथुनात् तृष्णा भोगमैथुनरागिणः ।
उपादानं तु भोगानां प्राप्तये परिधावतः ॥ ३.२३ ॥
```

## 2. Sanskrit (IAST)

```text
vittiḥ prāk maithunāt tṛṣṇā bhogamaithunarāgiṇaḥ /
upādānaṃ tu bhogānāṃ prāptaye paridhāvataḥ // 3.23 //
```

The Bhāṣya identifies *vittiḥ* as the stage of Feeling.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| vittiḥ | nominative feminine singular | Feeling; the Bhāṣya identifies it as the Feeling-stage |
| prāk | indeclinable governing the ablative | before; marks the limit of the Feeling-stage |
| maithunāt | ablative singular | before sexual coupling; the Bhāṣya specifies active sexual passion |
| tṛṣṇā | nominative feminine singular | Craving; the stage of active passion |
| bhoga-maithuna-rāgiṇaḥ | genitive masculine singular compound | of one passionately attached to sensual enjoyment and sexual coupling |
| upādānam | nominative neuter singular | Appropriation; the stage of acquisition-oriented search |
| tu | transitional or adversative particle | marks the transition to the pursuit-stage |
| bhogānām | genitive masculine plural | of enjoyments |
| prāptaye | dative singular of purpose | for attaining |
| paridhāvataḥ | genitive masculine singular present participle | of one running about in pursuit |

**Grammar tokens.** Sandhi is opened in verse order; compounds remain single tokens. The Sanskrit witness above is unchanged. The state-designations and the active-passion boundary are interpreted through the Bhāṣya.

```text
# tokens: vittiḥ prāk maithunāt tṛṣṇā bhoga-maithuna-rāgiṇaḥ upādānam tu bhogānām prāptaye paridhāvataḥ
```

## 4. Grammar

The verse gives three successive state-designations. First, *vitti* is Feeling, before *maithuna*. The Bhāṣya specifies the limit as the point at which sexual passion becomes actively manifest. The preceding unit supplies the lower boundary: the capacity to discriminate the causes of the three Feelings.

Craving names the state of one passionately attached to sensual enjoyments and sexual coupling. The Bhāṣya says that state continues until one enters a search for the relevant Condition. Appropriation then names the state of one who ranges about **for the purpose of attaining** enjoyments. The dative *prāptaye* expresses a goal; neither the verse nor the commentary says the goal has already been attained.

The feature grammar follows normalized verse order. `CASE=abl` marks the Feeling-stage's boundary; the two genitives describe the person whose state is named; `CASE=gen, NUM=pl` marks the sought enjoyments and `CASE=dat` the purpose of attaining them. `SUPPLIED=prose` records the stage interpretation and the active-passion boundary. `SEM` composes the three designations and selected determinations; it does not derive every causal link between them.

```nltk-fcfg
% start S
# tokens: vittiḥ prāk maithunāt tṛṣṇā bhoga-maithuna-rāgiṇaḥ upādānam tu bhogānām prāptaye paridhāvataḥ
S[SEM=<(?feeling & ?craving & ?appropriation)>] -> FEELING[SEM=?feeling] CRAVING[SEM=?craving] APPROPRIATION[SEM=?appropriation]
FEELING[SUPPLIED=prose, SEM=<(?name(?stage) & ?before(?boundary,?stage))>] -> FEELING_NOUN[CASE=nom, NUM=sg, GENDER=fem, SEM=?name, STAGE=?stage] BEFORE[SEM=?before] COUPLING[CASE=abl, SEM=?boundary]
FEELING_NOUN[CASE=nom, NUM=sg, GENDER=fem, SEM=<\s.DesignatedAs(s,feeling)>, STAGE=<feeling_stage>] -> 'vittiḥ'
BEFORE[SEM=<\e s.UntilBefore(s,e)>] -> 'prāk'
COUPLING[CASE=abl, SEM=<sexual_passion_active>] -> 'maithunāt'
CRAVING[SUPPLIED=prose, SEM=<(?name(?stage) & ?passion(?stage))>] -> CRAVING_NOUN[CASE=nom, NUM=sg, GENDER=fem, SEM=?name, STAGE=?stage] PASSIONATE[CASE=gen, NUM=sg, GENDER=masc, SEM=?passion]
CRAVING_NOUN[CASE=nom, NUM=sg, GENDER=fem, SEM=<\s.DesignatedAs(s,craving)>, STAGE=<craving_stage>] -> 'tṛṣṇā'
PASSIONATE[CASE=gen, NUM=sg, GENDER=masc, SEM=<\s.(PassionFor(s,enjoyments) & PassionFor(s,sexual_coupling))>] -> 'bhoga-maithuna-rāgiṇaḥ'
APPROPRIATION[SUPPLIED=prose, SEM=<(?name(?stage) & ?pursuit(?goal,?stage))>] -> APPROPRIATION_NOUN[CASE=nom, NUM=sg, GENDER=neut, SEM=?name, STAGE=?stage] CONTRAST ENJOYMENTS[CASE=gen, NUM=pl, SEM=?goal] ATTAIN[CASE=dat] RUNNING[CASE=gen, NUM=sg, GENDER=masc, SEM=?pursuit]
APPROPRIATION_NOUN[CASE=nom, NUM=sg, GENDER=neut, SEM=<\s.DesignatedAs(s,appropriation)>, STAGE=<appropriation_stage>] -> 'upādānam'
CONTRAST -> 'tu'
ENJOYMENTS[CASE=gen, NUM=pl, SEM=<enjoyments>] -> 'bhogānām'
ATTAIN[CASE=dat] -> 'prāptaye'
RUNNING[CASE=gen, NUM=sg, GENDER=masc, SEM=<\g s.RangesForAttainment(s,g)>] -> 'paridhāvataḥ'
```

```nltk-dep
'vittiḥ' -> 'prāk' | 'maithunāt' | 'tṛṣṇā' | 'upādānam'
'tṛṣṇā' -> 'bhoga-maithuna-rāgiṇaḥ'
'upādānam' -> 'tu' | 'paridhāvataḥ'
'paridhāvataḥ' -> 'bhogānām' | 'prāptaye'
```

**Feature chart checkpoints.** `FEELING` spans [0, 3), `CRAVING` [3, 5), `APPROPRIATION` [5, 10), and the root [0, 10). The feature values constrain the stated cases and numbers; the subject stages are Bhāṣya-informed semantic constants. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Feeling is before sexual coupling. Craving is the state of one
> passionately attached to sensual enjoyment and sexual coupling.
> Appropriation is the state of one running about to attain enjoyments.

### Bhāṣya-informed study translation

> The Feeling-stage lasts until sexual passion becomes active. Craving is
> the state of one passionate about sensual enjoyment and sexual coupling;
> Appropriation is the state of one who runs about to obtain enjoyments.

## 6. Philosophical Translation

> Feeling names the stage before active sexual passion. Craving names the
> state in which passion for sensual enjoyment and sexual coupling is
> manifest. Appropriation names the state in which one enters a search and
> ranges about to attain the sought Condition.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this passage |
|---|---|---|
| `vitti` | Feeling | the stage before active sexual passion |
| `maithuna` | sexual coupling | the boundary named in the verse; the Bhāṣya explains it through active passion |
| `tṛṣṇā` | Craving | active passion for sensual enjoyment and sexual coupling, before search begins |
| `bhoga` | enjoyment | what the Craving-stage desires and the pursuit seeks |
| `viṣaya` | Condition | the object of pursuit in the Bhāṣya's explanation |
| `upādāna` | Appropriation | the stage in which organized search for attainment begins |
| `paridhāvati` | runs about / ranges in pursuit | the Bhāṣya's description of seeking the Condition in all directions |

## 8. Logical Determination

**Reading the verse formula.** The Feeling-stage lasts until before active sexual passion. Craving names the state characterized by passion for enjoyments and sexual coupling. Appropriation names the state of ranging about for the attainment of enjoyments. The Bhāṣya supplies the active-passion interpretation of the first boundary and describes the movement from passion to search.

```nltk-sem
feeling : DesignatedAs(feeling_stage,feeling) & UntilBefore(feeling_stage,sexual_passion_active)
craving : DesignatedAs(craving_stage,craving) & PassionFor(craving_stage,enjoyments) & PassionFor(craving_stage,sexual_coupling)
appropriation : DesignatedAs(appropriation_stage,appropriation) & RangesForAttainment(appropriation_stage,enjoyments)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(DesignatedAs(feeling_stage,feeling) & UntilBefore(feeling_stage,sexual_passion_active)) & (DesignatedAs(craving_stage,craving) & (PassionFor(craving_stage,enjoyments) & PassionFor(craving_stage,sexual_coupling))) & (DesignatedAs(appropriation_stage,appropriation) & RangesForAttainment(appropriation_stage,enjoyments))

# THEORY bhashya_craving_boundary
# EXPECT bhashya_craving_boundary T
PassionFor(craving_stage,sexual_coupling) & UntilBefore(craving_stage,search_begins)

# THEORY feeling_capacity_from_previous_unit
# EXPECT feeling_capacity_from_previous_unit T
HasCapacity(feeling_stage,feeling_cause_discrimination) & DesignatedAs(feeling_stage,feeling)

# THEORY pursuit_without_attainment
# EXPECT pursuit_without_attainment T
RangesForAttainment(appropriation_stage,enjoyments) & -Attains(appropriation_stage,enjoyments)

# THEORY rejected_pursuit_guarantees_attainment
# EXPECT rejected_pursuit_guarantees_attainment F
all x.(RangesForAttainment(x,enjoyments) -> Attains(x,enjoyments))
```

```nltk-valuation
feeling_stage => feeling_period
craving_stage => craving_period
appropriation_stage => appropriation_period
feeling => feeling_designation
craving => craving_designation
appropriation => appropriation_designation
sexual_passion_active => active_passion
sexual_coupling => sexual_coupling_term
enjoyments => enjoyment_term
search_begins => search_start
feeling_cause_discrimination => cause_capacity
DesignatedAs => {(feeling_period,feeling_designation),(craving_period,craving_designation),(appropriation_period,appropriation_designation)}
UntilBefore => {(feeling_period,active_passion),(craving_period,search_start)}
PassionFor => {(craving_period,enjoyment_term),(craving_period,sexual_coupling_term)}
RangesForAttainment => {(appropriation_period,enjoyment_term)}
HasCapacity => {(feeling_period,cause_capacity)}
Attains => {}
```

**What the checks say.** The model records the selected distinctions between Feeling, Craving, and pursuit. It also gives a case where pursuit occurs without attainment, showing why “running about **to obtain**” should not be encoded as “has obtained.” This is a constructed counterexample to an added guarantee; the text itself does not say that attainment never occurs.

`UntilBefore` records a boundary in the Bhāṣya's stage-based account, not a universal timetable for every person or a rule that every feeling produces craving. The relation between Feeling and Craving remains a real question for our proposed Essence dyad: these formulas preserve the Bhāṣya's distinctions without claiming to settle that philosophical relation.

The model does not derive craving from Feeling or Becoming from Appropriation. The continuation at 3.24 explains Becoming through karma accumulated while pursuing the Condition. The sought *viṣaya* remains **Condition** in this study's vocabulary; the interpretation of a complete *Appropriation : Becoming* dyad is work for that continuation.

## 9. Interpretive Note

**Translation note.** The verse names the stages; the Bhāṣya specifies active passion and the
transition into search. The sought *viṣaya* is **Condition**, not Object,
the comprehended truth of Vastu.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_23
    a vak:Karika ;
    vak:continues vak:VAK_3_22 ;
    vak:definesStage vak:FeelingStage, vak:CravingStage,
        vak:AppropriationStage .

vak:FeelingStage
    a vak:TemporalStage ;
    vak:hasDesignation vak:Vitti ;
    vak:endsAt vak:ActiveManifestationOfPassion .

vak:CravingStage
    a vak:TemporalStage ;
    vak:hasDesignation vak:Trsna ;
    vak:orientsToward vak:SensualEnjoyment ;
    vak:endsAt vak:SearchForCondition .

vak:AppropriationStage
    a vak:TemporalStage ;
    vak:hasDesignation vak:Upadana ;
    vak:hasOperation vak:SearchForCondition ;
    vak:hasGoal vak:AttainmentOfEnjoyment ;
    organon:extendsInAllDirections true .

vak:FeelingStage
    vak:requires vak:CauseKnowledgeCapacity .
```
