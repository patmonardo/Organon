# VAK_3.13 — Projected Form and the Four Phases of Existence

## 1. Sanskrit (Devanāgarī)

```sanskrit
एकाक्षेपादसावैष्यत्पूर्वकालभवाकृतिः ।
स पुनर्मरणात्पूर्व उपपत्तिक्षणात्परः ॥ ३.१३ ॥
```

## 2. Sanskrit (IAST)

```text
ekākṣepād asāv aiṣyatpūrvakālabhavākṛtiḥ /
sa punar maraṇāt pūrva upapattikṣaṇāt paraḥ // 3.13 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| ekākṣepāt | ablative singular compound | through one and the same projection |
| asau | nominative masculine singular pronoun | this intermediate existence |
| aiṣyat | future participial form in compound | going to be; coming |
| pūrvakālabhava | masculine compound | existence from the rebirth-moment until before death |
| ākṛtiḥ | nominative feminine singular | form; configuration |
| saḥ | nominative masculine singular pronoun | that `pūrvakālabhava` |
| punaḥ | indeclinable | in turn; now |
| maraṇāt pūrvaḥ | ablative with predicate adjective | before death |
| upapattikṣaṇāt paraḥ | ablative with predicate adjective | after the moment of rebirth |

The referent changes across the two halves. `Asau` points to `antarābhava`;
`saḥ` resumes the immediately preceding `pūrvakālabhava`. This distinction is
required by the Bhāṣya's definition and by the natural government of `pūrvaḥ`
and `paraḥ`.

**Grammar tokens.** Sandhi is opened in verse order: `ekākṣepād asāv aiṣyat-` becomes `eka-ākṣepāt asau aiṣyat-`, and `pūrvakālabhavākṛtiḥ` remains a single compound within the final token of the first clause. The Sanskrit witness above remains unchanged. The pronoun referents and the karmic sense of projection follow the Bhāṣya.

```text
# tokens: eka-ākṣepāt asau aiṣyat-pūrvakālabhava-ākṛtiḥ saḥ punaḥ maraṇāt pūrvaḥ upapatti-kṣaṇāt paraḥ
```

## 4. Grammar

The first half says that **this intermediate existence** has the form of the coming *pūrvakālabhava* through one projection. The Bhāṣya explains that the same karma projects the coming destiny and the intermediate existence that reaches it. Form-correspondence is not already arrival at rebirth.

The second half defines **that prior-time existence**, not the intermediate phase: it is after the rebirth-moment and before death. The referent of `saḥ` shifts to the future life-phase mentioned in the preceding compound. “Prior-time” therefore does not mean “before rebirth”; in this passage the phase is prior to death and follows the rebirth-junction.

The feature grammar follows normalized verse order. The first pronoun has `REF=intermediate`; the second has `REF=life`. Shared feature variables connect each pronoun to the intended predicate, and `CASE=abl` marks the source of projection and the two temporal reference points. `SUPPLIED=prose` marks the Bhāṣya-informed referents and shared-projection reading. The formula represents the two phases as distinct constants; it does not derive their numerical distinctness or the mechanism of karma.

```nltk-fcfg
% start S
# tokens: eka-ākṣepāt asau aiṣyat-pūrvakālabhava-ākṛtiḥ saḥ punaḥ maraṇāt pūrvaḥ upapatti-kṣaṇāt paraḥ
S[SEM=<(?form & ?time)>] -> FORM_CLAUSE[SEM=?form] TIME_CLAUSE[SEM=?time]
FORM_CLAUSE[SUPPLIED=prose, SEM=<(?projection(?phase) & ?form(?phase))>] -> PROJECTION[CASE=abl, SEM=?projection] THIS[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?phase] COMING_FORM[REF=?r, SEM=?form]
PROJECTION[CASE=abl, SEM=<\x.SameProjection(x,coming_life)>] -> 'eka-ākṣepāt'
THIS[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<intermediate_phase>] -> 'asau'
COMING_FORM[REF=intermediate, SEM=<\x.HasFormOf(x,coming_life)>] -> 'aiṣyat-pūrvakālabhava-ākṛtiḥ'
TIME_CLAUSE[SUPPLIED=prose, SEM=<(?before(?life) & ?after(?life))>] -> THAT[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?life] AGAIN BEFORE_PART[REF=?r, SEM=?before] AFTER_PART[REF=?r, SEM=?after]
THAT[CASE=nom, NUM=sg, GENDER=masc, REF=life, SEM=<coming_life>] -> 'saḥ'
AGAIN -> 'punaḥ'
BEFORE_PART[REF=life, SEM=<?before(?death)>] -> DEATH[CASE=abl, SEM=?death] BEFORE[CASE=nom, NUM=sg, GENDER=masc, SEM=?before]
DEATH[CASE=abl, SEM=<death_moment>] -> 'maraṇāt'
BEFORE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\y x.Before(x,y)>] -> 'pūrvaḥ'
AFTER_PART[REF=life, SEM=<?after(?rebirth)>] -> REBIRTH[CASE=abl, SEM=?rebirth] AFTER[CASE=nom, NUM=sg, GENDER=masc, SEM=?after]
REBIRTH[CASE=abl, SEM=<rebirth_moment>] -> 'upapatti-kṣaṇāt'
AFTER[CASE=nom, NUM=sg, GENDER=masc, SEM=<\y x.After(x,y)>] -> 'paraḥ'
```

```nltk-dep
'asau' -> 'eka-ākṣepāt' | 'aiṣyat-pūrvakālabhava-ākṛtiḥ' | 'saḥ'
'saḥ' -> 'punaḥ' | 'pūrvaḥ' | 'paraḥ'
'pūrvaḥ' -> 'maraṇāt'
'paraḥ' -> 'upapatti-kṣaṇāt'
```

**Feature chart checkpoints.** `FORM_CLAUSE` spans [0, 3), `TIME_CLAUSE` [3, 9), and the root [0, 9). The two `REF` values track different referents; the shared variable within each clause constrains that clause's analysis. The dependency block records a proposed analysis and token coverage, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Through one and the same projection, this [intermediate existence] has the
> form of the coming prior-time existence. That [prior-time existence], in
> turn, is before death and after the moment of rebirth.

### Bhāṣya-informed study translation

> Through one projection, this [intermediate existence] has the form of the
> coming prior-time existence. That existence, in turn, follows the moment
> of rebirth and precedes death.

## 6. Philosophical Translation

> Transition is already configured by its result without being identical with
> that result. One karmic projection determines both the destination and a
> corresponding intermediate form ordered toward it. The ensuing embodied
> life is then discriminated as a temporal-functional phase of the Bases:
> after the rebirth-junction and before death.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| eka-ākṣepa | one and the same projection | one karma projects destination and matching intermediate existence |
| karma | action with projective efficacy | Bhāṣya-specified ground of the single projection; full mechanics deferred to Karmanirdeśa |
| gati | destiny / resultant course | destination projected by karma |
| antarābhava | intermediate existence | transition configuration shaped toward the coming destiny |
| aiṣyat | coming; going to be | marks the future life-form toward which transition is ordered |
| ākṛti | form / configuration | destiny-corresponding form borne in advance by intermediate existence |
| bhava | existence-phase | generally defined by the Bhāṣya as the five appropriated Bases |
| pañcopādānaskandha | five appropriated Bases | Bhāṣya definition of `bhava` in this analysis |
| pūrvakālabhava | prior-time existence | life-phase after rebirth and before death |
| upapattibhava | rebirth-existence | junction-moment within a destiny |
| pratisandhikṣaṇa | moment of junction | Bhāṣya specification of the rebirth-moment |
| maraṇabhava | death-existence | final moment of an embodied life |
| karmapratibandha | karmic obstruction | Bhāṣya explanation preventing imagined destructive contact |

The working Bhāṣya witness contains typographical irregularities such as
`upapattibhabo` and `maraṇabhabo`. They are evidence about the e-text, not
readings silently imported into the established Sanskrit.

## 8. Logical Determination

**Reading the verse formula.** The intermediate phase and the coming prior-time life are coordinated by one projection, and the intermediate phase has the form of that coming life. The coming life is **before death and after the rebirth-moment**. The two pronouns have different referents: `asau` is the intermediate phase; `saḥ` is the coming life-phase.

```nltk-sem
projection : \x.SameProjection(x,coming_life)
form : \x.HasFormOf(x,coming_life)
before : \y x.Before(x,y)
after : \y x.After(x,y)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SameProjection(intermediate_phase,coming_life) & HasFormOf(intermediate_phase,coming_life)) & (Before(coming_life,death_moment) & After(coming_life,rebirth_moment))

