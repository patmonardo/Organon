# VAK_4.75 — Seen, Heard, Thought, and Known

## 1. Sanskrit (Devanāgarī)

```sanskrit
चक्षुःश्रोत्रमनश्चित्तैरनुभूतं त्रिभिश्च यत् ।
तद्दृष्टश्रुतविज्ञातं मतं चोक्तं यथाक्रमम् ॥ ४.७५ ॥
```

## 2. Sanskrit (IAST)

```iast
cakṣuḥ śrotramanaścittairanubhūtaṃ tribhiśca yat /
taddṛṣṭaśrutavijñātaṃ mataṃ coktaṃ yathākramam // 4.75 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `cakṣuḥ` | compound member | eye |
| `śrotra` | compound member | ear |
| `manas` | compound member | Mind |
| `cittaiḥ` | instrumental plural of `citta` | through Consciousness associated with eye, ear, and Mind |
| `anubhūtam` | nominative neuter singular past participle | experienced; undergone |
| `tribhiḥ` | instrumental plural | through the three remaining Consciousnesses |
| `yat ... tat` | correlative pronouns | whatever ... that |
| `dṛṣṭam` | nominative neuter singular | seen |
| `śrutam` | nominative neuter singular | heard |
| `vijñātam` | nominative neuter singular | known |
| `matam` | nominative neuter singular | thought; considered |
| `uktam` | nominative neuter singular past participle | called; designated |
| `yathā-kramam` | adverb | respectively; in the stated order |

**The sixfold field**

The kārikā names Consciousness associated with the eye, ear, and Mind, then
three further Consciousnesses. The Bhāṣya interprets this compact structure
through six kinds of Cognition (`vijñāna`):

```text
visual Cognition
auditory Cognition
Mind-Cognition
olfactory Cognition
gustatory Cognition
tactile Cognition
```

The verse distributes these through four conventional expressions. The
distinction between the kārikā's `citta` and the Bhāṣya's `vijñāna` is
preserved: Consciousness is not silently rendered as Cognition.

```text
# tokens: cakṣuḥ-śrotra-manaś-cittaiḥ anubhūtam tribhiḥ ca yat tat dṛṣṭa-śruta-vijñātam matam ca uktam yathā-kramam
```

## 4. Grammar

**The correlative construction**

```text
yat
    through Consciousness associated with the eye, ear, and Mind
    through the three remaining Consciousnesses

tat
    dṛṣṭam
    śrutam
    vijñātam
    matam ca
    yathākramam uktam
