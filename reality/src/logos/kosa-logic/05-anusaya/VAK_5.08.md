# VAK_5.08 — Causal Fixation and Its Limit

## 1. Sanskrit (Devanāgarī)

```sanskrit
ईश्वरादिषु नित्यात्मविपर्यासात् प्रवर्तते ।
कारणाभिनिवेशोऽतो दुःखदृग्घेय एव सः ॥ ५.८ ॥
```

## 2. Sanskrit (IAST)

```text
īśvarādiṣu nityātma-viparyāsāt pravartate |
kāraṇābhiniveśo 'to duḥkha-dṛg-gheya eva saḥ || 5.8 ||
```

VAK 5.07 defined `śīlavrataparāmarśa` as taking a non-cause for a cause
or a non-path for a Path. VAK 5.08 explains why one causal form of this view
is abandoned through seeing suffering rather than seeing origination.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `īśvara-ādiṣu` | locative plural masculine | with respect to Īśvara and similar supposed causes |
| `nitya-ātma-viparyāsāt` | ablative singular compound | from inversion concerning permanence and self |
| `pravartate` | third-person singular present middle | proceeds, arises, becomes operative |
| `kāraṇa-abhiniveśaḥ` | nominative singular masculine compound | fixation upon something as cause |
| `ataḥ` | ablative adverb | therefore; from this ground |
| `duḥkha-dṛk-heyaḥ` | nominative singular masculine compound | to be abandoned through seeing suffering |
| `eva` | restrictive particle | precisely, only |
| `saḥ` | nominative singular masculine pronoun | that fixation |

Padaccheda: `īśvara-ādiṣu | nitya-ātma-viparyāsāt | pravartate |
kāraṇa-abhiniveśaḥ | ataḥ | duḥkha-dṛk-heyaḥ | eva | saḥ`.
The verse joins `abhiniveśaḥ` with `ataḥ` as `abhiniveśo 'to`.

`Abhiniveśa` is not neutral causal inquiry. It is settled adherence or
entrenched fixation. `Viparyāsa` names a positive inversion rather than a mere
absence of information.

```text
# tokens: īśvara-ādiṣu nitya-ātma-viparyāsāt pravartate kāraṇa-abhiniveśaḥ ataḥ duḥkha-dṛk-heyaḥ eva saḥ
```

## 4. Grammar

Read past the line break to find the subject of *pravartate*. What arises is
*kāraṇābhiniveśaḥ*, fixation on something as cause. The locative
*īśvarādiṣu* names those about whom the judgment is made. The ablative
*nityātma-viparyāsāt* gives its ground. The Bhāṣya unfolds that compound
into two graspings, marked by the dual *tau*.

*Ataḥ* draws the consequence. *Saḥ* resumes the singular fixation. *Eva*
restricts its abandonment to Seeing suffering alone.

```nltk-fcfg
% start S
# tokens: īśvara-ādiṣu nitya-ātma-viparyāsāt pravartate kāraṇa-abhiniveśaḥ ataḥ duḥkha-dṛk-heyaḥ eva saḥ
S[SEM=<(?a & ?b(?s))>] -> ARISING[NUM=?n,GEN=?g,SUBJ=?s,SEM=?a] THUS CONSEQUENCE[NUM=?n,GEN=?g,SEM=?b]
ARISING[NUM=?n,GEN=?g,SUBJ=?s,SEM=<(Concerns(?s,?x) & Depends(?s,?r))>] -> REGARD[CASE=loc,SEM=?x] GROUND[CASE=abl,SEM=?r] ARISES[NUM=?n] SUBJECT[CASE=nom,NUM=?n,GEN=?g,SEM=?s]
CONSEQUENCE[NUM=?n,GEN=?g,SEM=<\x.OnlyBy(x,?m)>] -> ABANDON[NUM=?n,GEN=?g,SEM=?m] ONLY THAT[NUM=?n,GEN=?g,CASE=nom]
REGARD[CASE=loc,NUM=pl,SEM=<ishvara_group>] -> 'īśvara-ādiṣu'
GROUND[CASE=abl,SEM=<inversion>] -> 'nitya-ātma-viparyāsāt'
ARISES[NUM=sg,PERSON=third] -> 'pravartate'
SUBJECT[CASE=nom,NUM=sg,GEN=m,SEM=<fixation>] -> 'kāraṇa-abhiniveśaḥ'
THUS -> 'ataḥ'
ABANDON[NUM=sg,GEN=m,SEM=<seeing_suffering>] -> 'duḥkha-dṛk-heyaḥ'
ONLY -> 'eva'
THAT[CASE=nom,NUM=sg,GEN=m] -> 'saḥ'
```

