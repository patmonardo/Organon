# VAK_3.10 — Intermediate Existence and Directed Transition

## 1. Sanskrit (Devanāgarī)

```sanskrit
मृत्यूपपत्तिभवयोरन्तरा भवतीह यः ।
गम्यदेशानुपेतत्वान्नोपपन्नोऽन्तराभवः ॥ ३.१० ॥
```

## 2. Sanskrit (IAST)

```text
mṛtyūpapattibhavayor antarā bhavatīha yaḥ /
gamyadeśānupetatvān nopapanno 'ntarābhavaḥ // 3.10 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| mṛtyu-upapatti-bhavayoḥ | locative dual compound | between death-existence and rebirth-existence |
| antarā | indeclinable | between; in the interval |
| bhavati | third-person singular present of √bhū | exists; comes to be |
| iha | indeclinable | here; in the account under discussion |
| yaḥ | nominative masculine singular relative pronoun | that which |
| gamya | future passive participle of √gam | to be reached |
| deśa | masculine noun | place; locus |
| anupetatvāt | ablative singular abstract noun from an-upeta | because of not having reached |
| upapannaḥ | nominative masculine singular past participle of upa-√pad | arrived into rebirth; reborn |
| antarābhavaḥ | nominative masculine singular | intermediate existence |

The compound `mṛtyu-upapatti-bhavayoḥ` establishes two terminal phases and
locates the referent of `yaḥ` between them. The second half names that referent
by excluding arrival at the destination.

**Grammar tokens.** Sandhi is opened in verse order: `bhavatīha` becomes `bhavati iha`, and `nopapanno’ntarābhavaḥ` becomes `na upapannaḥ antarābhavaḥ`. Compounds remain single tokens; the Sanskrit witness above remains unchanged.

```text
# tokens: mṛtyu-upapatti-bhavayoḥ antarā bhavati iha yaḥ gamya-deśa-anupetatvāt na upapannaḥ antarābhavaḥ
```

## 4. Grammar

The first half is a relative clause: *yaḥ*, “that which,” exists here between death-existence and rebirth-existence. The dual `-bhavayoḥ` names the two phases between which it occurs. The final term names the referent *antarābhavaḥ*, intermediate existence.

The ablative compound *gamya-deśa-anupetatvāt* gives a reason: because it has not reached the destination, it is not yet *upapanna*. The Bhāṣya explains that the intermediate configuration has already arisen, but has not arrived in the ensuing rebirth. “Arisen” and “arrived at rebirth” therefore cannot simply be treated as the same determination.

The feature grammar follows normalized verse order. `REF` and masculine singular features connect the relative pronoun with its named referent; `CASE=abl` records the reason phrase. `SEM` expressions combine the interval, existence, non-arrival, and naming around a single existentially bound referent. The model treats the destination as one contextual constant. It records the reason and conclusion together; it does not formalize the causal force of “because” as an unrestricted inference.

```nltk-fcfg
% start S
# tokens: mṛtyu-upapatti-bhavayoḥ antarā bhavati iha yaḥ gamya-deśa-anupetatvāt na upapannaḥ antarābhavaḥ
S[SEM=<exists x.(?relative(x) & ?resolution(x))>] -> RELATIVE[REF=?r, GENDER=?g, NUM=?n, SEM=?relative] RESOLUTION[REF=?r, GENDER=?g, NUM=?n, SEM=?resolution]
RELATIVE[REF=?r, GENDER=?g, NUM=?n, SEM=<\x.(?between(x) & ?existence(x))>] -> INTERVAL[CASE=loc, NUM=dual, SEM=?between] BETWEEN EXISTENCE[PERS=third, NUM=sg, SEM=?existence] HERE RELATIVE_PRON[CASE=nom, NUM=?n, GENDER=?g, REF=?r]
INTERVAL[CASE=loc, NUM=dual, SEM=<\x.Between(x,death_existence,rebirth_existence)>] -> 'mṛtyu-upapatti-bhavayoḥ'
BETWEEN -> 'antarā'
EXISTENCE[PERS=third, NUM=sg, SEM=<\x.ExistsHere(x)>] -> 'bhavati'
HERE -> 'iha'
RELATIVE_PRON[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate] -> 'yaḥ'
RESOLUTION[REF=?r, GENDER=?g, NUM=?n, SEM=<\x.(?reason(x) & ?notreborn(x) & ?name(x))>] -> REASON[CASE=abl, SEM=?reason] NEGATION REBORN[CASE=nom, NUM=?n, GENDER=?g, SEM=?notreborn] NAME[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?name]
REASON[CASE=abl, SEM=<\x.-Reached(x,destination)>] -> 'gamya-deśa-anupetatvāt'
NEGATION -> 'na'
REBORN[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.-ArrivedAtRebirth(x)>] -> 'upapannaḥ'
NAME[CASE=nom, NUM=sg, GENDER=masc, REF=intermediate, SEM=<\x.IntermediateExistence(x)>] -> 'antarābhavaḥ'
```

```nltk-dep
'antarābhavaḥ' -> 'yaḥ' | 'upapannaḥ'
'yaḥ' -> 'bhavati'
'bhavati' -> 'mṛtyu-upapatti-bhavayoḥ' | 'antarā' | 'iha'
'upapannaḥ' -> 'gamya-deśa-anupetatvāt' | 'na'
```

**Feature chart checkpoints.** `RELATIVE` spans [0, 5), `RESOLUTION` [5, 9), and the root [0, 9). Shared features link the relative and the named referent; lambda application and existential binding produce one referent in the root formula. The dependency block records token vocabulary and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> That which exists here between death-existence and rebirth-existence, because
> it has not reached the destination, is not yet reborn: it is intermediate
> existence.

### Bhāṣya-informed study translation

> Whatever arises here between death-existence and rebirth-existence is
> intermediate existence. Because it has not reached its destination, it has
> not yet arrived at rebirth.

## 6. Philosophical Translation

> The World System does not pass from death to rebirth as an unexplained jump.
> It determines an intermediate phase: a continuity has ceased to occupy its
> former embodiment but has not yet arrived at the locus where its projected
> result will become manifest and complete its realization. Transition is
> therefore directed and mediated through a determinate transition-phase.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| mṛtyubhava / maraṇabhava | death-existence | terminal phase of the preceding embodied course |
| upapattibhava | rebirth-existence | arrival into the ensuing mode and locus of existence |
| antarābhava | intermediate existence | arisen transition-phase between death and rebirth |
| intermediate configuration | sentient configuration | Bhāṣya designation for what arises in the interval |
| gatyantarāla | interval between destinies | doctrinal position occupied by intermediate existence |
| jāta | arisen | obtains of the intermediate configuration before arrival |
| upapanna | arrived into rebirth | arrival-force explained from the motion-sense of √pad |
| gamya-deśa | destination-locus | where the projected result manifests and completes |
| ākṣipta-vipāka | projected karmic result | result already cast or projected toward realization |
| abhivyakti | manifestation | coming to expression of the projected result |
| samāpti | completion | fulfillment of that result at its destination |
| yukti | reasoning | first announced control for proving intermediate existence |
| āgama | authoritative testimony | second announced control for proving it |
| nikāyāntarīya | adherent of another school | attribution for the discontinuous-rebirth thesis |

The working research e-text is non-critical. Its transmitted reading is
retained as the witness; grammatical normalization belongs to the analysis,
not to a silently substituted source text.

## 8. Logical Determination

**Reading the verse formula.** There is an intermediate existence that exists here between death-existence and rebirth-existence, has not reached the destination, and has not arrived at rebirth. The same bound `x` is used throughout: these are determinations of one referent, not five unrelated events. The formula is a logical projection of the verse's definition; writing an existential formula does not independently establish that such a phase exists.

```nltk-sem
interval : \x.Between(x,death_existence,rebirth_existence)
nonarrival : \x.-Reached(x,destination)
not_reborn : \x.-ArrivedAtRebirth(x)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
exists x.((Between(x,death_existence,rebirth_existence) & ExistsHere(x)) & (-Reached(x,destination) & -ArrivedAtRebirth(x) & IntermediateExistence(x)))

