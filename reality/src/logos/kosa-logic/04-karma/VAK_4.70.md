# VAK_4.70 — The Roots Operative at Completion

## 1. Sanskrit (Devanāgarī)

```sanskrit
वधव्यापादपारुष्यनिष्ठा द्वेषेण लोभतः ।
परस्त्रीगमनाभिध्यादत्तादानसमापनम् ॥ ४.७० ॥
```

## 2. Sanskrit (IAST)

```iast
vadhavyāpādapāruṣyaniṣṭhā dveṣeṇa lobhataḥ /
parastrīgamanābhidhyā 'dattādānasamāpanam // 4.70 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vadha` | compound member from `√han` | killing; destruction of life |
| `vyāpāda` | masculine compound member | hostility; the wish to harm |
| `pāruṣya` | neuter compound member | harsh speech |
| `niṣṭhā` | nominative feminine singular | culmination; completed status |
| `dveṣeṇa` | instrumental singular | through hatred |
| `lobhataḥ` | ablative singular used causally | from or through greed |
| `para-strī-gamana` | compound member | literally, going to another's wife; here sexual misconduct |
| `abhidhyā` | compound member | covetousness |
| `adatta-ādāna` | compound member | taking what has not been given |
| `samāpanam` | nominative neuter singular | completion; bringing to fulfillment |

**Two triads**

The verse arranges six unwholesome courses according to the root operative at
their completion:

```text
vadha + vyāpāda + pāruṣya
    through dveṣa

para-strī-gamana + abhidhyā + adattādāna
    through lobha
```

The standard course-name for killing is `prāṇātipāta`; `vadha` gives its
destructive act. `Para-strī-gamana` reflects the transmitted social phrasing;
the doctrinal category is the broader `kāma-mithyācāra`, sexual misconduct.

```text
# tokens: vadha-vyāpāda-pāruṣya-niṣṭhā dveṣeṇa lobhataḥ para-strī-gamana-abhidhyā-adatta-ādāna-samāpanam
```

## 4. Grammar

The instrumental *dveṣeṇa* closes one group. *Lobhataḥ* opens the next before the
line break. The nouns *niṣṭhā* and *samāpanam* both mark completion.

```nltk-fcfg
% start S
# tokens: vadha-vyāpāda-pāruṣya-niṣṭhā dveṣeṇa lobhataḥ para-strī-gamana-abhidhyā-adatta-ādāna-samāpanam
S[SEM=<(?hatred & ?greed)>] -> HATRED[SEM=?hatred] GREED[SEM=?greed]
HATRED[SEM=<(CompletesWith(?killing,?hatred) & CompletesWith(?hostility,?hatred) & CompletesWith(?harsh,?hatred))>] -> END[CASE=nom, NUM=sg, SEM=?killing, SECOND=?hostility, THIRD=?harsh] ROOT[CASE=ins, NUM=sg, SEM=?hatred]
END[CASE=nom, NUM=sg, SEM=<killing>, SECOND=<hostility>, THIRD=<harsh>] -> 'vadha-vyāpāda-pāruṣya-niṣṭhā'
ROOT[CASE=ins, NUM=sg, SEM=<hatred>] -> 'dveṣeṇa'
GREED[SEM=<(CompletesWith(?misconduct,?greed) & CompletesWith(?coveting,?greed) & CompletesWith(?theft,?greed))>] -> SOURCE[FORM=adverb, SEM=?greed] FINISH[CASE=nom, NUM=sg, SEM=?misconduct, SECOND=?coveting, THIRD=?theft]
SOURCE[FORM=adverb, SEM=<greed>] -> 'lobhataḥ'
FINISH[CASE=nom, NUM=sg, SEM=<misconduct>, SECOND=<coveting>, THIRD=<theft>] -> 'para-strī-gamana-abhidhyā-adatta-ādāna-samāpanam'
```

```nltk-dep
'vadha-vyāpāda-pāruṣya-niṣṭhā' -> 'dveṣeṇa' | 'para-strī-gamana-abhidhyā-adatta-ādāna-samāpanam'
'para-strī-gamana-abhidhyā-adatta-ādāna-samāpanam' -> 'lobhataḥ'
```

## 5. Translation

### Literal Translation
> The completion of killing, hostility, and harsh speech is through hatred.
> From greed comes the completion of going to another's wife, covetousness,
> and taking what is not given.

### Bhāṣya-informed study translation

> Killing, hostility, and harsh speech reach completion through hatred.
> Through greed comes the completion of sexual misconduct, covetousness, and
> taking what is not given.

## 6. Philosophical Translation

> The completion of killing, hostility, and harsh speech is through hatred. From greed comes the completion of going to another's wife, covetousness, and taking what is not given.

## 7. Technical Vocabulary

**`Niṣṭhā`, `samāpti`, and `samāpana` — completion**

Terms for culmination or bringing-to-completion. Here they identify the point
at which a preparatory karmic process has fulfilled the defining conditions
of a karmapatha.

**`Dveṣa` — hatred**

The afflictive root characterized by aversion and rejection. The Bhāṣya
explains the hatred-triad through the immediate presence of a rejecting,
harsh Consciousness (`parityāga-paruṣa-citta-saṃmukhībhāva`).

**The hatred-completed triad**

```text
prāṇātipāta / vadha    killing
vyāpāda                hostility
pāruṣya                harsh speech
```

These courses reach completion through the destructive or injurious form of
hatred.

**`Lobha` — greed**

The afflictive root of attachment and appropriation. It completes courses
whose defining movement concerns improper possession, enjoyment, or taking.

**The greed-completed triad**

```text
kāma-mithyācāra        sexual misconduct
abhidhyā                covetousness
adattādāna              taking what is not given
```

**`Moha` — delusion**

