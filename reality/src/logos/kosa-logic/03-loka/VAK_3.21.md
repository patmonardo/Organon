# VAK_3.21 — Four State-Designations of the Continuum

## 1. Sanskrit (Devanāgarī)

```sanskrit
पूर्वक्लेशा दशाविद्या संस्काराः पूर्वकर्मणः ।
संधिस्कन्धास्तु विज्ञानं नामरूपमतः परम् ॥ ३.२१ ॥
```

## 2. Sanskrit (IAST)

```text
pūrvakleśā daśāvidyā saṃskārāḥ pūrvakarmaṇaḥ /
saṃdhiskandhās tu vijñānaṃ nāmarūpam ataḥ param // 3.21 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| pūrvakleśā daśā | phrase; exact division of the first pāda remains uncertain | the state of afflictions in the former birth |
| avidyā | nominative feminine singular | Ignorance, the designation of that former afflictive state |
| saṃskārāḥ | nominative masculine plural | Formations, the designation of the former karmic state |
| pūrva-karmaṇaḥ | genitive singular | of former Karma |
| saṃdhi-skandhāḥ | nominative masculine plural compound | the Bases at the rebirth-junction |
| tu | particle | marks the transition from prior states to the junction |
| vijñānam | nominative neuter singular | Discriminative Cognition, designating the five Bases together at the junction |
| nāma-rūpam | nominative neuter singular compound | Name-and-Form, the stage following the junction |
| ataḥ | ablative singular used adverbially | from this; after this |
| param | nominative neuter singular used adverbially | later; subsequently |

The Bhāṣya explicitly reads *daśā* as “state” and carries it into the
definition of Formations. It is not the numeral *daśa*, “ten.”

**Grammar tokens.** Sandhi is opened in verse order: `daśāvidyā` becomes `daśā avidyā`, and `skandhās tu` becomes `skandhāḥ tu`. The first expression `pūrvakleśā daśā` follows the working Bhāṣya witness; its precise compound division remains provisional. The Sanskrit witness above is unchanged.

```text
# tokens: pūrvakleśā daśā avidyā saṃskārāḥ pūrva-karmaṇaḥ saṃdhi-skandhāḥ tu vijñānam nāma-rūpam ataḥ param
```

## 4. Grammar

The verse introduces four **state-designations** across the former and present births. The former state of afflictions is called Ignorance; the former karmic state is called Formations. The Bhāṣya carries *daśā*, “state,” forward into the second clause. It explains the first designation through association and predominance: other afflictions accompany Ignorance and operate under its influence. The name does not make every accompanying affliction identical with Ignorance.

At the rebirth-junction the Bases are called Discriminative Cognition. The Bhāṣya identifies the junctional configuration as the **five Bases together**. After that junction comes Name-and-Form; the present verse does not give its endpoint. The next verse takes up that boundary.

The feature grammar follows the normalized verse order. `CASE=gen` marks former Karma; nominative features mark the expressed names. `SUPPLIED=prose` records the carried-forward word “state,” the five-Base identification, and the understood designation of the subsequent state. `SEM` composes four relations using `DesignatedAs` and `After`: a name is assigned to a state without reducing the state's constituents to that name. The grammar's selected reading does not settle the provisional Sanskrit word division.

```nltk-fcfg
% start S
# tokens: pūrvakleśā daśā avidyā saṃskārāḥ pūrva-karmaṇaḥ saṃdhi-skandhāḥ tu vijñānam nāma-rūpam ataḥ param
S[SEM=<(?ignorance & ?formations & ?cognition & ?nameform)>] -> FIRST[SEM=?ignorance] SECOND[SEM=?formations] THIRD[SEM=?cognition] FOURTH[SEM=?nameform]
FIRST[SUPPLIED=prose, SEM=<?name(?state)>] -> FORMER_AFFLICTIONS[SEM=?state] STATE[CASE=nom, NUM=sg, GENDER=fem] IGNORANCE[CASE=nom, NUM=sg, GENDER=fem, SEM=?name]
FORMER_AFFLICTIONS[SEM=<former_afflictive_state>] -> 'pūrvakleśā'
STATE[CASE=nom, NUM=sg, GENDER=fem] -> 'daśā'
IGNORANCE[CASE=nom, NUM=sg, GENDER=fem, SEM=<\s.DesignatedAs(s,ignorance)>] -> 'avidyā'
SECOND[SUPPLIED=prose, SEM=<?name(?state)>] -> FORMATIONS[CASE=nom, NUM=pl, GENDER=masc, SEM=?name] FORMER_KARMA[CASE=gen, SEM=?state]
FORMATIONS[CASE=nom, NUM=pl, GENDER=masc, SEM=<\s.DesignatedAs(s,formations)>] -> 'saṃskārāḥ'
FORMER_KARMA[CASE=gen, SEM=<former_karmic_state>] -> 'pūrva-karmaṇaḥ'
THIRD[SUPPLIED=prose, SEM=<(?five(?bases) & ?name(?bases))>] -> JUNCTION_BASES[CASE=nom, NUM=pl, GENDER=masc, SEM=?bases] CONTRAST COGNITION[CASE=nom, NUM=sg, GENDER=neut, SEM=?name, FIVE=?five]
JUNCTION_BASES[CASE=nom, NUM=pl, GENDER=masc, SEM=<junction_bases>] -> 'saṃdhi-skandhāḥ'
CONTRAST -> 'tu'
COGNITION[CASE=nom, NUM=sg, GENDER=neut, SEM=<\s.DesignatedAs(s,cognition)>, FIVE=<\s.FiveBases(s)>] -> 'vijñānam'
FOURTH[SUPPLIED=prose, SEM=<(?name(?stage) & ?later(?junction,?stage))>] -> NAME_FORM[CASE=nom, NUM=sg, GENDER=neut, SEM=?name, STAGE=?stage] FROM_THIS[SEM=?junction] LATER[SEM=?later]
NAME_FORM[CASE=nom, NUM=sg, GENDER=neut, SEM=<\s.DesignatedAs(s,name_form)>, STAGE=<name_form_state>] -> 'nāma-rūpam'
FROM_THIS[SEM=<junction>] -> 'ataḥ'
LATER[SEM=<\j s.After(s,j)>] -> 'param'
```

```nltk-dep
'daśā' -> 'pūrvakleśā' | 'avidyā' | 'saṃskārāḥ' | 'saṃdhi-skandhāḥ' | 'nāma-rūpam'
'saṃskārāḥ' -> 'pūrva-karmaṇaḥ'
'saṃdhi-skandhāḥ' -> 'tu' | 'vijñānam'
'nāma-rūpam' -> 'ataḥ' | 'param'
```

**Feature chart checkpoints.** `FIRST` spans [0, 3), `SECOND` [3, 5), `THIRD` [5, 8), `FOURTH` [8, 11), and the root [0, 11). The plural junction Bases and the singular neuter name Cognition retain their own grammatical features: the collective designation does not require them to have identical number or gender. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> The state of former afflictions is Ignorance; Formations are the state of
> former Karma. The junction Bases, however, are Discriminative Cognition;
> thereafter comes Name-and-Form.

### Bhāṣya-informed study translation

> The state of former afflictions is Ignorance; Formations are the state of
> former Karma. At the junction, the five Bases are called Discriminative
> Cognition; thereafter comes Name-and-Form.

## 6. Philosophical Translation

> Ignorance designates the former state of affliction, and Formations the
> former state of Karma. At the rebirth-junction, the five Bases are
> designated Discriminative Cognition; Name-and-Form follows that junction.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this passage |
|---|---|---|
| `daśā` | state | Bhāṣya-confirmed reading in the first pāda; not the numeral ten |
| `avidyā` | Ignorance | designation of the former afflictive state |
| `saṃskāra` | Formations | designation of the former karmic state whose result matures here |
| `saṃdhiskandha` | junction Base | the Base configuration at rebirth-linking |
| `vijñāna` | Discriminative Cognition | designation of the five Bases together at the junction |
| `nāmarūpa` | Name-and-Form | the stage following the rebirth-junction |

## 8. Logical Determination

**Reading the verse formula.** The former afflictive state is designated Ignorance; the former karmic state is designated Formations. The five Bases at the rebirth-junction are collectively designated Discriminative Cognition. A subsequent state is designated Name-and-Form and follows the junction. The state supplied in the second clause and the five-Base qualification come from the Bhāṣya.

```nltk-sem
first : DesignatedAs(former_afflictive_state,ignorance)
second : DesignatedAs(former_karmic_state,formations)
third : FiveBases(junction_bases) & DesignatedAs(junction_bases,cognition)
fourth : DesignatedAs(name_form_state,name_form) & After(name_form_state,junction)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
DesignatedAs(former_afflictive_state,ignorance) & DesignatedAs(former_karmic_state,formations) & (FiveBases(junction_bases) & DesignatedAs(junction_bases,cognition)) & (DesignatedAs(name_form_state,name_form) & After(name_form_state,junction))

