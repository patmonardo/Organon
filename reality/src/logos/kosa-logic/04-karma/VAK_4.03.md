# VAK_4.03 — Perishing, Configuration, and Verbal Manifestation

## 1. Sanskrit (Devanāgarī)

```sanskrit
न कस्यचिदहेतोः स्याद्धेतुः स्याच्च विनाशकः ।
द्विग्राह्यं स्यान्न चाणौ तद्वाग्विज्ञप्तिस्तु वाग्ध्वनिः ॥ ४.३ ॥
```

## 2. Sanskrit (IAST)

```text
na kasyacid ahetoḥ syād hetuḥ syāc ca vināśakaḥ /
dvigrāhyaṃ syān na cāṇau tad vāgvijñaptis tu vāgdhvaniḥ // 4.3 //
```

This unusually compressed verse completes the argument against a separate
cause of destruction, turns the resulting momentariness against enduring
motion, and then records the Sautrāntika objections to configuration as an
independently real material entity. Its final pāda determines verbal
manifestation as vocal sound.

The argumentative subjects and school positions are not recoverable securely
from the isolated Kārikā alone. They are resolved by the continuous Bhāṣya
discussion extending from VAK 4.02 into this unit.

In its account of bodily action, the Bhāṣya distinguishes prior planning
Cetanā from the later Cetanā that impels the body. It also identifies verbal
manifestation with speech sound.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| na | negative particle | not |
| kasyacit | genitive singular indefinite pronoun | of anything / for anything |
| ahetoḥ | ablative singular compound | without a cause; because no cause is required |
| syāt | third-person singular optative | would be / would occur |
| hetuḥ | nominative masculine singular | cause or productive ground |
| vināśakaḥ | nominative masculine singular agent adjective | destructive; a producer of destruction |
| dvigrāhyam | nominative neuter singular gerundive compound | apprehensible by two sensory faculties |
| aṇau | locative masculine singular | in a single atom |
| tat | nominative neuter singular pronoun | that, namely configuration |
| vāgvijñaptiḥ | nominative feminine singular compound | verbal manifestation / verbal making-known |
| tu | contrastive particle | but / however |
| vāgdhvaniḥ | nominative masculine singular compound | vocal or speech-sound |

The Bhāṣya secures two otherwise uncertain referents:

```text
dvigrāhyam
    = configuration would be apprehensible by both eye and bodily touch

tat in na cāṇau tat
    = configuration is not present in a single atom
```

`Vināśaka` must be distinguished from `vināśa`:

```text
vināśa
    destruction / cessation

vināśaka
    something functioning as a destroyer
```

The verse contests the need for the second in order to explain the first.

```text
# tokens: na kasyacit ahetoḥ syāt hetuḥ syāt ca vināśakaḥ dvi-grāhyam syāt na ca aṇau tat vāk-vijñaptiḥ tu vāk-dhvaniḥ
```

## 4. Grammar

The first two clauses use the optative `syāt` with `ahetoḥ` and `hetuḥ ... vināśakaḥ`. The second line gives the nominal predicate `dvigrāhyam` and its qualification `na ca aṇau tad`. The final clause is a nominal identification: `vāk-vijñaptiḥ` is `vāk-dhvaniḥ`.

Keep the three optatives in the objections apart from the closing nominal clause. The two faculties are supplied from the discussion of configuration. The final *tu* shifts to speech.