# THEORY prose_same_karma
# EXPECT prose_same_karma T
Projects(karma,intermediate_phase) & Projects(karma,future_destiny) & DirectedToward(intermediate_phase,future_destiny)

# THEORY phases_distinguished
# EXPECT phases_distinguished T
intermediate_phase != coming_life & Before(intermediate_phase,rebirth_moment) & After(coming_life,rebirth_moment)

# THEORY rejected_prior_life_before_rebirth
# EXPECT rejected_prior_life_before_rebirth F
Before(coming_life,rebirth_moment) & Before(coming_life,death_moment)

# THEORY rejected_intermediate_already_life
# EXPECT rejected_intermediate_already_life F
intermediate_phase = coming_life
```

```nltk-valuation
intermediate_phase => interval_phase
coming_life => life_phase
rebirth_moment => rebirth_junction
death_moment => final_moment
karma => karmic_cause
future_destiny => projected_destiny
SameProjection => {(interval_phase,life_phase)}
HasFormOf => {(interval_phase,life_phase)}
Before => {(interval_phase,rebirth_junction),(life_phase,final_moment)}
After => {(life_phase,rebirth_junction)}
Projects => {(karmic_cause,interval_phase),(karmic_cause,projected_destiny)}
DirectedToward => {(interval_phase,projected_destiny)}
```

**What the checks say.** The model distinguishes the intermediate phase from the coming life and makes false the reading that the life-phase is before rebirth. `HasFormOf` records a correspondence of form, not identity of the two phases. `SameProjection` is a compact representation of the verse; the separate Bhāṣya formula specifies karma as projecting the intermediate phase and future destiny. No axiom in this model derives the former predicate from the latter.

`Before` and `After` represent the Bhāṣya's temporal bounds for a life-phase; they are not a general theory of time or of interval endpoints. The model stipulates the named objects as distinct and tests the proposed reading; it does not prove the doctrinal account.

The Bhāṣya defines the four *bhava* functions as rebirth-junction, prior-time life, death-moment, and intermediate existence. Its account of the intermediate form's size and the Bodhisattva's dream further distinguishes a described form from a symbolic appearance. Those are commentary-level determinations, not consequences generated by the verse grammar.

## 9. Interpretive Note

**Translation note.** The identification of karma as the one projection, and the precise extension
of the life-phase, are Bhāṣya determinations.

VAK 3.13 advances the World System from transition-continuity to
transition-configuration. The intermediate phase is not an empty corridor. It
is generated with a form already corresponding to the embodied course that
will follow.

```text
projected result
    determines destination
    and configures the transition toward it

