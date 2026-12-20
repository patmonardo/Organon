# VAK_6.11 — Mastery of Attention and the Extent of the Support

## 1. Sanskrit (Devanāgarī)

```sanskrit
अतिक्रान्तमनस्कारो भ्रूमध्ये चित्तधारणात् ।
अलोभो दशभूः कामदृश्यालम्बा नृजाशुभा ॥ ६.११ ॥
```

## 2. Sanskrit (IAST)

```text
atikrānta-manaskāro bhrūmadhye citta-dhāraṇāt |
alobho daśabhūḥ kāma-dṛśyālambā nṛjāśubhā || 6.11 ||
```

[6.10](VAK_6.10.md#4-grammar) left the practitioner attending to
half the skull. The [Bhāṣya](VAK_6.11_bhasya.md#3-continuous-translation)
now releases even that remainder. Before classifying the practice,
it asks whether we can tell how much command the practitioner has
by seeing how much the presentation includes.

**Textual note.** The separate kārikā and
[Gokhale, p. 93, VI.11](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
support *bhrūmadhye* against the running transcription's *brūmadhye*.
Gokhale marks the division *nṛjā ’śubhā*. The continuous spelling
*nṛjāśubhā* leaves a consequential question for the reader. Where
is the initial *a-* of *aśubhā*?

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *atikrānta-manaskāraḥ* | masculine nominative singular possessive compound | practitioner whose attention has passed beyond |
| *bhrū-madhye* | neuter locative singular | between the brows |
| *citta-dhāraṇāt* | neuter ablative singular | by holding Consciousness steady |
| *alobhaḥ* | masculine nominative singular noun | non-greed, the intrinsic nature of the practice |
| *daśa-bhūḥ* | feminine nominative singular compound in context | having ten grounds |
| *kāma-dṛśya-ālambā* | feminine nominative singular compound | having what is visible in the Desire Realm as Support |
| *nṛ-jā* | feminine nominative singular | arising among humans |
| *aśubhā* | feminine nominative singular | contemplation of the impure |

```text
# tokens: atikrānta-manaskāraḥ bhrū-madhye citta-dhāraṇāt alobhaḥ daśa-bhūḥ kāma-dṛśya-ālambā nṛ-jā aśubhā
```

## 4. Grammar

**Whose attention?** The first half completes the list begun in
6.10. Supply *yogācāraḥ*, the practitioner, with the masculine
*atikrānta-manaskāraḥ*. As with *-saṃkṣepāt* and *-tyāgāt* in
6.10, the ablative gives the ground for the designation.

| Verse | Prose | What the prose makes explicit |
|---|---|---|
| *bhrū-madhye* | *bhruvor madhye* | The genitive dual *bhruvoḥ* names the two brows. |
| *citta-dhāraṇāt* | *cittaṃ dhārayati* | Consciousness becomes the accusative object of a finite verb. |
| *atikrānta-manaskāraḥ* | *aśubhāyām … yogācāraḥ* | The locative limits the designation to this practice. |

In *manaskāro bhrūmadhye* and *alobho daśabhūḥ*, final *-aḥ*
becomes *-o* before a voiced consonant. The parallel sound
conceals a change of subject. The first line describes the
practitioner. The second describes what that person cultivates.

**Four answers before the subject.** At [338|21–22] the prose
supplies four questions and the instruction *yathākramam*,
“in the order given.” In [6.09](VAK_6.09.md#4-grammar) this
instruction paired two means with two kinds of practitioner.
Here all four answers concern a single practice.

| Question | Answer | Determination |
|---|---|---|
| *kiṃsvabhāvā* | *alobhaḥ* | What is its nature? Non-greed. |
| *katibhūmikā* | *daśabhūḥ* | On how many grounds? Ten. |
| *kimālambanā* | *kāmadṛśyālambā* | What is its Support? Visible Form of the Desire Realm. |
| *kva cotpadyate* | *nṛjā* | Where does it arise? Among humans. |

*Alobhaḥ* retains the gender of the predicate noun. The prose
restates it with the feminine adjective *alobha-svabhāvā*.
Likewise *daśa-bhūḥ* is glossed by *daśa-bhūmikā*. The final
three compounds agree with the feminine subject at the very end.

**Recovering the subject.** In *dṛśya + ālambā* the two vowels
give *ā*. In *nṛjā + aśubhā* the initial privative *a-* is absorbed
into the preceding *ā*. Reading *śubhā* instead would reverse the
aspect of the contemplation. The question itself resolves this
in *kiṃsvabhāveyam aśubhā*, “of what nature is this contemplation
of the impure?” The grammar retains the recovered *a-*.

```nltk-fcfg
% start S
# tokens: atikrānta-manaskāraḥ bhrū-madhye citta-dhāraṇāt alobhaḥ daśa-bhūḥ kāma-dṛśya-ālambā nṛ-jā aśubhā
S[SEM=<(?stage & ?practice)>] -> STAGE[SEM=?stage] PRACTICE[SEM=?practice]
STAGE[SEM=<?hold(?who,?where)>] -> PERSON[CASE=nom,NUM=sg,GEN=m,SEM=?who] PLACE[CASE=loc,NUM=sg,GEN=n,SEM=?where] GROUND[CASE=abl,NUM=sg,GEN=n,SEM=?hold]
PRACTICE[SEM=<(Nature(?p,?root) & ?count(?p) & ?support(?p) & ?birth(?p))>] -> ROOT[CASE=nom,NUM=sg,GEN=m,SEM=?root] COUNT[CASE=nom,NUM=?n,GEN=?g,SEM=?count] SUPPORT[CASE=nom,NUM=?n,GEN=?g,SEM=?support] BIRTH[CASE=nom,NUM=?n,GEN=?g,SEM=?birth] SUBJECT[CASE=nom,NUM=?n,GEN=?g,SEM=?p]
PERSON[CASE=nom,NUM=sg,GEN=m,SEM=<third>] -> 'atikrānta-manaskāraḥ'
PLACE[CASE=loc,NUM=sg,GEN=n,SEM=<betweenbrows>] -> 'bhrū-madhye'
GROUND[CASE=abl,NUM=sg,GEN=n,SEM=<\x y.Holds(x,consciousness,y)>] -> 'citta-dhāraṇāt'
ROOT[CASE=nom,NUM=sg,GEN=m,SEM=<nongreed>] -> 'alobhaḥ'
COUNT[CASE=nom,NUM=sg,GEN=f,SEM=<\x.GroundCount(x,ten)>] -> 'daśa-bhūḥ'
SUPPORT[CASE=nom,NUM=sg,GEN=f,SEM=<\x.Support(x,desirevisible)>] -> 'kāma-dṛśya-ālambā'
BIRTH[CASE=nom,NUM=sg,GEN=f,SEM=<\x.ArisesAmong(x,humans)>] -> 'nṛ-jā'
SUBJECT[CASE=nom,NUM=sg,GEN=f,SEM=<asubha>] -> 'aśubhā'
```

```nltk-dep
'atikrānta-manaskāraḥ' -> 'citta-dhāraṇāt' | 'aśubhā'
'citta-dhāraṇāt' -> 'bhrū-madhye'
'aśubhā' -> 'alobhaḥ' | 'daśa-bhūḥ' | 'kāma-dṛśya-ālambā' | 'nṛ-jā'
```

## 5. Translation

### Literal Translation

> By holding Consciousness between the brows, [one is called]
> one whose attention has passed beyond. Contemplation of the
> impure is non-greed, has ten grounds, takes the visible of
> the Desire Realm as Support and arises among humans.

### Bhāṣya-informed study translation

> Having released even the remaining half of the skull, the
> practitioner holds Consciousness between the brows. In this
> practice such a person's attention is said to have passed beyond.
> Contemplation of the impure has non-greed as its nature, occurs
> on ten grounds, takes visible Form of the Desire Realm as its
> Support and arises among humans.

## 6. Philosophical Translation

> I may be able to gather my attention to this one body. I may
> also be unable to extend it any further. What you see me
> attending to is the same in either case. How would you tell
> whether I have command of my attention?

The distinction in this Organon reading is between the extent
of what is presented and the power of the person attending to it.
The Bhāṣya gives the converse example too. A presentation can
extend to the ocean while command remains limited.

## 7. Technical Vocabulary

**Atikrāntamanaskāra.** The third designation is relative to
*aśubhā*. The verb *dhārayati* still names an act performed by
the practitioner. What has been released is the remaining half
of the skull.

**Ālambana and vaśitā — Support and mastery.** *Parītta*,
“limited,” can be predicated in either respect. The instrumental
expressions *ālambana-parīttatayā* and *vaśitā-parīttatayā* tell
us in which respect.

**Dṛśya and artha — the visible and Meaning.** The first specifies
the range of visible Form. The commentary goes on to call the
practice *arthālambanā*, “having Meaning as Support.” Compare
[6.05](VAK_6.05.md#8-logical-determination) on Name and Meaning.
The [textual difficulty](VAK_6.11_bhasya.md#5-translation-and-interpretation)
concerns the intervening description of what is visible.

**Adhimukti-manaskāra and sāsrava.** The prose attributes the
practice's status with influx to its use of resolutive attention.
The four cases of mastery all fall within that characterization.

## 8. Logical Determination

**Limited in what respect?** The first case is stated in full.
The practice can be limited through the narrowness of its Support
without being limited through lack of mastery. The commentary
then says *catuṣkoṭikam* and supplies the two pairs from which
the four cases can be recovered.

| Case | Support | Command of attention | Limited in respect of |
|---|---|---|---|
| One | Own body | Mastered | Support alone |
| Two | Earth to the ocean | Unmastered | Mastery alone |
| Three | Own body | Unmastered | Both |
| Four | Earth to the ocean | Mastered | Neither |

Read down the middle columns. The sequence *jita, ajita, ajita,
jita* gives the status of attention. The pair *svakāya* and
*samudraparyanta* supplies the alternating Supports. These are
four possible cases. Reading them as successive achievements
would make the practitioner lose mastery after the first case.

**What is tested?** *Extent* and *Command* record the two
determinations separately. The model requires a witness for
every pairing. The two false implications test the tempting
inferences in opposite directions. Equal scope leaves command
undetermined, and equal command leaves scope undetermined.

The verse names ten grounds. The prose enumerates them. The
valuation lists four dhyānas, four adjacent grounds, the intermediate
dhyāna and the Desire Realm. A separate test counts the entries.
The distinction between the time of an occurrence and the range
of Supports for what will never arise is likewise drawn from
the prose. The four cases supply no chronology for that distinction.

```nltk-sem
person : Holds(third,consciousness,betweenbrows)
practice : (Nature(asubha,nongreed) & GroundCount(asubha,ten) & Support(asubha,desirevisible) & ArisesAmong(asubha,humans))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Holds(third,consciousness,betweenbrows) & Nature(asubha,nongreed) & GroundCount(asubha,ten) & Support(asubha,desirevisible) & ArisesAmong(asubha,humans))

# THEORY transition
# EXPECT transition T
Releases(third,remaininghalf) & InPractice(third,asubha)

# THEORY four_cases
# EXPECT four_cases T
exists x.(Extent(x,own) & Command(x,mastered))
exists x.(Extent(x,ocean) & Command(x,unmastered))
exists x.(Extent(x,own) & Command(x,unmastered))
exists x.(Extent(x,ocean) & Command(x,mastered))

# THEORY vast_implies_mastered
# EXPECT vast_implies_mastered F
all x.(Extent(x,ocean) -> Command(x,mastered))

# THEORY mastered_implies_vast
# EXPECT mastered_implies_vast F
all x.(Command(x,mastered) -> Extent(x,ocean))

# THEORY grounds
# EXPECT grounds T
all x.(Ground(x) <-> (Dhyana(x) | Adjacent(x) | (x=intermediate) | (x=desirerealm)))

# THEORY meaning
# EXPECT meaning T
Support(asubha,desirevisible) & Support(asubha,meaning)

# THEORY status
# EXPECT status T
Resolutive(asubha) & WithInflux(asubha) & Excludes(asubha,uttarakuru)

# THEORY nongreed_implies_no_influx
# EXPECT nongreed_implies_no_influx F
all x.(Nature(x,nongreed) -> -WithInflux(x))

# THEORY time
# EXPECT time T
all x y.((Time(x) & Time(y)) -> (SupportsAt(x,y) <-> (x=y)))
all y.(Time(y) -> SupportsAt(neverarising,y))

# THEORY acquisition
# EXPECT acquisition T
ObtainedBy(familiar,detachment) & ObtainedBy(unfamiliar,application)
```

```nltk-valuation
third => third
consciousness => consciousness
betweenbrows => betweenbrows
remaininghalf => remaininghalf
asubha => asubha
nongreed => nongreed
ten => ten
desirevisible => desirevisible
humans => humans
own => own
ocean => ocean
mastered => mastered
unmastered => unmastered
intermediate => intermediate
desirerealm => desirerealm
meaning => meaning
uttarakuru => uttarakuru
neverarising => neverarising
familiar => familiar
unfamiliar => unfamiliar
detachment => detachment
application => application
Holds => {(third,consciousness,betweenbrows)}
Releases => {(third,remaininghalf)}
InPractice => {(third,asubha)}
Nature => {(asubha,nongreed)}
GroundCount => {(asubha,ten)}
Support => {(asubha,desirevisible), (asubha,meaning)}
ArisesAmong => {(asubha,humans)}
Extent => {(one,own), (two,ocean), (three,own), (four,ocean)}
Command => {(one,mastered), (two,unmastered), (three,unmastered), (four,mastered)}
Ground => {first, second, thirdlevel, fourth, nearone, neartwo, nearthree, nearfour, intermediate, desirerealm}
Dhyana => {first, second, thirdlevel, fourth}
Adjacent => {nearone, neartwo, nearthree, nearfour}
Resolutive => {asubha}
WithInflux => {asubha}
Excludes => {(asubha,uttarakuru)}
Time => {past, present, future}
SupportsAt => {(past,past), (present,present), (future,future), (neverarising,past), (neverarising,present), (neverarising,future)}
ObtainedBy => {(familiar,detachment), (unfamiliar,application)}
```

## 9. Interpretive Note

**Organon reading.** Consider the return in [6.10](VAK_6.10.md#9-interpretive-note).
One person attends to a single body because that is as far as the
presentation goes. Another has deliberately gathered it there.
The four cases explain why an account of the presented world alone
cannot tell us which act the living individual is performing.

The qualification also runs the other way. Even when mastery is
present, we must ask what kind of attention the practitioner
exercises. The commentary can affirm mastery, identify non-greed
as the nature of the practice and still classify it as with influx.
Each judgment answers a different question.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: AsubhaPractitioner
    SubClassOf: Practitioner
Class: AttentionPassedBeyondPractitioner
    SubClassOf: AsubhaPractitioner
Class: Practice
Class: AsubhaCultivation
    SubClassOf: Practice
Class: MentalFactor
Class: NonGreed
    SubClassOf: MentalFactor
Class: MeditativeGround
Class: TenGroundRange
Class: CognitiveSupport
Class: DesireRealmVisibleForm
    SubClassOf: CognitiveSupport
Class: ProductionLocus
Class: HumanDestiny
    SubClassOf: ProductionLocus
Class: HumanDestinyExcludingUttarakuru
    SubClassOf: HumanDestiny
Class: AttentionMode
Class: ConstructedResolutiveAttention
    SubClassOf: AttentionMode
Class: InfluxStatus
Class: SasravaStatus
    SubClassOf: InfluxStatus
Class: PracticeEffect
Class: Suppression
    SubClassOf: PracticeEffect
Class: DefinitiveAbandonment
    SubClassOf: PracticeEffect
Class: PracticeMastery
Class: SupportExtent

ObjectProperty: hasIntrinsicNature
    Domain: Practice
    Range: MentalFactor

ObjectProperty: validOnGround
    Domain: Practice
    Range: MeditativeGround

ObjectProperty: takesSupport
    Domain: Practice
    Range: CognitiveSupport

ObjectProperty: generatedIn
    Domain: Practice
    Range: ProductionLocus

ObjectProperty: usesAttentionMode
    Domain: Practice
    Range: AttentionMode

ObjectProperty: hasInfluxStatus
    Domain: Practice
    Range: InfluxStatus

ObjectProperty: producesEffect
    Domain: Practice
    Range: PracticeEffect

ObjectProperty: hasMasteryStatus
    Domain: Practice
    Range: PracticeMastery

ObjectProperty: hasSupportExtent
    Domain: Practice
    Range: SupportExtent

Assertion: AsubhaCultivation hasIntrinsicNature NonGreed
Assertion: AsubhaCultivation validOnGround TenGroundRange
Assertion: AsubhaCultivation takesSupport DesireRealmVisibleForm
Assertion: AsubhaCultivation generatedIn HumanDestinyExcludingUttarakuru
Assertion: AsubhaCultivation usesAttentionMode ConstructedResolutiveAttention
Assertion: AsubhaCultivation hasInfluxStatus SasravaStatus
Assertion: AsubhaCultivation producesEffect Suppression

Constraint: AttentionPassedBeyondPractitioner
    hasScope AsubhaSupportMastery
    doesNotEntail TranscendenceOfAllCognition

Constraint: AsubhaCultivation
    doesNotEntail DefinitiveAbandonment

Constraint: PracticeMastery
    independentOf SupportExtent

View: ClassifiedAsubhaPractice
    Preserves: PractitionerStage, IntrinsicNature,
               GroundRange, CognitiveSupport, ProductionLocus,
               AttentionMode, InfluxStatus,
               ProvenanceType, MasteryStatus, SupportExtent,
               EffectType, SourceAttribution,
               SourceProvenance
```

The seed records the full practice type and prevents mastery, wholesomeness,
and large Support range from being confused with the absence of influx or
definitive abandonment.