```nltk-fcfg
% start S
# tokens: na kasyacit ahetoḥ syāt hetuḥ syāt ca vināśakaḥ dvi-grāhyam syāt na ca aṇau tat vāk-vijñaptiḥ tu vāk-dhvaniḥ
S[SEM=<(?loss & ?cause & ?shape & ?speech)>] -> LOSS[SEM=?loss] CAUSE[SEM=?cause] SHAPE[SEM=?shape] SPEECH[SEM=?speech]
LOSS[SEM=<(Consequence(caused_loss,no_causeless_loss))>] -> NEG[FORM=particle] ANY[CASE=gen, NUM=sg] CAUSELESS[CASE=abl, NUM=sg] CONDITIONAL[FORM=optative]
NEG[FORM=particle] -> 'na'
ANY[CASE=gen, NUM=sg] -> 'kasyacit'
CAUSELESS[CASE=abl, NUM=sg] -> 'ahetoḥ'
CONDITIONAL[FORM=optative] -> 'syāt'
CAUSE[SEM=<(Consequence(caused_loss,producer_as_destroyer) & WouldBecome(?producer,?destroyer))>] -> CAUSE[CASE=nom, NUM=sg, SEM=?producer] WOULD[FORM=optative] AND[FORM=particle] DESTROYER[CASE=nom, NUM=sg, SEM=?destroyer]
CAUSE[CASE=nom, NUM=sg, SEM=<producer>] -> 'hetuḥ'
WOULD[FORM=optative] -> 'syāt'
AND[FORM=particle] -> 'ca'
DESTROYER[CASE=nom, NUM=sg, SEM=<destroyer>] -> 'vināśakaḥ'
SHAPE[SEM=<(Consequence(real_shape,?two_faculties) & -PresentIn(?shape,?atom))>] -> TWOFOLD[CASE=nom, NUM=sg, SEM=?two_faculties] MIGHT[FORM=optative] NEG[FORM=particle] AND[FORM=particle] ATOM[CASE=loc, NUM=sg, SEM=?atom] THAT[CASE=nom, NUM=sg, SEM=?shape]
TWOFOLD[CASE=nom, NUM=sg, SEM=<two_faculties>] -> 'dvi-grāhyam'
MIGHT[FORM=optative] -> 'syāt'
NEG[FORM=particle] -> 'na'
AND[FORM=particle] -> 'ca'
ATOM[CASE=loc, NUM=sg, SEM=<atom>] -> 'aṇau'
THAT[CASE=nom, NUM=sg, SEM=<shape>] -> 'tat'
SPEECH[SEM=<(IdentifiedWith(?verbal,?vocal_sound))>] -> SUBJECT[CASE=nom, NUM=sg, SEM=?verbal] TURN[FORM=particle] SOUND[CASE=nom, NUM=sg, SEM=?vocal_sound]
SUBJECT[CASE=nom, NUM=sg, SEM=<verbal>] -> 'vāk-vijñaptiḥ'
TURN[FORM=particle] -> 'tu'
SOUND[CASE=nom, NUM=sg, SEM=<vocal_sound>] -> 'vāk-dhvaniḥ'
```

```nltk-dep
'syāt' -> 'na' | 'kasyacit' | 'ahetoḥ' | 'hetuḥ' | 'ca' | 'vināśakaḥ' | 'dvi-grāhyam' | 'aṇau' | 'tat' | 'vāk-dhvaniḥ'
'vāk-dhvaniḥ' -> 'vāk-vijñaptiḥ' | 'tu'
```

## 5. Translation

### Literal Translation
> For nothing would [destruction] be causeless, and the cause would become a
> destroyer. [Configuration] would be apprehensible by two [faculties], and it
> does not exist in a single atom. Verbal manifestation, however, is vocal
> sound.

### Bhāṣya-informed study translation

> If destruction required a cause as arising does, no destruction would be
> causeless, and the productive cause would become a destroyer. Configuration
> would be apprehended by sight and touch, yet is absent from a single atom.
> Verbal manifestation, however, is speech-sound.

## 6. Philosophical Translation

