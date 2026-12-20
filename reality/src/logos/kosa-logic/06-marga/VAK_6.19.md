# VAK_6.19 — Strong Acceptance and the Highest Mundane Dharmas

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामाप्तदुःखविषया त्वधिमात्रा क्षणं च सा ।
तथाग्रधर्माः सर्वे तु पञ्चस्कन्धा विनाप्तिभिः ॥ ६.१९ ॥
```

## 2. Sanskrit (IAST)

```text
kāmāptaduḥkhaviṣayā tv adhimātrā kṣaṇaṃ ca sā |
tathāgradharmāḥ sarve tu pañcaskandhā vināptibhiḥ || 6.19 ||
```

[6.18](VAK_6.18.md) specified how every grade of Acceptance
is strengthened. Here the feminine *adhimātrā* singles out
the strong grade. The question changes. What does the practitioner
attend to, and for how long?

The study retains the numbering of [Pradhan, pp. 344–345](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=182).
Compare `vakobhau.txt`, lines 1042–1043, and [Gokhale, p. 93,
VI.20](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *kāma-āpta-duḥkha-viṣayā* | feminine nominative singular, possessive compound | having suffering belonging to the Desire Realm as Condition |
| *tu* | particle marking a distinction | turns to the strong grade |
| *adhimātrā* | feminine nominative singular adjective | strong [Acceptance] |
| *kṣaṇam* | accusative singular of *kṣaṇa*, duration | for one moment |
| *ca* | connective | and |
| *sā* | feminine nominative singular of *tad* | that same Acceptance |
| *tathā* | adverb of comparison | likewise in both respects |
| *agra-dharmāḥ* | masculine nominative plural | the highest dharmas, specified as mundane in the gloss |
| *sarve* | masculine nominative plural of *sarva* | all [the roots beginning with Heat] |
| *tu* | particle marking a new determination | turns to their constitution |
| *pañca-skandhāḥ* | masculine nominative plural | comprising the five Bases |
| *vinā* | indeclinable governing the instrumental here | excluding |
| *āptibhiḥ* | feminine instrumental plural of *āpti* | acquisitions, glossed as *prāptayaḥ* |

```text
# tokens: kāma-āpta-duḥkha-viṣayā tu adhimātrā kṣaṇam ca sā tathā agra-dharmāḥ sarve tu pañca-skandhāḥ vinā āptibhiḥ
```

## 4. Grammar

**The carried subject.** The prose begins *kṣāntir iti vartate*,
“the word Acceptance continues to apply.” This supplies the
noun for *adhimātrā*. The long final *ā* of *viṣayā* marks
agreement with it. Within the compound, *kāma + āpta* gives
*kāmāpta*. The gloss *kāmāvacara* shows what belongs to the
Desire Realm, namely the suffering that is attended to.
*Tu + adhimātrā* gives *tv adhimātrā*.

**The pronoun and the moment.** *Sā* resumes the feminine
subject. The accusative *kṣaṇam* gives the extent in time.
The gloss first contrasts two moments with one, then restates
the duration as a predicate, *kṣaṇikā ... na prākarṣikī*.

**How far does *tathā* reach?** Resolve *tathāgradharmāḥ* as
*tathā agra-dharmāḥ*. The prose changes the number and gender
of both predicates. *Kāmāvacaraduḥkhālambanāḥ* and *kṣaṇikāḥ*
are masculine plural. The Highest Mundane Dharmas share the
Support and duration of strong Acceptance. Their power to
draw forth the Path receives a separate explanation.

**Who are “all”?** Before quoting *sarve tu* the prose
introduces *ta eta ūṣmagatādayaḥ*, “these beginning with
Heat.” The reference expands beyond the immediately preceding
plural. *Pañcaskandhāḥ* loses its visarga before *v*. In
*vinā + āptibhiḥ* the long vowels coalesce. The instrumental
states the exception to the count with accompanying factors.

The feature grammar applies one description to two distinct
subjects. *Sarve* then introduces a universal judgment over
the preparatory roots. The Bhāṣya supplies its domain and
explains the sense in which the five Bases are counted.

```nltk-fcfg
% start S
# tokens: kāma-āpta-duḥkha-viṣayā tu adhimātrā kṣaṇam ca sā tathā agra-dharmāḥ sarve tu pañca-skandhāḥ vinā āptibhiḥ
S[SEM=<(?profile(?strong) & ?same(?profile,?highest) & ?all)>] -> STRONG[REF=?strong,SEM=?profile] LIKE[SEM=?same] HIGHEST[CASE=nom,NUM=pl,GEN=m,SEM=?highest] WHOLE[SEM=?all]
STRONG[REF=?a,SEM=<\x.(?scope(x) & ?time(x))>] -> CONDITION[CASE=nom,NUM=?n,GEN=?g,SEM=?scope] TURN GRADE[CASE=nom,NUM=?n,GEN=?g,REF=?a] MOMENT[CASE=acc,NUM=sg,SEM=?time] AND RESUME[CASE=nom,NUM=?n,GEN=?g,REF=?a]
WHOLE[SEM=<?every(\x.(?five(x) & ?except(x,?what)))>] -> ALL[CASE=nom,NUM=?n,GEN=?g,SEM=?every] TURN BASES[CASE=nom,NUM=?n,GEN=?g,SEM=?five] WITHOUT[SEM=?except] ACQUISITIONS[CASE=ins,NUM=pl,SEM=?what]
CONDITION[CASE=nom,NUM=sg,GEN=f,SEM=<\x.Condition(x,desiresuffering)>] -> 'kāma-āpta-duḥkha-viṣayā'
TURN -> 'tu'
GRADE[CASE=nom,NUM=sg,GEN=f,REF=<strong>] -> 'adhimātrā'
MOMENT[CASE=acc,NUM=sg,SEM=<\x.Duration(x,one)>] -> 'kṣaṇam'
AND -> 'ca'
RESUME[CASE=nom,NUM=sg,GEN=f,REF=<strong>] -> 'sā'
LIKE[SEM=<\P x.P(x)>] -> 'tathā'
HIGHEST[CASE=nom,NUM=pl,GEN=m,SEM=<highest>] -> 'agra-dharmāḥ'
ALL[CASE=nom,NUM=pl,GEN=m,SEM=<\P.all x.(Root(x) -> P(x))>] -> 'sarve'
BASES[CASE=nom,NUM=pl,GEN=m,SEM=<\x.WithAssociates(x,fivebases)>] -> 'pañca-skandhāḥ'
WITHOUT[SEM=<\x y.Excludes(x,y)>] -> 'vinā'
ACQUISITIONS[CASE=ins,NUM=pl,SEM=<acquisitions>] -> 'āptibhiḥ'
```

```nltk-dep
'adhimātrā' -> 'kāma-āpta-duḥkha-viṣayā' | 'tu' | 'sā' | 'agra-dharmāḥ' | 'pañca-skandhāḥ'
'sā' -> 'kṣaṇam' | 'ca'
'agra-dharmāḥ' -> 'tathā'
'pañca-skandhāḥ' -> 'sarve' | 'tu' | 'vinā'
'vinā' -> 'āptibhiḥ'
```

## 5. Translation

### Literal Translation

> Strong [Acceptance], however, has suffering belonging to the
> Desire Realm as its Condition, and it lasts one moment.
> Likewise the highest dharmas. All comprise the five Bases,
> excluding acquisitions.

### Bhāṣya-informed study translation

> Strong Acceptance takes only the suffering of the Desire Realm
> as Support and lasts one moment. The Highest Mundane Dharmas
> do likewise. Heat, the Summits, Acceptance and the Highest
> Mundane Dharmas are intrinsically Prajñā. Taken together
> with their accompanying factors, each comprises the five
> Bases, excluding acquisitions.

## 6. Philosophical Translation

> My attention has narrowed to this suffering for one moment.
> What I cultivate for the future still extends to body,
> feeling, Consciousness and dharmas. How much is present now
> and how much I cultivate are different questions.

In the Organon comparison with the Idea, the fourth establishment
can comprehend what the first three distinguish. Here that
comparison meets a further test. Can we understand how all four
are cultivated when only the fourth is present? The closing
prose gives the temporal distinction on which this reading rests.

## 7. Technical Vocabulary

**Viṣaya and ālambana — Condition and Support.** The verse
states what is presented to strong Acceptance. The prose
describes what Acceptance takes as Support. In both constructions
the referent is suffering belonging to the Desire Realm.

**Laukikāgradharmāḥ — Highest Mundane Dharmas.** The gloss
unpacks *laukikāḥ* and *agrāḥ* separately. Their preeminence
lies in their efficacy in drawing forth the Path. Their
resemblance to seeing has a limit. The commentary continues
to call them mundane.

**Prajñā and the five Bases.** For intrinsic nature follow
[6.15](VAK_6.15.md). For the wider count include what
accompanies Prajñā. *Saparivāragrahaṇāt* states the change
in what is being counted.

**Āpti and prāpti — acquisition.** The gloss uses *prāptayaḥ*
to explain *āptibhiḥ*. Compare [2.36](../02-indriya/VAK_2.36.md).
The presence of an acquisition cannot by itself establish
that the corresponding preparatory practice is now occurring.

## 8. Logical Determination

**What changes at one moment?** At the end of medium Acceptance,
attention already takes Desire Realm suffering alone as Support.
The commentary gives two moments for this limiting case. One
moment distinguishes strong Acceptance. The Highest Mundane
Dharmas share both determinations. The designation *strong*
in the model names a grade of Acceptance. *Acceptance* names
the entire root when the four roots are counted.

**What is cultivated?** In the closing passage *antyam*, “the
last,” means the establishment concerning dharmas. “Any one”
means one of the four establishments may be present. The number
four in the future column counts establishments. The final column
counts aspects, following the more explicit enumeration in
[Xuanzang, fascicle 23](https://deerpark.app/cbeta/T1558/23).
See the [translation notes](VAK_6.19_bhasya.md#5-translation-and-interpretation)
for the qualification concerning Acceptance.

| Practice | Truth taken as Support | Present establishment | Future establishments | Aspects cultivated for the future |
|---|---|---|---|---|
| Heat, first placement | Suffering, origin or Path | Dharma | All four | Four corresponding to that Truth |
| Heat, first placement | Cessation | Dharma | Dharma alone | Four corresponding to cessation |
| Heat, strengthening | Suffering, origin or Path | Any one | All four | All sixteen |
| Heat, strengthening | Cessation | Dharma | All four | All sixteen |
| Summits, first placement | Any of the four | Dharma | All four | All sixteen |
| Summits, strengthening | Suffering, origin or Path | Any one | All four | All sixteen |
| Summits, strengthening | Cessation | Dharma | All four | All sixteen |
| Acceptance | Throughout the discussion of Acceptance | Dharma | All four | All, subject to reduction in the parallel |
| Highest Mundane Dharmas | Desire Realm suffering | Dharma | All four | Four alone |

The three rows for strengthening with cessation or first placing
the Summits have the same outcome, but different antecedents.
The model records each case separately. *Corresponding* preserves
the Sanskrit *sabhāgāḥ*. *All* records *sarve* as stated in the
Sanskrit. *Fouralone* records the final *catvāra eva*.

```nltk-sem
strong_grade : (Condition(strong,desiresuffering) & Duration(strong,one))
likewise : (Condition(highest,desiresuffering) & Duration(highest,one))
constitution : all x.(Root(x) -> (WithAssociates(x,fivebases) & Excludes(x,acquisitions)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Condition(strong,desiresuffering) & Duration(strong,one) & Condition(highest,desiresuffering) & Duration(highest,one) & all x.(Root(x) -> (WithAssociates(x,fivebases) & Excludes(x,acquisitions))))
# THEORY roots
# EXPECT roots T
all x.(Root(x) <-> ((x = heat) | (x = summits) | (x = acceptance) | (x = highest)))
# THEORY intrinsic
# EXPECT intrinsic T
all x.(Root(x) -> Nature(x,prajna))
# THEORY contraction
# EXPECT contraction T
(GradeOf(strong,acceptance) & GradeOf(endmedium,acceptance) & Duration(endmedium,two) & TakesSupport(endmedium,desiresuffering) & TakesSupport(strong,desiresuffering) & TakesSupport(highest,desiresuffering))
# THEORY support_fixes_duration
# EXPECT support_fixes_duration F
all x.(TakesSupport(x,desiresuffering) -> Duration(x,one))
# THEORY threshold
# EXPECT threshold T
(Mundane(highest) & DrawsForth(highest,path) & -HomogeneousCause(highest,path))
# THEORY acquisition_entails_presence
# EXPECT acquisition_entails_presence F
all x.(AcquisitionPresent(x) -> Manifest(x))
# THEORY present
# EXPECT present T
all x.(Case(x) -> ((Present(x,anyone) <-> ((x = heatgrowth) | (x = summitgrowth))) & (Present(x,dharma) <-> -Present(x,anyone))))
# THEORY future
# EXPECT future T
all x.(Case(x) -> ((Future(x,dharma) <-> (x = heatfirstcessation)) & (Future(x,four) <-> -(x = heatfirstcessation))))
# THEORY aspects
# EXPECT aspects T
all x.(Case(x) -> ((Aspects(x,corresponding) <-> ((x = heatfirst) | (x = heatfirstcessation))) & (Aspects(x,fouralone) <-> (x = highest)) & (Aspects(x,full) <-> -(Aspects(x,corresponding) | Aspects(x,fouralone)))))
# THEORY present_fixes_future
# EXPECT present_fixes_future F
all x.(Present(x,dharma) -> Future(x,dharma))
```

```nltk-valuation
strong => strong
desiresuffering => desiresuffering
one => one
highest => highest
fivebases => fivebases
acquisitions => acquisitions
heat => heat
summits => summits
acceptance => acceptance
endmedium => endmedium
two => two
prajna => prajna
path => path
anyone => anyone
dharma => dharma
four => four
corresponding => corresponding
fouralone => fouralone
full => full
heatfirst => heatfirst
heatfirstcessation => heatfirstcessation
heatgrowth => heatgrowth
summitgrowth => summitgrowth
Condition => {(strong,desiresuffering),(highest,desiresuffering)}
Duration => {(endmedium,two),(strong,one),(highest,one)}
Root => {heat,summits,acceptance,highest}
WithAssociates => {(heat,fivebases),(summits,fivebases),(acceptance,fivebases),(highest,fivebases)}
Excludes => {(heat,acquisitions),(summits,acquisitions),(acceptance,acquisitions),(highest,acquisitions)}
Nature => {(heat,prajna),(summits,prajna),(acceptance,prajna),(highest,prajna)}
GradeOf => {(strong,acceptance),(endmedium,acceptance)}
TakesSupport => {(endmedium,desiresuffering),(strong,desiresuffering),(highest,desiresuffering)}
Mundane => {highest}
DrawsForth => {(highest,path)}
HomogeneousCause => {}
AcquisitionPresent => {heat}
Manifest => {}
Case => {heatfirst,heatfirstcessation,heatgrowth,heatgrowthcessation,summitfirst,summitgrowth,summitgrowthcessation,acceptance,highest}
Present => {(heatfirst,dharma),(heatfirstcessation,dharma),(heatgrowth,anyone),(heatgrowthcessation,dharma),(summitfirst,dharma),(summitgrowth,anyone),(summitgrowthcessation,dharma),(acceptance,dharma),(highest,dharma)}
Future => {(heatfirst,four),(heatfirstcessation,dharma),(heatgrowth,four),(heatgrowthcessation,four),(summitfirst,four),(summitgrowth,four),(summitgrowthcessation,four),(acceptance,four),(highest,four)}
Aspects => {(heatfirst,corresponding),(heatfirstcessation,corresponding),(heatgrowth,full),(heatgrowthcessation,full),(summitfirst,full),(summitgrowth,full),(summitgrowthcessation,full),(acceptance,full),(highest,fouralone)}
```

The acquisition test constructs the counterexample that motivates
the exclusion. It considers an ārya for whom acquisition of Heat
is present while Heat itself is absent. The cultivation rows
describe rules of practice. They do not assert that this ārya
is currently practising all nine cases.

## 9. Interpretive Note

Compare the first placement of Heat with cessation as Support
and the strengthening of Heat with that same Support. The
present establishment stays the same. What is cultivated for
the future expands from the fourth establishment alone to all
four. This is a particularly clear case where knowing what
stands before the practitioner now leaves something essential
about the activity still to be learned.

## 10. OWL++ Seed

```text
Class: PreparatoryStage
Class: StrongAcceptance
    SubClassOf: PreparatoryStage
Class: HighestMundaneDharmas
    SubClassOf: PreparatoryStage
Class: CognitiveCondition
Class: DesireRealmSufferingCondition
    SubClassOf: CognitiveCondition
Class: CognitiveSupport
Class: DesireRealmSufferingSupport
    SubClassOf: CognitiveSupport
Class: OneMoment
Class: DiscriminativeComprehension
Class: FiveBaseComplex
Class: Acquisition
Class: Path

ObjectProperty: hasCondition
    Domain: PreparatoryStage
    Range: CognitiveCondition

ObjectProperty: takesSupport
    Domain: PreparatoryStage
    Range: CognitiveSupport

ObjectProperty: hasDuration
    Domain: PreparatoryStage

ObjectProperty: hasIntrinsicNature
    Domain: PreparatoryStage

ObjectProperty: hasCompleteConstitution
    Domain: PreparatoryStage

ObjectProperty: drawsIn
    Domain: PreparatoryStage
    Range: Path

Assertion: StrongAcceptance hasCondition DesireRealmSufferingCondition
Assertion: StrongAcceptance takesSupport DesireRealmSufferingSupport
Assertion: StrongAcceptance hasDuration OneMoment
Assertion: HighestMundaneDharmas hasCondition DesireRealmSufferingCondition
Assertion: HighestMundaneDharmas takesSupport DesireRealmSufferingSupport
Assertion: HighestMundaneDharmas hasDuration OneMoment
Assertion: HighestMundaneDharmas drawsIn Path
Assertion: PreparatoryStage hasIntrinsicNature DiscriminativeComprehension
Assertion: PreparatoryStage hasCompleteConstitution FiveBaseComplex

Constraint: HighestMundaneDharmas notHomogeneousCauseOf Path
Constraint: Acquisition doesNotEntail PresentManifestation

View: MundanePathThreshold
    Preserves: CognitiveCondition, CognitiveSupport, Duration,
               MundaneStatus, CausalRole, IntrinsicNature,
               AssociatedConstitution, AcquisitionStatus,
               PresentManifestation, SourceProvenance
```

The seed keeps the one-moment threshold and two levels of constitution
explicitly distinct.
