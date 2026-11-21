# VAK_3.29 — Why Ignorance Is Not Defective Discriminative Comprehension

## 1. Sanskrit (Devanāgarī)


```sanskrit
संयोजनादिवचनात् कुप्रज्ञा चेन्न दर्शनात् ।
दृष्टेस्तत्संप्रयुक्तत्वात् प्रज्ञोपक्लेशदेशनात् ॥ ३.२९ ॥
```

## 2. Sanskrit (IAST)


```text
saṃyojanādivacanāt kuprajñā cen na darśanāt /
dṛṣṭes tatsaṃprayuktatvāt prajñopakleśadeśanāt // 3.29 //
```

The first pāda closes the positive argument of 3.28 and then introduces a new
proposal:

```text
saṃyojana-ādi-vacanāt
[avidyā dharmāntaram]

ku-prajñā cet?
na
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saṃyojanādivacanāt | ablative singular compound | because ignorance is called a fetter and by related functional names |
| kuprajñā | nominative feminine singular compound | faulty or afflicted discriminative comprehension |
| cet | conditional particle | if; suppose one identifies ignorance this way |
| na | negative response | no; rejects the proposed identity |
| darśanāt | ablative neuter singular | because of the case of views; wrong views are afflicted prajñā |
| dṛṣṭeḥ | genitive feminine singular | of view / wrong view |
| tatsaṃprayuktatvāt | ablative singular abstract compound | because of its being associated with that, namely avidyā |
| prajñopakleśadeśanāt | ablative singular compound | because ignorance is taught as a defilement of prajñā |

`Darśanāt` is elliptical. The Bhāṣya supplies `dṛṣṭayo hi kuprajñāḥ`: wrong
views are instances of faulty prajñā.

**Grammar tokens.** Sandhi is opened in verse order: `cen na` becomes `cet na`. Compounds remain single tokens; the Sanskrit witness above remains unchanged. The first ablative completes the 3.28 argument, while the following words introduce and reject a new proposal.

```text
# tokens: saṃyojana-ādi-vacanāt ku-prajñā cet na darśanāt dṛṣṭeḥ tat-saṃprayuktatvāt prajñā-upakleśa-deśanāt
```

## 4. Grammar

The opening ablative, “because it is spoken of as a fetter and the like,” completes the preceding argument that Ignorance is a distinct Dharma. The next words begin a **new proposal**: “if [Ignorance is] faulty *prajñā*?” The reply is “no,” with the case of views as the first reason. The two parts should not be fused into “because it is a fetter, is it faulty *prajñā*?”

The Bhāṣya explains the elliptical appeal to views: wrong view is afflicted discriminative comprehension and is associated with Ignorance. Its argument invokes a specific doctrine of association: two factors of the same kind of *prajñā* are not associated in the relevant manner. It then cites the teaching that Ignorance defiles *prajñā*. An opponent proposes another reading of that defilement; the commentary records the challenge while maintaining the received distinction.

The feature grammar follows the normalized verse order. `CASE=abl` marks the reason-expressions, and `CASE=gen` marks “of view.” `SUPPLIED=prose` supplies Ignorance as the subject of the proposed identity and resolves `tat`, “that,” to Ignorance. The grammar records a **proposal and its rejection**, not an unqualified statement that the proposal is true. Its semantic expression records the teaching of defilement; the premise needed for the association argument is stated separately in §8.

```nltk-fcfg
% start S
# tokens: saṃyojana-ādi-vacanāt ku-prajñā cet na darśanāt dṛṣṭeḥ tat-saṃprayuktatvāt prajñā-upakleśa-deśanāt
S[SEM=<(?prior & ?proposal & ?association & ?teaching)>] -> PRIOR[SEM=?prior] PROPOSAL[SEM=?proposal] ASSOCIATION[SEM=?association] TEACHING[SEM=?teaching]
PRIOR[SUPPLIED=prose, SEM=<?description(ignorance)>] -> FETTER[CASE=abl, SEM=?description]
FETTER[CASE=abl, SEM=<\x.DescribedAsFetterEtc(x)>] -> 'saṃyojana-ādi-vacanāt'
PROPOSAL[SUPPLIED=prose, SEM=<(?proposed(ignorance) & ?rejected(ignorance) & ?reason(ignorance))>] -> FAULTY_PRAJNA[CASE=nom, NUM=sg, GENDER=fem, SEM=?proposed] IF NOT[SEM=?rejected] VIEW_REASON[CASE=abl, SEM=?reason]
FAULTY_PRAJNA[CASE=nom, NUM=sg, GENDER=fem, SEM=<\x.ProposedAs(x,faulty_prajna)>] -> 'ku-prajñā'
IF -> 'cet'
NOT[SEM=<\x.RejectedAs(x,faulty_prajna)>] -> 'na'
VIEW_REASON[CASE=abl, SEM=<\x.ReasonFromViews(x)>] -> 'darśanāt'
ASSOCIATION[SUPPLIED=prose, SEM=<?association(?view,ignorance)>] -> VIEW[CASE=gen, NUM=sg, GENDER=fem, SEM=?view] ASSOCIATED[CASE=abl, SEM=?association]
VIEW[CASE=gen, NUM=sg, GENDER=fem, SEM=<wrong_view>] -> 'dṛṣṭeḥ'
ASSOCIATED[CASE=abl, SEM=<\x y.AssociatedWith(x,y)>] -> 'tat-saṃprayuktatvāt'
TEACHING[SUPPLIED=prose, SEM=<?defilement(ignorance)>] -> DEFILEMENT[CASE=abl, SEM=?defilement]
DEFILEMENT[CASE=abl, SEM=<\x.TaughtToDefile(x,prajna)>] -> 'prajñā-upakleśa-deśanāt'
```

```nltk-dep
'na' -> 'saṃyojana-ādi-vacanāt' | 'ku-prajñā' | 'cet' | 'darśanāt' | 'tat-saṃprayuktatvāt' | 'prajñā-upakleśa-deśanāt'
'tat-saṃprayuktatvāt' -> 'dṛṣṭeḥ'
```

**Feature chart checkpoints.** `PRIOR` spans [0, 1), `PROPOSAL` [1, 5), `ASSOCIATION` [5, 7), `TEACHING` [7, 8), and the root [0, 8). The grammar marks the case of the stated reasons; the commentary supplies the implicit subject and the reference of `tat`. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation


### Literal Translation
> [Ignorance is a distinct operative factor] because it is spoken of as a
> fetter and so forth. If it is faulty discriminative comprehension? No:
> views themselves are afflicted discriminative comprehension, and they are
> associated with ignorance; moreover, ignorance is taught as a defilement of
> discriminative comprehension.

### Bhāṣya-informed study translation

> [Ignorance is a distinct Dharma] because it is spoken of as a fetter and
> the like. If it is faulty discriminative comprehension—no: views are
> associated with it, and ignorance is taught to defile discriminative
> comprehension.

## 6. Philosophical Translation


In the source's argument, wrong view is a determinate instance of faulty
discriminative comprehension; ignorance is distinct from that view, is
associated with it, and is taught as defiling *prajñā*. The Bhāṣya does not
settle ignorance's intrinsic nature: it questions the proposed definition as
non-discernment and leaves Dharmatrāta's “I-am” account under discussion.

In the Organon's inner-instrument Techne, *prajñā* is Science of Principles.
This names the project-level function and is not a lexical gloss. The
passage's useful distinction is between a defective determination and the
associated factor that defiles the operation; it does not license treating
every error as the product of one fully specified hidden mechanism.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| saṃyojana | fetter | functional scriptural designation showing causal-operational status |
| ku | faulty / afflicted | prefix qualifying prajñā in this compound |
| kuprajñā | faulty discriminative comprehension | class to which wrong views belong; rejected identity of avidyā |
| prajñā | discriminative comprehension | cognitive operation that can be defiled by avidyā; in the Techne, Science of Principles |
| darśana | seeing / view | used elliptically for the doctrinal case of wrong views |
| dṛṣṭi | view / wrong view | faulty prajñā associated with avidyā |
| saṃprayukta | associated / conjoined | technical relation requiring distinguishable factors |
| upakleśa | defilement / contaminating factor | role of avidyā relative to prajñā |
| deśanā | teaching / exposition | doctrinal statement used as evidence for the distinction |
| avidyā | ignorance | distinct afflictive condition associated with view and defiling prajñā |

VAK 3.28–3.29 jointly exclude:

```text
avidyā = everything other than vidyā
avidyā = absence of vidyā
avidyā = faulty prajñā
avidyā = wrong view
```

The positive working determination is:

```text
avidyā
    = operative afflictive dharma
    = contrary to vidyā
    = associated with wrong view
    = defiling prajñā