```nltk-dep
'pravartate' -> 'īśvara-ādiṣu' | 'nitya-ātma-viparyāsāt' | 'kāraṇa-abhiniveśaḥ' | 'duḥkha-dṛk-heyaḥ'
'duḥkha-dṛk-heyaḥ' -> 'ataḥ' | 'eva' | 'saḥ'
```

## 5. Translation

### Literal Translation

> Fixation upon a cause such as Īśvara proceeds from inversion concerning
> permanence and self. Therefore that fixation is to be abandoned precisely
> through Seeing suffering.

### Bhāṣya-informed study translation

> Fixation on Īśvara and the like as causes arises from taking them as
> permanent and as self. Hence this fixation is to be abandoned through Seeing
> suffering alone.

## 6. Philosophical Translation

> A false causal doctrine is not adequately diagnosed from its surface claim
> about origination. Its genesis must be recovered. Conditioned existence is
> first inverted into something permanent and self-identical; this supposed
> self is then projected as one agent standing behind the process; finally,
> that agent is fixed as its cause. Seeing suffering removes the underlying
> permanence/self construction and thereby deprives the derivative causal
> posit of its ground. Correction proceeds genetically: it transforms the
> prior determination that makes the later error appear necessary.

The sequence is:

```text
conditioned field
    → construed as permanent self
        → construed as one agent
            → fixed as external first cause
```

The target is not causal intelligibility as such. It is the hypostatization of
Reason as a permanent, unitary agent externally related to its Product.

## 7. Technical Vocabulary

**`Īśvarādi` — Īśvara and analogous supposed causes**

The pluralizing `ādi` makes Īśvara an instance of a class. The Bhāṣya also
names Prajāpati and any other principle grasped as permanent, one, self, and
agent-cause.

**`Nityātmaviparyāsa` — inversion concerning permanence and self**

The Bhāṣya unfolds the compound through `nitya`, `eka`, `ātman`, and `kartṛ`.
The explanatory cause is posited as permanent, unitary, self-subsistent, and
an agent. This prior construction generates the causal fixation.

**`Kāraṇābhiniveśa` — fixation upon a cause**

Not the inquiry into causes practiced throughout Abhidharma. It is entrenched
commitment to a falsely constituted causal principle.

**`Nityagrāha` and `ātmagrāha`**

Grasping permanence and grasping self. Since seeing suffering abandons these
generative misdeterminations, the causal fixation produced by them is assigned
to the same seeing-abandonment class.

**`Vipratipanna` — mistaken with respect to**

The commentary also says that this view is mistaken with respect to suffering
and generalizes the point to views whose Support has outflows. This challenges
a simple assignment by the view's surface predicate “cause,” but the ensuing
questions leave the full classification criterion under examination.

**`Parīkṣya` — to be examined**

Vasubandhu closes the broader discussion with `tasmāt parīkṣya eṣo 'rthaḥ`,
“therefore this matter must be examined.” This is an explicit reservation
about whether the inherited truth-specific classifications have been rendered
fully coherent.

## 8. Logical Determination

Why would Seeing suffering remove an error about a cause? The person has
already taken the supposed agent as a permanent self. Seeing suffering
removes those two graspings. The fixation that depends on them falls with
them.

Now consider someone who expects a ritual to purify them. Where is the
premise about a permanent self? The Bhāṣya reports the same means of
abandonment here. The model tests whether the same explanation follows. The
further question of what distinguishes the Path case remains open.