```

> What is experienced through Consciousness associated with the eye, ear,
> and Mind, and through the three other Consciousnesses, is called seen,
> heard, known, and thought, respectively.

`Yathākramam` requires an ordered correspondence. The Bhāṣya states the
Vaibhāṣika allocation in terms of six Cognitions:

```text
visual Cognition                         → seen
auditory Cognition                       → heard
Mind-Cognition                           → known
olfactory, gustatory, tactile Cognition  → thought
```

The last collective allocation is explicitly identified as the Vaibhāṣika
account in the prose.

*Yat* gathers the experiences and *tat* resumes them. Read the three named
Cognitions individually and the instrumental *tribhiḥ* collectively. The order
here places known before thought.

```nltk-fcfg
% start S
# tokens: cakṣuḥ-śrotra-manaś-cittaiḥ anubhūtam tribhiḥ ca yat tat dṛṣṭa-śruta-vijñātam matam ca uktam yathā-kramam
S[SEM=<(?channels & ?report)>] -> CHANNELS[SEM=?channels, VISUAL=?ref_visual, AUDITORY=?ref_auditory, MENTAL=?ref_mental, OTHER_THREE=?ref_other_three] REPORT[SEM=?report, VISUAL=?ref_visual, AUDITORY=?ref_auditory, MENTAL=?ref_mental, OTHER_THREE=?ref_other_three]
CHANNELS[SEM=<(Channel(?visual) & Channel(?auditory) & Channel(?mental) & Channel(?other_three))>, VISUAL=?visual, AUDITORY=?auditory, MENTAL=?mental, OTHER_THREE=?other_three] -> SERIES[CASE=ins, NUM=pl, SEM=?visual, SECOND=?auditory, THIRD=?mental] EXPERIENCE[CASE=nom, NUM=sg] REMAINDER[CASE=ins, NUM=pl, SEM=?other_three] AND[FORM=particle] REL[CASE=nom, NUM=sg]
SERIES[CASE=ins, NUM=pl, SEM=<visual>, SECOND=<auditory>, THIRD=<mental>] -> 'cakṣuḥ-śrotra-manaś-cittaiḥ'
EXPERIENCE[CASE=nom, NUM=sg] -> 'anubhūtam'
REMAINDER[CASE=ins, NUM=pl, SEM=<other_three>] -> 'tribhiḥ'
AND[FORM=particle] -> 'ca'
REL[CASE=nom, NUM=sg] -> 'yat'
REPORT[SEM=<(Called(?visual,?seen) & Called(?auditory,?heard) & Called(?mental,?known) & Called(?other_three,?thought))>, VISUAL=?visual, AUDITORY=?auditory, MENTAL=?mental, OTHER_THREE=?other_three] -> RESUME[CASE=nom, NUM=sg] FIRSTTHREE[CASE=nom, NUM=sg, SEM=?seen, SECOND=?heard, THIRD=?known] LAST[CASE=nom, NUM=sg, SEM=?thought] ALSO[FORM=particle] CALLED[CASE=nom, NUM=sg] ORDER[FORM=adverb]
RESUME[CASE=nom, NUM=sg] -> 'tat'
FIRSTTHREE[CASE=nom, NUM=sg, SEM=<seen>, SECOND=<heard>, THIRD=<known>] -> 'dṛṣṭa-śruta-vijñātam'
LAST[CASE=nom, NUM=sg, SEM=<thought>] -> 'matam'
ALSO[FORM=particle] -> 'ca'
CALLED[CASE=nom, NUM=sg] -> 'uktam'
ORDER[FORM=adverb] -> 'yathā-kramam'
```

```nltk-dep
'anubhūtam' -> 'cakṣuḥ-śrotra-manaś-cittaiḥ' | 'tribhiḥ' | 'ca' | 'yat' | 'uktam'
'uktam' -> 'tat' | 'dṛṣṭa-śruta-vijñātam' | 'matam' | 'ca' | 'yathā-kramam'
```

## 5. Translation

### Literal Translation
> What is experienced through Consciousness associated with the eye, ear,
> and Mind, and through the three other Consciousnesses, is called seen,
> heard, known, and thought, respectively.

### Bhāṣya-informed study translation

> What is experienced through Consciousness associated with the eye, ear, and
> Mind, and through the three other Consciousnesses, is called seen, heard,
> known, and thought, respectively.

## 6. Philosophical Translation

> What is experienced through Consciousness associated with the eye, ear, and Mind, and through the three other Consciousnesses, is called seen, heard, known, and thought, respectively.

## 7. Technical Vocabulary

**`Dṛṣṭa`, `śruta`, `mata`, and `vijñāta`**

Four conventional expressions operative in truthful and false assertion:

```text
dṛṣṭa      seen
śruta      heard
mata       thought or considered
vijñāta    known
```

Their presence in the preceding scriptural classification makes this an
ethical-semantic question, not abstract epistemology detached from speech.

**`Anubhūta` — experienced**

What has been encountered through a determinate cognitive route. The dispute
concerns how that route licenses one of the four expressions.

**`Ṣoḍaśa vyavahārāḥ` — sixteen modes of assertion**

The Bhāṣya's surrounding context distinguishes eight non-noble and eight noble
usages according to whether one speaks falsely or truthfully of what was seen,
heard, thought, or known.

**The Vaibhāṣika allocation**

```text
cakṣur-vijñāna      → dṛṣṭa
śrotra-vijñāna      → śruta
mano-vijñāna        → vijñāta
ghrāṇa-vijñāna
jihvā-vijñāna       → mata
kāya-vijñāna
```

The Vaibhāṣikas argue that odor, taste, and tangibles must receive `mata`
because the other three Conditions have been assigned to seen, heard, and
known.

**`Pratyakṣa` / `pratyakṣīkṛta` — directly apprehended**

Used by alternative accounts to define what is seen more broadly through
direct sensory presence, or by the earlier teachers specifically through the
eye.

**`Yuktyanumāna` — reasoning and inference**

One alternative account calls what the agent accepts through reasoning and
inference `mata`, thought.

**`Pratyātmavedya` — inwardly experienced**

What is directly realized within one's own continuum; an alternative
definition of `vijñāta`, known.

**`Pūrvācārya` — earlier teacher**

The earlier teachers give a related but not identical access-based account:
eye-directness as seen, reception through ear or another as heard,
self-consideration as thought, and inward experience as known.

## 8. Logical Determination

**The immediate Kārikā model**

```text
MODEL A — FACULTY / OBJECT INDEXED