```

## 8. Logical Determination

**Reading the verse formula.** Ignorance is described as a fetter and the like. The proposal that it is faulty discriminative comprehension is rejected with reference to views; wrong view is associated with Ignorance, and Ignorance is taught to defile *prajñā*. `ProposedAs` and `RejectedAs` mark an argument's voices: they do not assert the proposed identity.

```nltk-sem
prior : DescribedAsFetterEtc(ignorance)
proposal : ProposedAs(ignorance,faulty_prajna) & RejectedAs(ignorance,faulty_prajna) & ReasonFromViews(ignorance)
association : AssociatedWith(wrong_view,ignorance)
teaching : TaughtToDefile(ignorance,prajna)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
DescribedAsFetterEtc(ignorance) & (ProposedAs(ignorance,faulty_prajna) & RejectedAs(ignorance,faulty_prajna) & ReasonFromViews(ignorance)) & AssociatedWith(wrong_view,ignorance) & TaughtToDefile(ignorance,prajna)

# THEORY bhashya_view_and_association
# EXPECT bhashya_view_and_association T
WrongView(wrong_view) & FaultyPrajna(wrong_view) & PrajnaFactor(wrong_view) & AssociatedWith(wrong_view,ignorance) & -PrajnaFactor(ignorance)

# THEORY association_premise
# EXPECT association_premise T
all x.all y.((PrajnaFactor(x) & PrajnaFactor(y)) -> -AssociatedWith(x,y))

