# VAK_5.42 — Envy, Avarice, and a Counterexample

## 1. Sanskrit (Devanāgarī)

```sanskrit
एकान्ताकुशलं यस्मात् स्वतन्त्रं चोभयं यतः ।
ईर्ष्यामात्सर्यमेषूक्तं पृथक् संयोजनद्वयम् ॥ ५.४२ ॥
```

## 2. Sanskrit (IAST)

```text
ekāntākuśalaṃ yasmāt svatantraṃ cobhayaṃ yataḥ |
īrṣyā-mātsaryam eṣūktaṃ pṛthak saṃyojana-dvayam || 5.42 ||
```

VAK 5.42 asks why envy and avarice, unlike the other paryavasthānas, are each
counted independently among the nine fetters introduced in VAK 5.41. It offers
two differentiating marks, which the Bhāṣya immediately tests against competing
enumerations.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ekānta-akuśalam` | nominative singular neuter predicate | exclusively or invariably unwholesome |
| `yasmāt` | ablative singular relative pronoun used causally | because, since |
| `sva-tantram` | nominative singular neuter predicate | independent; the local mode is not specified |
| `ca` | conjunction | and |
| `ubhayam` | nominative singular neuter collective | both, the pair together |
| `yataḥ` | relative adverb used causally | because, since |
| `īrṣyā-mātsaryam` | nominative singular neuter coordinative compound | envy and avarice |
| `eṣu` | locative plural pronoun | among these [fetters] |
| `uktam` | nominative singular neuter past passive participle | stated or taught |
| `pṛthak` | indeclinable adverb | separately, each apart |
| `saṃyojana-dvayam` | nominative singular neuter | a pair of fetters, two fetters |

The working Bhāṣya witness transmits `īṣryā` in both its question and verse,
while the paired Kārikā study prints `īrṣyā`. The difference remains a
witness-level issue and is not silently resolved.

```text
# tokens: ekānta-akuśalam yasmāt sva-tantram ca ubhayam yataḥ īrṣyā-mātsaryam eṣu uktam pṛthak saṃyojana-dvayam
```

## 4. Grammar

**How many does the singular name?** Resolve *cobhayam* into *ca ubhayam*.
The two causal expressions *yasmāt* and *yataḥ* give two predicates of the
same collective subject. Each member has both marks.

In *eṣūktam* hear *eṣu uktam*. The neuter singular *uktam* agrees with the
collective *īrṣyā-mātsaryam*. Read *pṛthak* with *saṃyojana-dvayam*. We
count a pair of distinct fetters. In 5.41 two views made just one.

```nltk-fcfg
% start S
# tokens: ekānta-akuśalam yasmāt sva-tantram ca ubhayam yataḥ īrṣyā-mātsaryam eṣu uktam pṛthak saṃyojana-dvayam
S[SEM=<(?s0 & ?s1)>] -> MARKS[SEM=?s0] COUNT[SEM=?s1]
MARKS[SEM=<(InvariablyUnwholesome(?pair) & Independent(?pair))>] -> UNWHOLESOME[CASE=nom,NUM=sg,GEN=n] BECAUSE INDEPENDENT[CASE=nom,NUM=sg,GEN=n] AND BOTH[CASE=nom,NUM=sg,GEN=n,SEM=?pair] SINCE
COUNT[SEM=<CountsAs(?pair,?two)>] -> PAIR[CASE=nom,NUM=sg,GEN=n,SEM=?pair] AMONG[CASE=loc,NUM=pl] STATED[CASE=nom,NUM=sg,GEN=n] SEPARATELY FETTERPAIR[CASE=nom,NUM=sg,GEN=n,SEM=?two]
UNWHOLESOME[CASE=nom,NUM=sg,GEN=n] -> 'ekānta-akuśalam'
BECAUSE -> 'yasmāt'
INDEPENDENT[CASE=nom,NUM=sg,GEN=n] -> 'sva-tantram'
AND -> 'ca'
BOTH[CASE=nom,NUM=sg,GEN=n,SEM=<pair>] -> 'ubhayam'
SINCE -> 'yataḥ'
PAIR[CASE=nom,NUM=sg,GEN=n,SEM=<pair>] -> 'īrṣyā-mātsaryam'
AMONG[CASE=loc,NUM=pl] -> 'eṣu'
STATED[CASE=nom,NUM=sg,GEN=n] -> 'uktam'
SEPARATELY -> 'pṛthak'
FETTERPAIR[CASE=nom,NUM=sg,GEN=n,SEM=<two>] -> 'saṃyojana-dvayam'
```

```nltk-dep
'uktam' -> 'ekānta-akuśalam' | 'īrṣyā-mātsaryam' | 'eṣu' | 'pṛthak' | 'saṃyojana-dvayam'
'ekānta-akuśalam' -> 'yasmāt' | 'sva-tantram' | 'ca' | 'ubhayam' | 'yataḥ'
```

## 5. Translation

### Literal Translation

> Because both are exclusively unwholesome and because each is independent,
> envy and avarice are taught separately among these as two fetters.

### Bhāṣya-informed study translation

> Envy and avarice each count as a fetter because both are invariably
> unwholesome and both are independent.

## 6. Philosophical Translation

> A class distinction is not justified merely because its stated predicates
> are true of the selected members. The predicates must distinguish those
> members within the complete relevant field. Exclusive unwholesomeness and
> independence isolate envy and avarice under an eight-member field; when the
> field expands to ten, the same conjunction also includes anger and
> concealment. The proposed ground then loses the power to generate the
> intended boundary. Anger and concealment also meet the proposed marks; what
> fails is the sufficiency of a reason for granting only two of them exclusive
> classificatory privilege.

The Bhāṣya thus preserves the kārikā's proposed rationale while also preserving
the counterexample that limits it.

## 7. Technical Vocabulary

**`Ekāntākuśala` — exclusively unwholesome**

Unwholesome without qualification in the relevant classification. It is the
first proposed mark distinguishing envy and avarice from other
paryavasthānas.

**`Svatantra` — independent**

Independence is the second proposed mark. In what respect does a
factor count as independent? Compare [5.52](VAK_5.52_bhasya.md#4-argument-and-doctrinal-determination),
where the account turns on the strength of association.

**`Īrṣyā` — envy**

One of the paryavasthānas and one of the nine separately named fetters. Its
precise psychological definition is not supplied in this Bhāṣya passage; the
present question concerns why it receives independent fetter-status.

**`Mātsarya` — avarice or stinginess**

The second paryavasthāna separately counted as a fetter. As with envy, the
local argument concerns classification rather than a complete phenomenology.

**`Paryavasthāna` — enveloping or dominating manifestation**

The comparison domain within which the proposed marks are tested. The Bhāṣya
compares people who count eight with people who count ten such factors; it
does not identify their schools here.

**`Krodha` — anger**

One of the two additional factors in the tenfold enumeration. Because it too
is exclusively unwholesome and independent, it functions as a counterexample
to the proposed exclusive distinction.

**`Mrakṣa` — concealment**

It supplies the second counterexample under the tenfold enumeration. This
unit does not define its psychological character.

**`Parihāra` — reply or resolution**

A proposed answer to an objection. The critics' statement `na bhavaty ayaṃ
parihāraḥ` judges that the two stated marks do not constitute an adequate
resolution.

**`Apare` — others**

The attribution of the closing criticism. The objection should not be
silently presented either as the kārikā itself or as an unqualified statement
of Vasubandhu's final position.

## 8. Logical Determination

**Try the reason twice.** In the list of eight at 5.47, select the factors
that are both invariably unwholesome and independent. Envy and avarice pass.
Add the two factors of 5.48 without changing the test. Anger and concealment
pass as well.

The objection leaves both predicates true of envy and avarice. What fails
under the count of ten is the inference from possessing both marks to being
singled out as a fetter. The formulas compare candidates with the two
actually named.

```nltk-sem
marks : (InvariablyUnwholesome(pair) & Independent(pair))
count : CountsAs(pair,two)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((InvariablyUnwholesome(pair) & Independent(pair)) & CountsAs(pair,two))