visual field       → seen
auditory field     → heard
mental field       → known
remaining sensory fields
                   → thought
```

This is the mapping the verse states and the Bhāṣya attributes to the
Vaibhāṣikas.

**The alternative model**

```text
MODEL B — MODE OF ACCESS INDEXED

direct apprehension       → seen
received from another     → heard
reasoned consideration    → thought
inward direct realization → known
```

Under this account, one sensory object can receive different predicates
according to how the speaker stands in relation to it. The sixth Condition
is excluded only from direct visual “seen,” not from all four expressions.

**The earlier-teacher variant**

```text
eye-directness       → seen
ear / report         → heard
self-consideration   → thought
inward experience    → known
```

This resembles Model B but should not be silently identified with it.

**Context governs proof from scripture**

The Vaibhāṣikas cite a sūtra that speaks of merely the seen in the seen,
merely the heard in the heard, and so forth. The Bhāṣya's criticism is that
the passage has another purpose: preventing the superimposition of agreeable
and disagreeable signs upon the sixfold Condition field, not defining a technical
four-term table.

```text
same vocabulary
    ≠ same doctrinal function

scriptural citation
    requires determination of contextual purpose
```

**Ethical-semantic consequence**

The practical problem remains stable across the disputed definitions:

```text
actual standing under the governing account
    must correspond to
asserted status
```

But which account governs that status is precisely what the Bhāṣya keeps open.

In this distribution smell, taste and touch form one group. For the sixteen
assertions, try saying “seen” of something unseen and then denying that same
experience. The object stays fixed.

```nltk-sem
channels : Channel(visual) & Channel(auditory) & Channel(mental) & Channel(other_three)
report : Called(visual,seen) & Called(auditory,heard) & Called(mental,known) & Called(other_three,thought)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Channel(visual) & Channel(auditory) & Channel(mental) & Channel(other_three)) & (Called(visual,seen) & Called(auditory,heard) & Called(mental,known) & Called(other_three,thought))

# THEORY report
# EXPECT report T
Noble(unseen,denied) & -Noble(unseen,affirmed)