> [Destruction] would not be causeless for anything, and the cause would become a destroyer. [Configuration] would be apprehensible by two [faculties], and it does not exist in a single atom. Verbal manifestation, however, is vocal sound.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| vināśa | destruction / cessation | absence following a conditioned occurrence; not a further positive product |
| akāryatva | not being an effect or product | Bhāṣya ground for denying that destruction needs a productive cause |
| vināśaka | destroyer / destructive cause | alleged positive producer of destruction rejected by the argument |
| bhaṅgura | intrinsically perishable | Bhāṣya determination of produced conditioned occurrences |
| utpannamātra | having merely arisen | occurrence that perishes in the very fact of momentary production |
| kṣaṇabhaṅga | momentary perishing | result of the destruction argument and ground for rejecting enduring motion |
| gatyabhimāna | appearance or conviction of motion | serial arising in successive places mistakenly taken as one persisting motion |
| saṃsthāna | configuration | Vaibhāṣika: real bodily manifestation; Sautrāntika: designation upon arrangement |
| dravyataḥ | as an independently real entity | status denied to configuration by the Sautrāntika |
| dvigrāhya | apprehensible by two faculties | objection that one alleged material determination would belong to both sight and touch |
| aṇu / paramāṇu | atom | minimal material unit in which configuration is not found |
| saṃniveśa | arrangement / disposition | organized plurality upon which longness and other configurations are designated |
| prajñapti | designation | attribution grounded in arrangement without a separate configuration-entity |
| kāyādhiṣṭhāna karma | action having the body as its locus | Sautrāntika reconstruction of bodily action; *adhiṣṭhāna* is not the technical Basis (*āśraya*) |
| cetanā | Cetanā; volition or intending | specific role in the definition and division of karma; not all mental activity |
| saṃkalpa-cetanā | planning Cetanā | Bhāṣya: prior intending, “I shall act thus” |
| kriyā-cetanā | operative Cetanā | Bhāṣya: later volition that directs and impels the body |
| praṇetrī | directing / leading | Bhāṣya characterization of operative volition's relation to the body |
| citta | consciousness | distinct from Cetanā; in this passage, the Bhāṣya asks whether non-disclosing continuity follows consciousness |
| tejodhātu | Fire Principle | the intelligible rule of fiery operation in the boiling-water reply; distinct from Fire as Element at the Base level and from its Essential aspect |
| vijñapti / avijñapti | manifestation/disclosure / non-disclosing continuity | distinct modes in the karma discussion; the further dispute over avijñapti begins in 4.04 |
| vāg-vijñapti | verbal manifestation | speech as manifest action |
| vāk-dhvani | vocal sound / speech-sound | material manifestation of verbal karma |

The two schools preserve different meanings of `saṃsthāna`:

```text
Vaibhāṣika:
    saṃsthāna is a real material determination

Sautrāntika:
    saṃsthāna is a grounded designation
    upon material determinations arranged in a certain manner
```

`Prajñapti` does not here mean arbitrary fiction. The configuration is grounded
in a real arrangement; what is denied is an additional independent entity over
and above the arranged plurality.

## 8. Logical Determination

The verse moves from its two clauses about cause and destruction, to a predication about configuration, and closes by identifying verbal manifestation with vocal sound.

Both schools can speak of configuration. The disagreement concerns its separate reality. The Sautrāntika account distinguishes a planning volition from the volition that moves the body.

```nltk-sem
loss : Consequence(caused_loss,no_causeless_loss)
cause : Consequence(caused_loss,producer_as_destroyer) & WouldBecome(producer,destroyer)
shape : Consequence(real_shape,two_faculties) & -PresentIn(shape,atom)
speech : IdentifiedWith(verbal,vocal_sound)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Consequence(caused_loss,no_causeless_loss)) & (Consequence(caused_loss,producer_as_destroyer) & WouldBecome(producer,destroyer)) & (Consequence(real_shape,two_faculties) & -PresentIn(shape,atom)) & (IdentifiedWith(verbal,vocal_sound))

# THEORY operative_volition
# EXPECT operative_volition T
Precedes(planning,operative) & Impels(operative,body)

# THEORY designation_entails_substance
# EXPECT designation_entails_substance F
all x.(Designates(x,shape) -> RealFor(x,shape))

# THEORY opposed_readings
# EXPECT opposed_readings T
RealFor(vaibhasika,shape) & -RealFor(sautrantika,shape)
```