# THEORY bhashya_ignorance_designation
# EXPECT bhashya_ignorance_designation T
Accompanies(other_afflictions,ignorance) & OperatesUnder(other_afflictions,ignorance) & DesignatedAs(former_afflictive_state,ignorance)

# THEORY bhashya_former_karma
# EXPECT bhashya_former_karma T
FormerBirth(former_karmic_state) & MaturesHere(former_karmic_state) & DesignatedAs(former_karmic_state,formations)

# THEORY bhashya_junction
# EXPECT bhashya_junction T
AtJunction(junction_bases) & FiveBases(junction_bases) & DesignatedAs(junction_bases,cognition)

# THEORY rejected_name_form_before_junction
# EXPECT rejected_name_form_before_junction F
Before(name_form_state,junction) & After(name_form_state,junction)
```

```nltk-valuation
former_afflictive_state => past_afflictive_state
former_karmic_state => past_karmic_state
junction_bases => junction_configuration
name_form_state => subsequent_state
junction => rebirth_junction
ignorance => ignorance_designation
formations => formations_designation
cognition => cognition_designation
name_form => name_form_designation
other_afflictions => accompanying_afflictions
DesignatedAs => {(past_afflictive_state,ignorance_designation),(past_karmic_state,formations_designation),(junction_configuration,cognition_designation),(subsequent_state,name_form_designation)}
FiveBases => {junction_configuration}
After => {(subsequent_state,rebirth_junction)}
Before => {}
Accompanies => {(accompanying_afflictions,ignorance_designation)}
OperatesUnder => {(accompanying_afflictions,ignorance_designation)}
FormerBirth => {past_karmic_state}
MaturesHere => {past_karmic_state}
AtJunction => {junction_configuration}
```

**What the checks say.** The model keeps the four designations distinct and places the Name-and-Form state after the junction. The Bhāṣya's royal-retinue comparison explains why Ignorance can name a state in which other afflictions accompany it and operate under its influence. Likewise, calling the five-Base junction “Cognition” does not assert that all five Bases are numerically identical to the Cognition Base.

`FiveBases` is a predicate here: the valuation does not enumerate or count the five. `After` is stipulated for this passage and does not determine the endpoint of Name-and-Form. The model tests the chosen state-designations; it does not derive causal sufficiency, identity of successive states, or the full dependent-arising sequence. The Bhāṣya's explanation of the Name-and-Form boundary begins in 3.22.

The adjacency of Vijñāna and Nāmarūpa invites the project's proposed **Idea** dyad. The present verse gives their ordered state-designations; the *Idea* determination and the question of how their relation develops remain interpretive work, not consequences of these formulas.

## 9. Interpretive Note

**Translation note.** The Bhāṣya confirms *daśā*, “state,” rather than *daśa*, “ten”; the precise
compound division remains editorial. Here *vijñāna* designates the junctional
five-Base configuration and remains distinct from consciousness (*citta*)
and Mind (*manas*).

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_21
    a vak:Karika ;
    vak:continues vak:VAK_3_20 ;
    vak:definesStage vak:FormerAfflictiveState,
        vak:FormerKarmicState, vak:RebirthJunction, vak:NameAndForm .

vak:StageDesignation
    a organon:ReflectiveDesignation ;
    organon:maps vak:TemporalState ;
    organon:by vak:PredominantDetermination .

vak:FormerAfflictiveState
    a vak:TemporalState ;
    vak:hasDesignation vak:Avidya .

vak:FormerKarmicState
    a vak:TemporalState ;
    vak:hasDesignation vak:Samskara ;
    vak:maturesAs vak:PresentResult .

vak:RebirthJunction
    a vak:TemporalState ;
    vak:hasBaseCount 5 ;
    vak:hasDesignation vak:Vijnana .

vak:NameAndForm
    a vak:TemporalState ;
    vak:follows vak:RebirthJunction ;
    vak:boundarySpecifiedIn vak:VAK_3_22 .
```