# THEORY modern_guess
# EXPECT modern_guess F
Called(mental,thought) & Called(other_three,known)
```

```nltk-valuation
visual => visual_d
auditory => auditory_d
mental => mental_d
other_three => other_three_d
seen => seen_d
heard => heard_d
known => known_d
thought => thought_d
smell => smell_d
taste => taste_d
touch => touch_d
unseen => unseen_d
denied => denied_d
affirmed => affirmed_d
Channel => {visual_d, auditory_d, mental_d, other_three_d}
Called => {(visual_d,seen_d), (auditory_d,heard_d), (mental_d,known_d), (other_three_d,thought_d)}
Member => {(smell_d,other_three_d), (taste_d,other_three_d), (touch_d,other_three_d)}
Noble => {(unseen_d,denied_d), (seen_d,affirmed_d)}
```

## 9. Interpretive Note

**Translation note.** The attribution of the table, its offered proof, the
criticism, and the alternative definitions all belong to the Bhāṣya. The
Bhāṣya interprets this through the Vaibhāṣika allocation: visual Cognition is
called seen; auditory Cognition, heard; Mind-Cognition, known; and olfactory,
gustatory, or tactile Cognition, thought. It then challenges the scriptural
and classificatory proof offered for this table and records alternative
accounts in which the four expressions are determined by the mode of access:
direct sensory presence, report from another, reasoning or consideration, and
inward realization.

**Do not flatten dispute into ontology**

The earlier reading treated the verse as a settled provenance taxonomy.
The Bhāṣya shows that this is too quick. Provenance becomes a legitimate
interpretive development only under the alternative access-based positions;
it is not the immediate and uncontested meaning of the Kārikā.

**Ground of differentiation**

The decisive philosophical question is not which table is easiest to encode,
but what relation generates the four distinctions:

```text
fixed Cognition type and Condition?

or

mode by which the speaker acquires or realizes the matter?
```

Meaning emerges through the systematic principle governing the terms, not
through four isolated glosses.

**Use before abstraction**

The scriptural criticism gives a general discipline: identical words can
perform different work in different arguments. The sūtra's practical aim must
be determined before its terms are extracted as technical definitions.

This is the project's interpretive synthesis. The Vaibhāṣika table, scriptural rationale,
criticism, alternative accounts, and earlier-teacher account belong to the
Bhāṣya; the explicit contrast between two grounds of differentiation is the
project synthesis.

**Former Philosophical Translation.**
> Truthful speech requires a determination of the sense in which a matter is
> seen, heard, thought, or known. One account fixes these expressions by the
> Cognition type or Condition-field; competing accounts fix them by how the
> speaker has gained access to the matter. The passage therefore does not
> deliver a single unchallenged epistemic table. It exposes a question about
> the ground of differentiation: are the predicates licensed by Faculty and
> Condition, or by the agent's mode of access?

The logical movement is:

```text
received allocation
    → explanatory proof
    → contextual criticism
    → alternative classificatory principle
```

## 10. OWL++ Seed

```text
Class: ConventionalExpression
Class: Seen
Class: Heard
Class: Thought
Class: Known
Class: CognitionType
Class: ModeOfAccess
Class: VaibhasikaAllocation
Class: AlternativeAccessAllocation
Class: ScripturalCitation
Class: ContextualPurpose

ObjectProperty: experiencedThrough
ObjectProperty: designatedAs
ObjectProperty: classifiedByCognitionType
ObjectProperty: classifiedByAccessMode
ObjectProperty: offeredAsProofFor
ObjectProperty: hasContextualPurpose
ObjectProperty: attributedTo

Seen SubClassOf ConventionalExpression
Heard SubClassOf ConventionalExpression
Thought SubClassOf ConventionalExpression
Known SubClassOf ConventionalExpression

Rule: VaibhasikaVisualAllocation
    experiencedThrough(?x, VisualCognition)
    -> designatedAs(?x, Seen)

Rule: VaibhasikaAuditoryAllocation
    experiencedThrough(?x, AuditoryCognition)
    -> designatedAs(?x, Heard)

Rule: VaibhasikaMentalAllocation
    experiencedThrough(?x, MindCognition)
    -> designatedAs(?x, Known)

Rule: VaibhasikaRemainingSenseAllocation
    experiencedThrough(?x, OlfactoryGustatoryOrTactileCognition)
    -> designatedAs(?x, Thought)

Constraint: CompetingAllocationsRemainDistinct
    VaibhasikaAllocation
    is not identical with
    AlternativeAccessAllocation

Constraint: CitationVocabularyDoesNotFixTechnicalFunction
    shared terminology between Scripture and Abhidharma table
    does not establish
    identity of contextual purpose

Constraint: ProvenanceOntologyIsNotPrimaryKarikaMeaning
    mode-of-access classification
    is preserved as an attributed Bhāṣya alternative
```
