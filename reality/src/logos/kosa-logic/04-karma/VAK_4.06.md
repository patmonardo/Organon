# VAK_4.06 — Two Genealogies of Non-disclosing Continuity

## 1. Sanskrit (Devanāgarī)

```sanskrit
नैःष्यन्दिकी च सत्त्वाख्या निष्यन्दोपात्तभूतजा ।
समाधिजौपचयिकानुपात्ताभिन्नभूतजा ॥ ४.६ ॥
```

## 2. Sanskrit (IAST)

```text
naiḥṣyandikī ca sattvākhyā niṣyandopātta-bhūtajā /
samādhijā aupacayikānupāttābhinna-bhūtajā // 4.6 //
```

VAK 4.05 determined the level-relative Great-Element support of bodily and verbal
karma. VAK 4.06 now differentiates `avijñapti` according to its genesis and
according to the organization of its supporting Elements. The Bhāṣya divides the
verse between ordinary, non-concentrated `avijñapti` and the `avijñapti` born
from samādhi.

```text
non-concentrated level
    → homogeneous-outflow continuation
    → designated in relation to a sentient continuum

samādhi-born restraint
    → produced through cultivation
    → non-appropriated
    → seven restraints share one undivided Great-Element basis
```

The verse contrasts two modes of production. The Bhāṣya further distinguishes
the common Great-Element basis of concentration-born restraints from the
separate bases of prātimokṣa restraint.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| naiḥṣyandikī | nominative feminine singular adjective | homogeneous-outflow-derived |
| sattvākhyā | nominative feminine singular compound | designated in relation to a sentient being or continuum |
| niṣyandopāttabhūtajā | feminine singular compound | born from outflow-derived, appropriated Great Elements |
| samādhijā | feminine singular compound | born from concentration |
| aupacayikā | feminine singular adjective | produced through cultivation or development |
| anupāttā | feminine singular adjective | non-appropriated |
| abhinnabhūtajā | feminine singular compound | born from an undivided, common Great-Element basis |

```text
# tokens: naiḥṣyandikī ca sattva-ākhyā niṣyanda-upātta-bhūta-jā samādhi-jā aupacayikā anupāttā abhinna-bhūta-jā
```

## 4. Grammar

Both hemistichs share the understood subject `avijñaptiḥ`. The first coordinates `naiḥṣyandikī`, `sattvākhyā`, and `niṣyandopāttabhūtajā` as predicates. The second coordinates `samādhijā`, `aupacayikā`, `anupāttā`, and `abhinnabhūtajā`.

The head supplied in the first clause is ordinary avijñapti. The feminine *samādhi-jā* narrows the subject to the concentration-born case. Keep the appropriation of Elements separate from the status of their product in 4.05.

```nltk-fcfg
% start S
# tokens: naiḥṣyandikī ca sattva-ākhyā niṣyanda-upātta-bhūta-jā samādhi-jā aupacayikā anupāttā abhinna-bhūta-jā
S[SEM=<(?ordinary & ?absorption)>] -> ORDINARY[SEM=?ordinary] ABSORPTION[SEM=?absorption]
ORDINARY[SEM=<(DerivedFromOutflow(?ordinary) & BelongsToBeing(?ordinary) & DependsOn(?ordinary,?outflow_elements) & Appropriated(?outflow_elements))>] -> OUTFLOW[CASE=nom, NUM=sg, SEM=?ordinary] AND[FORM=particle] BEING[CASE=nom, NUM=sg] BASIS[CASE=nom, NUM=sg, SEM=?outflow_elements]
OUTFLOW[CASE=nom, NUM=sg, SEM=<ordinary>] -> 'naiḥṣyandikī'
AND[FORM=particle] -> 'ca'
BEING[CASE=nom, NUM=sg] -> 'sattva-ākhyā'
BASIS[CASE=nom, NUM=sg, SEM=<outflow_elements>] -> 'niṣyanda-upātta-bhūta-jā'
ABSORPTION[SEM=<(Cultivated(?absorbed) & -Appropriated(?absorbed) & DependsOn(?absorbed,?cultivated_elements) & -Appropriated(?cultivated_elements) & Shared(?cultivated_elements))>] -> CONCENTRATED[CASE=nom, NUM=sg, SEM=?absorbed] CULTIVATED[CASE=nom, NUM=sg] UNCLAIMED[CASE=nom, NUM=sg] SHARED[CASE=nom, NUM=sg, SEM=?cultivated_elements]
CONCENTRATED[CASE=nom, NUM=sg, SEM=<absorbed>] -> 'samādhi-jā'
CULTIVATED[CASE=nom, NUM=sg] -> 'aupacayikā'
UNCLAIMED[CASE=nom, NUM=sg] -> 'anupāttā'
SHARED[CASE=nom, NUM=sg, SEM=<cultivated_elements>] -> 'abhinna-bhūta-jā'
```

