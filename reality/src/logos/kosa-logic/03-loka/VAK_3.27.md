# VAK_3.27 — The Recursion Rule of the Members of Becoming

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्लेशात् क्लेशः क्रिया चैव ततो वस्तु ततः पुनः ।
वस्तु क्लेशाश्च जायन्ते भवाङ्गानामयं नयः ॥ ३.२७ ॥
```

## 2. Sanskrit (IAST)

```text
kleśāt kleśaḥ kriyā caiva tato vastu tataḥ punaḥ /
vastukleśāś ca jāyante bhavāṅgānām ayaṃ nayaḥ // 3.27 //
```

The second line is construed as `tataḥ punaḥ vastu kleśāḥ ca jāyante`:
from Vastu in its support-function, further Vastu and afflictions arise
again.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| kleśāt | ablative masculine singular | from affliction; causal source |
| kleśaḥ | nominative masculine singular | another affliction |
| kriyā | nominative feminine singular | activity; karmic action |
| caiva | particles `ca + eva` | and indeed; both are produced |
| tataḥ | ablative adverb | from that; the Bhāṣya takes the transition through karma |
| vastu | nominative neuter singular | Vastu (Thing/basis) in its support-function |
| tataḥ punaḥ | ablative adverb plus particle | from that again |
| vastukleśāḥ | nominative coordination resolved contextually | further Vastu and afflictions |
| jāyante | third-person plural middle present of √jan | arise; are generated |
| bhavāṅgānām | genitive neuter plural compound | of the members of becoming |
| ayam | nominative masculine singular pronoun | this rule just stated |
| nayaḥ | nominative masculine singular | governing rule |

The Bhāṣya identifies `kriyā` functionally with karma and expands the compact
verse into five permitted transition-types.

**Grammar tokens.** Sandhi and the coordinated `vastukleśāḥ` are opened in verse order: `caiva` becomes `ca eva`, and the compound is represented as `vastu kleśāḥ`. Both occurrences of `tataḥ` and `vastu` remain separate tokens. The Sanskrit witness above remains unchanged; the source of each `tataḥ` follows the Bhāṣya.

```text
# tokens: kleśāt kleśaḥ kriyā ca eva tataḥ vastu tataḥ punaḥ vastu kleśāḥ ca jāyante bhava-aṅgānām ayam nayaḥ
```

## 4. Grammar

The first clause says that from affliction arise affliction and activity. The Bhāṣya identifies the activity here as karma. The first *tataḥ*, “from that,” then refers to action: Vastu arises from karma. The second *tataḥ* refers to Vastu: from Vastu arise further Vastu and affliction. The final nominal phrase calls this the *naya*, the governing rule of the members of becoming.

The commentary unfolds the compressed wording into five transition-types: affliction to affliction, affliction to karma, karma to Vastu, Vastu to Vastu, and Vastu to affliction. It gives examples for each. These are possible causal patterns in the account; saying that affliction can give rise to karma does not mean that every affliction is followed by every karmic member.

The feature grammar follows the normalized verse order. `CASE=abl` marks the initial source; the two `tataḥ` tokens have separate contextual categories, resolving their different referents from the Bhāṣya. `CASE=gen` marks the members governed by the rule. `SEM` represents the five types with `AllowsTransition(source,target)` and identifies the rule. This relation records the stated pattern, not an assertion that a member of the target kind automatically occurs whenever any source member occurs.

```nltk-fcfg
% start S
# tokens: kleśāt kleśaḥ kriyā ca eva tataḥ vastu tataḥ punaḥ vastu kleśāḥ ca jāyante bhava-aṅgānām ayam nayaḥ
S[SEM=<(?affliction & ?karma & ?vastu & ?rule)>] -> FROM_AFFLICTION[SEM=?affliction] FROM_KARMA[SEM=?karma] FROM_VASTU[SEM=?vastu] RULE[SEM=?rule]
FROM_AFFLICTION[SUPPLIED=prose, SEM=<(AllowsTransition(?source,?affliction) & AllowsTransition(?source,?action))>] -> AFF_SOURCE[CASE=abl, SEM=?source] AFF_RESULT[CASE=nom, NUM=sg, GENDER=masc, SEM=?affliction] ACTION[CASE=nom, NUM=sg, GENDER=fem, SEM=?action] AND EMPHASIS
AFF_SOURCE[CASE=abl, SEM=<affliction_kind>] -> 'kleśāt'
AFF_RESULT[CASE=nom, NUM=sg, GENDER=masc, SEM=<affliction_kind>] -> 'kleśaḥ'
ACTION[CASE=nom, NUM=sg, GENDER=fem, SEM=<karma_kind>] -> 'kriyā'
AND -> 'ca'
EMPHASIS -> 'eva'
FROM_KARMA[SUPPLIED=prose, SEM=<AllowsTransition(?source,?target)>] -> FROM_ACTION[REF=karma, SEM=?source] VASTU_TARGET[SEM=?target]
FROM_ACTION[REF=karma, SEM=<karma_kind>] -> 'tataḥ'
VASTU_TARGET[SEM=<vastu_kind>] -> 'vastu'
FROM_VASTU[SUPPLIED=prose, SEM=<(AllowsTransition(?source,?basis) & AllowsTransition(?source,?affliction))>] -> FROM_BASIS[REF=vastu, SEM=?source] AGAIN VASTU_TARGET[SEM=?basis] AFF_PLURAL[CASE=nom, NUM=pl, GENDER=masc, SEM=?affliction] AND ARISE[PERS=third, NUM=pl]
FROM_BASIS[REF=vastu, SEM=<vastu_kind>] -> 'tataḥ'
AGAIN -> 'punaḥ'
AFF_PLURAL[CASE=nom, NUM=pl, GENDER=masc, SEM=<affliction_kind>] -> 'kleśāḥ'
ARISE[PERS=third, NUM=pl] -> 'jāyante'
RULE[SUPPLIED=prose, SEM=<?rule(?this)>] -> MEMBERS[CASE=gen, NUM=pl] THIS[CASE=nom, NUM=sg, GENDER=masc, SEM=?this] RULE_NOUN[CASE=nom, NUM=sg, GENDER=masc, SEM=?rule]
MEMBERS[CASE=gen, NUM=pl] -> 'bhava-aṅgānām'
THIS[CASE=nom, NUM=sg, GENDER=masc, SEM=<transition_rule>] -> 'ayam'
RULE_NOUN[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.RuleOf(x,members_of_becoming)>] -> 'nayaḥ'
```

```nltk-dep
'nayaḥ' -> 'bhava-aṅgānām' | 'ayam' | 'jāyante'
'jāyante' -> 'kleśāt' | 'kleśaḥ' | 'kriyā' | 'ca' | 'eva' | 'tataḥ' | 'vastu' | 'punaḥ' | 'kleśāḥ'
```

**Feature chart checkpoints.** `FROM_AFFLICTION` spans [0, 5), `FROM_KARMA` [5, 7), `FROM_VASTU` [7, 13), `RULE` [13, 16), and the root [0, 16). The two source categories fix the Bhāṣya-informed referents of `tataḥ`; the parser does not infer those referents independently. Dependency checking covers vocabulary, not both occurrences of `tataḥ`, `vastu`, and `ca`, and does not derive a second semantics.

## 5. Translation

### Literal Translation
> From affliction arise both affliction and activity; from that arises the
> Vastu in its support-function. From that again arise further Vastu and
> afflictions.
> This is the governing rule of the members of becoming.

### Bhāṣya-informed study translation

> From affliction arise affliction and karmic action; from action, Vastu; from
> Vastu again arise Vastu and afflictions. This is the governing rule of the
> members of becoming.

## 6. Philosophical Translation

> The list has become a generative law. Affliction can reproduce its own
> functional kind or pass into projective action; action produces an embodied
> support; the support develops immanently and becomes the condition of
> renewed affliction. The World System therefore regenerates the conditions
> of its own recurrence. Its apparent first and final members are boundaries
> of exposition, not absolute boundaries of the operating law.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| kleśa | affliction | causal class capable of producing affliction or karma |
| kriyā | activity / karmic action | action generated by affliction; functionally `karma` here |
| vastu | Thing or basis (Vastu) | produced by karma; serves as support, develops into further Vastu, and supports affliction |
| jāyate | arises / is generated | marks a licensed causal transition |
| bhavāṅga | member of becoming | concrete member governed by the transition rule |
| naya | governing rule | generative grammar reconnecting the twelve-member sequence |
| anupadiṣṭahetukatva | absence of an explicitly stated cause | objection concerning avidyā as the first listed member |
| anupadiṣṭaphalatva | absence of an explicitly stated result | objection concerning jarāmaraṇa as the last listed member |
| aṅgāntara | additional member | proposed but rejected supplementation of the twelve |
| anavasthāprasaṅga | consequence of infinite regress | result of repeatedly adding a member to ground another member |
| upasaṃkhyāna | additional enumeration | rejected procedure of extending the list |
| karmavastu | karma-to-Vastu relation | Bhāṣya rubric for karma producing Vastu in its support-function |
| sāmarthya | force / explanatory efficacy | capacity of the recursive rule to explain the whole arising |

The five transitions and their principal examples are:

```text
kleśa → kleśa
    tṛṣṇā → upādāna

