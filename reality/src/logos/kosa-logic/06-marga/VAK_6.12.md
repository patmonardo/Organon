# VAK_6.12 — Recollection of Breathing Is Prajñā

## 1. Sanskrit (Devanāgarī)

```sanskrit
आनापानस्मृतिः प्रज्ञा पञ्चभूर्वायुगोचरा ।
कामाश्रया न बाह्यानां षड्विधा गणनादिभिः ॥ ६.१२ ॥
```

## 2. Sanskrit (IAST)

```text
ānāpānasmṛtiḥ prajñā pañcabhūr vāyugocarā |
kāmāśrayā na bāhyānāṃ ṣaḍvidhā gaṇanādibhiḥ || 6.12 ||
```

[6.09](VAK_6.09.md#4-grammar) named two ways into cultivation.
With the account of *aśubhā* complete, the second now receives
its own definition. The first two words pose a question. Why
does a practice whose nature is Prajñā bear the name of smṛti?

**Textual note.** The study adopts *vāyugocarā* from
[Gokhale, p. 93, VI.12](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
Both local electronic texts read *vāyurgīcarā*, also visible in
[Pradhan, p. 339](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=179).
The prose *vāyvālambanā* confirms the reference to wind. Gokhale
numbers the [closing mnemonic](VAK_6.12_bhasya.md#5-translation-and-interpretation)
as VI.13. The local sequence keeps it with the Bhāṣya of 6.12.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *ānāpāna-smṛtiḥ* | feminine nominative singular | recollection of inhalation and exhalation |
| *prajñā* | feminine nominative singular predicate noun | discriminative comprehension, the practice's intrinsic nature |
| *pañca-bhūḥ* | feminine nominative singular compound | having five grounds |
| *vāyu-gocarā* | feminine nominative singular compound | having wind as its range |
| *kāma-āśrayā* | feminine nominative singular compound | having a Basis in the Desire Realm |
| *na* | negative particle | negates the following attribution |
| *bāhyānām* | masculine genitive plural | of those outside this teaching |
| *ṣaṭ-vidhā* | feminine nominative singular | sixfold |
| *gaṇanā-ādibhiḥ* | instrumental plural | by counting and the factors beginning with it |

```text
# tokens: ānāpāna-smṛtiḥ prajñā pañca-bhūḥ vāyu-gocarā kāma-āśrayā na bāhyānām ṣaṭ-vidhā gaṇanā-ādibhiḥ
```

## 4. Grammar

**What does *sā eva* pick up?** The prose first distinguishes
*āna* and *apāna*, the wind entering and the wind going out.
It gathers the two in a genitive dual and then returns to a
feminine singular.

| Prose | Reference |
|---|---|
| *tayoḥ smṛtiḥ* | Recollection of **those two** movements |
| *sā eva prajñā-svabhāvā* | **That very recollection** has Prajñā as its nature |
| *smṛti-vacanaṃ tu* | But why the designation “recollection”? |

*Āna + apāna* gives *ānāpāna*. In *saiva*, *sā + eva* gives
*ai*. The feminine pronoun resumes the practice just named.
The explanation of the name comes **after** the predication of
nature. The power of recollection sustains the activity.

**Three predicates, three questions.** The ending of *pañcabhūḥ*
becomes *-ūr* before *v*. The *r* in *pañcabhūr vāyugocarā*
belongs to the sandhi at this boundary. Within *vāyu-gocarā*,
*vāyu* is a stem. In the gloss *vāyu + ālambanā* the final *u*
becomes *v*. In *kāma + āśrayā* the vowels give *ā*.

| Verse | Prose | Question |
|---|---|---|
| *pañcabhūḥ* | *pañcasu bhūmiṣu* | On how many grounds does the practice occur? |
| *vāyugocarā* | *vāyvālambanā* | What does it take as Support? |
| *kāmāśrayā* | *kāmadhātvāśrayā* | Where does it have its Basis? |

**How far does *na* reach?** The Bhāṣya quotes *na bāhyānām*
separately and gives two reasons concerning instruction and the
discernment of subtle dharmas. It resumes the feminine subject
with *sā ca iyam* before quoting *ṣaḍvidhā gaṇanādibhiḥ*.
The restriction concerns possession of this taught practice.
The genitive plural ends in *-ām*, written *-āṃ* before *ṣ*.

**What are the six?** *Ṣaṭ* becomes *ṣaḍ-* before *v*. In
*gaṇanā + ādibhiḥ* the two long vowels coalesce. The instrumental
answers how the practice is sixfold. The commentary unfolds it
into six instrumentals, beginning with *gaṇanayā*. The grammar
derives the count and the first member. The remaining names
belong to the prose.

```nltk-fcfg
% start S
# tokens: ānāpāna-smṛtiḥ prajñā pañca-bhūḥ vāyu-gocarā kāma-āśrayā na bāhyānām ṣaṭ-vidhā gaṇanā-ādibhiḥ
S[SEM=<(?subject(?p) & Nature(?p,?nature) & ?ground(?p) & ?range(?p) & ?basis(?p) & ?restriction(?p) & ?six(?p,?first))>] -> NAME[CASE=nom,NUM=?n,GEN=?g,REF=?p,SEM=?subject] NATURE[CASE=nom,NUM=?n,GEN=?g,SEM=?nature] GROUNDS[CASE=nom,NUM=?n,GEN=?g,SEM=?ground] RANGE[CASE=nom,NUM=?n,GEN=?g,SEM=?range] BASIS[CASE=nom,NUM=?n,GEN=?g,SEM=?basis] EXCLUSION[SEM=?restriction] MODES[CASE=nom,NUM=?n,GEN=?g,SEM=?six] FIRST[CASE=ins,NUM=pl,SEM=?first]
EXCLUSION[SEM=<\x.?neg(BelongsTo(x,?who))>] -> NEG[SEM=?neg] OUTSIDE[CASE=gen,NUM=pl,SEM=?who]
NAME[CASE=nom,NUM=sg,GEN=f,REF=<practice>,SEM=<\x.NamedFor(x,recollection)>] -> 'ānāpāna-smṛtiḥ'
NATURE[CASE=nom,NUM=sg,GEN=f,SEM=<prajna>] -> 'prajñā'
GROUNDS[CASE=nom,NUM=sg,GEN=f,SEM=<\x.GroundCount(x,five)>] -> 'pañca-bhūḥ'
RANGE[CASE=nom,NUM=sg,GEN=f,SEM=<\x.Range(x,wind)>] -> 'vāyu-gocarā'
BASIS[CASE=nom,NUM=sg,GEN=f,SEM=<\x.Basis(x,desirerealm)>] -> 'kāma-āśrayā'
NEG[SEM=<\P.-P>] -> 'na'
OUTSIDE[CASE=gen,NUM=pl,SEM=<outsiders>] -> 'bāhyānām'
MODES[CASE=nom,NUM=sg,GEN=f,SEM=<\x y.(ModeCount(x,six) & BeginsWith(x,y))>] -> 'ṣaṭ-vidhā'
FIRST[CASE=ins,NUM=pl,SEM=<counting>] -> 'gaṇanā-ādibhiḥ'
```

```nltk-dep
'ānāpāna-smṛtiḥ' -> 'prajñā' | 'pañca-bhūḥ' | 'vāyu-gocarā' | 'kāma-āśrayā' | 'bāhyānām' | 'ṣaṭ-vidhā'
'bāhyānām' -> 'na'
'ṣaṭ-vidhā' -> 'gaṇanā-ādibhiḥ'
```

## 5. Translation

### Literal Translation

> Recollection of inhalation and exhalation is Prajñā. It has
> five grounds, wind as its range and a Desire Realm Basis.
> It does not belong to outsiders. It is sixfold through
> counting and the rest.

### Bhāṣya-informed study translation

> Recollection of breathing has Prajñā as its intrinsic nature.
> It occurs on five grounds, takes wind as its Support and has
> its Basis in the Desire Realm. Those outside this teaching
> lack this practice. Counting is the first of the six factors
> that bring it to completion.

## 6. Philosophical Translation

> I give my attention to the breath. At first I count what comes
> in and goes out. When I examine what is there, I find the body,
> Consciousness and its factors. The Consciousness I brought to
> the breath has itself come within the scope of discernment.

This Organon reading brings together two passages of the Bhāṣya.
The first places Consciousness on the breaths. In the fourth the
practitioner discerns the five Bases, including Consciousness
and the factors of Consciousness. The text identifies the nature
of the **practice** as Prajñā. Wind remains its initial Support.

## 7. Technical Vocabulary

**Smṛti and Prajñā.** Recollection gives the activity its name
and supplies the power by which it proceeds. Prajñā, discriminative
comprehension, answers the question of intrinsic nature. Compare
[6.09](VAK_6.09.md#4-grammar), where the immediate question was
why *smṛtam* could stand for *smṛti*.

**Gocara, ālambana and āśraya.** Wind names the range of the
practice. The commentary specifies it as Support. The Basis
belongs to the Desire Realm. The five grounds count something
else again, the levels on which this practice occurs.

**Tattva-manaskāra — attention according to actuality.** The
prose uses this characterization to adjudicate a disagreement
about how far one may follow the outgoing breath. Compare the
resolutive attention of [6.11](VAK_6.11.md#7-technical-vocabulary).

**Upalakṣaṇā — discerning.** The expression *naite kevalā
vāyava eva* interrupts a description confined to wind. The
account now includes the four Great Elements, derivative Form
and *citta-caittāḥ*, Consciousness and its factors. The verb
*upalakṣayati* takes *pañca skandhān*, the five Bases, as its
object. Here “five” counts what is discerned.

**Vivarta and pariśuddhi — turning and purification.** The
last two factors concern the direction of development and
entry into the Path. The Bhāṣya reports two accounts of where
the transition falls. See the [paired translation](VAK_6.12_bhasya.md#3-continuous-translation).

## 8. Logical Determination

**Where does Consciousness enter the account?** Follow the
accusative objects of two expressions in the commentary.

| Passage | Expression | What is being done? |
|---|---|---|
| Counting [339\|20–22] | *āśvāsapraśvāseṣu cittaṃ dattvā* | Having directed Consciousness to the inhalations and exhalations |
| Discerning [340\|08–10] | *pañca skandhān upalakṣayati* | One discerns the five Bases |

The second sentence explicitly includes *tadāśritāś citta-caittāḥ*,
Consciousness and mental factors dependent on that material Basis.
In the model *Directs* and *Discerns* can therefore both take
*consciousness* as an argument. The term names the same concept
across the two passages. Nothing here requires a single moment
of Consciousness to take itself as its own simultaneous Support.

**How can a correct total conceal a fault?** Suppose two breaths
are counted as one, and then one as two. The total is three in
either reckoning. Both local judgments are wrong. A third error
preserves number entirely while mistaking the direction. The
model tests number and direction independently. Its examples
are constructed from the three faults at [339|23–24].

**Which count belongs where?** The kārikā gives five grounds
and six modes. The commentary adds a reported count of eight
grounds, gives ten as the upper bound of counting and identifies
the five Bases in discernment. The two accounts of the last
modes also need distinct attributions. The model checks their
endpoints separately from the shared order of the six.

```nltk-sem
definition : (NamedFor(practice,recollection) & Nature(practice,prajna))
conditions : (GroundCount(practice,five) & Range(practice,wind) & Basis(practice,desirerealm) & -BelongsTo(practice,outsiders))
completion : (ModeCount(practice,six) & BeginsWith(practice,counting))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(NamedFor(practice,recollection) & Nature(practice,prajna) & GroundCount(practice,five) & Range(practice,wind) & Basis(practice,desirerealm) & -BelongsTo(practice,outsiders) & ModeCount(practice,six) & BeginsWith(practice,counting))

# THEORY sustaining_power
# EXPECT sustaining_power T
SustainedBy(practice,recollection) & Support(practice,wind) & Actuality(practice)

# THEORY name_fixes_nature
# EXPECT name_fixes_nature F
all x.(NamedFor(practice,x) -> Nature(practice,x))

# THEORY grounds
# EXPECT grounds T
GroundsFor(standard,five) & GroundsFor(alternative,eight) & AdmitsPrincipalEquanimity(alternative)

# THEORY six_factors
# EXPECT six_factors T
Next(counting,following) & Next(following,establishing) & Next(establishing,discerning) & Next(discerning,turning) & Next(turning,purification)

# THEORY counting
# EXPECT counting T
Limit(counting,ten) & RestartAfter(counting,distraction)
all x.(Correct(x) <-> (RightNumber(x) & RightDirection(x)))

# THEORY number_suffices
# EXPECT number_suffices F
all x.(RightNumber(x) -> Correct(x))

# THEORY following
# EXPECT following T
Rejects(following,cosmicextension) & Actuality(practice)

# THEORY consciousness
# EXPECT consciousness T
Directs(counting,consciousness,breaths) & Discerns(discerning,consciousness) & Discerns(discerning,mentalfactors)

# THEORY five_bases
# EXPECT five_bases T
Discerns(discerning,greatelements) & Discerns(discerning,derivedform) & Discerns(discerning,fivebases)

# THEORY wind_only
# EXPECT wind_only F
all x.(Discerns(discerning,x) -> (x=wind))

# THEORY turning_points
# EXPECT turning_points T
Through(standard,turning,highestmundane) & BeginsAt(standard,purification,seeing)
Through(others,turning,diamond) & BeginsAt(others,purification,exhaustionknowledge)
```

```nltk-valuation
practice => practice
recollection => recollection
prajna => prajna
wind => wind
desirerealm => desirerealm
outsiders => outsiders
five => five
six => six
eight => eight
ten => ten
standard => standard
alternative => alternative
others => others
counting => counting
following => following
establishing => establishing
discerning => discerning
turning => turning
purification => purification
distraction => distraction
cosmicextension => cosmicextension
consciousness => consciousness
breaths => breaths
mentalfactors => mentalfactors
greatelements => greatelements
derivedform => derivedform
fivebases => fivebases
highestmundane => highestmundane
seeing => seeing
diamond => diamond
exhaustionknowledge => exhaustionknowledge
NamedFor => {(practice,recollection)}
Nature => {(practice,prajna)}
GroundCount => {(practice,five)}
Range => {(practice,wind)}
Basis => {(practice,desirerealm)}
BelongsTo => {(practice,disciples)}
ModeCount => {(practice,six)}
BeginsWith => {(practice,counting)}
SustainedBy => {(practice,recollection)}
Support => {(practice,wind)}
Actuality => {practice}
GroundsFor => {(standard,five), (alternative,eight)}
AdmitsPrincipalEquanimity => {alternative}
Next => {(counting,following), (following,establishing), (establishing,discerning), (discerning,turning), (turning,purification)}
Limit => {(counting,ten)}
RestartAfter => {(counting,distraction)}
RightNumber => {accurate, reversed}
RightDirection => {accurate, undercount, overcount}
Correct => {accurate}
Rejects => {(following,cosmicextension)}
Directs => {(counting,consciousness,breaths)}
Discerns => {(discerning,wind), (discerning,greatelements), (discerning,derivedform), (discerning,consciousness), (discerning,mentalfactors), (discerning,fivebases)}
Through => {(standard,turning,highestmundane), (others,turning,diamond)}
BeginsAt => {(standard,purification,seeing), (others,purification,exhaustionknowledge)}
```

## 9. Interpretive Note

**Organon reading.** The living individual who counts the breaths
can come to discriminate the conditions of that very activity.
The movement from counting to discernment makes this reflexive
reading possible. By the fourth operation, the account of what
is present includes the Consciousness with which the first
operation began.

The fifth operation poses a further question of Agency. Once the
practitioner can attend steadily to the breath, what is that power
to be directed toward? The two accounts of turning and purification
agree that the activity opens onto the Path. They differ over
how far along the Path the name “turning” still applies.

## 10. OWL++ Seed

```text
Class: Practice
Class: BreathRecollection
    SubClassOf: Practice
Class: CognitiveFaculty
Class: Recollection
    SubClassOf: CognitiveFaculty
Class: Prajna
    SubClassOf: CognitiveFaculty
Class: MeditativeGround
Class: FiveGroundRange
Class: EightGroundAlternative
Class: CognitiveField
Class: CognitiveSupport
Class: WindProcess
    SubClassOf: CognitiveField
    SubClassOf: CognitiveSupport
Class: PracticeBasis
Class: DesireRealmEmbodiment
    SubClassOf: PracticeBasis
Class: AttentionMode
Class: TattvaManaskara
    SubClassOf: AttentionMode
Class: PracticeOperation
Class: Counting
    SubClassOf: PracticeOperation
Class: Following
    SubClassOf: PracticeOperation
Class: Establishing
    SubClassOf: PracticeOperation
Class: Discerning
    SubClassOf: PracticeOperation
Class: Turning
    SubClassOf: PracticeOperation
Class: Purification
    SubClassOf: PracticeOperation
Class: CountingFault
Class: UnderCounting
    SubClassOf: CountingFault
Class: OverCounting
    SubClassOf: CountingFault
Class: BreathEventConfusion
    SubClassOf: CountingFault

ObjectProperty: hasIntrinsicNature
    Domain: Practice
    Range: CognitiveFaculty

ObjectProperty: functionsThrough
    Domain: Practice
    Range: CognitiveFaculty

ObjectProperty: validOnGround
    Domain: Practice
    Range: MeditativeGround

ObjectProperty: hasCognitiveField
    Domain: Practice
    Range: CognitiveField

ObjectProperty: takesSupport
    Domain: Practice
    Range: CognitiveSupport

ObjectProperty: hasBasis
    Domain: Practice
    Range: PracticeBasis

ObjectProperty: usesAttentionMode
    Domain: Practice
    Range: AttentionMode

ObjectProperty: hasOperation
    Domain: Practice
    Range: PracticeOperation

ObjectProperty: precedes
    Domain: PracticeOperation
    Range: PracticeOperation

ObjectProperty: produces
    Domain: PracticeOperation
    Range: PathResult

Assertion: BreathRecollection hasIntrinsicNature Prajna
Assertion: BreathRecollection functionsThrough Recollection
Assertion: BreathRecollection validOnGround FiveGroundRange
Assertion: BreathRecollection hasCognitiveField WindProcess
Assertion: BreathRecollection takesSupport WindProcess
Assertion: BreathRecollection hasBasis DesireRealmEmbodiment
Assertion: BreathRecollection usesAttentionMode TattvaManaskara

Assertion: Counting precedes Following
Assertion: Following precedes Establishing
Assertion: Establishing precedes Discerning
Assertion: Discerning precedes Turning
Assertion: Turning precedes Purification

Assertion: Counting produces SequenceFidelity
Assertion: Following produces ProcessContinuity
Assertion: Establishing produces StableCognitiveLocation
Assertion: Discerning produces BaseAnalysis
Assertion: Turning produces ConnectionToHigherWholesomeRoots
Assertion: Purification produces EntryIntoPathOfSeeingAndSubsequentPaths
    attributedTo FirstAccount
AlternativeAssertion: Purification beginsWith KnowledgeOfExhaustion
    attributedTo OtherTeachers

AlternativeAssertion: BreathRecollection validOnGround EightGroundAlternative
    attributedTo ReportedAlternativePosition
    conditionalOn EquanimityInPrincipalDhyanas

View: SixfoldBreathRecollectionPipeline
    Preserves: PracticeName, IntrinsicNature,
               FunctionalPower, GroundRange,
               CognitiveField, CognitiveSupport, PracticeBasis,
               AttentionMode, OperationOrder,
               OperationOutput, ErrorType,
               DoctrinalAlternative, SourceAttribution,
               SourceProvenance
```

The seed distinguishes what the practice is from why it is named, and records
the six operations as an ordered transformation culminating in Mārga-entry.