```nltk-dep
'niṣyanda-upātta-bhūta-jā' -> 'naiḥṣyandikī' | 'ca' | 'sattva-ākhyā' | 'abhinna-bhūta-jā'
'abhinna-bhūta-jā' -> 'samādhi-jā' | 'aupacayikā' | 'anupāttā'
```

## 5. Translation

### Literal Translation
> [Non-disclosing continuity] is homogeneous-outflow-derived and designated in
> relation to a sentient being, born from homogeneous-outflow-derived,
> appropriated Great Elements. That born from samādhi is
> cultivation-produced, non-appropriated, and born from an undivided
> Great-Element basis.

### Bhāṣya-informed study translation

> [Non-disclosing continuity] is homogeneous-outflow-derived and designated in
> relation to a sentient being; it is born from appropriated Great Elements
> produced by homogeneous outflow. Samādhi-born [non-disclosing continuity] is
> cultivation-produced and born from non-appropriated, undivided Great Elements.

## 6. Philosophical Translation

> [Non-disclosing continuity] is homogeneous-outflow-derived and designated in relation to a sentient being, born from homogeneous-outflow-derived, appropriated Great Elements. That born from concentration is cultivation-produced, non-appropriated, and born from an undivided Great-Element basis.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| avijñapti | non-disclosing continuity | karma not expressed as a presently manifest gesture or utterance |
| naiḥṣyandika | homogeneous-outflow-derived | produced as a continuation resembling its homogeneous cause |
| niṣyanda | homogeneous outflow / causal continuation | causal mode of ordinary `avijñapti` and its material support |
| sattvākhyā | designated in relation to a sentient being | conventional attribution to a sentient causal continuum |
| mahābhūta | Great Element | basis from which `avijñapti` is derived |
| upātta | appropriated | incorporated into the living psycho-physical support |
| anupātta | non-appropriated | not incorporated as a living bodily constituent |
| asamāhita-bhūmika | belonging to a non-concentrated level | Bhāṣya classification of the first-hemistich mode |
| citta-caitta | Consciousness and mental factors | co-condition, with Great Elements, of ordinary `avijñapti` |
| samādhijā | born from samādhi | generated through meditative concentration |
| aupacayika | cultivation-produced / development-produced | produced by cultivated increase rather than ordinary homogeneous outflow |
| dhyānasaṃvara | restraint of dhyāna | one form of samādhi-born `avijñapti` |
| anāsravasaṃvara | Pure restraint | Path restraint generated through Pure concentration |
| abhinna-bhūta | undivided or common Great-Element basis | the same supporting Great Elements underlying all seven samādhi restraints |
| prātimokṣasaṃvara | individual-liberation restraint | contrasting case in which the seven `avijñaptis` have distinct material bases |
| prāṇātipātād virati | abstention from killing | first member of the seven bodily and verbal restraints |
| saṃbhinnapralāpa | incoherent or frivolous speech | final member of the seven bodily and verbal restraints |

Three distinctions must remain controlled:

```text
sattvākhyā
    ≠ an enduring self or substance

abhinna material support
    ≠ absence of seven distinct normative functions

non-disclosing
    ≠ causally or conceptually indeterminate
```