```nltk-sem
arising : (Concerns(fixation,ishvara_group) & Depends(fixation,inversion))
consequence : \x.OnlyBy(x,seeing_suffering)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Concerns(fixation,ishvara_group) & Depends(fixation,inversion) & OnlyBy(fixation,seeing_suffering))

# THEORY ground
# EXPECT ground T
Grasp(inversion,permanence) & Grasp(inversion,selfhood) & Clears(seeing_suffering,inversion)

# THEORY dependent
# EXPECT dependent T
all x.((Depends(x,inversion) & Clears(seeing_suffering,inversion)) -> Clears(seeing_suffering,x))

# THEORY same_result
# EXPECT same_result T
Clears(seeing_suffering,fixation) & Clears(seeing_suffering,ritual)

# THEORY same_reason
# EXPECT same_reason F
all x.(CausalClaim(x) -> Depends(x,inversion))

# THEORY by_topic
# EXPECT by_topic F
all x.(CausalClaim(x) -> OnlyBy(x,seeing_origin))
```

```nltk-valuation
fixation => fixation
inversion => inversion
ishvara_group => ishvara_group
permanence => permanence
ritual => ritual
seeing_origin => seeing_origin
seeing_suffering => seeing_suffering
selfhood => selfhood
Concerns => {(fixation,ishvara_group)}
Depends => {(fixation,inversion)}
OnlyBy => {(fixation,seeing_suffering)}
Grasp => {(inversion,permanence), (inversion,selfhood)}
Clears => {(seeing_suffering,inversion), (seeing_suffering,fixation), (seeing_suffering,ritual)}
CausalClaim => {fixation, ritual}
```

## 9. Interpretive Note

VAK 5.08 sharply distinguishes the Absolute Concept from an external first
agent. The error criticized here is not that Reason has a Product. It is that
Reason and Product are separated, after which Reason is represented as a
permanent personal maker standing outside the conditioned field.

```text
false representation:
    permanent self-agent
        externally produces
    an otherwise separate world

Absolute-logical movement:
    Reason self-determines
        and has its truth in
    its Product
```

This distinction belongs to the Organon reconstruction, not to Vasubandhu's
explicit vocabulary. Yet it lets the Kośa polemic illuminate rather than
simply oppose our telos. The Absolute is not rescued by reasserting an
eternal agent; it is comprehended by refusing the externalization that makes
cause and consequence independent things.

The verse also reveals a necessary diagnostic principle for implementation:

```text
do not correct only the visible conclusion

trace the conclusion to
    its supporting determination,
    the prior inversion that generates it,
    and the transformation that removes that ground
```

Most strikingly, the Bhāṣya applies this critical principle to its own
classification. `Parīkṣya` means that the mapping from error to corrective
truth cannot be treated as an unquestionable lookup table. The System must be
able to examine whether its own classifications preserve the genesis and
actual correction-condition of the determination.

That self-examination is a genuine emergence of the Middle: inherited doctrine
becomes a Product presented before Reason, tested for adequacy, and retained
only through its rational mediation.

## 10. OWL++ Seed

```ttl
vak:VAK_5_08 a vak:Karika ;
    rdfs:label "VAK 5.08" ;
    vak:continues vak:VAK_5_07 ;
    vak:hasTopic vak:GeneticDiagnosisOfCausalFixation .

vak:EternalAgentCauseModel a vak:CausalMisdetermination ;
    vak:generatedBy vak:PermanenceGrasping,
                    vak:SelfGrasping,
                    vak:UnitaryAgentProjection ;
    vak:expressedAs vak:KaranaAbhinivesa .

vak:DuhkhaSeeingCorrection
    vak:abandons vak:PermanenceGrasping,
                 vak:SelfGrasping ;
    vak:therebyRemovesGroundOf vak:KaranaAbhinivesa .

vak:TruthSpecificClassificationRule
    vak:mustConsider vak:SurfaceClaim,
                     vak:GeneticGround,
                     vak:Support,
                     vak:ActualCorrectionCondition ;
    vak:hasReviewStatus vak:RequiresExamination .

vak:RequiresExamination
    rdfs:label "parīkṣya eṣo 'rthaḥ" .
```

The seed represents the false causal judgment through its dependency chain and
marks the classification rule itself as requiring examination. It does not
encode Vasubandhu's target as a generic rejection of Reason, causality, or the
Absolute.