```nltk-valuation
caused_loss => caused_loss_d
no_causeless_loss => no_causeless_loss_d
producer_as_destroyer => producer_as_destroyer_d
producer => producer_d
destroyer => destroyer_d
real_shape => real_shape_d
two_faculties => two_faculties_d
verbal => verbal_d
vocal_sound => vocal_sound_d
sautrantika => sautrantika_d
shape => shape_d
vaibhasika => vaibhasika_d
planning => planning_d
operative => operative_d
body => body_d
atom => atom_d
Consequence => {(caused_loss_d,no_causeless_loss_d), (caused_loss_d,producer_as_destroyer_d), (real_shape_d,two_faculties_d)}
WouldBecome => {(producer_d,destroyer_d)}
PresentIn => {}
IdentifiedWith => {(verbal_d,vocal_sound_d)}
Designates => {(sautrantika_d,shape_d)}
RealFor => {(vaibhasika_d,shape_d)}
Precedes => {(planning_d,operative_d)}
Impels => {(operative_d,body_d)}
```

## 9. Interpretive Note

**Translation note.** The conditional premise—that destruction would require a cause as arising does—and the examples of momentary cognition, sound, and flame ceasing without a separate destroyer are supplied by the Bhāṣya. It resolves *dvigrāhya* as apprehension by eye and bodily faculty, infers from configuration's absence in one atom, and frames the Sautrāntika challenge as a denial of an independently real material entity.

The Bhāṣya preserves distinct positions rather than giving one unqualified
account of configuration: the Sautrāntikas treat it as a grounded
designation, while the Vaibhāṣikas retain it as real. It also distinguishes
planning Cetanā from operative Cetanā in its account of bodily action.
`Avijñapti` is mentioned but its further dispute is deferred to 4.04.

### Bhāṣya-Based Synthesis

The Bhāṣya connects three determinations. Destruction is not a further
positive effect requiring a destroyer; apparent motion is explained through
successive arising; and the Sautrāntikas treat configuration as a designation
grounded in arranged material plurality rather than as a separate entity.
The Vaibhāṣikas retain configuration as real. The commentary then explains
bodily karma through the volition that directs the body and identifies verbal
manifestation with speech sound.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix logic: <http://127.0.0.1:3000/logic#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

vak:VAK_4_03
    a vak:Karika ;
    rdfs:label "VAK 4.03" ;
    vak:continues vak:VAK_4_02 ;
    vak:belongsTo karma:AbhidharmaKarmaSection ;
    vak:hasTopic karma:MomentaryPerishing,
        karma:ConfigurationControversy,
        karma:VerbalVijnapti .

karma:ConditionedOccurrence
    logic:requiresForArising logic:ProductiveCause ;
    logic:doesNotRequireForPerishing karma:DestroyingCause .

karma:SerialArising
    logic:groundsAppearance karma:ApparentMotion ;
    logic:isNotIdenticalWith karma:EnduringMotion .

karma:SautrantikaConfiguration
    a logic:GroundedDesignation ;
    logic:isGroundedIn karma:ArrangedMaterialPlurality ;
    logic:isNot karma:IndependentMaterialEntity .

karma:VaibhasikaConfiguration
    a karma:RealMaterialDetermination ;
    logic:constitutes karma:BodilyVijnapti .

karma:OperativeCetana
    a logic:DeterminingActivity ;
    logic:directs karma:Body ;
    logic:isManifestAs karma:DesignatedBodilyConfiguration .

karma:VerbalVijnapti
    a logic:ManifestAction ;
    logic:hasMaterialManifestation karma:SpeechSound .

organon:TranscendentalDiscipline
    a organon:InterpretiveMethod ;
    logic:preserves logic:NecessaryFunction ;
    logic:rejects logic:UnlicensedHypostatization ;
    organon:isNotPrimaryDoctrine true .
```
