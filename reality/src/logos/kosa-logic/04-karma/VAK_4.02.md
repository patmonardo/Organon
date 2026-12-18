# VAK_4.02 — Manifest Action, Configuration, and Momentariness

## 1. Sanskrit (Devanāgarī)

```sanskrit
ते तु विज्ञप्त्यविज्ञप्ती कायविज्ञप्तिरिष्यते ।
संस्थानं न गतिर्यस्मात् संस्कृतं क्षणिकं व्ययात् ॥ ४.२ ॥
```

## 2. Sanskrit (IAST)

```text
te tu vijñaptyavijñaptī kāyavijñaptir iṣyate /
saṃsthānaṃ na gatir yasmāt saṃskṛtaṃ kṣaṇikaṃ vyayāt // 4.2 //
```

VAK 4.01 identifies Cetanā as mental karma and distinguishes the bodily and
verbal actions produced after intending. `Te` resumes those two actions. The
Bhāṣya makes the opening compression explicit: bodily and verbal karma each
have both a `vijñapti` and an `avijñapti` mode. These terms do not rename
Cetanā.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| te | nominative neuter dual pronoun | those two: bodily and verbal actions from 4.01 |
| tu | contrastive or transitional particle | now / as for those two |
| vijñaptyavijñaptī | nominative feminine dual compound | manifestation/disclosure and non-disclosing continuity; the Bhāṣya supplies the distributive relation to each of the two actions |
| kāyavijñaptiḥ | nominative feminine singular compound | bodily manifestation / bodily making-known |
| iṣyate | present passive, third-person singular | is accepted, maintained, or held to be |
| saṃsthānam | nominative neuter singular | configuration, determinate spatial arrangement |
| na | negative particle | not |
| gatiḥ | nominative feminine singular | going, motion, passage to another place |
| yasmāt | ablative singular relative pronoun | because; for the reason that |
| saṃskṛtam | nominative neuter singular, substantival adjective | whatever is conditioned |
| kṣaṇikam | nominative neuter singular adjective | momentary; immediately perishing after arising |
| vyayāt | ablative singular | because of perishing / from its passing away |

`Vijñapti` belongs to the semantic field of causing something to be distinctly
known or manifest. It must remain distinct from `vijñāna`:

```text
vijñāna
    Cognition (Discriminative Cognition)

vijñapti
    manifestation / making-known through action
```

`Avijñapti` is not simple nonexistence or failure to act. The controlled
technical rendering is **non-disclosing continuity**. The verse names it as a
mode of bodily and verbal karma, but its positive constitution must be
established by the following units.

```text
# tokens: te tu vijñapti-avijñaptī kāya-vijñaptiḥ iṣyate saṃsthānam na gatiḥ yasmāt saṃskṛtam kṣaṇikam vyayāt
```

## 4. Grammar

`Te tu` resumes the neuter dual `vākkāyakarmaṇī` of 4.01. The feminine
dual `vijñaptyavijñaptī` names the two modes in a compressed predicate;
the Bhāṣya spells out that each action has both. The next clause predicates
`saṃsthānam`, and denies `gati`, of bodily manifestation. `Yasmāt`
introduces the reason: the conditioned is momentary because it perishes.

Resolve *te* from 4.01. The Bhāṣya supplies *pratyekam*, so the two duals give four mode assignments. The second clause reports a position with *iṣyate*. The final ablative supplies the reason for momentariness.

