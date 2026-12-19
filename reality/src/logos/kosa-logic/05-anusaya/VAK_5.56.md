# VAK_5.56 — Doubt, Equanimity, and Higher Levels

## 1. Sanskrit (Devanāgarī)

```sanskrit
दौर्मनस्येन काङ्क्षा अन्ये सौमनस्येन कामजाः ।
सर्वेऽप्युपेक्षया स्वैः स्वैर्यथाभूम्यूर्ध्वभूमिकाः ॥ ५.५६ ॥
```

## 2. Sanskrit (IAST)

```text
daurmanasyena kāṅkṣā anye saumanasyena kāmajāḥ |
sarve 'py upekṣayā svaiḥ svair yathā-bhūmy ūrdhva-bhūmikāḥ || 5.56 ||
```

VAK 5.56 completes the anuśaya–feeling analysis begun in 5.55. It first
specifies further Desire Realm pairings, then states a general equanimity
rule, and finally constrains higher-level conjunctions by the faculties
available in each level.

**Textual caution.** The running Bhāṣya reads `dṛṣṭano` in its
enumeration, `yathābhumy` in the last verse fragment, and
`adhobhūmikāḥ` in the question before a higher-level answer.
The local prose gives the count of four views and explicitly
explains `ūrdhvabhūmikāḥ`; the divergent forms remain in the
working Sanskrit witness.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `daurmanasyena` | instrumental singular neuter | with mental distress or dejection |
| `kāṅkṣā` | nominative singular feminine | afflictive doubt; the Bhāṣya treats it as unresolved seeking for certainty |
| `anye` | nominative plural masculine | the others: specifically the other four views and conceit |
| `saumanasyena` | instrumental singular neuter | with mental gladness |
| `kāma-jāḥ` | nominative plural masculine | arising in the Desire Realm |
| `sarve api` | nominative plural plus particle | all also; all the anuśayas under discussion |
| `upekṣayā` | instrumental singular feminine | with the faculty of neutral or equanimous feeling |
| `svaiḥ svaiḥ` | repeated instrumental plural masculine/neuter | with their own respective faculties |
| `yathā-bhūmi` | adverbial compound | according to the level or domain |
| `ūrdhva-bhūmikāḥ` | nominative plural masculine | afflictions belonging to higher levels |

`Kāmajāḥ` limits the determinate pairings in the first half to the desire-
domain. `Yathābhūmi` makes the final rule domain-relative rather than a simple
extension of that matrix upward.

```text
# tokens: daurmanasyena kāṅkṣā anye saumanasyena kāma-jāḥ sarve api upekṣayā svaiḥ svaiḥ yathā-bhūmi ūrdhva-bhūmikāḥ
```

## 4. Grammar

**How far back does *kāmajāḥ* reach?** The Bhāṣya asks which anuśayas the
preceding assignments describe. “Born in desire” gives the range of the
whole account begun in 5.55. *Anye* picks out the four views left after
false view, together with conceit.

Resolve *sarve ’py upekṣayā* into *sarve api upekṣayā*. The added
possibility applies to all. The repetition *svaiḥ svaiḥ* distributes the
Faculties level by level. Supply *indriyaiḥ* in the instrumental plural.

```nltk-fcfg
% start S
# tokens: daurmanasyena kāṅkṣā anye saumanasyena kāma-jāḥ sarve api upekṣayā svaiḥ svaiḥ yathā-bhūmi ūrdhva-bhūmikāḥ
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> DOUBT[SEM=?s0] REST[SEM=?s1] NEUTRAL[SEM=?s2] HIGHER[SEM=?s3]
DOUBT[SEM=<With(?doubt,?distress)>] -> DISTRESS[CASE=ins,NUM=sg,SEM=?distress] LEXDOUBT[CASE=nom,NUM=sg,SEM=?doubt]
REST[SEM=<With(?others,?gladness)>] -> OTHERS[CASE=nom,NUM=pl,SEM=?others] GLADNESS[CASE=ins,NUM=sg,SEM=?gladness] BORN[CASE=nom,NUM=pl]
NEUTRAL[SEM=<With(?all_desire,?equanimity)>] -> ALL[CASE=nom,NUM=pl,SEM=?all_desire] ALSO EQUANIMITY[CASE=ins,NUM=sg,SEM=?equanimity]
HIGHER[SEM=<RestrictedBy(?higher,level)>] -> OWN[CASE=ins,NUM=pl] OWN[CASE=ins,NUM=pl] BYLEVEL LEXHIGHER[CASE=nom,NUM=pl,SEM=?higher]
DISTRESS[CASE=ins,NUM=sg,SEM=<distress>] -> 'daurmanasyena'
LEXDOUBT[CASE=nom,NUM=sg,SEM=<doubt>] -> 'kāṅkṣā'
OTHERS[CASE=nom,NUM=pl,SEM=<others>] -> 'anye'
GLADNESS[CASE=ins,NUM=sg,SEM=<gladness>] -> 'saumanasyena'
BORN[CASE=nom,NUM=pl] -> 'kāma-jāḥ'
ALL[CASE=nom,NUM=pl,SEM=<all_desire>] -> 'sarve'
ALSO -> 'api'
EQUANIMITY[CASE=ins,NUM=sg,SEM=<equanimity>] -> 'upekṣayā'
OWN[CASE=ins,NUM=pl] -> 'svaiḥ'
BYLEVEL -> 'yathā-bhūmi'
LEXHIGHER[CASE=nom,NUM=pl,SEM=<higher>] -> 'ūrdhva-bhūmikāḥ'
```