# THEORY eight_members
# EXPECT eight_members T
all x.(Candidate(eight,x) <-> Named(x))

# THEORY ten_members
# EXPECT ten_members F
all x.(Candidate(ten,x) -> Named(x))
```

```nltk-valuation
eight => eight
pair => pair
ten => ten
two => two
InvariablyUnwholesome => {pair}
Independent => {pair}
CountsAs => {(pair,two)}
Candidate => {(eight,envy), (eight,avarice), (ten,envy), (ten,avarice), (ten,anger), (ten,concealment)}
Named => {envy, avarice}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya frames VAK 5.42 as an answer to a precise
question: why are two paryavasthānas, envy and avarice, counted separately as
fetters while the others are not? The answer proposes exclusive
unwholesomeness and independence as jointly distinguishing marks.

**The counterexample.** The proposed marks succeed for an enumeration of
eight paryavasthānas. For one recognizing ten, anger
and concealment share both marks. The reported critics therefore conclude:

```text
the predicates remain true
    but
the predicates no longer uniquely select the intended pair
```

This is not a decorative scholastic reservation. It tests the explanatory
reason against a differently constituted field and exposes its failure of
sufficiency.

**Correction of an earlier tendency.** The local source does not ground
the separation in a developed opposition between envy's attitude toward
another's good and avarice's withholding of one's own good. Such an analysis
may be pursued elsewhere if textually supported, but it cannot replace the two
marks actually stated here or the Bhāṣya's immediate objection.

