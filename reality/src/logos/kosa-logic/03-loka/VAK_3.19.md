# VAK_3.19 — The Beginningless but Terminable Wheel of Becoming

## 1. Sanskrit (Devanāgarī)

```sanskrit
यथाक्षेपं क्रमाद्वृद्धः सन्तानः क्लेशकर्मभिः ।
परलोकं पुनर्याति इत्यनादिभवचक्रकम् ॥ ३.१९ ॥
```

## 2. Sanskrit (IAST)

```text
yathākṣepaṃ kramād vṛddhaḥ santānaḥ kleśakarmabhiḥ /
paralokaṃ punar yāti ity anādibhavacakrakam // 3.19 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| yathākṣepam | adverbial compound | according to the operative projection |
| kramāt | ablative singular used adverbially | in sequence; gradually; by ordered stages |
| vṛddhaḥ | nominative masculine singular past participle | grown; developed |
| santānaḥ | nominative masculine singular | continuum; serial continuity |
| kleśakarmabhiḥ | instrumental plural compound | by afflictions and karmic actions |
| paralokam | accusative masculine singular compound | another world; a subsequent world-position |
| punaḥ | indeclinable | again |
| yāti | third-person singular present of √yā | goes; proceeds |
| iti | quotative/conclusive particle | thus; marks the completed determination |
| anādi | compound member | without a first beginning |
| bhavacakrakam | nominative neuter singular | wheel of becoming |

The subject is `santānaḥ`, modified by `vṛddhaḥ`. `Kramāt` and
`yathākṣepam` determine the order and measure of its development. The
Bhāṣya's `sa taiḥ ... paralokaṃ punar yāti` takes `kleśakarmabhiḥ` with
its onward passage, after afflictions and karma have arisen anew.

**Grammar tokens.** Sandhi is opened in verse order: `ity anādi` becomes `iti anādi-`. Compounds remain single tokens; `yathākṣepam` is represented as `yathā-ākṣepam`. The Sanskrit witness above remains unchanged. The preceding Base-continuum is the subject resumed here.

```text
# tokens: yathā-ākṣepam kramāt vṛddhaḥ santānaḥ kleśa-karmabhiḥ paralokam punaḥ yāti iti anādi-bhava-cakrakam
```

## 4. Grammar

The subject is the *santāna*, the continuum discussed in 3.18. It has developed gradually, according to its projection. The Bhāṣya explains that the extent of development varies with the lifespan-producing karma; *krama* concerns the sequence of that development.

The continuum then goes again to another world through afflictions and karma. The Bhāṣya connects the instrumental `kleśakarmabhiḥ` with this renewed passage: after Faculties mature, afflictions become active and karma accumulates again. The final *iti* gathers that recurring process under the name “beginningless wheel of becoming.”

The feature grammar follows normalized verse order. Nominative masculine singular features connect the developed continuum with its participle; `REF` links that continuum to the later movement. `CASE=ins` marks afflictions and karma as conditions of the passage, while `CASE=acc` marks the world reached. `SUPPLIED=prose` marks the identification of the subject and the instrumental relation. `SEM` records development, renewed passage, and the name of the wheel; it does not derive the Bhāṣya's entire causal cycle or its argument for cessation.

```nltk-fcfg
% start S
# tokens: yathā-ākṣepam kramāt vṛddhaḥ santānaḥ kleśa-karmabhiḥ paralokam punaḥ yāti iti anādi-bhava-cakrakam
S[SEM=<(?development & ?passage & ?wheel)>] -> DEVELOPMENT[REF=?r, SEM=?development] PASSAGE[REF=?r, SEM=?passage] CONCLUSION[SEM=?wheel]
DEVELOPMENT[REF=?r, SUPPLIED=prose, SEM=<(?projection(?series) & ?gradual(?series))>] -> ACCORDING[SEM=?projection] SEQUENCE DEVELOPED[CASE=nom, NUM=sg, GENDER=masc, SEM=?gradual] CONTINUUM[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?series]
ACCORDING[SEM=<\x.DevelopsAccordingToProjection(x)>] -> 'yathā-ākṣepam'
SEQUENCE -> 'kramāt'
DEVELOPED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.GraduallyDeveloped(x)>] -> 'vṛddhaḥ'
CONTINUUM[CASE=nom, NUM=sg, GENDER=masc, REF=series, SEM=<base_continuum>] -> 'santānaḥ'
PASSAGE[REF=series, SUPPLIED=prose, SEM=<(?conditions(base_continuum) & ?go(?world,base_continuum))>] -> CONDITIONS[CASE=ins, SEM=?conditions] WORLD[CASE=acc, SEM=?world] AGAIN GO[PERS=third, NUM=sg, SEM=?go]
CONDITIONS[CASE=ins, SEM=<\x.(PassageConditionedBy(x,afflictions) & PassageConditionedBy(x,karma))>] -> 'kleśa-karmabhiḥ'
WORLD[CASE=acc, SEM=<another_world>] -> 'paralokam'
AGAIN -> 'punaḥ'
GO[PERS=third, NUM=sg, SEM=<\w x.GoesAgainTo(x,w)>] -> 'yāti'
CONCLUSION[SEM=<(WheelOfBecoming(wheel) & Beginningless(wheel) & Describes(wheel,base_continuum))>] -> THUS WHEEL
THUS -> 'iti'
WHEEL -> 'anādi-bhava-cakrakam'
```

```nltk-dep
'yāti' -> 'santānaḥ' | 'kleśa-karmabhiḥ' | 'paralokam' | 'punaḥ' | 'anādi-bhava-cakrakam'
'santānaḥ' -> 'vṛddhaḥ'
'vṛddhaḥ' -> 'yathā-ākṣepam' | 'kramāt'
'anādi-bhava-cakrakam' -> 'iti'
```

**Feature chart checkpoints.** `DEVELOPMENT` spans [0, 4), `PASSAGE` [4, 8), `CONCLUSION` [8, 10), and the root [0, 10). The shared `REF` links development and renewed passage to the same continuum; its semantic constant is fixed in both rules. The dependency block records a proposed analysis and token coverage, not a second semantic derivation.

## 5. Translation

### Literal Translation
> The continuum, developed in sequence according to its projection, goes
> again to another world through afflictions and karmic actions. Thus is the
> beginningless wheel of becoming.

### Bhāṣya-informed study translation

> The continuum, developed in sequence according to its projection, again
> goes to another world through afflictions and karma; this is the
> beginningless wheel of becoming.

## 6. Philosophical Translation

> The conditioned World process proceeds recursively. A projected continuity
> develops into embodiment; mature embodiment becomes a field for renewed
> affliction and action; these conditions project another embodiment. No first
> cycle can be admitted without abandoning causal determination, yet no cycle
> is necessary once its causes are exhausted. Beginninglessness belongs to the
> regress of conditioned arising; liberation belongs to the exhaustibility of
> its grounds.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| yathākṣepam | according to projection | development follows the karmic projection established in the preceding verses |
| krama | ordered sequence | gradual developmental order rather than instantaneous completed embodiment |
| santāna | continuum / serial continuity | causally ordered series of developing phases |
| vṛddha | developed / grown | maturation through embryonic and embodied stages |
| kleśa | affliction | becomes active again as Faculties mature and helps reproduce the wheel |
| karma | karmic action | accumulates anew during embodied life and conditions further birth |
| paraloka | another world | subsequent world-position reached after death and intermediate continuity |
| anādi | beginningless | no causeless first member is admitted within the conditioned series |
| bhavacakraka | wheel of becoming | recursive system of birth, maturation, affliction, action, death, and rebirth |
| garbhāvasthā | embryonic stage | Bhāṣya's material specification of ordered development |
| kalala | first embryonic stage | first of the five cited developmental stages |
| arbuda | second embryonic stage | development following `kalala` |
| peśī | third embryonic stage | development following `arbuda` |
| ghana | fourth embryonic stage | compact stage following `peśī` |
| praśākhā | branching stage | development of limbs and subsequently hair, nails, Faculties, and marks |
| indriya-paripāka | maturation of Faculties | condition for renewed activation of affliction |
| karma-upacaya | accumulation of karma | regenerated projective capacity during embodied life |
| nirhetuka-prādurbhāva | causeless arising | unacceptable consequence of positing an absolute first birth |
| hetu-kṣaya | exhaustion of causes | ground for the possible end of the wheel |
| hetvadhīnatva | dependence upon causes | explains why the series is terminable |

The Bhāṣya's embryological passage contains probable e-text irregularities and
graphic medical descriptions. The present study extracts its ordered causal
argument without claiming to complete the philological or historical analysis
of that material.

## 8. Logical Determination

**Reading the verse formula.** The Base-continuum develops gradually according to its projection and, through afflictions and karma, goes again to another world. The concluding expression names this the beginningless wheel of becoming. The formula records these determinations together; it does not by itself derive every causal connection in the commentary.

```nltk-sem
development : \x.(DevelopsAccordingToProjection(x) & GraduallyDeveloped(x))
passage : \x.(PassageConditionedBy(x,afflictions) & PassageConditionedBy(x,karma) & GoesAgainTo(x,another_world))
wheel : WheelOfBecoming(wheel) & Beginningless(wheel) & Describes(wheel,base_continuum)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(DevelopsAccordingToProjection(base_continuum) & GraduallyDeveloped(base_continuum)) & ((PassageConditionedBy(base_continuum,afflictions) & PassageConditionedBy(base_continuum,karma)) & GoesAgainTo(base_continuum,another_world)) & (WheelOfBecoming(wheel) & Beginningless(wheel) & Describes(wheel,base_continuum))