```nltk-fcfg
% start S
# tokens: te tu vijñapti-avijñaptī kāya-vijñaptiḥ iṣyate saṃsthānam na gatiḥ yasmāt saṃskṛtam kṣaṇikam vyayāt
S[SEM=<(?modes & ?form & ?reason)>] -> MODES[SEM=?modes] FORM[SEM=?form] REASON[SEM=?reason]
MODES[SEM=<(HasMode(?body,?disclosure) & HasMode(?body,?continuity) & HasMode(?speech,?disclosure) & HasMode(?speech,?continuity))>] -> ANTECEDENT[CASE=nom, NUM=dual, SEM=?body, SECOND=?speech] TURN[FORM=particle] MODESPAIR[CASE=nom, NUM=dual, SEM=?disclosure, SECOND=?continuity]
ANTECEDENT[CASE=nom, NUM=dual, SEM=<body>, SECOND=<speech>] -> 'te'
TURN[FORM=particle] -> 'tu'
MODESPAIR[CASE=nom, NUM=dual, SEM=<disclosure>, SECOND=<continuity>] -> 'vijñapti-avijñaptī'
FORM[SEM=<(HeldAs(?bodily_disclosure,?configuration) & -HeldAs(?bodily_disclosure,?motion))>] -> SUBJECT[CASE=nom, NUM=sg, SEM=?bodily_disclosure] HELD[FORM=passive] SHAPE[CASE=nom, NUM=sg, SEM=?configuration] NEG[FORM=particle] MOTION[CASE=nom, NUM=sg, SEM=?motion]
SUBJECT[CASE=nom, NUM=sg, SEM=<bodily_disclosure>] -> 'kāya-vijñaptiḥ'
HELD[FORM=passive] -> 'iṣyate'
SHAPE[CASE=nom, NUM=sg, SEM=<configuration>] -> 'saṃsthānam'
NEG[FORM=particle] -> 'na'
MOTION[CASE=nom, NUM=sg, SEM=<motion>] -> 'gatiḥ'
REASON[SEM=<(Momentary(?conditioned) & GroundOf(momentariness,?perishing))>] -> BECAUSE[FORM=particle] CONDITIONED[CASE=nom, NUM=sg, SEM=?conditioned] BRIEF[CASE=nom, NUM=sg] GROUND[CASE=abl, NUM=sg, SEM=?perishing]
BECAUSE[FORM=particle] -> 'yasmāt'
CONDITIONED[CASE=nom, NUM=sg, SEM=<conditioned>] -> 'saṃskṛtam'
BRIEF[CASE=nom, NUM=sg] -> 'kṣaṇikam'
GROUND[CASE=abl, NUM=sg, SEM=<perishing>] -> 'vyayāt'
```

```nltk-dep
'te' -> 'tu' | 'vijñapti-avijñaptī' | 'iṣyate' | 'kṣaṇikam'
'iṣyate' -> 'kāya-vijñaptiḥ' | 'saṃsthānam' | 'na' | 'gatiḥ'
'kṣaṇikam' -> 'yasmāt' | 'saṃskṛtam' | 'vyayāt'
```

## 5. Translation

### Literal Translation
> Those two, however, are manifestation and non-disclosing continuity. Bodily
> manifestation is held to be configuration, not motion, because the
> conditioned is momentary owing to its perishing.

### Bhāṣya-informed study translation

> Those two actions, bodily and verbal, each have manifestation and
> non-disclosing continuity. Bodily manifestation is configuration, not motion,
> because whatever is conditioned perishes in the moment it arises.

## 6. Philosophical Translation

> Those two [bodily and verbal karmas], however, are manifestation and non-disclosing continuity. Bodily manifestation is held to be configuration, not motion, because the conditioned is momentary on account of its perishing.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| vijñapti | manifestation / disclosure | expressive mode of bodily or verbal karma |
| avijñapti | non-disclosing continuity | mode assigned to each bodily and verbal action; positive determination remains for subsequent verses |
| vijñapti-avijñapti-svabhāva | having manifestation and non-disclosing continuity as natures | Bhāṣya's distributive analysis of bodily and verbal karma |
| kāya-vijñapti | bodily manifestation | bodily configuration generated under the determination of consciousness |
| cittavaśena | under the direction or power of consciousness | Bhāṣya-only condition distinguishing expressive configuration from mere shape |
| tathā tathā saṃsthāna | configuration in this or that determinate manner | Bhāṣya expansion of bodily manifestation |
| saṃsthāna | configuration | determinate bodily arrangement rather than enduring transit |
| gati | motion / going | rival account of bodily karma as the motion of a moving body |
| prasyandamāna | moving / flowing forth | Bhāṣya's characterization of the body in the rival account |
| saṃskṛta | conditioned | dependently produced and necessarily perishing occurrence |
| kṣaṇa | moment | Bhāṣya: acquisition of existence immediately followed by destruction |
| kṣaṇika | momentary | possessing such a moment; not persisting into a second moment |
| ātmalābha | acquisition of its own existence | Bhāṣya expression for the arising of a conditioned occurrence |
| anantaravināśin | immediately perishing | Bhāṣya determination of the momentary |
| vyaya | perishing / passing away | verse's ground for the momentariness of the conditioned |
| deśāntarasaṃkrānti | transference to another place | what an enduring-motion account requires and momentariness excludes |
| akasmika-vināśa | destruction without a separately producing cause | Bhāṣya claim initiating the proof of momentariness |
| anumānasādhya | to be established by inference | Bhāṣya's methodological judgment about destruction and succession |

The working distinction is:

```text
saṃsthāna
    the presently determinate articulation of the body

gati
    the alleged transit of one identical conditioned entity
    across successive places
```