# THEORY rejected_ignorance_as_prajna_factor
# EXPECT rejected_ignorance_as_prajna_factor F
PrajnaFactor(ignorance) & AssociatedWith(wrong_view,ignorance)

# THEORY competing_defilement_reading
# EXPECT competing_defilement_reading T
ReportsAlternative(opponent,mixed_prajna_reading) & MaintainsDistinctKind(received_account,ignorance)

# THEORY dharmatrata_unresolved
# EXPECT dharmatrata_unresolved T
Proposes(dharmatrata,mayata_reading) & LeftOpen(mayata_reading)
```

```nltk-valuation
ignorance => ignorance_factor
faulty_prajna => faulty_comprehension_kind
wrong_view => view_factor
prajna => comprehension_term
opponent => opposing_interlocutor
mixed_prajna_reading => alternative_defilement_reading
received_account => received_description
dharmatrata => dharmatrata_teacher
mayata_reading => mayata_proposal
DescribedAsFetterEtc => {ignorance_factor}
ProposedAs => {(ignorance_factor,faulty_comprehension_kind)}
RejectedAs => {(ignorance_factor,faulty_comprehension_kind)}
ReasonFromViews => {ignorance_factor}
AssociatedWith => {(view_factor,ignorance_factor)}
TaughtToDefile => {(ignorance_factor,comprehension_term)}
WrongView => {view_factor}
FaultyPrajna => {view_factor}
PrajnaFactor => {view_factor}
ReportsAlternative => {(opposing_interlocutor,alternative_defilement_reading)}
MaintainsDistinctKind => {(received_description,ignorance_factor)}
Proposes => {(dharmatrata_teacher,mayata_proposal)}
LeftOpen => {mayata_proposal}
```

**What the checks say.** In this model a wrong view is a *prajñā* factor associated with Ignorance. The separately stated association premise formalizes the Bhāṣya's rule, for this argument, that two *prajñā* factors cannot be associated in that manner. Together, those premises support the conclusion that Ignorance is not a *prajñā* factor. **Association alone would not establish that conclusion**: the doctrinal restriction is essential. This formal premise also rules out self-association; the precise technical scope of *saṃprayoga* requires further study. A separate tableau proof checks the inference from these stated premises; its validity depends on accepting them.

The finite model records the opponent's alternative interpretation of defilement as an attributed proposal, not as a contradiction erased from the discussion. It also records Dharmatrāta's *mayatā* proposal as left open. The exact technical scope of *saṃprayoga*, the account of non-discernment, and the damaged wording of that proposal remain provisional in the paired Bhāṣya study. Rejecting the proposed identities here does not by itself furnish a complete account of Ignorance's intrinsic nature.

The relation `TaughtToDefile(ignorance,prajna)` records the cited teaching. The formula does not infer a general logical rule that a defiling factor must always be numerically distinct from what it affects; the Bhāṣya's opponent explicitly tests that interpretation. In the Organon's inner-instrument Techne, Prajñā as Science of Principles remains the project-level determination in §6, not a meaning generated by this FOL model.

## 9. Interpretive Note


**Translation note.** The Bhāṣya expands “fetter and the like” to bondage, latent
tendency, flood, and yoke. It argues that faulty views are forms of faulty
discriminative comprehension associated with Ignorance, while Ignorance is also said
to defile discriminative comprehension; these relations distinguish the factors
rather than identify them. The explicit identification of wrong views with
`ku-prajñā` and the two non-identity arguments are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .

vak:VAK_3_29
    a vak:Karika ;
    vak:continues vak:VAK_3_28 ;
    vak:rejectsIdentity vak:AvidyaAsFaultyPrajna ;
    vak:statesRelation vak:ViewAvidyaAssociation,
        vak:AvidyaDefilesDiscriminativeComprehension .

vak:FaultyPrajna
    a vak:CognitiveDetermination ;
    vak:hasInstance vak:WrongView .

vak:ViewAvidyaAssociation
    a vak:AssociationRelation ;
    vak:hasFactor vak:WrongView, vak:Avidya .

vak:AvidyaDefilesDiscriminativeComprehension
    a vak:DefilementRelation ;
    vak:hasDefilingCondition vak:Avidya ;
    vak:hasDefiledOperation vak:DiscriminativeComprehension .
```