# THEORY arisen_not_arrived
# EXPECT arisen_not_arrived T
HasArisen(intermediate_phase) & -ArrivedAtRebirth(intermediate_phase) & IntermediateExistence(intermediate_phase)

# THEORY rejected_arisen_already_reborn
# EXPECT rejected_arisen_already_reborn F
HasArisen(intermediate_phase) & ArrivedAtRebirth(intermediate_phase)

# THEORY rejected_every_nonarrival_is_intermediate
# EXPECT rejected_every_nonarrival_is_intermediate F
all x.(-Reached(x,destination) -> IntermediateExistence(x))

# THEORY alternative_reported
# EXPECT alternative_reported T
ReportsDiscontinuity(other_school,rebirth_existence) & AnnouncesReasonAndTeaching(commentary)
```

```nltk-valuation
death_existence => death_phase
rebirth_existence => rebirth_phase
destination => destination_locus
intermediate_phase => interval_phase
other_school => rival_school
commentary => bhasya_account
Between => {(interval_phase,death_phase,rebirth_phase)}
ExistsHere => {interval_phase}
Reached => {}
ArrivedAtRebirth => {}
IntermediateExistence => {interval_phase}
HasArisen => {interval_phase}
ReportsDiscontinuity => {(rival_school,rebirth_phase)}
AnnouncesReasonAndTeaching => {bhasya_account}
```

**What the checks say.** The model represents one arisen intermediate phase that has not reached its destination or arrived at rebirth. It also makes false the universal claim that every non-arrival is an intermediate existence: the model's other objects are not thereby intermediate phases. Non-arrival alone is not a sufficient definition; the interval and the account's other determinations matter.

`Between` records the ordered phase relation; it does not model a physical journey. The destination is a contextual constant, not a function assigning a destination to every possible continuity. The conjunction records non-arrival and not-yet-rebirth without deriving the latter from the former. The Bhāṣya defines the destination as the place where projected `vipāka` manifests and reaches completion; that further determination is not derived by the verse grammar.

The rival school is represented as **reporting** a discontinuous rebirth, while the commentary announces reasoning and authoritative teaching in response. The finite model does not prove either position. The proof begins in 3.11; 3.10 defines the proposed phase and states the dispute.

## 9. Interpretive Note

**Translation note.** “Sentient configuration,” orientation toward another rebirth, and the
definition of the destination through `vipāka` are Bhāṣya determinations. The
Kārikā itself defines the interval by non-arrival.

VAK 3.10 gives the World System a transition protocol. Death, transit, and
rebirth are distinguishable system-states, while the destination is specified
by the manifestation and completion of projected `vipāka`. This is
Transcendental Technē as our project characterization, not Vasubandhu's own
name for his doctrine.

The previously hidden subtle process is now partly exposed:

```text
withdrawal from a prior embodied station
    ↓