**Organon interpretation.** Every classification rationale must retain its
evaluation domain:

```text
ClassificationRationale
    hasCriteria
    hasComparisonDomain
    hasIntendedExtension
    hasCounterexampleStatus
```

The rule is not validated merely by fitting its positive examples. It must be
tested against every relevant member of the declared domain. This is an
Organon formalization of the Bhāṣya's actual dialectical test, not a doctrine
back-projected into the kārikā.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Fetter
Class: Paryavasthana
    SubClassOf: AfflictiveFactor
Class: Envy
    SubClassOf: Paryavasthana
Class: Avarice
    SubClassOf: Paryavasthana
Class: Anger
    SubClassOf: Paryavasthana
Class: Concealment
    SubClassOf: Paryavasthana
Class: ClassificationRationale
Class: ComparisonDomain
Class: Counterexample

ObjectProperty: qualifiesAs
    Domain: AfflictiveFactor
    Range: Fetter

ObjectProperty: evaluatedAgainst
    Domain: ClassificationRationale
    Range: ComparisonDomain

ObjectProperty: hasCounterexample
    Domain: ClassificationRationale
    Range: Counterexample

DataProperty: isExclusivelyUnwholesome
    Domain: AfflictiveFactor
    Range: Boolean

DataProperty: hasIndependentStatus
    Domain: AfflictiveFactor
    Range: Boolean

RuleProposal: Paryavasthana(?x)
    AND isExclusivelyUnwholesome(?x, true)
    AND hasIndependentStatus(?x, true)
    -> qualifiesAs(?x, SeparateFetter)

Audit: RuleProposal distinguishes Envy and Avarice in EightMemberDomain.
Audit: RuleProposal fails to distinguish them in TenMemberDomain.

Fact: Extension(EightMemberDomain, ProposedCriteria,
                {Envy, Avarice})

Fact: Extension(TenMemberDomain, ProposedCriteria,
                {Envy, Avarice, Anger, Concealment})

Constraint: ValidExclusiveRationale(?r)
    requires Extension(?domain, CriteriaOf(?r), IntendedExtensionOf(?r))

View: FetterRationaleAudit
    Preserves: Criteria, ComparisonDomain, IntendedExtension,
               ActualExtension, Counterexamples, Attribution
```

This is a project-level sketch, not executable OWL. It records the proposed
rule and the domain-dependent objection while preserving the Bhāṣya's
attribution of that objection to “others.”