```nltk-dep
'kāṅkṣā' -> 'saumanasyena' | 'upekṣayā' | 'ūrdhva-bhūmikāḥ' | 'daurmanasyena'
'saumanasyena' -> 'anye' | 'kāma-jāḥ'
'upekṣayā' -> 'sarve' | 'api'
'ūrdhva-bhūmikāḥ' -> 'svaiḥ' | 'yathā-bhūmi'
```

## 5. Translation

### Literal Translation

> Doubt is [conjoined] with mental distress; the other desire-born
> [afflictions] with mental gladness. All are also [conjoined] with
> equanimity. Those belonging to higher levels [are conjoined] with their
> own respective [faculties], according to the level.

### Bhāṣya-informed study translation

> In the Desire Realm doubt goes with mental distress, the four remaining
> views and conceit with mental gladness. Equanimity can accompany all these
> anuśayas. On higher levels each is conjoined with the Faculties available
> to it there.

## 6. Philosophical Translation

> Afflictive doubt seeks determination and becomes distressed. The remaining
> four views and conceit can occur with gladness in the Desire Realm. Yet characteristic
> affect is not exclusive affect: every anuśaya can also persist with neutral
> feeling. In higher levels, possible conjunction is governed by the affective
> and cognitive constitution of each field. Calmness, subtlety, and elevation
> accordingly alter the mode in which affliction appears without, by
> themselves, abolishing affliction.

The verse replaces any one-to-one equation between affliction and feeling
with a domain-indexed structure of possible conjunctions.

## 7. Technical Vocabulary

**`Kāṅkṣā` — afflictive doubt**

The Bhāṣya explains doubt through the doubter's desire for certainty
(`niścayenārthī`) and consequent mental distress. Doubt is the unresolved
cognitive-afflictive orientation; distress is its conjoined painful mental
tone.

**`Anye` — the specified others**

Not an unrestricted remainder. The Bhāṣya identifies:

```text
four other views
    +
conceit
```

These are associated with gladness because they operate in a mode of
exhilaration or elation (`harṣākāravartitva`).

**`Kāmaja` — arising in the Desire Realm**

A domain predicate delimiting the specific first-half conjunctions of
VAK 5.56. It does not mean merely sensual in an ordinary psychological
sense.

**`Pratiniyata-saṃprayoga` — specifically fixed conjunction**

The Bhāṣya's description of the characteristic pairings stated before the
general equanimity rule. A characteristic pairing remains compatible with an
additional neutral pairing.

**`Upekṣā` — neutral or equanimous feeling-faculty**

Here one of the five feeling-faculties, not perfected liberative equanimity.
Its affective neutrality does not entail the absence of an afflicted
orientation.

**`Pravāha-ccheda-kāla` — time of cutting the stream**

The reported (`kila`) doctrinal explanation for why equanimity remains when
the stream of kleśas is being cut off. The general compatibility rule is
secure; its prose rationale should retain its reported status.

**`Yathābhūmi` — according to the level**

The set of possible feeling-conjunctions is constrained by the faculties
constituting each domain or level.

**`Ūrdhvabhūmika` — belonging to a higher level**

Higher in domain does not mean unafflicted. The passage indexes
conjunction to that level's available faculties and cognitive Basis.

## 8. Logical Determination

**Can a doubtful person feel equanimity?** A person seeking certainty may be
distressed. That explains the particular assignment. The statement about
equanimity then applies to doubt too. The two judgments concern possible
conjunctions on different occasions.

To carry an assignment upward, first ask which Faculties exist on the level
in question. Then ask which Cognitions the factor can accompany.
Availability on the level alone does not settle compatibility.