The afflictive root that obscures correct determination. The Bhāṣya says false
view is brought to completion not by delusion's bare presence but by delusion
that has become intense (`adhimātrabhūta`).

**The variably completed speech-courses**

```text
mṛṣāvāda             false speech
paiśunya              divisive speech
saṃbhinnapralāpa      disordered speech
```

According to the Bhāṣya on VAK 4.71, any of these can reach completion
through greed, hatred, or delusion.

## 8. Logical Determination

Read this with IV.68. Greed can initiate preparation for killing. The ordinary
rule assigns hatred to its completion. See IV.81 for the qualification when the
state of Consciousness changes at completion.

```nltk-sem
hatred : CompletesWith(killing,hatred) & CompletesWith(hostility,hatred) & CompletesWith(harsh,hatred)
greed : CompletesWith(misconduct,greed) & CompletesWith(coveting,greed) & CompletesWith(theft,greed)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CompletesWith(killing,hatred) & CompletesWith(hostility,hatred) & CompletesWith(harsh,hatred)) & (CompletesWith(misconduct,greed) & CompletesWith(coveting,greed) & CompletesWith(theft,greed))

# THEORY changed_root
# EXPECT changed_root T
MayStart(killing,greed) & CompletesWith(killing,hatred)

# THEORY unchanged_root
# EXPECT unchanged_root F
all x.(MayStart(killing,x) -> CompletesWith(killing,x))
```

```nltk-valuation
killing => killing_d
hatred => hatred_d
hostility => hostility_d
harsh => harsh_d
misconduct => misconduct_d
greed => greed_d
coveting => coveting_d
theft => theft_d
CompletesWith => {(killing_d,hatred_d), (hostility_d,hatred_d), (harsh_d,hatred_d), (misconduct_d,greed_d), (coveting_d,greed_d), (theft_d,greed_d)}
MayStart => {(killing_d,greed_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains the hatred-triad through the immediate presence of a
rejecting and harsh Consciousness. Its discussion here completes the two
triads named by the Kārikā. VAK 4.71 continues the classification by assigning
false view to intense delusion and the three remaining speech-courses to any
of the three roots.

**Two axes of ethical determination**

The ten courses name objective practical forms; the roots name the afflictive
grounds through which those forms are completed:

```text
objective course-form
        ×
subjective completion-ground
```

Neither axis is sufficient alone. Naming false speech does not yet disclose
whether it served acquisition, hostility, or deluded assertion. Naming greed
does not yet disclose whether it culminated in theft, sexual misconduct,
covetousness, or a speech-course.

**The completed act does not narrate its whole genesis**

Killing for payment may have greed in its preparatory history while reaching
completion through the destructive rejection classified as hatred. Theft
undertaken to injure an enemy may begin from hatred while reaching completion
as an appropriative course through greed. These examples express the formal
distinction established by VAK 4.68–4.70; they are not separate examples in
the Kārikā.

**Delusion as genetic deformation of principle**

In false view, delusion becomes sufficiently intense to determine a principial
denial or inversion of moral causality. This is stronger than lack of
information:

```text
obscuration
    → intensification
    → false orientation becomes determinate
```

This is the Organon contact. The six mappings in VAK 4.70, the four mappings
added in VAK 4.71, and the explanations of the completing roots belong to the
source layers; the
two-axis account of course-form and completion-ground is the project
synthesis.

**Former Philosophical Translation.**
> The affliction that first generates an action-process need not be the
> affliction under which its defining course reaches fulfillment. At
> completion, destructive rejection gives killing, hostility, and harsh
> speech their determinate character; appropriation gives sexual misconduct,
> covetousness, and theft theirs; intensified delusion completes false view.
> Yet false, divisive, and disordered speech remain formally compatible with
> all three afflictive grounds. The completed course and its completion-root
> are therefore distinct but internally related determinations.

The taxonomy requires both questions:

```text
What course has been completed?
Through which root has it been completed?
```

## 10. OWL++ Seed

```text
Class: UnwholesomeKarmicCourse
Class: CompletionRoot
Class: Greed
Class: Hatred
Class: Delusion
Class: Killing
Class: Hostility
Class: HarshSpeech
Class: SexualMisconduct
Class: Covetousness
Class: TakingWhatIsNotGiven
Class: FalseView
Class: FalseSpeech
Class: DivisiveSpeech
Class: DisorderedSpeech

ObjectProperty: hasCompletionRoot
ObjectProperty: hasPreparatoryRoot
ObjectProperty: reachesCompletionThrough
ObjectProperty: intensifiesInto

Greed SubClassOf CompletionRoot
Hatred SubClassOf CompletionRoot
Delusion SubClassOf CompletionRoot

Rule: HatredCompletionTriad
    Killing(?c) or Hostility(?c) or HarshSpeech(?c)
    -> hasCompletionRoot(?c, Hatred)

Rule: GreedCompletionTriad
    SexualMisconduct(?c) or Covetousness(?c) or TakingWhatIsNotGiven(?c)
    -> hasCompletionRoot(?c, Greed)

Rule: DelusionCompletesFalseView
    FalseView(?c)
    and Intensified(Delusion)
    -> hasCompletionRoot(?c, Delusion)

Rule: SpeechCourseHasVariableCompletionRoot
    FalseSpeech(?c) or DivisiveSpeech(?c) or DisorderedSpeech(?c)
    -> hasCompletionRoot(?c, Greed)
       or hasCompletionRoot(?c, Hatred)
       or hasCompletionRoot(?c, Delusion)

Constraint: PreparatoryAndCompletionRootsRemainDistinct
    hasPreparatoryRoot
    is not identical with
    hasCompletionRoot

Constraint: CourseAndRootRemainDistinct
    UnwholesomeKarmicCourse
    is not identical with
    CompletionRoot
```