# THEORY prose_beginningless_and_terminable
# EXPECT prose_beginningless_and_terminable T
Beginningless(wheel) & CanCeaseWhenCausesExhausted(wheel)

# THEORY rejected_beginningless_means_endless
# EXPECT rejected_beginningless_means_endless F
all x.(Beginningless(x) -> -CanCeaseWhenCausesExhausted(x))

# THEORY prose_renewal
# EXPECT prose_renewal T
BirthConditionedBy(birth,afflictions) & BirthConditionedBy(birth,karma) & ConditionsRenewal(birth,renewed_afflictions) & ConditionsRenewal(birth,renewed_karma)
```

```nltk-valuation
base_continuum => base_series
afflictions => prior_afflictions
karma => karmic_actions
another_world => later_world
wheel => becoming_wheel
birth => embodied_birth
renewed_afflictions => later_afflictions
renewed_karma => later_karma
DevelopsAccordingToProjection => {base_series}
GraduallyDeveloped => {base_series}
PassageConditionedBy => {(base_series,prior_afflictions),(base_series,karmic_actions)}
GoesAgainTo => {(base_series,later_world)}
WheelOfBecoming => {becoming_wheel}
Beginningless => {becoming_wheel}
Describes => {(becoming_wheel,base_series)}
CanCeaseWhenCausesExhausted => {becoming_wheel}
BirthConditionedBy => {(embodied_birth,prior_afflictions),(embodied_birth,karmic_actions)}
ConditionsRenewal => {(embodied_birth,later_afflictions),(embodied_birth,later_karma)}
```

**What the checks say.** The model makes the beginningless wheel compatible with possible cessation when its causes are exhausted. The false universal tests the proposed inference “beginningless means unable to cease.” This is a stipulated countermodel, not a derivation of cessation from beginninglessness or proof that the wheel actually ceases.

The Bhāṣya distinguishes prior affliction and karma, which condition birth, from renewed affliction and karma arising in dependence on the developed life. The separate `prose_renewal` formula records that distinction but does not build an infinite series or prove its beginninglessness. The text argues against a first causeless birth and compares cessation to a sprout no longer arising when its seed is exhausted.

The Bhāṣya also describes embryonic development and vulnerability in detail; its historical physiology is not validated by this model. The next unit, 3.20, turns explicitly to the twelve-membered formulation of dependent arising.

## 9. Interpretive Note

**Translation note.** Embryonic development, Faculty-maturation, renewed causal accumulation, and
termination through cause-exhaustion are Bhāṣya determinations.

VAK 3.19 closes the first great World-System movement. The spectacular Middle
World of karmic flight, distorted appearance, clarified womb-entry, and subtle
transition now descends into embryology, growth, mature Faculties, renewed
affliction, action, death, and another passage through the Middle.

```text
hidden transition
    becomes body

