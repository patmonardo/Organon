# VAK_6.06 — The Two Withdrawals, Discontent and Great Desire

## 1. Sanskrit (Devanāgarī)

```sanskrit
व्यपकर्षद्वयवतो नासन्तुष्टमहेच्छयोः ।
लब्धे भूयःस्पृहातुष्टिरलब्धेच्छा महेच्छता ॥ ६.६ ॥
```

## 2. Sanskrit (IAST)

```text
vyapakarṣa-dvayavato nāsantuṣṭa-mahecchayoḥ |
labdhe bhūyaḥ spṛhātuṣṭir alabdhecchā mahecchatā || 6.6 ||
```

[6.05](VAK_6.05.md#4-grammar) ended with a practitioner undertaking
cultivation. The [Bhāṣya](VAK_6.06_bhasya.md#3-continuous-translation)
now asks how cultivation succeeds for that very person. Listen for a
change of question between the two genitives of the first line.

**Textual note.** The running verse [335|14] ends in *mahecchātā*.
The separate kārikā, the closing definition [335|18] and the printed
texts of [Pradhan, p. 335](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=177)
and [Gokhale, p. 93, VI.6](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
support *mahecchatā*. The IAST spaces *bhūyaḥ spṛhā* with Gokhale
and uses the simple *e* of *alabdhecchā*. Where the separate
text reads *-vataḥ nāsaṃtuṣṭa-*, the study gives continuous
sandhi *-vato nāsantuṣṭa-* and writes the nasal before *t* as *n*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *vyapakarṣa-dvaya-vataḥ* | masculine genitive singular of a possessive in *-vant* | for one who has the pair of withdrawals |
| *na* | negative particle | denies ease of withdrawal to each of the following two |
| *asantuṣṭa-mahecchayoḥ* | masculine genitive dual, coordinative compound | for the discontented person and the person of great desire |
| *labdhe* | neuter locative singular of *labdha*, past participle of √*labh* | with regard to what has been obtained |
| *bhūyaḥ* | comparative adverb | more |
| *spṛhā* | feminine nominative singular | longing |
| *atuṣṭiḥ* | feminine nominative singular | discontent |
| *alabdha-icchā* | feminine nominative singular compound | desire for what has yet to be obtained |
| *mahecchatā* | feminine nominative singular abstract noun in *-tā* | great desire |

```text
# tokens: vyapakarṣa-dvaya-vataḥ na asantuṣṭa-mahecchayoḥ labdhe bhūyaḥ spṛhā atuṣṭiḥ alabdha-icchā mahecchatā
```

## 4. Grammar

**What happened to the verb of 6.05?** *Bhāvanāyāṃ prayujyate*,
“one undertakes cultivation,” returns as *bhāvanāyāṃ prayuktasya*,
“for one engaged in cultivation.” The practitioner now stands in the
genitive. *Bhāvanā* itself moves from the locative to the nominative
and becomes the subject of *saṃpadyate*, “succeeds.”

**Which predicate goes with which genitive?** The verse contains no
finite verb. Restore the two questions precisely where the Bhāṣya
asks them.

| Question in the prose | Answer in the verse | What is supplied |
|---|---|---|
| *Kathaṃ bhāvanā saṃpadyate?* [335\|08] | *vyapakarṣa-dvaya-vataḥ* | Cultivation succeeds for one who possesses the two withdrawals. |
| *Vyapakarṣa-dvayaṃ kasya sukaraṃ bhavati?* [335\|11] | *na asantuṣṭa-mahecchayoḥ* | Twofold withdrawal is easy for neither of these two. |

*Dvaya* counts withdrawals belonging to **one** practitioner.
The ending *-yoḥ* in the second answer counts **two** kinds of
practitioner. The singular *kasya*, “for whom?”, fixes the genitive
reading of the dual. The positive answer in the prose puts both
favorable traits together in a single *yaḥ*, “one who.”

Restore *-vato nāsantuṣṭa-* to *-vataḥ na asantuṣṭa-*. The first
*-aḥ* becomes *-o* before *n*. The *a* of *na* then joins the privative
*a-* of *asantuṣṭa*. The independent *na* governs the answer about
ease. The prefix belongs to the description of the first person.

**Where is the discontent in the word division?** Resolve
*spṛhātuṣṭir* as *spṛhā + atuṣṭiḥ*. The initial *a-* of discontent
is absorbed into the long *ā*. Reading *tuṣṭiḥ* here would make longing
for more the definition of contentment. The preceding question
*kā punar iyam asaṃtuṣṭiḥ* [335|13] and the following explanation settle the division. Before
the next vowel *atuṣṭiḥ* becomes *atuṣṭir*.

The two definitions have different syntax. *Labdhe* is a free locative
qualifying the longing for more. In *alabdha + icchā* the vowels *a + i*
give *e* inside the compound. The prose subsequently gives us the parallel
locatives *labdheṣu* and *alabdheṣu*.

The chart supplies the two predicates from the prose. It applies the
negation to each member of the dual. *Gloss* records the two definitions
as stated, before the Bhāṣya puts them to the test.

```nltk-fcfg
% start S
# tokens: vyapakarṣa-dvaya-vataḥ na asantuṣṭa-mahecchayoḥ labdhe bhūyaḥ spṛhā atuṣṭiḥ alabdha-icchā mahecchatā
S[SEM=<(?practice & ?first & ?second)>] -> PRACTICE[SEM=?practice] FIRST[SEM=?first] SECOND[SEM=?second]
PRACTICE[SEM=<(CultivationSucceedsFor(?who) & ?neg(WithdrawalEasyFor(?a)) & ?neg(WithdrawalEasyFor(?b)))>] -> POSSESSOR[CASE=gen,NUM=sg,GEN=m,SEM=?who] NEG[SEM=?neg] PAIR[CASE=gen,NUM=du,GEN=m,LEFT=?a,RIGHT=?b]
FIRST[SEM=<?wish(?label,?degree,?base)>] -> OBTAINED[CASE=loc,NUM=sg,GEN=n,SEM=?base] MORE[FORM=adv,SEM=?degree] LONGING[CASE=nom,NUM=?n,GEN=?g,SEM=?wish] DISCONTENT[CASE=nom,NUM=?n,GEN=?g,SEM=?label]
SECOND[SEM=<?wish(?label)>] -> DESIRE[CASE=nom,NUM=?n,GEN=?g,SEM=?wish] GREAT[CASE=nom,NUM=?n,GEN=?g,SEM=?label]
POSSESSOR[CASE=gen,NUM=sg,GEN=m,SEM=<withdrawn>] -> 'vyapakarṣa-dvaya-vataḥ'
NEG[SEM=<\P.-P>] -> 'na'
PAIR[CASE=gen,NUM=du,GEN=m,LEFT=<discontented>,RIGHT=<desirous>] -> 'asantuṣṭa-mahecchayoḥ'
OBTAINED[CASE=loc,NUM=sg,GEN=n,SEM=<obtained>] -> 'labdhe'
MORE[FORM=adv,SEM=<more>] -> 'bhūyaḥ'
LONGING[CASE=nom,NUM=sg,GEN=f,SEM=<\x y z.(Gloss(x,longing,z) & Seeks(x,y))>] -> 'spṛhā'
DISCONTENT[CASE=nom,NUM=sg,GEN=f,SEM=<discontent>] -> 'atuṣṭiḥ'
DESIRE[CASE=nom,NUM=sg,GEN=f,SEM=<\x.Gloss(x,desire,unobtained)>] -> 'alabdha-icchā'
GREAT[CASE=nom,NUM=sg,GEN=f,SEM=<greatdesire>] -> 'mahecchatā'
```

```nltk-dep
'vyapakarṣa-dvaya-vataḥ' -> 'asantuṣṭa-mahecchayoḥ' | 'atuṣṭiḥ' | 'mahecchatā'
'asantuṣṭa-mahecchayoḥ' -> 'na'
'atuṣṭiḥ' -> 'spṛhā'
'spṛhā' -> 'labdhe' | 'bhūyaḥ'
'mahecchatā' -> 'alabdha-icchā'
```

## 5. Translation

### Literal Translation

> [Cultivation succeeds] for one who has the two withdrawals.
> [The pair is] not [easy] for the discontented or the greatly
> desirous. Longing for more with regard to what is obtained is
> discontent. Desire for what is unobtained is great desire.

### Bhāṣya-informed study translation

> Cultivation succeeds for one who withdraws in body and Consciousness.
> This twofold withdrawal comes easily neither to a discontented person
> nor to one of great desire. Discontent is longing for more of what
> one has. Great desire is wanting what one has yet to obtain.

## 6. Philosophical Translation

> I may have withdrawn from company and still be preoccupied with
> what I lack. My attention can return to the robe I have, vexed at
> how little it affords me. Or I can be occupied with the fine robes
> I want to acquire. What would leave me free to cultivate?

This Organon reading brings the distinction back to practice. A change
of surroundings can leave a train of thought undisturbed. The question
of withdrawal must therefore be asked of both body and Consciousness.

## 7. Technical Vocabulary

**Vyapakarṣa-dvaya — the two withdrawals.** The instrumental dual
*kāya-cittābhyām* identifies body and Consciousness. The ablative
*saṃsarga-akuśala-vitarka-dūrīkaraṇāt* explains how withdrawal
is effected. Read the two pairs in order. Bodily withdrawal puts
association at a distance. Withdrawal in Consciousness puts unskillful
thought at a distance.

**Alpeccha and saṃtuṣṭa — of few desires and content.** The prose
places these qualifications together in the answer to *kasya
sukaram*, “easy for whom?” The first concerns the reach of desire,
the second one's relation to what one already has.

**Atuṣṭi and asaṃtuṣṭi — discontent.** The shorter form occurs in
the verse. The prose uses the longer form in both its question and
its revised answer. The corresponding adjective *asantuṣṭa* describes
the practitioner.

**Maheccha and mahecchatā — greatly desirous and great desire.**
The abstract suffix *-tā* lets the verse move from a description
of a person in the first half to a disposition in the second.

**Spṛhā, paritāpa and icchā — longing, vexation and desire.**
The verse sets *spṛhā* beside *icchā*. The reply replaces the
first with *paritāpa*. That change of noun allows the distinction
to survive the objection.

**Praṇīta and prabhūta — excellent and abundant.** The first
names a quality of the goods, the second their quantity.
The reply uses the privatives *apraṇīta* and *aprabhūta* of what
has been received.

## 8. Logical Determination

**Why does the first distinction fail?** Take the fine robes of
the [Bhāṣya](VAK_6.06_bhasya.md#3-continuous-translation). I have
received one fine robe and want another just like it. Which robe
does *labdhe*, “with regard to what is obtained,” pick out? The
one I have. Which robe would satisfy the longing for more? The
other one. That is the force of *alabdha eva*, “precisely what
has yet to be obtained” [335|16–17].

One and the same request now answers to both descriptions. The
robe already received supplies the comparison. The further robe
is the object of desire. If we enter just “obtained” or “unobtained”
against the request, which relation have we recorded?

**What changes at *evaṃ tu yujyate*?** The reply changes both
the word for the disposition and the case of *labdha*.

| Passage | Construction | Question |
|---|---|---|
| Verse | *labdhe … spṛhā* | With reference to what do I long for more? |
| Reply | *labdhena … paritāpaḥ* | What have I received that causes me distress? |
| Reply | *alabdha-praṇīta-prabhūta-icchā* | What excellent and abundant provision do I want to obtain? |

The instrumental *labdhena* gives the occasion of the vexation.
The two adjectives in the same case specify what troubles me about
what I have. In the other definition *icchā* remains the final
member. The preceding members now tell us what is wanted and in
what quality and quantity.

**How to test the distinction.** The chart derives the verse with
the two predicates restored from the prose. *Gloss* and *Seeks*
record the inherited wording. The following five cases are study
examples. The two cases with the same modest allotment isolate
the contribution of *paritāpa*.

| Case | What is present | What the example adds |
|---|---|---|
| *request* | One fine robe | A second fine robe is wanted. It illustrates the overlap. |
| *troubled* | A plain, scant allotment | The recipient is vexed by it. |
| *settled* | The same plain, scant allotment | The recipient is content and has few desires. |
| *ambition* | The desired supply has yet to be obtained | The recipient wants a fine and abundant supply. |
| *repair* | A robe needs mending | The wearer wants a small piece of plain cloth. |

The first case tests the inherited distinction. The remaining four
cases (*RevisedCase*) test the reply. The patch supplies a simple
counterexample to classifying every desire for something unobtained
as great desire. The examples leave mixed cases of quality and
quantity open. The tests allow a person to exhibit both dispositions.

```nltk-sem
practice : (CultivationSucceedsFor(withdrawn) & -WithdrawalEasyFor(discontented) & -WithdrawalEasyFor(desirous))
first : (Gloss(discontent,longing,obtained) & Seeks(discontent,more))
second : Gloss(greatdesire,desire,unobtained)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((CultivationSucceedsFor(withdrawn) & -WithdrawalEasyFor(discontented) & -WithdrawalEasyFor(desirous)) & (Gloss(discontent,longing,obtained) & Seeks(discontent,more)) & Gloss(greatdesire,desire,unobtained))

# THEORY withdrawals
# EXPECT withdrawals T
WithdrawsFrom(body,association) & WithdrawsFrom(consciousness,unskillfulthought)
HasWithdrawal(withdrawn,body) & HasWithdrawal(withdrawn,consciousness)

# THEORY ease
# EXPECT ease T
FewDesires(settled) & Content(settled) & WithdrawalEasyFor(settled)

# THEORY more_of_the_same
# EXPECT more_of_the_same T
Has(request,robe) & Fine(robe) & Additional(secondrobe,robe) & Wants(request,secondrobe) & Fine(secondrobe) & Unobtained(request,secondrobe)

# THEORY exclusive_by_possession
# EXPECT exclusive_by_possession F
all x y.((Has(request,x) & Fine(x) & Additional(y,x) & Wants(request,y)) -> -(Unobtained(request,y) & Fine(y)))

# THEORY revised_discontent
# EXPECT revised_discontent T
all x.(RevisedCase(x) -> (Discontent(x) <-> exists y.(Has(x,y) & Plain(y) & Scant(y) & VexedBy(x,y))))

# THEORY possession_suffices
# EXPECT possession_suffices F
all x y.((RevisedCase(x) & Has(x,y) & Plain(y) & Scant(y)) -> Discontent(x))

# THEORY revised_desire
# EXPECT revised_desire T
all x.(RevisedCase(x) -> (GreatDesire(x) <-> exists y.(Unobtained(x,y) & Fine(y) & Abundant(y) & Wants(x,y))))

# THEORY any_unobtained_good
# EXPECT any_unobtained_good F
all x y.((RevisedCase(x) & Unobtained(x,y) & Wants(x,y)) -> GreatDesire(x))
```

```nltk-valuation
withdrawn => withdrawn
discontented => discontented
desirous => desirous
discontent => discontent
greatdesire => greatdesire
longing => longing
more => more
obtained => obtained
desire => desire
unobtained => unobtained
body => body
consciousness => consciousness
association => association
unskillfulthought => unskillfulthought
settled => settled
request => request
robe => robe
secondrobe => secondrobe
CultivationSucceedsFor => {withdrawn}
WithdrawalEasyFor => {settled}
HasWithdrawal => {(withdrawn,body), (withdrawn,consciousness)}
WithdrawsFrom => {(body,association), (consciousness,unskillfulthought)}
FewDesires => {settled}
Content => {settled}
Gloss => {(discontent,longing,obtained), (greatdesire,desire,unobtained)}
Seeks => {(discontent,more)}
RevisedCase => {troubled, settled, ambition, repair}
Has => {(request,robe), (troubled,allotment), (settled,allotment)}
Additional => {(secondrobe,robe)}
Wants => {(request,secondrobe), (ambition,supply), (repair,patch)}
Unobtained => {(request,secondrobe), (ambition,supply), (repair,patch)}
VexedBy => {(troubled,allotment)}
Fine => {robe, secondrobe, supply}
Abundant => {supply}
Plain => {allotment, patch}
Scant => {allotment, patch}
Discontent => {troubled}
GreatDesire => {ambition}
```

## 9. Interpretive Note

**What the practitioner is doing.** In [6.05](VAK_6.05.md#8-logical-determination)
the same Support could enter different activities of understanding.
Here the same provision can occasion vexation in one recipient and
contentment in another. In both passages the activity has to be
determined in its own right.

**Organon reading.** The practical question for an Agent is what
occupies Consciousness after bodily withdrawal. I can be alone and
still be comparing what I received with what I might acquire. The
two withdrawals let us ask what has changed in my situation and
what has changed in my thinking. The text speaks here about the
conditions for cultivation. It makes no judgment that a practitioner
has already attained Seeing.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: CultivationCondition
Class: Withdrawal
Class: BodilyWithdrawal
    SubClassOf: Withdrawal
Class: ConsciousnessWithdrawal
    SubClassOf: Withdrawal
Class: DesireDisposition
Class: FewDesires
    SubClassOf: DesireDisposition
Class: Contentment
    SubClassOf: DesireDisposition
Class: Discontent
    SubClassOf: DesireDisposition
Class: GreatDesire
    SubClassOf: DesireDisposition
Class: SocialEntanglement
Class: UnskillfulThought
Class: Possession
Class: Vexation
Class: ProjectedAcquisition

ObjectProperty: possessesCondition
    Domain: Practitioner
    Range: CultivationCondition

ObjectProperty: counters
    Domain: CultivationCondition
    Range: PathObstacle

ObjectProperty: vexedBy
    Domain: Practitioner
    Range: Possession

ObjectProperty: desiresAcquisitionOf
    Domain: Practitioner
    Range: Possession

ObjectProperty: favorableTo
    Domain: CultivationCondition
    Range: PathOperation

Axiom: BodilyWithdrawal SubClassOf CultivationCondition
Axiom: ConsciousnessWithdrawal SubClassOf CultivationCondition
Axiom: FewDesires SubClassOf CultivationCondition
Axiom: Contentment SubClassOf CultivationCondition

Assertion: BodilyWithdrawal counters SocialEntanglement
Assertion: ConsciousnessWithdrawal counters UnskillfulThought
Assertion: FewDesires counters GreatDesire
Assertion: Contentment counters Discontent

Rule: vexedBy(?person, ?presentPossession)
      AND judgedInferiorAndInsufficient(?presentPossession)
    -> hasDisposition(?person, Discontent)

Rule: desiresAcquisitionOf(?person, ?unpossessedObject)
      AND projectedExcellentAndAbundant(?unpossessedObject)
    -> hasDisposition(?person, GreatDesire)

Constraint: FavorableCultivationCondition
    doesNotEntail LiberatingCognition

View: CultivationPracticalGround
    Preserves: PractitionerIdentity, WithdrawalType,
               ObstacleRange, PossessionStatus,
               EvaluativeRelation, DesireDirection,
               CultivationFunction, SourceAttribution,
               SourceProvenance
```

This provisional sketch leaves the combination of quality and
quantity open for review. The finite examples in §8 use the paired
descriptions in the Sanskrit.