## 8. Logical Determination


Ordinary non-disclosing continuity → the first set of predicates; meditation-born continuity → the second set, including cultivation-produced, non-appropriated, and common-Element origin.

The commentary contrasts the shared material support of the seven concentration-born continuities with distinct supports in prātimokṣa. Two representative members suffice to test identity of support.

```nltk-sem
ordinary : DerivedFromOutflow(ordinary) & BelongsToBeing(ordinary) & DependsOn(ordinary,outflow_elements) & Appropriated(outflow_elements)
absorption : Cultivated(absorbed) & -Appropriated(absorbed) & DependsOn(absorbed,cultivated_elements) & -Appropriated(cultivated_elements) & Shared(cultivated_elements)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(DerivedFromOutflow(ordinary) & BelongsToBeing(ordinary) & DependsOn(ordinary,outflow_elements) & Appropriated(outflow_elements)) & (Cultivated(absorbed) & -Appropriated(absorbed) & DependsOn(absorbed,cultivated_elements) & -Appropriated(cultivated_elements) & Shared(cultivated_elements))

# THEORY common_basis
# EXPECT common_basis T
exists x.(Basis(first_absorption,x) & Basis(second_absorption,x))

# THEORY one_basis_for_vows
# EXPECT one_basis_for_vows F
exists x.(Basis(first_vow,x) & Basis(second_vow,x))
```

```nltk-valuation
ordinary => ordinary_d
outflow_elements => outflow_elements_d
absorbed => absorbed_d
cultivated_elements => cultivated_elements_d
first_vow => first_vow_d
first_group => first_group_d
second_vow => second_vow_d
second_group => second_group_d
first_absorption => first_absorption_d
common_group => common_group_d
second_absorption => second_absorption_d
DerivedFromOutflow => {ordinary_d}
BelongsToBeing => {ordinary_d}
DependsOn => {(ordinary_d,outflow_elements_d), (absorbed_d,cultivated_elements_d)}
Appropriated => {outflow_elements_d}
Cultivated => {absorbed_d}
Shared => {cultivated_elements_d}
Basis => {(first_vow_d,first_group_d), (second_vow_d,second_group_d), (first_absorption_d,common_group_d), (second_absorption_d,common_group_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya places the first kind at the non-concentrated level and adds dependence on Consciousness and mental factors. It identifies the two samādhi-born forms as dhyāna restraint and Pure restraint. Their seven abstentions depend on one undivided, common Great-Element basis, unlike the seven distinct bases of prātimokṣa restraint.

The Bhāṣya distinguishes two sources of `avijñapti`: ordinary causal
continuation, supported by appropriated Great Elements and mental factors,
and restraint born from samādhi, supported by a common undivided set of Great
Elements. It contrasts the latter with prātimokṣa restraint, whose seven
non-disclosing continuities have distinct bases. This unit does not develop a
broader account of the Path or of samādhi's place in the whole chapter.

### Interpretation

The first line describes ordinary `avijñapti` as a homogeneous continuation
associated with a sentient continuum and dependent on appropriated Great
Elements and mental factors. The second describes restraint born from samādhi:
it is cultivated, non-appropriated, and supported by one undivided set of Great
Elements. The Bhāṣya contrasts this shared basis with the distinct bases of
prātimokṣa restraint.

## 10. OWL++ Seed

```text
Class: Avijnapti
Class: OrdinaryAvijnapti
Class: SamadhiBornAvijnapti
Class: DhyanaRestraintAvijnapti
Class: UncontaminatedRestraintAvijnapti
Class: PratimokshaRestraintAvijnapti
Class: GreatElementBasis
Class: AppropriatedGreatElementBasis
Class: NonAppropriatedGreatElementBasis
Class: HomogeneousOutflowCause
Class: CultivationCause
Class: SentientContinuum
Class: CittaCaittaComplex
Class: Abstention
Class: SevenfoldBodilyVerbalRestraint