kleśa → karma
    avidyā → saṃskāra
    upādāna → bhava

karma → vastu
    saṃskāra → vijñāna
    bhava → jāti

vastu → vastu
    vijñāna → nāmarūpa → ṣaḍāyatana → sparśa → vedanā
    jāti → jarāmaraṇa

vastu → kleśa
    vedanā → tṛṣṇā
```

## 8. Logical Determination

**Reading the verse formula.** The rule allows five kinds of transition: affliction to affliction, affliction to karma, karma to Vastu, Vastu to Vastu, and Vastu to affliction. These are relations **between kinds**. They are not propositional implications saying that every occurrence of one kind automatically produces an occurrence of every permitted target kind.

```nltk-sem
affliction_sources : AllowsTransition(affliction_kind,affliction_kind) & AllowsTransition(affliction_kind,karma_kind)
karma_source : AllowsTransition(karma_kind,vastu_kind)
vastu_sources : AllowsTransition(vastu_kind,vastu_kind) & AllowsTransition(vastu_kind,affliction_kind)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AllowsTransition(affliction_kind,affliction_kind) & AllowsTransition(affliction_kind,karma_kind)) & AllowsTransition(karma_kind,vastu_kind) & (AllowsTransition(vastu_kind,vastu_kind) & AllowsTransition(vastu_kind,affliction_kind)) & RuleOf(transition_rule,members_of_becoming)