```nltk-sem
doubt : With(doubt,distress)
rest : With(others,gladness)
neutral : With(all_desire,equanimity)
higher : RestrictedBy(higher,level)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(With(doubt,distress) & With(others,gladness) & With(all_desire,equanimity) & RestrictedBy(higher,level))

# THEORY added
# EXPECT added T
With(doubt,distress) & With(doubt,equanimity)

# THEORY exhaustive
# EXPECT exhaustive F
all x.(With(doubt,x) -> (x = distress))
```

```nltk-valuation
all_desire => all_desire
distress => distress
doubt => doubt
equanimity => equanimity
gladness => gladness
higher => higher
level => level
others => others
With => {(doubt,distress), (others,gladness), (all_desire,equanimity), (doubt,equanimity), (others,equanimity)}
RestrictedBy => {(higher,level)}
```

## 9. Interpretive Note

**Bhāṣya-controlled scope.** The prose corrects the tempting but overbroad
reading of `anye`: only the four views other than false view and conceit are
meant. It also makes the first-half classification specifically a desire-
domain matrix.

**Organon distinction.** The verse's doubt seeks certainty and becomes
distressed. A later comparison with disciplined inquiry should preserve
that afflictive context.

**Neutrality is not liberation.** `Sarve 'py upekṣayā` blocks inference from
low affective intensity to purity. Attachment, view, ignorance, doubt, or
conceit can remain operative without vivid pleasure or distress.

**Domain and level.** `Yathābhūmi` indexes which feeling faculties
and cognitive Basis are available at each level, thereby delimiting possible
conjunctions.

**Closure and transition.** The Bhāṣya concludes that the conjunction of the
kleśas with the faculties has now been explained. VAK 5.57 therefore begins
the corresponding upakleśa analysis rather than adding another anuśaya rule.

**Organon interpretation.** The source structure can later be represented by
a qualified compatibility assertion:

```text
PermittedConjunction
    hasAfflictionType
    hasFeelingFaculty
    occursInDomain
    hasCognitivePlane
    hasScope {Characteristic, General}
    supportedBy SourceSpan
```

This modeling proposal preserves the source distinctions; it is not projected
back into the Abhidharma exposition as source doctrine.

## 10. OWL++ Seed

```text
Class: Anusaya
Class: Doubt
    SubClassOf: Anusaya
Class: View
    SubClassOf: Anusaya
Class: Conceit
    SubClassOf: Anusaya
Class: FeelingFaculty
Class: MentalDistress
    SubClassOf: FeelingFaculty
Class: MentalGladness
    SubClassOf: FeelingFaculty
Class: EquanimousFeeling
    SubClassOf: FeelingFaculty
Class: Domain
Class: DesireDomain
    SubClassOf: Domain
Class: HigherLevel
    SubClassOf: Domain
Class: PermittedConjunction

ObjectProperty: hasAfflictionType
    Domain: PermittedConjunction
    Range: Anusaya

ObjectProperty: hasFeelingFaculty
    Domain: PermittedConjunction
    Range: FeelingFaculty

ObjectProperty: occursInDomain
    Domain: PermittedConjunction
    Range: Domain

ObjectProperty: feelingAvailableInDomain
    Domain: FeelingFaculty
    Range: Domain

DataProperty: hasScope
    Domain: PermittedConjunction
    Range: {Characteristic, General}

Assertion: Doubt permitsConjunctionWith MentalDistress
    InDomain: DesireDomain
    Scope: Characteristic

Assertion: FourOtherViews permitsConjunctionWith MentalGladness
    InDomain: DesireDomain
    Scope: Characteristic

Assertion: Conceit permitsConjunctionWith MentalGladness
    InDomain: DesireDomain
    Scope: Characteristic

Rule: Anusaya(?x) AND DomainAppropriate(?x, ?d)
    -> MayConjoinWith(?x, EquanimousFeeling, ?d)

Rule: HigherLevelAffliction(?x) AND OccursIn(?x, ?d)
      AND FeelingAvailableInDomain(?f, ?d)
      AND CognitiveBasisCompatible(?x, ?f, ?d)
    -> MayConjoinWith(?x, ?f, ?d)

Constraint: EquanimousFeeling(?f)
    doesNotEntail UnafflictedEvent(?event)

Constraint: CharacteristicFeeling(?x, ?f)
    doesNotEntail ExclusiveFeeling(?x, ?f)

View: DomainIndexedAfflictionFeelingMatrix
    Preserves: AfflictionIdentity, FeelingFaculty, Domain, CognitivePlane,
               SpecificOrGeneralScope, SourceProvenance
```

The seed records the completed matrix as a domain-indexed compatibility
system, while keeping affective neutrality distinct from liberation.
