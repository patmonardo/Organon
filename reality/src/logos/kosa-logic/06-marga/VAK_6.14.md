# VAK_6.14 — From Accomplished Calm to Examination

## 1. Sanskrit (Devanāgarī)

```sanskrit
निष्पन्नशमथः कुर्यात् स्मृत्युपस्थानभावनाम् ।
कायविच्चित्तधर्माणां द्विलक्षणपरीक्षणात् ॥ ६.१४ ॥
```

## 2. Sanskrit (IAST)

```text
niṣpannaśamathaḥ kuryāt smṛtyupasthānabhāvanām |
kāyaviccittadharmāṇāṃ dvilakṣaṇaparīkṣaṇāt || 6.14 ||
```

The Bhāṣya interrupts the stanza after *bhāvanām* to ask
*kathaṃ ca punaḥ kuryāt*, “And how should one do this?”
The whole second line answers that question.

[Pradhan, p. 341, VI.13–15](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=180)
and [Gokhale, p. 93, VI.15](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
support *niṣpanna-* against *niṣpranna-* in the separate local
verse (`vakobhau.txt`, lines 1032–1033). The numbering here
follows the running Bhāṣya.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *niṣpanna-śamathaḥ* | masculine nominative singular, possessive compound with past participle of *nis* + √*pad* | one whose calm has been accomplished |
| *kuryāt* | third singular active optative of √*kṛ* | should undertake |
| *smṛtyupasthāna-bhāvanām* | feminine accusative singular, head *bhāvanā* | cultivation of the establishments of recollection |
| *kāya-vid-citta-dharmāṇām* | genitive plural of a coordinative compound | of body, feeling, Consciousness and dharmas |
| *dvi-lakṣaṇa-parīkṣaṇāt* | neuter ablative singular, head *parīkṣaṇa* | by examination with respect to two kinds of characteristic |

```text
# tokens: niṣpanna-śamathaḥ kuryāt smṛtyupasthāna-bhāvanām kāya-vid-citta-dharmāṇām dvi-lakṣaṇa-parīkṣaṇāt
```

## 4. Grammar

**Who should act?** Expand *niṣpannaśamathaḥ* as *niṣpannaḥ
śamatho yasya*, “one whose calm is accomplished.” The prose
has already named this person *samādhilabdhā*, one who has
gained concentration. The optative *kuryāt* governs a further
activity. Its object is the entire accusative *smṛtyupasthāna-
bhāvanām*. In *smṛti + upasthāna*, *i* becomes *y* before *u*.

**What is examined?** The one genitive ending *-āṇām* serves
all four members. The obscurity lies in *-vic-citta-*. Before
*c* the final dental of *vid* assimilates, giving *-vic-citta-*.
The prose supplies *vedanām*, fixing the sense as feeling.
When the nominal *parīkṣaṇa* becomes the finite *parīkṣate*,
the object relation expressed by the genitive reappears in
*kāyaṃ ... parīkṣate*, “one examines the body.”

**How many characteristics?** The verse has a singular
ablative *parīkṣaṇāt*. The Bhāṣya opens up its first members
with the instrumental **dual** *sva-sāmānya-lakṣaṇābhyām*.
Each object is examined under its own characteristic and under
what it shares with others. Several common characteristics can
therefore appear in the exposition without altering *dvi*.

The grammar keeps the five inflected units intact. The optative
introduces a prescription for a qualified practitioner. The
genitive attaches to the examination, and the ablative supplies
the means of carrying out the prescription. The names of the
two characteristics enter with the prose.

```nltk-fcfg
% start S
# tokens: niṣpanna-śamathaḥ kuryāt smṛtyupasthāna-bhāvanām kāya-vid-citta-dharmāṇām dvi-lakṣaṇa-parīkṣaṇāt
S[SEM=<(?agent(?who) & ?ought(?who,?act) & ?how(?act))>] -> PERSON[CASE=nom,NUM=?n,REF=?who,SEM=?agent] DO[NUM=?n,MOOD=opt,SEM=?ought] CULTIVATION[CASE=acc,NUM=sg,SEM=?act] MEANS[SEM=?how]
MEANS[SEM=<\x.(?means(x,?exam) & ?objects(?exam))>] -> OBJECTS[CASE=gen,NUM=pl,SEM=?objects] EXAM[CASE=abl,NUM=sg,REF=?exam,SEM=?means]
PERSON[CASE=nom,NUM=sg,REF=<student>,SEM=<\x.Accomplished(x,calm)>] -> 'niṣpanna-śamathaḥ'
DO[NUM=sg,MOOD=opt,SEM=<\x y.ShouldUndertake(x,y)>] -> 'kuryāt'
CULTIVATION[CASE=acc,NUM=sg,SEM=<cultivation>] -> 'smṛtyupasthāna-bhāvanām'
OBJECTS[CASE=gen,NUM=pl,SEM=<\x.(Examines(x,body) & Examines(x,feeling) & Examines(x,citta) & Examines(x,remaining))>] -> 'kāya-vid-citta-dharmāṇām'
EXAM[CASE=abl,NUM=sg,REF=<examination>,SEM=<\x y.(ByMeans(x,y) & KindCount(y,two))>] -> 'dvi-lakṣaṇa-parīkṣaṇāt'
```

```nltk-dep
'kuryāt' -> 'niṣpanna-śamathaḥ' | 'smṛtyupasthāna-bhāvanām' | 'dvi-lakṣaṇa-parīkṣaṇāt'
'dvi-lakṣaṇa-parīkṣaṇāt' -> 'kāya-vid-citta-dharmāṇām'
```

## 5. Translation

### Literal Translation

> One whose calm is accomplished should undertake cultivation
> of the establishments of recollection by examining body, feeling,
> Consciousness and dharmas with respect to two kinds of characteristic.

### Bhāṣya-informed study translation

> Having gained concentration through the means of entry and
> accomplished calm, one should cultivate the establishments of
> recollection to bring insight to completion. One examines body,
> feeling, Consciousness and the remaining dharmas, each according
> to its own characteristic and the characteristics it shares.

## 6. Philosophical Translation

> My attention has become steady. What am I now able to see?
> I take the body itself for examination. What constitutes it?
> What does it share with everything conditioned? I can ask
> these questions of feeling and of the very Consciousness
> with which I examine the body.

In this Organon reading, the turn to Consciousness continues
the inquiry of [6.13](VAK_6.13.md#9-interpretive-note). The
verse gives Consciousness its own place among the four objects.

## 7. Technical Vocabulary

**Śamatha and vipaśyanā — calm and insight.** The opening
compound presents calm as accomplished. The prose places
insight in a purpose clause. The examination occupies the
interval between these two determinations.

**Smṛtyupasthāna — establishment of recollection.** The
singular *bhāvanām* names the work of cultivation. The four
members of the genitive name what is to be examined. The
question of the intrinsic nature of the establishments
themselves opens [6.15](VAK_6.15_bhasya.md#2-continuous-sanskrit).

**Svalakṣaṇa and sāmānyalakṣaṇa — own and common characteristic.**
The prose identifies the first with *svabhāva*, intrinsic nature.
For the second, always retain the genitive that states the range.
Impermanence belongs to the conditioned. Emptiness and absence
of self extend to all dharmas.

## 8. Logical Determination

**What is complete?** The opening *niṣpanna-* qualifies calm.
The closing *niṣpannaṃ bhavati* in the Bhāṣya concerns the
establishment of recollection of the body. Between these two
expressions stands an optative. The model represents what the
practitioner should undertake, with insight as the aim. A case
in which calm is accomplished while insight is still to be
accomplished tests the difference between purpose and result.

**What is common to what?** Take three examples from the
classification in [1.04](../01-dhatu/VAK_1.04.md) and
[1.05](../01-dhatu/VAK_1.05.md). An ordinary bodily instance
is conditioned and has influx. The Path is conditioned and
free of influx. Space is unconditioned. Thus the Path tests
whether we have given suffering too wide a range. Space tests
whether we have given emptiness and absence of self too narrow
a range.

| Example | Impermanence | Suffering | Emptiness | Absence of self |
|---|---|---|---|---|
| Ordinary bodily Form | yes | yes | yes | yes |
| Path | yes | — | yes | yes |
| Space | — | — | yes | yes |

A dash places the example outside the corresponding genitive
in this passage. The model uses *remaining* for the fourth
heading and *Dharma* for the full domain of examples. The
headings and the instances classified under them are distinct.

```nltk-sem
prescription : (Accomplished(student,calm) & ShouldUndertake(student,cultivation))
method : (ByMeans(cultivation,examination) & KindCount(examination,two))
objects : (Examines(examination,body) & Examines(examination,feeling) & Examines(examination,citta) & Examines(examination,remaining))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Accomplished(student,calm) & ShouldUndertake(student,cultivation) & ByMeans(cultivation,examination) & KindCount(examination,two) & Examines(examination,body) & Examines(examination,feeling) & Examines(examination,citta) & Examines(examination,remaining))
# THEORY purpose
# EXPECT purpose T
(Gained(student,samadhi) & Aim(cultivation,insight))
# THEORY calm_suffices
# EXPECT calm_suffices F
all x.(Accomplished(x,calm) -> Accomplished(x,insight))
# THEORY two_kinds
# EXPECT two_kinds T
all x.(Examines(examination,x) -> (ExaminedUnder(x,own) & ExaminedUnder(x,common)))
# THEORY body_nature
# EXPECT body_nature T
(Includes(body,greatelements) & Includes(body,derivedform))
# THEORY impermanence
# EXPECT impermanence T
all x.(Dharma(x) -> (Conditioned(x) <-> Impermanent(x)))
# THEORY suffering
# EXPECT suffering T
all x.(Dharma(x) -> (WithInflux(x) <-> Suffering(x)))
# THEORY path
# EXPECT path T
(Dharma(path) & Conditioned(path) & -WithInflux(path))
# THEORY conditioned_suffices
# EXPECT conditioned_suffices F
all x.(Conditioned(x) -> Suffering(x))
# THEORY all_dharmas
# EXPECT all_dharmas T
all x.(Dharma(x) -> (Empty(x) & WithoutSelf(x)))
# THEORY fourth_only
# EXPECT fourth_only F
all x.(Dharma(x) -> Under(x,remaining))
# THEORY unconditioned
# EXPECT unconditioned T
(Dharma(space) & -Conditioned(space) & Under(space,remaining))
# THEORY reported_completion
# EXPECT reported_completion T
(ReportedFor(body,concentrated) & ReportedFor(body,atomwise) & ReportedFor(body,momentary))
```

```nltk-valuation
student => student
calm => calm
cultivation => cultivation
examination => examination
two => two
body => body
feeling => feeling
citta => citta
remaining => remaining
samadhi => samadhi
insight => insight
own => own
common => common
greatelements => greatelements
derivedform => derivedform
path => path
space => space
concentrated => concentrated
atomwise => atomwise
momentary => momentary
Accomplished => {(student,calm)}
ShouldUndertake => {(student,cultivation)}
ByMeans => {(cultivation,examination)}
KindCount => {(examination,two)}
Examines => {(examination,body),(examination,feeling),(examination,citta),(examination,remaining)}
Gained => {(student,samadhi)}
Aim => {(cultivation,insight)}
ExaminedUnder => {(body,own),(body,common),(feeling,own),(feeling,common),(citta,own),(citta,common),(remaining,own),(remaining,common)}
Includes => {(body,greatelements),(body,derivedform)}
Dharma => {bodilyform,path,space}
Under => {(bodilyform,body),(space,remaining)}
Conditioned => {bodilyform,path}
WithInflux => {bodilyform}
Impermanent => {bodilyform,path}
Suffering => {bodilyform}
Empty => {bodilyform,path,space}
WithoutSelf => {bodilyform,path,space}
ReportedFor => {(body,concentrated),(body,atomwise),(body,momentary)}
```

The biconditionals check the exact columns of this finite table.
*Under* records only the placements needed to distinguish the
two uses of *dharma*. *ReportedFor* keeps the force of *kila*
visible. It records the features of the reported account of
completion without extending it to the other three objects.

## 9. Interpretive Note

Consider the body with which the practitioner breathes.
In [6.13](VAK_6.13.md) the body gave the breaths their ground.
Now the body itself is in question. The answer to “What is
it?” names the Great Elements and derivative Form. The answer
to “In what respect is it like the Path?” can be given in
one word, *anityatā*. This is what the distinction between
own and common characteristic enables us to see.

## 10. OWL++ Seed

```text
Class: PathStage
Class: Samadhi
    SubClassOf: PathStage
Class: Shamatha
    SubClassOf: PathStage
Class: Vipasyana
    SubClassOf: PathStage
Class: SmrtyupasthanaCultivation
    SubClassOf: PathStage
Class: ExaminationField
Class: BodyField
    SubClassOf: ExaminationField
Class: FeelingField
    SubClassOf: ExaminationField
Class: CittaField
    SubClassOf: ExaminationField
Class: DharmaField
    SubClassOf: ExaminationField
Class: Determination
Class: IntrinsicDetermination
    SubClassOf: Determination
Class: CommonCharacteristic
    SubClassOf: Determination
Class: Impermanence
    SubClassOf: CommonCharacteristic
Class: Suffering
    SubClassOf: CommonCharacteristic
Class: Emptiness
    SubClassOf: CommonCharacteristic
Class: NotSelf
    SubClassOf: CommonCharacteristic
Class: DharmaStatus
Class: ConditionedStatus
    SubClassOf: DharmaStatus
Class: WithInfluxStatus
    SubClassOf: DharmaStatus
Class: AllDharmaStatus
    SubClassOf: DharmaStatus

ObjectProperty: preparesFor
    Domain: PathStage
    Range: PathStage

ObjectProperty: examinesField
    Domain: SmrtyupasthanaCultivation
    Range: ExaminationField

ObjectProperty: examinesAccordingTo
    Domain: SmrtyupasthanaCultivation
    Range: Determination

ObjectProperty: hasIntrinsicNature
    Domain: ExaminationField
    Range: IntrinsicDetermination

ObjectProperty: hasCommonCharacteristic
    Domain: DharmaStatus
    Range: CommonCharacteristic

Assertion: Samadhi preparesFor SmrtyupasthanaCultivation
Assertion: Shamatha preparesFor SmrtyupasthanaCultivation
Assertion: SmrtyupasthanaCultivation preparesFor Vipasyana

Assertion: SmrtyupasthanaCultivation examinesField BodyField
Assertion: SmrtyupasthanaCultivation examinesField FeelingField
Assertion: SmrtyupasthanaCultivation examinesField CittaField
Assertion: SmrtyupasthanaCultivation examinesField DharmaField

Assertion: ConditionedStatus hasCommonCharacteristic Impermanence
Assertion: WithInfluxStatus hasCommonCharacteristic Suffering
Assertion: AllDharmaStatus hasCommonCharacteristic Emptiness
Assertion: AllDharmaStatus hasCommonCharacteristic NotSelf

Assertion: BodyField hasIntrinsicNature GreatElementsAndDerivativeForm

Constraint: CommonCharacteristic
    requires ExplicitApplicabilityRange

Constraint: AccomplishedShamatha
    doesNotEntail CompletedVipasyana

View: TwoDeterminationPathExamination
    Preserves: FieldIdentity, IntrinsicDetermination,
               CommonCharacteristic, ApplicabilityRange,
               ExaminationOperation, PreparatoryStage,
               CompletionTarget, DoctrinalAttribution,
               SourceProvenance
```

The seed preserves own and common characteristics together while
requiring explicit scope for every common characteristic.