body
    becomes an operative cognition-platform

mature platform
    regenerates affliction and action

those conditions
    project another hidden transition
```

The recursive structure is:

```text
karma and affliction
    → projected rebirth
    → embryonic and embodied development
    → maturation of Faculties
    → renewed affliction and karma
    → death and intermediate existence
    → another birth
```

`Santāna` names the causal continuity among these phases, not an owner behind
them. No ātman carries the process: each phase depends on conditions and
contributes conditions to what follows.

The two temporal claims are distinct:

```text
anādi
    no first conditioned birth

hetu-kṣaya
    causes can be exhausted
    → no further birth
```

Beginninglessness therefore establishes neither an eternal world nor an
eternal bearer. Termination occurs through exhaustion of the conditions that
sustain recurrence, not through the escape of a permanent self.

The Kārikā names the beginningless wheel; the Bhāṣya supplies the
embryological sequence and the argument for termination through
cause-exhaustion. This note stays with those source-grounded determinations.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_19 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:BeginninglessWheelOfBecoming .

loka:BeginninglessWheelOfBecoming a organon:RecursiveCausalSystem ;
    organon:hasPhase loka:Projection,
        loka:IntermediateExistence,
        loka:Birth,
        loka:EmbodiedDevelopment,
        loka:FacultyMaturation,
        loka:RenewedAffliction,
        loka:KarmaAccumulation,
        loka:Death ;
    organon:reentersThrough loka:IntermediateExistence ;
    organon:hasFirstTemporalMember false ;
    organon:canTerminate true .

loka:EmbodiedDevelopment a organon:OrderedProcess ;
    organon:hasStage loka:Kalala,
        loka:Arbuda,
        loka:Pesi,
        loka:Ghana,
        loka:Prasakha .

loka:WheelTermination a organon:CausalCessation ;
    organon:requires loka:ExhaustionOfCauses ;
    organon:prevents loka:FurtherBirth .

organon:BeginningEndAsymmetry a organon:LogicalDetermination ;
    organon:rejects loka:CauselessFirstBirth ;
    organon:permits loka:CauseExhaustionEnding .
```