The first is maintained here; the second is rejected.

## 8. Logical Determination

Bodily and verbal action → the two forms named in the verse; bodily manifestation → configuration, not movement; the final clause relates conditioned existence to momentariness and perishing.

The model records the argument against transfer of the same entity. The four mode assignments classify actions. Actual possession by a person is a separate question in 4.25.

```nltk-sem
modes : HasMode(body,disclosure) & HasMode(body,continuity) & HasMode(speech,disclosure) & HasMode(speech,continuity)
form : HeldAs(bodily_disclosure,configuration) & -HeldAs(bodily_disclosure,motion)
reason : Momentary(conditioned) & GroundOf(momentariness,perishing)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(HasMode(body,disclosure) & HasMode(body,continuity) & HasMode(speech,disclosure) & HasMode(speech,continuity)) & (HeldAs(bodily_disclosure,configuration) & -HeldAs(bodily_disclosure,motion)) & (Momentary(conditioned) & GroundOf(momentariness,perishing))

# THEORY perishing_in_place
# EXPECT perishing_in_place T
CeasesAt(conditioned,origin) & -Transfers(conditioned)

# THEORY pair_by_order_only
# EXPECT pair_by_order_only F
HasMode(body,disclosure) & -HasMode(body,continuity)

# THEORY extend_dual
# EXPECT extend_dual F
HasMode(body,disclosure) & HasMode(mental,disclosure)
```

```nltk-valuation
body => body_d
continuity => continuity_d
disclosure => disclosure_d
speech => speech_d
bodily_disclosure => bodily_disclosure_d
configuration => configuration_d
conditioned => conditioned_d
momentariness => momentariness_d
perishing => perishing_d
origin => origin_d
motion => motion_d
mental => mental_d
HasMode => {(body_d,continuity_d), (body_d,disclosure_d), (speech_d,disclosure_d), (speech_d,continuity_d)}
HeldAs => {(bodily_disclosure_d,configuration_d)}
Momentary => {conditioned_d}
GroundOf => {(momentariness_d,perishing_d)}
CeasesAt => {(conditioned_d,origin_d)}
Transfers => {}
```

## 9. Interpretive Note

**Translation note.** The distributive **each**, the body's being configured `cittavaśena`, “under
the direction of consciousness,” and the denial of passage by one identical
thing into another place are Bhāṣya determinations.

### Textual Connection

VAK 4.01 identifies Cetanā as mental karma and distinguishes the bodily and
verbal actions produced from it. VAK 4.02 takes up those produced actions,
states that each has both modes, and examines bodily manifestation. The
Bhāṣya's account of configuration and momentariness addresses bodily action;
the positive constitution of `avijñapti` and the wider account of karmic
continuity remain for the following verses.

### Cetanā and Bodily Manifestation

VAK 4.01 identifies Cetanā as mental karma and distinguishes the bodily and
verbal actions produced from it. VAK 4.02 takes up those two actions and
assigns both modes to each. The Bhāṣya then treats bodily manifestation in
particular: it is the body's configuration under the direction of
consciousness, not the transfer of one enduring conditioned thing between
places. The verse grounds this rejection of motion in momentariness. It names
`avijñapti` but does not yet establish its constitution.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix logic: <http://127.0.0.1:3000/logic#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

vak:VAK_4_02
    a vak:Karika ;
    rdfs:label "VAK 4.02" ;
    vak:continues vak:VAK_4_01 ;
    vak:belongsTo karma:AbhidharmaKarmaSection ;
    vak:hasTopic karma:Vijnapti,
        karma:Avijnapti,
        karma:MomentaryBodilyManifestation .

karma:BodilyAction
    logic:hasMode karma:BodilyVijnapti,
        karma:BodilyAvijnapti .

karma:VerbalAction
    logic:hasMode karma:VerbalVijnapti,
        karma:VerbalAvijnapti .

karma:BodilyVijnapti
    a logic:ManifestAction ;
    logic:hasDeterminateForm karma:Samsthana ;
    logic:isNotIdenticalWith karma:EnduringMotion .

karma:Samsthana
    a logic:MomentaryConfiguration ;
    logic:isGeneratedUnder karma:ConsciousnessDetermination .

karma:ConditionedOccurrence
    logic:hasTemporalMode logic:Momentary ;
    logic:perishesAt logic:PlaceOfArising .

organon:ExistentialActionReading
    a organon:InterpretiveModel ;
    logic:reads karma:ActionAsMomentaryEffectiveEvent ;
    organon:isNotPrimaryDoctrine true .
```