ObjectProperty: generatedBy
ObjectProperty: arisesFromMaterialBasis
ObjectProperty: conditionedBy
ObjectProperty: conventionallyAttributedTo
ObjectProperty: hasNormativeDifferentiation
ObjectProperty: sharesMaterialBasisWith
ObjectProperty: hasDistinctMaterialBasisFrom

DataProperty: isAppropriated
DataProperty: isHomogeneousOutflowDerived
DataProperty: isCultivationProduced
DataProperty: isMaterialBasisUndivided

OrdinaryAvijnapti SubClassOf Avijnapti
OrdinaryAvijnapti SubClassOf
    generatedBy some HomogeneousOutflowCause
OrdinaryAvijnapti SubClassOf
    conventionallyAttributedTo some SentientContinuum
OrdinaryAvijnapti SubClassOf
    arisesFromMaterialBasis some AppropriatedGreatElementBasis
OrdinaryAvijnapti SubClassOf
    conditionedBy some CittaCaittaComplex
OrdinaryAvijnapti SubClassOf
    isHomogeneousOutflowDerived value true

SamadhiBornAvijnapti SubClassOf Avijnapti
SamadhiBornAvijnapti SubClassOf
    generatedBy some CultivationCause
SamadhiBornAvijnapti SubClassOf
    arisesFromMaterialBasis some NonAppropriatedGreatElementBasis
SamadhiBornAvijnapti SubClassOf
    isAppropriated value false
SamadhiBornAvijnapti SubClassOf
    isCultivationProduced value true
SamadhiBornAvijnapti SubClassOf
    isMaterialBasisUndivided value true

DhyanaRestraintAvijnapti SubClassOf SamadhiBornAvijnapti
UncontaminatedRestraintAvijnapti SubClassOf SamadhiBornAvijnapti

SamadhiBornAvijnapti SubClassOf
    hasNormativeDifferentiation exactly 7 Abstention

PratimokshaRestraintAvijnapti SubClassOf Avijnapti
PratimokshaRestraintAvijnapti SubClassOf
    hasNormativeDifferentiation exactly 7 Abstention

Constraint: CommonBasisDoesNotCollapseNormativeDifference
    if x Type SamadhiBornAvijnapti
    and x hasNormativeDifferentiation exactly 7 Abstention
    then the seven abstentions may share one GreatElementBasis
    without becoming one indistinct abstention

Constraint: PratimokshaContrast
    if x Type PratimokshaRestraintAvijnapti
    then each differentiated avijnapti has a distinct GreatElementBasis

Constraint: NoSubstantialSelfFromSattvakhya
    conventionallyAttributedTo some SentientContinuum
    does not entail
    inheresIn some PermanentSelf

Constraint: NonManifestDoesNotEntailIndeterminate
    Avijnapti
    may be determinedBy
        causal genesis,
        material support,
        appropriation status,
        contemplative level,
        normative function

Rule: OrdinaryMode
    Avijnapti(?x)
    and generatedBy(?x, HomogeneousOutflowCause)
    and arisesFromMaterialBasis(?x, AppropriatedGreatElementBasis)
    and conditionedBy(?x, CittaCaittaComplex)
    -> OrdinaryAvijnapti(?x)

Rule: SamadhiMode
    Avijnapti(?x)
    and generatedBy(?x, CultivationCause)
    and arisesFromMaterialBasis(?x, NonAppropriatedGreatElementBasis)
    and isMaterialBasisUndivided(?x, true)
    -> SamadhiBornAvijnapti(?x)

Boundary:
    the class structure through the samadhi/pratimoksha contrast
        formalizes the karika and Bhasya

    this seed records the local distinctions in VAK 4.06
        and does not add a broader Organon interpretation
```

The Bhāṣya closes this unit by beginning the next differentiation: `vijñapti`
is homogeneous-outflow-derived, and bodily `vijñapti` is appropriated. That
transition should be developed with the following kārikā rather than allowed
to obscure the twofold architecture established here.