transition-form
    prefigures successor embodiment
    without yet constituting rebirth
```

This is Transcendental Technē as project architecture. The World System does
not merely move an already finished Agent between locations; it configures the
mode through which the sentient continuity can arrive at its next embodiment.
The Rational Moral Agent here undergoes conditioned projection rather than
freely selecting its platform.

This comes close to the **Siva Trademark** problem of taking up bodies, but
only from below. The Kośa identifies a single projective law coordinating
destination and transitional embodiment. It does not yet disclose Rudra as a
free operator of manifestation and withdrawal. That higher reading remains a
declared Organon horizon.

The fourfold `bhava` analysis also gives us a cleaner state-machine:

```text
rebirth-junction
    → embodied life-course
    → death-moment
    → intermediate transition
    → rebirth-junction
```

But this is not merely a loop of locations. Each phase is a determination of
the five appropriated Bases, and the coming embodied configuration is
already operative as the telos of the intermediate form.

The Bhāṣya has only been used here to establish those load-bearing relations.
Its subtle-body claims, karmic obstruction, and theory of projection still
require later direct study.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_13 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:SingleProjectionSchema,
        loka:FourBhavaPhaseSchema .

loka:SingleProjectionSchema a organon:CausalCoordination ;
    organon:hasProjectingCondition loka:OneKarma ;
    organon:projects loka:FutureDestiny,
        loka:IntermediateExistence ;
    organon:coordinates loka:IntermediateForm,
        loka:ComingEmbodiedForm .

loka:IntermediateExistence a organon:TransitionPhase ;
    organon:hasForm loka:IntermediateForm ;
    organon:directedToward loka:FutureDestiny ;
    organon:isAlreadyRebirth false .

loka:FourBhavaPhaseSchema a organon:TemporalFunctionalSchema ;
    organon:hasPhase loka:RebirthExistence,
        loka:PriorTimeExistence,
        loka:DeathExistence,
        loka:IntermediateExistence .

loka:PriorTimeExistence a organon:BaseLifePhase ;
    organon:beginsAfter loka:RebirthMoment ;
    organon:endsBefore loka:DeathMoment ;
    organon:hasConstituents loka:FiveAppropriatedBases .
```
