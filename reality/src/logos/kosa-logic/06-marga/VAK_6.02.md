# VAK_6.02 — Four Truths; Order of Realization

## 1. Sanskrit (Devanāgarī)

```sanskrit
सत्यान्युक्तानि चत्वारि दुःखं समुदयस्तथा ।
निरोधमार्ग इत्येषां यथाभिसमयं क्रमः ॥ ६.२ ॥
```

## 2. Sanskrit (IAST)

```text
satyāny uktāni catvāri duḥkhaṃ samudayas tathā |
nirodho mārga ity eṣāṃ yathābhisamayaṃ kramaḥ || 6.2 ||
```

**Reading the two scripts.** The Devanāgarī preserves *nirodhamārga*
as in both the separate kārikā (`vakobhau.txt`) and the [running
Bhāṣya](VAK_6.02_bhasya.md#2-continuous-sanskrit) [327|17]. The IAST
above gives the study's reading *nirodho mārga* (निरोधो मार्ग). This is
an editorial restoration. The prose asks separately about cessation and
Path [328|07–08] and later takes them together in the dual
*nirodha-mārgayoḥ* [328|16]. That establishes the two referents while
leaving the transmitted wording visible.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `satyāni` | nominative plural neuter of `satya` | truths |
| `uktāni` | nominative plural neuter past passive participle of `√vac` | have been stated |
| `catvāri` | nominative plural neuter | four |
| `duḥkham` | nominative singular neuter | suffering; the afflicted appropriated Bases as result |
| `samudayaḥ` | nominative singular masculine | arising or origin; the afflicted complex as cause |
| `tathā` | indeclinable adverb | likewise, as previously stated |
| `nirodhaḥ` | nominative singular masculine | cessation |
| `mārgaḥ` | nominative singular masculine | Path |
| `iti` | quotative particle | thus; closes the enumeration |
| `eṣām` | genitive plural neuter of `idam` | of these truths |
| `yathā-abhisamayam` | adverbial compound | according to direct realization |
| `kramaḥ` | nominative singular masculine | order, sequence |

```text
# tokens: satyāni uktāni catvāri duḥkham samudayaḥ tathā nirodhaḥ mārgaḥ iti eṣām yathā-abhisamayam kramaḥ
```

## 4. Grammar

**What is the object of Seeing?** The Bhāṣya detaches *satya-darśanāt*
from the compound in [6.01](VAK_6.01.md#4-grammar) and asks *kāni imāni
satyāni kati ca*, “Which are these truths, and how many?” The verse
answers *kati* first. Restore *satyāny uktāni* to *satyāni uktāni*.
The final *i* becomes *y* before *u*. The noun, participle and numeral
*catvāri* agree in the neuter plural. *Uktāni*, “already stated,” sends
us back to Dhātu.

**What stays the same?** Read the citations in the order in which the
Bhāṣya gives them [327|13–15].

| Earlier passage | Words recalled | Truth named here |
|---|---|---|
| [1.05](../01-dhatu/VAK_1.05.md#2-sanskrit-iast) | *anāsravā mārgasatyam* | Path |
| [1.06](../01-dhatu/VAK_1.06.md#2-sanskrit-iast) | *pratisaṃkhyānirodho yo visaṃyogaḥ* | Cessation |
| [1.08](../01-dhatu/VAK_1.08.md#2-sanskrit-iast) | *duḥkhaṃ samudayo lokaḥ* | Suffering and origin |

Is that their sequence here? The Bhāṣya answers *na*. Its gloss on
*tathā* points back to *svabhāva*. Each truth retains the nature
previously stated, even as the Path moves from first place to last.

**Where does the list end?** Four singular nominatives answer *kāni*.
In *duḥkhaṃ samudayas tathā* restore *duḥkham* and *samudayaḥ*. In
the study reading, *nirodhaḥ* gives *nirodho* before *m*, while
*mārgaḥ* loses its visarga before *iti*. Resolve *ity eṣāṃ* as
*iti eṣām*. The *iti* closes the enumeration. The genitive *eṣām*
reaches back over all four to *satyāni*.

**What governs their order?** Supply *asti* with the singular *kramaḥ*.
The vowels *ā + a* coalesce in *yathā + abhisamayam*. The resulting
adverb gives the measure of that order, “in accordance with direct
realization.” Its final *-m* appears as *-ṃ* before *kramaḥ*.
Compare two uses of *yathā* in the commentary.
At [327|18] the comparison concerns what was said earlier. At [328|10–11]
*yathā … tathā* compares how one examines the truths with how one
subsequently realizes them.

The grammar passes the four-member enumeration from *satyāni* to *eṣām*.
Each name stands in the nominative singular with its own gender. Case
alone would equally permit *samudayaḥ* to come first. We can test that
reading against the principle expressed by *yathābhisamayam*.

```nltk-fcfg
% start S
# tokens: satyāni uktāni catvāri duḥkham samudayaḥ tathā nirodhaḥ mārgaḥ iti eṣām yathā-abhisamayam kramaḥ
S[SEM=<(?recall & ?list(?group) & ?order(?group))>] -> RECALL[NUM=?n,GEN=?g,REF=?group,COUNT=?k,SEM=?recall] LIST[COUNT=?k,SEM=?list] ORDER[NUM=?n,GEN=?g,SEM=?order]
RECALL[NUM=?n,GEN=?g,REF=?group,COUNT=?k,SEM=<(?said(?group) & Count(?group,?k))>] -> TRUTHS[CASE=nom,NUM=?n,GEN=?g,SEM=?group] SAID[CASE=nom,NUM=?n,GEN=?g,FORM=ppp,SEM=?said] NUMBER[CASE=nom,NUM=?n,GEN=?g,SEM=?k]
LIST[COUNT=<four>,SEM=<\s.(Next(s,?a,?b) & Next(s,?b,?c) & Next(s,?c,?d))>] -> NAME[CASE=nom,NUM=sg,SEM=?a] NAME[CASE=nom,NUM=sg,SEM=?b] LIKEWISE NAME[CASE=nom,NUM=sg,SEM=?c] NAME[CASE=nom,NUM=sg,SEM=?d] END
ORDER[NUM=?n,GEN=?g,SEM=<\s.all x y.(Next(s,x,y) <-> Next(?norm,x,y))>] -> THESE[CASE=gen,NUM=?n,GEN=?g] ACCORDING[FORM=adv,SEM=?norm] SEQUENCE[CASE=nom,NUM=sg,GEN=m]
TRUTHS[CASE=nom,NUM=pl,GEN=n,SEM=<truths>] -> 'satyāni'
SAID[CASE=nom,NUM=pl,GEN=n,FORM=ppp,SEM=<\s.Stated(s)>] -> 'uktāni'
NUMBER[CASE=nom,NUM=pl,GEN=n,SEM=<four>] -> 'catvāri'
NAME[CASE=nom,NUM=sg,GEN=n,SEM=<suffering>] -> 'duḥkham'
NAME[CASE=nom,NUM=sg,GEN=m,SEM=<origin>] -> 'samudayaḥ'
LIKEWISE -> 'tathā'
NAME[CASE=nom,NUM=sg,GEN=m,SEM=<cessation>] -> 'nirodhaḥ'
NAME[CASE=nom,NUM=sg,GEN=m,SEM=<path>] -> 'mārgaḥ'
END -> 'iti'
THESE[CASE=gen,NUM=pl,GEN=n] -> 'eṣām'
ACCORDING[FORM=adv,SEM=<realization>] -> 'yathā-abhisamayam'
SEQUENCE[CASE=nom,NUM=sg,GEN=m] -> 'kramaḥ'
```

```nltk-dep
'uktāni' -> 'satyāni' | 'catvāri' | 'duḥkham' | 'kramaḥ'
'duḥkham' -> 'samudayaḥ' | 'tathā' | 'nirodhaḥ' | 'mārgaḥ' | 'iti'
'kramaḥ' -> 'eṣām' | 'yathā-abhisamayam'
```

## 5. Translation

### Literal Translation

> Four truths have been stated: suffering, origin, cessation, and Path. The
> order of these accords with direct realization.

### Bhāṣya-informed study translation

> The four truths have been taught: suffering, its origin, cessation, and the
> Path. Their order follows direct realization: suffering, its origin,
> cessation, and then the Path.

## 6. Philosophical Translation

> Truth becomes the content of a liberating Path in an order distinct from the
> causal production of the world. The practitioner begins with the actuality
> of bondage, penetrates its generating ground, determines cessation, and then
> determines the effective mediation of cessation. This is neither arbitrary
> enumeration nor detached knowledge: it is the sequence in which reality must
> be rightly realized for knowing to become oriented toward release.

The Bhāṣya preserves both sides of this determination:

```text
truth
    is not made true by the practitioner

abhisamaya-order
    determines how the practitioner becomes adequate to truth
```

## 7. Technical Vocabulary

**`Satya` — truth**

Here truth is not merely a proposition. Each truth is a real determination
that can be examined and directly realized. The Bhāṣya says that the four are
true for noble and non-noble beings alike because they are non-inverted; the
difference lies in whether they are seen according to reality.

**`Duḥkha-satya` — truth of suffering**

The appropriated Bases insofar as they are result. It comes first because
the practitioner initially examines that in which one is situated, by which
one is afflicted, and from which one seeks release.

**`Samudaya-satya` — truth of origin**

The causal determination of the afflicted conditioned complex. The Bhāṣya
holds that suffering and origin differ by designation rather than as two
distinct real entities: the same complex is determined as result and as cause.

**`Nirodha-satya` — truth of cessation**

The cessation sought after the cause of suffering has been determined. The
Bhāṣya treats cessation and Path as really distinct determinations, so
cessation must not be reduced to the activity that realizes it.

**`Mārga-satya` — truth of the Path**

The effective way to cessation. It is fourth in the order of realization, not
because it is an afterthought, but because a path can be adequately sought only
after the condition, its cause, and its cessation have been discriminated.

**`Krama` — order**

The relevant order is neither arbitrary textual arrangement nor causal order.
The Bhāṣya distinguishes teachings arranged in ways favorable to arising,
formulation, or direct realization. The Four Truths follow the third principle.

**`Abhisamaya` — direct realization**

Glossed by the Bhāṣya as `abhisaṃbodha`. Its full local determination is:

```text
samyak-bodha
    right knowing

tattvena
    according to reality

nirvāṇābhimukha
    oriented toward nirvāṇa
```

Its uncontaminated status depends not on immediacy alone but on truth,
orientation, and liberating direction together.

**`Abhisaṃbodha` — full awakening-knowing**

The Bhāṣya's explicit gloss on `abhisamaya`. It names right knowing of the
truths according to reality and oriented toward nirvāṇa; the gloss must not
be treated as a fifth truth or as a synonym for preparatory examination.

**`Vyavacāraṇā-avasthā` — stage of examination**

The preparatory discrimination of the truths. The Bhāṣya says examination
proceeds in the same sequence as their later direct realization.

**`Pūrvavedha` — prior penetration or preparatory orientation**

The earlier examination establishes the direction subsequently followed by
direct realization. Abhisamaya is therefore not an isolated flash without a
prepared trajectory.

**`Ārya-satya` — Noble Truth**

The truths do not become false for non-noble beings. Noble ones see their
non-inverted determination as it is; others apprehend them through inversion.
The title concerns adequacy of seeing, not a knower-relative truth.

**`Phala-hetu-bhāva` — result-and-cause relation**

The Bhāṣya determines appropriated Bases as suffering when result and
as origin when cause. This is a difference of designation, `nāmato`, rather
than two distinct entities, `dravyataḥ`; cessation and Path differ in reality
as well.

## 8. Logical Determination

**If the origin comes first, why teach suffering first?** The Bhāṣya
lets the rival principle determine the opening pair. *Itarathā*, “otherwise,”
introduces the consequence. One would teach the cause first (*pūrvaṃ
hetunirdeśaḥ*) and the result afterwards (*paścāt phalanirdeśaḥ*).
That would answer a question about how suffering arises. The question
here is how one comes to see the truths.

The clue is the single *tad eva*, “that very thing,” answering three
relative expressions in [328|06–07]. Each approaches suffering through
a different relation.

| Expression | Question answered |
|---|---|
| *yatra* (locative adverb) | Where is one caught? |
| *yena* (instrumental) | By what is one afflicted? |
| *yataḥ* (ablatival adverb) | From what does one seek release? |

All three point to what is examined first, *duḥkha-satyaṃ parīkṣyate*.
Restore the repeated *ko ’sya* to *kaḥ asya*. What is its cause? What is its cessation? What is the Path to that cessation?
The medical comparison makes the last step particularly clear. One can
ask what would count as recovery before one knows the remedy.

**Which order determines which?** The Bhāṣya says that what is realized
earlier is taught earlier [328|01]. It then asks why realization itself
has this order. Its answer is *pūrvavedhāt*, “because of prior
penetration” [328|11–12]. Examination has already traced the course
that realization follows. The order runs from examination into realization,
and from realization into the exposition of the truths.

This explains why the same sequence can belong to two distinct acts.
In the first one examines. In the second one knows rightly, *tattvena*,
according to reality, and *nirvāṇābhimukhaḥ*, facing Nirvāṇa. The
Bhāṣya calls this *abhisaṃbodha*. Its closing question about *ārya-satya*
preserves the distinction. The truths hold for everyone (*sarveṣām*).
Who sees them as they are is a further question.

**What does “four” count?** Read *phala-bhūtāḥ* and *hetu-bhūtāḥ* with
the same subject, *upādāna-skandhāḥ*. The appropriated Bases as result
are suffering. As cause they are origin. In *tayoḥ … nāmato bhedo na
dravyataḥ*, the dual refers to these two designations. The next dual,
*nirodha-mārgayoḥ*, changes the judgment with *tu dravyato ’pi*.
Cessation and Path differ in reality as well.

In the model, *Next* records immediate succession in a specified list.
*truths* is the list taught here. *realization* and *examination* supply
independent sequences for comparison. *CauseOf* tests the Bhāṣya's
counterproposal on the first pair alone. *Designates* lets two entries
in the list refer to the same Bases under different roles. The chart
derives the verse. The remaining tests concern the commentary.

Try exchanging *duḥkham* and *samudayaḥ*. In the [permutation
test](../tests/test_marga_nltk.py) each proposed list supplies its own
three successive pairs. The order of realization stays fixed. All 24
lists parse with the restored words. Only one preserves all three
transitions of direct realization.

```nltk-sem
recall : (Stated(truths) & Count(truths,four))
list : (Next(truths,suffering,origin) & Next(truths,origin,cessation) & Next(truths,cessation,path))
order : all x y.(Next(truths,x,y) <-> Next(realization,x,y))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Stated(truths) & Count(truths,four)) & (Next(truths,suffering,origin) & Next(truths,origin,cessation) & Next(truths,cessation,path)) & all x y.(Next(truths,x,y) <-> Next(realization,x,y)))

# THEORY prior_examination
# EXPECT prior_examination T
Prepares(examination,realization) & -(examination = realization)
all x y.(Next(examination,x,y) <-> Next(realization,x,y))

# THEORY cause_and_result
# EXPECT cause_and_result T
CauseOf(origin,suffering) & Next(realization,suffering,origin)

# THEORY cause_first
# EXPECT cause_first F
all x y.(CauseOf(x,y) -> Next(truths,x,y))

# THEORY two_roles
# EXPECT two_roles T
Designates(suffering,bases) & Role(suffering,result) & Designates(origin,bases) & Role(origin,cause)

# THEORY cessation_and_path
# EXPECT cessation_and_path T
exists x y.(Designates(cessation,x) & Designates(path,y) & -(x = y))
-exists x.(Designates(cessation,x) & Designates(path,x))

# THEORY four_separate_realities
# EXPECT four_separate_realities F
all x y z.((Designates(x,z) & Designates(y,z)) -> (x = y))
```

```nltk-valuation
truths => truths
four => four
suffering => suffering
origin => origin
cessation => cessation
path => path
realization => realization
examination => examination
bases => bases
result => result
cause => cause
Stated => {truths}
Count => {(truths,four)}
Next => {(truths,suffering,origin), (truths,origin,cessation), (truths,cessation,path), (realization,suffering,origin), (realization,origin,cessation), (realization,cessation,path), (examination,suffering,origin), (examination,origin,cessation), (examination,cessation,path)}
Prepares => {(examination,realization)}
CauseOf => {(origin,suffering)}
Designates => {(suffering,bases), (origin,bases), (cessation,disconnection), (path,way)}
Role => {(suffering,result), (origin,cause)}
```

## 9. Interpretive Note

**The order is practical without being subjective.** The truths retain their
objective determination. Their sequence is governed by the transformation
required for a practitioner to see them adequately.

**Result precedes cause in the Path.** Causation runs from origin to suffering,
but inquiry begins from suffering and regresses to its origin. The Path does
not first reconstruct the world from a remote first cause; it begins from the
afflicted actuality requiring release.

**Examination prepares realization.** `Vyavacāraṇā` and `abhisamaya` must not
be collapsed, yet the former gives the latter its trajectory through
`pūrvavedha`. Preparatory discrimination is neither direct realization itself
nor external to its genesis.

**Truth and adequate seeing remain distinct.** The Four Truths are not true
only for the noble. The noble person is one whose seeing has become adequate
to their actual determination.

**Path is distinct from cessation.** The Path mediates release but is not
identical with cessation. The Bhāṣya expressly treats `nirodha` and `mārga` as
really distinct, a boundary that any later synthesis must preserve.

**Organon interpretation.** VAK 6.02 supplies a textual basis for Path as the
order of Practical Meaning. This is a project-level determination, not
Vasubandhu's own terminology:

```text
Truth
    what is non-inverted

Abhisamaya-order
    how the practitioner becomes adequate to Truth

Mārga
    the effective mediation by which realization is oriented toward release
```

On this reading, Meaning is not an additional fifth truth placed between truth
and knowledge. It is the relational and transformative order in which the
truths become Path-capacity. The textual controls are `yathābhisamayam`, the
diagnostic sequence, and the Bhāṣya's definition of realization as right
knowing according to reality and oriented toward nirvāṇa.

The Logical Determination above records the source's first-order relations.
A later higher-order account can ask how Relative Essence Reflection orders
the examination of the four truths and how Absolute Essence Reflection
determines their unity for the Yoga of the Agent. Those are further Organon
questions, not additional assertions of this kārikā.

## 10. OWL++ Seed

```text
Class: Satya
Class: DuhkhaSatya
    SubClassOf: Satya
Class: SamudayaSatya
    SubClassOf: Satya
Class: NirodhaSatya
    SubClassOf: Satya
Class: MargaSatya
    SubClassOf: Satya
Class: Abhisamaya
Class: Examination
Class: TeachingOrder
Class: AbhisamayaOrder
    SubClassOf: TeachingOrder

ObjectProperty: directlyRealizes
    Domain: Abhisamaya
    Range: Satya

ObjectProperty: hasRealizationPredecessor
    Domain: Satya
    Range: Satya

ObjectProperty: hasCausalGround
    Domain: DuhkhaSatya
    Range: SamudayaSatya

ObjectProperty: isCessationOf
    Domain: NirodhaSatya
    Range: ConditionedAfflictedComplex

ObjectProperty: isPathTo
    Domain: MargaSatya
    Range: NirodhaSatya

ObjectProperty: preparesTrajectoryOf
    Domain: Examination
    Range: Abhisamaya

Assertion: SamudayaSatya causallyPrecedes DuhkhaSatya
Assertion: DuhkhaSatya hasRealizationPosition 1
Assertion: SamudayaSatya hasRealizationPosition 2
Assertion: NirodhaSatya hasRealizationPosition 3
Assertion: MargaSatya hasRealizationPosition 4

Constraint: Abhisamaya
    requires RightKnowing,
             AccordingToReality,
             OrientationTowardNirvana

View: FourTruthPathOrder
    Preserves: TruthIdentity, CausalRole, RealizationPosition,
               ExaminationStage, DirectRealizationStage,
               NirvanaOrientation, SourceProvenance
```

The seed keeps causal order, realization order, truth identity, and Path
efficacy separate. It records the sequence through which the Four Truths become
the ordered field of direct realization.
