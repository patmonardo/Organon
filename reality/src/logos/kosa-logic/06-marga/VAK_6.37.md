# VAK_6.37 — Five Non-Returners and the Akaniṣṭha Course

## 1. Sanskrit (Devanāgarī)

```sanskrit
सोऽन्तरोत्पन्नसंस्कारासंस्कारपरिनिर्वृतिः ।
ऊर्ध्वस्रोताश्च स ध्याने व्यवकीर्णोऽकनिष्ठगः ॥ ६.३७ ॥
```

## 2. Sanskrit (IAST)

```text
so 'ntarotpanna-saṃskārāsaṃskāra-parinirvṛtiḥ |
ūrdhvasrotāś ca sa dhyāne vyavakīrṇo 'kaniṣṭhagaḥ || 6.37 ||
```

The subject of *saḥ* narrows during the verse. First it is the non-returner. By
the last pāda it is the upward-streamer.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1078–1079.
Compare [Pradhan, pp. 358–359](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=189) and [Gokhale, p. 94, VI.38](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Read *ūrdhvasrotāś* with the running quotation for *ūrdhvastrotāś*. For the
disagreement over *vyavakīrṇa-* see the commentary note.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **saḥ** | masculine nominative singular pronoun | that same non-returner from the preceding verse |
| **antara-** | first member of compressed classificatory series | attaining final nirvāṇa in the intermediate existence |
| **utpanna-** | member of the same series | attaining final nirvāṇa after arising in a new existence |
| **saṃskāra-** | member of the same series | attaining final nirvāṇa with exertion |
| **asaṃskāra-** | member of the same series | attaining final nirvāṇa without renewed exertion |
| **parinirvṛtiḥ** | masculine nominative singular in technical compounds | one whose final nirvāṇa occurs in the specified manner |
| **ūrdhva-srotāḥ** | masculine nominative singular | one whose stream or course proceeds upward |
| **dhyāne** | neuter locative singular | with respect to dhyāna |
| **vyavakīrṇaḥ** | masculine nominative singular | intermingled or mixed |
| **akaniṣṭha-gaḥ** | masculine nominative singular compound | one who goes to Akaniṣṭha |

```text
# tokens: saḥ antara-utpanna-saṃskāra-asaṃskāra-parinirvṛtiḥ ūrdhva-srotāḥ ca saḥ dhyāne vyavakīrṇaḥ akaniṣṭha-gaḥ
```

## 4. Grammar

The prose supplies *parinirvṛtir asya*, “whose final Nirvāṇa …”, and distributes
that one ending over four members. Their relations differ. *Antarā* gives the
interval, *utpannasya* the one already arisen, *saṃskāreṇa* and *asaṃskāreṇa*
the manner. *Ca* adds the fifth. The second *saḥ* takes its nearer antecedent.
The two *saḥ* entries encode these distinct antecedents. A dependency edge alone
cannot resolve the repetition.

```nltk-fcfg
% start S
# tokens: saḥ antara-utpanna-saṃskāra-asaṃskāra-parinirvṛtiḥ ūrdhva-srotāḥ ca saḥ dhyāne vyavakīrṇaḥ akaniṣṭha-gaḥ
S[SEM=<(?kinds & ?special)>] -> KINDS[SEM=?kinds] SPECIAL[SEM=?special]
KINDS[SEM=<(?four(?he)&?up(?he))>] -> HE[CASE=nom,NUM=?n,REF=general,SEM=?he] FOUR[CASE=nom,NUM=?n,SEM=?four] UP[CASE=nom,NUM=?n,SEM=?up] AND
SPECIAL[SEM=<(?mixed(?meditation)&?go(?he))>] -> HE[CASE=nom,NUM=?n,REF=specific,SEM=?he] MEDITATION[CASE=loc,NUM=sg,SEM=?meditation] MIXED[CASE=nom,NUM=?n,SEM=?mixed] GO[CASE=nom,NUM=?n,SEM=?go]
HE[CASE=nom,NUM=sg,REF=general,SEM=<nonreturn>] -> 'saḥ'
FOUR[CASE=nom,NUM=sg,SEM=<\x.Modes(x,four)>] -> 'antara-utpanna-saṃskāra-asaṃskāra-parinirvṛtiḥ'
UP[CASE=nom,NUM=sg,SEM=<\x.Adds(x,upward)>] -> 'ūrdhva-srotāḥ'
AND -> 'ca'
HE[CASE=nom,NUM=sg,REF=specific,SEM=<upward>] -> 'saḥ'
MEDITATION[CASE=loc,NUM=sg,SEM=<dhyana>] -> 'dhyāne'
MIXED[CASE=nom,NUM=sg,SEM=<\x.Mixed(x)>] -> 'vyavakīrṇaḥ'
GO[CASE=nom,NUM=sg,SEM=<\x.Limit(x,akanistha)>] -> 'akaniṣṭha-gaḥ'
```

```nltk-dep
'antara-utpanna-saṃskāra-asaṃskāra-parinirvṛtiḥ' -> 'saḥ' | 'ūrdhva-srotāḥ' | 'akaniṣṭha-gaḥ'
'ūrdhva-srotāḥ' -> 'ca'
'akaniṣṭha-gaḥ' -> 'saḥ' | 'vyavakīrṇaḥ'
'vyavakīrṇaḥ' -> 'dhyāne'
```

## 5. Translation

### Literal Translation

> That one has final Nirvāṇa in the interval, after arising, with exertion or
> without exertion, and there is the upward-streamer. That one, with
> intermingling in dhyāna, goes to Akaniṣṭha.

### Bhāṣya-informed study translation

> The non-returner may reach final Nirvāṇa in the intermediate existence, soon
> after rebirth, with exertion or without exertion. A fifth proceeds upward
> beyond the first station of rebirth. For this upward-streamer, when dhyāna is
> intermingled, the furthest destination is Akaniṣṭha.

## 6. Philosophical Translation

The Bhāṣya glosses stream by course, *sroto gatir ity eko ’rthaḥ*. Non-return
determines a direction without fixing the station at which the course ends.

## 7. Technical Vocabulary

**`Anāgāmin` — five modes of non-return**

The Bhāṣya unfolds the kārikā into five principal types:

```text
anāgāmin
    ├─ antarāparinirvāyin
    ├─ upapadyaparinirvāyin
    ├─ sābhisaṃskāraparinirvāyin
    ├─ anabhisaṃskāraparinirvāyin
    └─ ūrdhvasrotas
```

They are not five fruits. They are five modes in which the continuum already
established in the third fruit proceeds to final nirvāṇa.

**`Antarāparinirvāyin` — completion in an intermediate existence**

This non-returner reaches final nirvāṇa during the intermediate existence,
before a new rebirth is established. The classification is determined by the
temporal locus at which the remaining course terminates.

**`Upapadyaparinirvāyin` — completion after arising**

This type reaches final nirvāṇa shortly after rebirth. The Bhāṣya associates the
rapid completion with a strongly developed carrying Path (*vāhi-mārga*) and
weaker residual tendencies.

An alternative view concerning whether this completion is nirvāṇa with or
without remainder is reported; the latter account is rejected here because the
practitioner lacks mastery over relinquishing lifespan. The disagreement should
remain attributed rather than silently harmonized.

**`Sābhisaṃskāra / anabhisaṃskāra` — with or without renewed effort**

The effortful type reaches completion through continued deliberate exertion; its
*prayoga* has not relaxed. The effortless type reaches completion without such
renewed exertion:

```text
sābhisaṃskāra
    → effort remains an operative condition

anabhisaṃskāra
    → completion occurs without renewed effort
```

The Bhāṣya rejects the alternative explanation that contrasts Paths
taking conditioned and unconditioned things as Supports, because that
interpretation would overextend the classification. The operative
distinction is attainment through effort or without effort. The source
also names two corresponding Paths in `vāhyavāhimārgayor`; the first
member's precise force remains open, while their relation to effort is
explicit.

**`Vāhimārga / anuśaya` — carrying Path and residual affliction**

Time to completion is jointly determined by both sides of the process:

```text
greater carrying strength of Path
    + weaker residual anuśaya
    → more immediate completion
```

Thus an attained fruit underdetermines the manner of completion; the continuing
relation between Path-power and residue remains decisive.

**`Ūrdhvasrotas` — upward-streamer**

The **upward-streamer** does not reach final nirvāṇa in the first place of
higher rebirth. The course proceeds upward through successive loci. The Bhāṣya
treats *srotas*, stream, and *gati*, course or movement, as equivalent in this
context.

The upward-streamer is classified from two sides:

```text
cause:
    intermingled or non-intermingled dhyāna

result:
    Akaniṣṭha or summit-of-existence destination
```

This verse states the intermingled-dhyāna and Akaniṣṭha member; the contrasting
case follows in VAK 6.38.

**`Vyavakīrṇa-dhyāna` — intermingled dhyāna**

At this point the Bhāṣya establishes only its local Path-function: the technical
history or configuration of dhyāna causally determines the upward trajectory and
maximal destination. **Vyavakīrṇa** should not be reduced to ordinary
psychological distraction or mixture.

Nor should this technical Kośa classification be identified with the project's
dhyāna on OM-Artha. That practice concerns the semantic relation enacted through
OM; this passage concerns a specific Abhidharma meditative condition governing
post-Desire Realm rebirth.

**`Akaniṣṭha` — endpoint of this upward course**

Akaniṣṭha is the maximal destination of the intermingled-dhyāna upward-streamer
in this classification. The verse makes a meditative determination causally
effective as an objective trajectory.

## 8. Logical Determination

The model selects the intermingled case. The first judgment counts four and adds
a fifth. The second assigns the upper limit within that fifth case only.

```nltk-sem
kinds : (Modes(nonreturn,four) & Adds(nonreturn,upward))
special : (Mixed(dhyana) & Limit(upward,akanistha))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Modes(nonreturn,four) & Adds(nonreturn,upward)) & (Mixed(dhyana) & Limit(upward,akanistha)))
# THEORY scope
# EXPECT scope F
(Limit(nonreturn,akanistha) & Limit(upward,akanistha))
# THEORY fifth
# EXPECT fifth T
(Adds(nonreturn,upward) & LaterStation(upward))
```

```nltk-valuation
nonreturn => nonreturn
four => four
upward => upward
dhyana => dhyana
akanistha => akanistha
Modes => {(nonreturn,four)}
Adds => {(nonreturn,upward)}
Mixed => {dhyana}
Limit => {(upward,akanistha)}
LaterStation => {upward}
```

## 9. Interpretive Note

The discussion tests a rival explanation by conditioned and unconditioned
Supports. It rejects that division as too broad. Here exertion concerns how the
Path carries the practitioner forward.

## 10. OWL++ Seed

```text
Class: NonReturner
  SanskritLabel: anāgāmin
Class: IntermediateStateCompletion
  SanskritLabel: antarāparinirvāyin
Class: PostArisingCompletion
  SanskritLabel: upapadyaparinirvāyin
Class: EffortfulCompletion
  SanskritLabel: sābhisaṃskāraparinirvāyin
Class: EffortlessCompletion
  SanskritLabel: anabhisaṃskāraparinirvāyin
Class: UpwardStreamer
  SanskritLabel: ūrdhvasrotas
Class: CarryingPath
  SanskritLabel: vāhimārga
Class: ResidualAnusaya
Class: IntermingledDhyana
  SanskritLabel: vyavakīrṇadhyāna
Class: Akanistha

ObjectProperty: hasCompletionMode
ObjectProperty: completesIn
ObjectProperty: requiresExertion
ObjectProperty: hasPathStrength
ObjectProperty: hasResidualStrength
ObjectProperty: hasMeditativeCondition
ObjectProperty: followsTrajectory
ObjectProperty: proceedsTo

NonReturner hasCompletionMode IntermediateStateCompletion
NonReturner hasCompletionMode PostArisingCompletion
NonReturner hasCompletionMode EffortfulCompletion
NonReturner hasCompletionMode EffortlessCompletion
NonReturner hasCompletionMode UpwardStreamer
EffortfulCompletion requiresExertion RenewedPrayoga
UpwardStreamer hasMeditativeCondition IntermingledDhyana
UpwardStreamer proceedsTo Akanistha

KārikāRule: NonReturner has five principal modes of completion.
KārikāRule: Intermingled-dhyāna upward-streamer proceeds to Akaniṣṭha.
BhāṣyaRule: CompletionMode depends upon Path-current, residue, effort, and meditative condition.
```