arising of an intermediate configuration
    ↓
directed transition without arrival
    ↓
manifestation of projected result at its fitting locus
    ↓
new embodied station
```

This is not yet the **Siva Trademark** code for freely taking up and disposing
of bodies. It is the conditioned World-process within which embodiments are
exchanged. The text determines a directed continuity and its successive
configurations.

For the Rational Moral Agent, the decisive distinction is between an
available position and an achieved Cognition-station:

```text
sthāna
    a locus that can be occupied

vijñānasthiti
    a lawful station of Cognition
```

A physical refuge can alter the former without securing the latter. Within
the World System, the operative result determines where a configuration can
manifest and complete—not the Agent's declaration that some place is secure.
Rudra's destabilization of a Cognition-station remains our speculative
Siva-level reading; the Kārikā's textual machinery is `antarābhava`,
`gamya-deśa`, and projected `vipāka`.

Finally, the passage is methodological as well as cosmological. Vasubandhu
does not answer a rival transition-model by spectacle. The contested process
must submit to both inferential articulation and received testimony. The
World System is thus reconstructed as an accountable Technē whose hidden
operations are to be demonstrated, beginning in the next verse.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_10 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:IntermediateTransitionSchema ;
    vak:announces organon:TwofoldProofStandard .

loka:IntermediateTransitionSchema a organon:TransitionSchema ;
    organon:hasInitialPhase loka:DeathExistence ;
    organon:hasMediatingPhase loka:IntermediateExistence ;
    organon:hasArrivalPhase loka:RebirthExistence .

loka:IntermediateExistence a organon:ConditionedPhase ;
    organon:isArisen true ;
    organon:hasDestination loka:DestinationLocus ;
    organon:hasReachedDestination false .

loka:DestinationLocus a organon:ResultRealizationLocus ;
    organon:manifests loka:ProjectedVipaka ;
    organon:completes loka:ProjectedVipaka .

loka:NikayantarikaDiscontinuityThesis a organon:ContestedThesis ;
    organon:denies loka:IntermediateExistence ;
    organon:rejectedBy vak:VAK_3_10 ;
    organon:proofDeferredTo vak:VAK_3_11 .

organon:TwofoldProofStandard a organon:ValidationSchema ;
    organon:requires organon:Yukti, organon:Agama .
```
