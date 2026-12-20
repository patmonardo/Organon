# VAK_6.04 — Conventional and Ultimate: What Cognition Survives

## 1. Sanskrit (Devanāgarī)

```sanskrit
यत्र भिन्नेन तद्बुद्धिरन्यापोहे धिया च तत् ।
घटार्थवत्संवृतिसत्परमार्थसदन्यथा ॥ ६.४ ॥
```

## 2. Sanskrit (IAST)

```text
yatra bhinnena tadbuddhir anyāpohe dhiyā ca tat |
ghaṭārthavat saṃvṛtisat paramārthasad anyathā || 6.4 ||
```

**Where to divide the words.** Both local Sanskrit files run *bhinne na*
together. Read भिन्ने न, “when [it is] broken, no …”. The prose
[334|03] separates the two words. The negative is in the verse itself.

**Two readings of the comparison.** The scripts above, the translations
and the chart follow *ghaṭārthavat* in [Pradhan, p. 334](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=177)
and both local files. With the Organon rendering of *artha* as Meaning,
this gives “as with the Meaning ‘pot’.” [Gokhale, p. 93, VI.4](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
prints *ghaṭā’mbuvat*, resolving to *ghaṭa-ambu-vat*, “as with a pot
and water.” The [Bhāṣya](VAK_6.04_bhasya.md#6-the-two-analytic-tests)
gives each example its own operation. The second reading names both in
the verse.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *yatra* | relative adverb | in the case of which |
| *bhinne* | locative singular of *bhinna*, past passive participle of √*bhid* | when [the thing] has been divided |
| *na* | negative particle | negates the arising of that Cognition |
| *tad-buddhiḥ* | feminine nominative singular compound | Cognition of that very thing |
| *anya-apohe* | masculine locative singular of *anya-apoha* | upon exclusion of other [dharmas] |
| *dhiyā* | feminine instrumental singular of *dhī* | by thought, the means of exclusion |
| *ca* | coordinating particle | and likewise, extending the test to the second case |
| *tat* | neuter nominative singular correlative | that which is being classified |
| *ghaṭa-artha-vat* | comparative in *-vat* | as with the Meaning “pot” |
| *saṃvṛti-sat* | neuter nominative singular predicate | conventionally real |
| *paramārtha-sat* | neuter nominative singular predicate | ultimately real |
| *anyathā* | adverb | otherwise, with the opposite result |

```text
# tokens: yatra bhinne na tad-buddhiḥ anya-apohe dhiyā ca tat ghaṭa-artha-vat saṃvṛti-sat paramārtha-sat anyathā
```

## 4. Grammar

**Where is the negation?** In isolation *bhinnena* could be an
instrumental singular. Read it aloud again with the prose expansion
*yasminn avayavaśo bhinne na tadbuddhir bhavati* [334|03].
*Yasmin* and *bhinne* are locatives. *Na* goes with *bhavati*.
The verse leaves the verb to be supplied. The two divisions of the
same letters would give quite different judgments.

**What does *tat* pick out?** Follow the two occurrences across the
first line. In *tad-buddhiḥ* it specifies which Cognition to look for.
In *yatra … tat* the independent pronoun takes up the thing about
which we make the judgment. The shift from feminine *buddhiḥ* to
neuter *tat* matters. It is the pot that we call conventionally real.
It is the arising of pot-Cognition that we test.

| Read in the verse | Supply from the prose | Question |
|---|---|---|
| *yatra bhinne na tad-buddhiḥ [bhavati]* | *kapālaśo bhinne* | When the pot lies in shards, does pot-Cognition arise? |
| *anyāpohe dhiyā ca* | *[na tad-buddhir bhavati]* | When thought sets aside visible Form and the other dharmas, does water-Cognition arise? |
| *tat … saṃvṛti-sat* | *[asti]* | What judgment follows in each case? |
| *paramārtha-sad anyathā* | *tad-buddhir bhavaty eva* | What if that very Cognition still arises? |

**Why can the translation say “or” for *ca*?** The two locatives
*bhinne* and *apohe* supply parallel circumstances. *Dhiyā* is the
instrumental within the second. The prose first completes the judgment
about the pot. It then gives a second judgment, *tac cāpi*, “that too,”
about water. The conjunction joins two applications of the rule. Either
can establish the conventional case on its own.

**Sandhi.** In *tadbuddhir anyāpohe*, restore *tad-buddhiḥ* before
the vowel and separate *anya + apohe*. Likewise *ghaṭa + artha*
gives *ghaṭārtha*. At the close *-sat* appears as *-sad* before
*anyathā*. The two predicates end in *sat*, “real.” The commentary
will ask what makes an assertion about each *satya*, “true.”

The chart shares one predicate of Cognition and one negation across the
two circumstances. *Tested* marks a case with a recorded outcome.
*After(x,o,x)* asks whether the Cognition after operation *o* still
picks out *x*. The positive expansion of *anyathā* follows the two
*api* clauses in the prose and is tested on visible Form.

```nltk-fcfg
% start S
# tokens: yatra bhinne na tad-buddhiḥ anya-apohe dhiyā ca tat ghaṭa-artha-vat saṃvṛti-sat paramārtha-sat anyathā
S[SEM=<((all x.(?loss(x) -> ?conv(x))) & ?example & (all x.(?other(?cog,?a,?b,x) -> ?ult(x))))>] -> REL[FIRST=?a,SECOND=?b,COG=?cog,SEM=?loss] CORR[CASE=nom,NUM=?n,GEN=?g] LIKE[SEM=?example] COMMON[CASE=nom,NUM=?n,GEN=?g,SEM=?conv] ULTIMATE[CASE=nom,NUM=?n,GEN=?g,SEM=?ult] OTHERWISE[SEM=?other]
REL[FIRST=?a,SECOND=?b,COG=?cog,SEM=<\x.((Tested(x,?a) & ?neg(?cog(x,?a))) | (Tested(x,?b) & ?neg(?cog(x,?b))))>] -> WHERE BROKEN[CASE=loc,NUM=sg,FORM=ppp,SEM=?a] NEG[SEM=?neg] COGNITION[CASE=nom,NUM=sg,GEN=f,SEM=?cog] EXCLUSION[CASE=loc,NUM=sg,SEM=?b] THOUGHT[CASE=ins,NUM=sg,GEN=f] AND
WHERE -> 'yatra'
BROKEN[CASE=loc,NUM=sg,FORM=ppp,SEM=<division>] -> 'bhinne'
NEG[SEM=<\P.-P>] -> 'na'
COGNITION[CASE=nom,NUM=sg,GEN=f,SEM=<\x y.After(x,y,x)>] -> 'tad-buddhiḥ'
EXCLUSION[CASE=loc,NUM=sg,SEM=<exclusion>] -> 'anya-apohe'
THOUGHT[CASE=ins,NUM=sg,GEN=f] -> 'dhiyā'
AND -> 'ca'
CORR[CASE=nom,NUM=sg,GEN=n] -> 'tat'
LIKE[SEM=<Example(pot)>] -> 'ghaṭa-artha-vat'
COMMON[CASE=nom,NUM=sg,GEN=n,SEM=<\x.Conventional(x)>] -> 'saṃvṛti-sat'
ULTIMATE[CASE=nom,NUM=sg,GEN=n,SEM=<\x.Ultimate(x)>] -> 'paramārtha-sat'
OTHERWISE[SEM=<\R a b x.(Tested(x,a) & R(x,a) & Tested(x,b) & R(x,b))>] -> 'anyathā'
```

```nltk-dep
'saṃvṛti-sat' -> 'tad-buddhiḥ' | 'tat' | 'ghaṭa-artha-vat' | 'paramārtha-sat'
'tad-buddhiḥ' -> 'yatra' | 'bhinne' | 'na' | 'anya-apohe'
'anya-apohe' -> 'dhiyā' | 'ca'
'paramārtha-sat' -> 'anyathā'
```

## 5. Translation

### Literal Translation

> That of which there is no Cognition when it is divided, and likewise
> when others are excluded by thought, is conventionally real, as with
> the Meaning “pot.” What is otherwise is ultimately real.

### Bhāṣya-informed study translation

> A thing is conventionally real if Cognition of that very thing no
> longer arises when it is divided or when other dharmas are excluded
> in thought. Consider the Meaning “pot.” What is ultimately real is
> otherwise.

## 6. Philosophical Translation

> I can speak truly when I say that there is a pot. Once it is broken,
> I can speak just as truly of the shards. The question is whether
> I can still discern in them the very unity I meant by “pot.”
> In the case of visible Form, analysis still discloses the very
> nature by which I know it as Form.

In this Organon reading, the two judgments require fidelity to the
determination under examination. To substitute Cognition of a shard
for pot-Cognition would change the Meaning halfway through the test.

## 7. Technical Vocabulary

**`Saṃvṛti-satya` — conventional truth**

Truthful discourse under the force of convention. The Bhāṣya explicitly says
that one who says “the pot exists” or “water exists” speaks truth, not
falsehood, because conventional designation is established upon the relevant
dharmas.

**`Saṃvṛti-sat` — conventionally real**

A named and functioning unity whose corresponding cognition does not survive
the decomposition of its basis. This is dependent reality, not sheer
nonexistence.

**`Paramārtha-satya` — ultimate truth**

Truth concerning what exists ultimately. In the Vaibhāṣika analysis presented
here, cognition of the dharma's own nature persists after the relevant
division and cognitive exclusion.

**`Paramārtha-sat` — ultimately real**

The analytically final determination exemplified by `rūpa`, visible Form, and
extended by the Bhāṣya to feeling and other dharmas. The plural examples block
identification with a single all-encompassing substance.

**`Tad-buddhi` — Cognition of that**

The classification test concerns persistence of a determinate cognition. When
the pot is reduced to shards, cognitions of shards and qualities may remain,
but the cognition “pot” does not.

**`Avayavaśo bhinne` — when divided part by part**

The Bhāṣya's expansion of physical division. The pot is broken into shards;
the ultimate example is considered under division atom by atom.

**`Anya-apoha` — removal or exclusion of others**

Here an operation of cognitive analysis: other supporting or associated
dharmas are excluded in thought to test whether cognition of the proposed
object remains. This local use should not be silently equated with every later
Buddhist theory bearing the name `apoha`.

**`Ghaṭārtha` — the Meaning “pot”**

This is the local reading. In *ghaṭa-artha-vat*, *-vat* marks the
comparison. With the alternative *ghaṭa-ambu-vat* the two nouns name
the examples that the prose introduces separately by *tadyathā*,
“for instance.”

**`Ambu` — water**

The Bhāṣya's example for cognitive exclusion. Water-cognition ceases when the
dharmas supporting that configured object are removed in analysis.

**`Rūpa` — visible Form or material Form**

The primary ultimate example. Its own-nature cognition is said to remain after
atomization and after other associated dharmas are excluded. This is a
school-specific Abhidharma determination, not an unqualified cross-Buddhist
definition of ultimate reality.

**`Svabhāva-buddhi` — Cognition of own nature**

The cognition that persists in the ultimate case. The criterion is not mere
survival of a word but continued cognition of the dharma's specific nature.

**`Pūrvācārya` — former teacher**

The prose closes by reporting how former teachers distinguish the truths
according to the way something is apprehended. Their *vā* allows either
supramundane Knowing or the mundane Knowing acquired in its wake. The
final *iti pūrvācāryāḥ* marks the attribution.

## 8. Logical Determination

**What has to be held fixed?** Imagine answering the question about the
broken pot by pointing to a shard. You have shown that something is still
cognized. The repeated *tad* requires more. What the Bhāṣya denies at
[334|04] is specifically *ghaṭa-buddhiḥ*. In the second example the
corresponding word is *ambu-buddhiḥ*. Here the operation is entirely
in thought. No one has to break water into pieces.

| Subject | Operation described | What the prose says about Cognition |
|---|---|---|
| Pot | Divide into shards | *Ghaṭa-buddhiḥ* no longer arises. |
| Water | Exclude visible Form and the other dharmas in thought | *Ambu-buddhiḥ* no longer arises. |
| Visible Form | Divide the Thing atom by atom and mentally exclude taste and the other dharmas | Cognition of the own nature of Form still arises. |
| Feeling and the rest | *Evaṃ … draṣṭavyāḥ*, “to be understood likewise” | The result is extended by analogy. The text gives no physical procedure for dividing a Feeling. |

**How can “there is water” still be true?** Attend to *teṣv eva*,
“upon those very [dharmas]” [334|06–07]. Thought can set aside the
dharmas upon which the conventional designation was established.
That dependence explains both the success of the original assertion
and the loss of water-Cognition under analysis. The Bhāṣya says
*satyam evāhur na mṛṣā*, “they speak truly, without falsehood.”
The truth of the assertion concerns water under the convention.
It makes no claim that water-Cognition survives the exclusion.

**What does *anyathā* reverse?** The answer to the question whether
that Cognition arises. Compare *na bhavati* with *bhavaty eva*. The
Bhāṣya makes the positive case more precise by naming *rūpasya
svabhāva-buddhiḥ*, Cognition of the own nature of Form. There is no
requirement that one mental event last through the operation.

**Why keep the opening debate about origin?** The earlier objection
[333|02–04] takes the sūtra's naming of craving alone as a complete
definition of origin. The reply distinguishes a principal cause from
an exhaustive account. *Yathākramam* [333|14] then distributes two
causal roles. Action accounts for the particular kind of birth.
Craving for existence accounts for renewed arising considered apart
from those differences. The [seed and water comparison](VAK_6.04_bhasya.md#4-movement-of-the-commentary)
makes the two questions concrete.

**How to read the model.** The chart derives the first theory. The
valuation records only the operations described above. An untested
operation cannot count as a loss. If only one operation is recorded
and Cognition still arises, the verse model leaves the classification
open. This is a limit of the model. The shard is an illustrative answer
to the wrong question. *TrueByConvention* concerns the two positive
existence claims in the prose. *ExtendedTo* records the analogy with
Feeling. The final tests of origin have their own predicates. The
former teachers' account remains separately attributed in the
[Bhāṣya](VAK_6.04_bhasya.md#6-the-two-analytic-tests).

```nltk-sem
loss : \x.((Tested(x,division) & -After(x,division,x)) | (Tested(x,exclusion) & -After(x,exclusion,x)))
comparison : Example(pot)
otherwise : \x.(Tested(x,division) & After(x,division,x) & Tested(x,exclusion) & After(x,exclusion,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x.(((Tested(x,division) & -After(x,division,x)) | (Tested(x,exclusion) & -After(x,exclusion,x))) -> Conventional(x))) & Example(pot) & (all x.((Tested(x,division) & After(x,division,x) & Tested(x,exclusion) & After(x,exclusion,x)) -> Ultimate(x))))

# THEORY two_cases
# EXPECT two_cases T
Tested(pot,division) & -After(pot,division,pot) & Conventional(pot)
Tested(water,exclusion) & -After(water,exclusion,water) & Conventional(water)

# THEORY requires_both
# EXPECT requires_both F
all x.(Conventional(x) -> (Tested(x,division) & Tested(x,exclusion)))

# THEORY any_cognition
# EXPECT any_cognition F
(exists y.After(pot,division,y)) -> After(pot,division,pot)

# THEORY own_nature
# EXPECT own_nature T
Tested(form,division) & After(form,division,form) & Tested(form,exclusion) & After(form,exclusion,form) & Ultimate(form)
ExtendedTo(feeling) & Ultimate(feeling)

# THEORY true_speech
# EXPECT true_speech T
TrueByConvention(pot) & TrueByConvention(water) & -Ultimate(pot) & -Ultimate(water)

# THEORY only_ultimate
# EXPECT only_ultimate F
all x.(TrueByConvention(x) -> Ultimate(x))

# THEORY principal
# EXPECT principal T
Principal(craving) & CitedCause(craving) & CitedCause(action) & CitedCause(ignorance)

# THEORY exclusive
# EXPECT exclusive F
all x.(CitedCause(x) -> (x = craving))

# THEORY respective_causes
# EXPECT respective_causes T
Explains(action,specificbirth) & Explains(craving,renewal)
Illustrates(seed,specificbirth) & Illustrates(water,renewal)
```

```nltk-valuation
division => division
exclusion => exclusion
pot => pot
water => water
form => form
feeling => feeling
action => action
craving => craving
ignorance => ignorance
specificbirth => specificbirth
renewal => renewal
seed => seed
Example => {pot}
Tested => {(pot,division), (water,exclusion), (form,division), (form,exclusion)}
After => {(pot,division,shard), (form,division,form), (form,exclusion,form)}
Conventional => {pot, water}
Ultimate => {form, feeling}
ExtendedTo => {feeling}
TrueByConvention => {pot, water}
Principal => {craving}
CitedCause => {action, craving, ignorance}
Explains => {(action,specificbirth), (craving,renewal)}
Illustrates => {(seed,specificbirth), (water,renewal)}
```

## 9. Interpretive Note

**The two truths do not replace the Four Truths.** VAK 6.02 names the fourfold
field of realization; 6.04 now discriminates the mode of reality of what is
spoken and known within that field.

**The origin-truth bridge.** Before this kārikā, the Bhāṣya explains why
craving is named prominently in one sūtra although action, ignorance,
Cognition, and other factors also enter accounts of origin. It distinguishes
action as cause of differentiated rebirth from craving as cause of renewed
coming into being. This discussion belongs to the 6.04 Bhāṣya unit, but its
causal distinctions are not predicates of the two-truth kārikā.

**Convention remains truth.** The strongest anti-nihilist control comes from
the Bhāṣya itself: claims that a pot and water exist are true, not false, under
convention. Analytical non-finality is not non-being.

**The two conventional tests must remain distinct.** Physical breakage is
illustrated by the pot; cognitive exclusion is illustrated by water. Combining
both into a single pot example loses the Bhāṣya's articulation.

**Ultimate reality is analytically disclosed.** It is not an indeterminate
beyond inaccessible to cognition. `Rūpa`, `vedanā`, and other dharmas are the
examples, and the criterion is persistence of own-nature cognition.

**The account is school-specific.** This is the Vaibhāṣika analytic realism
presented in the Kośa context. It should not be projected without qualification
onto Madhyamaka, Yogācāra, Vedānta, or a generic notion of “absolute truth.”

**Organon interpretation.** VAK 6.04 gives a rigorous textual threshold for
our search for paramārthika Meaning. The following is project synthesis, not
source doctrine:

```text
configured meaning
    valid within a functioning relational whole
    yet lost when that configuration is decomposed

paramārthika determination
    not a grander verbal unity
    but what remains determinately cognizable through analysis
```

The Ideal Copula cannot merely declare a conventional whole ultimate. It must
preserve conventional truth while exposing which determinations depend upon
composition and which survive disciplined discrimination. Yet 6.04 does not
itself equate paramārtha with Path. Rather, it supplies the truth-test that the
Path of Knowing must enact. The Path remains the practical mediation; the
ultimate is what adequate discrimination discloses.

## 10. OWL++ Seed

```text
Class: Truth
Class: ConventionalTruth
    SubClassOf: Truth
Class: UltimateTruth
    SubClassOf: Truth
Class: Real
Class: ConventionalReal
    SubClassOf: Real
Class: UltimateReal
    SubClassOf: Real
Class: CompositeConfiguration
Class: Dharma
Class: Cognition
Class: OwnNatureCognition
    SubClassOf: Cognition
Class: DecompositionOperation
Class: PhysicalDivision
    SubClassOf: DecompositionOperation
Class: CognitiveExclusion
    SubClassOf: DecompositionOperation

ObjectProperty: testsObject
    Domain: DecompositionOperation
    Range: Real

ObjectProperty: hasCognitionBefore
    Domain: DecompositionOperation
    Range: Cognition

ObjectProperty: hasCognitionAfter
    Domain: DecompositionOperation
    Range: Cognition

ObjectProperty: designatedOnBasisOf
    Domain: ConventionalReal
    Range: Dharma

ObjectProperty: apprehendedBy
    Domain: Real
    Range: Cognition

Rule: PhysicalDivision(?operation)
      AND testsObject(?operation, ?object)
      AND cognitionOfObjectCeases(?operation, ?object)
    -> ConventionalReal(?object)

Rule: CognitiveExclusion(?operation)
      AND testsObject(?operation, ?object)
      AND cognitionOfObjectCeases(?operation, ?object)
    -> ConventionalReal(?object)

Rule: DecompositionOperation(?operation)
      AND testsObject(?operation, ?object)
      AND ownNatureCognitionPersists(?operation, ?object)
    -> UltimateReal(?object)

Assertion: Pot instanceOf ConventionalReal
Assertion: Water instanceOf ConventionalReal
Assertion: Rupa instanceOf UltimateReal
Assertion: Vedana instanceOf UltimateReal

Constraint: ConventionalReal
    doesNotEntail False
    doesNotEntail Nonexistent

View: TwoTruthAnalyticTest
    Preserves: ObjectIdentity, ConfigurationBasis, DecompositionType,
               CognitionBefore, CognitionAfter, RealityStatus,
               Attribution, SourceProvenance
```

This provisional design records individual operations. Its last rule
generalizes from a single persistence result. The executable reading in
§8 checks both results in the example of visible Form. The former
teachers’ account belongs to the closing prose.