# THEORY bhashya_named_examples
# EXPECT bhashya_named_examples T
MemberTransition(craving,appropriation) & MemberTransition(appropriation,becoming) & MemberTransition(ignorance,formations) & MemberTransition(formations,cognition) & MemberTransition(becoming,birth) & MemberTransition(cognition,name_form) & MemberTransition(contact,feeling) & MemberTransition(birth,aging_death) & MemberTransition(feeling,craving)

# THEORY named_examples_fit_types
# EXPECT named_examples_fit_types T
all x.all y.(MemberTransition(x,y) -> exists a.exists b.(KindOf(x,a) & KindOf(y,b) & AllowsTransition(a,b)))

# THEORY disputed_boundary
# EXPECT disputed_boundary T
MayAriseFrom(ignorance,vastu_kind) & MayAriseFrom(ignorance,affliction_kind) & AfflictionReturnsFrom(aging_death,feeling)

# THEORY rejected_every_affliction_produces_every_karma
# EXPECT rejected_every_affliction_produces_every_karma F
all x.all y.((KindOf(x,affliction_kind) & KindOf(y,karma_kind)) -> MemberTransition(x,y))
```

```nltk-valuation
affliction_kind => affliction_type
karma_kind => karma_type
vastu_kind => vastu_type
transition_rule => rule_d
members_of_becoming => becoming_members
ignorance => ignorance_member
formations => formations_member
cognition => cognition_member
name_form => name_form_member
six_essences => six_essences_member
contact => contact_member
feeling => feeling_member
craving => craving_member
appropriation => appropriation_member
becoming => becoming_member
birth => birth_member
aging_death => aging_death_member
AllowsTransition => {(affliction_type,affliction_type),(affliction_type,karma_type),(karma_type,vastu_type),(vastu_type,vastu_type),(vastu_type,affliction_type)}
RuleOf => {(rule_d,becoming_members)}
KindOf => {(ignorance_member,affliction_type),(craving_member,affliction_type),(appropriation_member,affliction_type),(formations_member,karma_type),(becoming_member,karma_type),(cognition_member,vastu_type),(name_form_member,vastu_type),(six_essences_member,vastu_type),(contact_member,vastu_type),(feeling_member,vastu_type),(birth_member,vastu_type),(aging_death_member,vastu_type)}
MemberTransition => {(craving_member,appropriation_member),(appropriation_member,becoming_member),(ignorance_member,formations_member),(formations_member,cognition_member),(becoming_member,birth_member),(cognition_member,name_form_member),(contact_member,feeling_member),(birth_member,aging_death_member),(feeling_member,craving_member)}
MayAriseFrom => {(ignorance_member,vastu_type),(ignorance_member,affliction_type)}
AfflictionReturnsFrom => {(aging_death_member,feeling_member)}
```

**What the checks say.** Each named transition in the valuation fits one of the five stated type-relations. For example, Craving to Appropriation is affliction to affliction; Appropriation to Becoming is affliction to karma; and Formations to Vijñāna is karma to Vastu. The false universal shows why a permitted type-relation must not be read as a claim that **every** affliction produces **every** karmic member. The predicates and examples are stipulated from the Bhāṣya; the finite model checks their consistency, not the truth or necessity of their causal claims.

The Bhāṣya gives the Vastu-to-Vastu sequence from Vijñāna through Feeling and also Birth to Aging-and-Death. The selected example relation above is not an exhaustive graph of all links. It also says Ignorance can arise from Vastu or affliction, and that affliction recurs from the Aging-and-Death Vastu under the influence of Feeling. `AfflictionReturnsFrom` records that compressed boundary explanation; it does not specify a unique immediate successor to every instance of Aging-and-Death. The source's wording and the damaged compounds remain qualified in the paired study.

The boundary objection asks whether the list's first and last names require a first cause, a last result, or an endlessly extended list. The Bhāṣya answers with the rule of the member-types. The model represents that answer's selected relations; it does not prove an actually infinite causal history or that the wheel cannot cease. The possibility of cessation when causes are exhausted was addressed in 3.19.

## 9. Interpretive Note

**Translation note.** The Bhāṣya resolves the verse into five transition-types:
affliction from affliction (Appropriation from Craving); action from affliction
(Becoming from Appropriation and Formations from Ignorance); Vastu from action
(Cognition from Formations and Birth from Becoming); Vastu from Vastu (Name-and-Form
from Cognition, onward through Aging-and-Death from Birth); and affliction from
Vastu (Craving from Feeling). It uses this rule to answer the objection that the
twelve members leave an uncaused beginning or an unresulted end, and explains that
Ignorance may arise from Vastu or affliction, while affliction recurs under Feeling
even at Aging-and-Death.

The Organon's project-level synthesis reads the Bhāṣya's transitions as a
recursive Ground–Condition pattern: affliction conditions karma, karma
conditions Vastu, and Vastu supports renewed affliction or further Vastu.
Where the Path can exhaust this recurrence is a further question, not settled
by this verse.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_27
    a vak:Karika ;
    vak:continues vak:VAK_3_26 ;
    vak:statesPrinciple vak:BhavangaNaya ;
    vak:closesUnder vak:RecursiveTransitionGrammar .

vak:BhavangaNaya
    a organon:GenerativeRule ;
    vak:governs vak:TwelveMemberDependentOrigination ;
    vak:prevents vak:AdditionalMemberRegress .

vak:RecursiveTransitionGrammar
    a organon:ConditionalRuleSet ;
    organon:hasRule vak:KleshaToKlesha, vak:KleshaToKarma,
        vak:KarmaToVastu, vak:VastuToVastu, vak:VastuToKlesha .

vak:KleshaToKlesha
    organon:hasAntecedent vak:Klesha ;
    organon:hasConsequent vak:Klesha .

vak:KleshaToKarma
    organon:hasAntecedent vak:Klesha ;
    organon:hasConsequent vak:Karma .

vak:KarmaToVastu
    organon:hasAntecedent vak:Karma ;
    organon:hasConsequent vak:Vastu .

vak:VastuToVastu
    organon:hasAntecedent vak:Vastu ;
    organon:hasConsequent vak:Vastu .

vak:VastuToKlesha
    organon:hasAntecedent vak:Vastu ;
    organon:hasConsequent vak:Klesha .

organon:LiberationInterventionProblem
    a organon:ProjectResearchQuestion ;
    organon:asksWhereToInterrupt vak:RecursiveTransitionGrammar .
```
