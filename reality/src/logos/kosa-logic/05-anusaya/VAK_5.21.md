# VAK_5.21 — Rival Accounts of Indeterminate Roots

## 1. Sanskrit (Devanāgarī)

```sanskrit
द्वैधोर्ध्ववृत्तेर्नातोऽन्यौ चत्वार्येवेति बाह्यकाः ।
तृष्णादृङ्मानमोहास्ते ध्यायितृत्वादविद्यया ॥ ५.२१ ॥
```

The kārikā-only witness reads `द्विधोर्ध्ववृत्तेः`, but the Bhāṣya
transmits and distributively explains `द्वैधोर्ध्ववृत्तेः`: twofold movement
belongs to doubt and upward movement to conceit. The official study adopts the
Bhāṣya-supported reading while retaining the variant as an open critical-text
matter.

## 2. Sanskrit (IAST)

```text
dvaidhordhva-vṛtter nāto 'nyau catvāry eveti bāhyakāḥ |
tṛṣṇā-dṛṅ-māna-mohās te dhyāyitṛtvād avidyayā || 5.21 ||
```

The verse tests the Kāśmīra account of indeterminate roots from VAK 5.20 and
then records an alternative four-root doctrine.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dvaidhordhva-vṛtteḥ` | ablative singular compound, distributed by the Bhāṣya | because doubt's movement is divided and conceit's upward |
| `na ataḥ anyau` | negative, ablative adverb, nominative dual | therefore the other two are not [roots] |
| `catvāri eva` | nominative neuter plural numeral with restriction | four only |
| `iti bāhyakāḥ` | quotative plus nominative plural | thus the outside authorities maintain |
| `tṛṣṇā-dṛk-māna-mohāḥ` | nominative plural enumeration | craving, view, conceit, and delusion |
| `te` | nominative plural pronoun | those; those indeterminate ones |
| `dhyāyitṛ-tvāt` | ablative singular abstract noun | because of the existence of meditator-types |
| `avidyayā` | instrumental singular | through or under the power of ignorance |

The Bhāṣya applies the two members of the initial compound separately:
`dvaidha-vṛtti` to doubt and `ūrdhva-vṛtti` to conceit.

```text
# tokens: dvaidhordhva-vṛtteḥ na ataḥ anyau catvāri eva iti bāhyakāḥ tṛṣṇā-dṛk-māna-mohāḥ te dhyāyitṛ-tvāt avidyayā
```

## 4. Grammar

Divide *nāto ’nyau* into *na ataḥ anyau*. The dual *anyau* leaves two names
to supply from the Bhāṣya. Read the first compound twice, *dvaidha-vṛtteḥ*
for doubt and *ūrdhva-vṛtteḥ* for conceit. Each exclusion has its own
reason.

*Iti* closes the quotation *catvāry eva*, “just four.” *Bāhyakāḥ* identifies
the speakers. The neuter *catvāri* counts roots. The masculine *te* resumes
the four factors just named. The ablative *dhyāyitṛtvāt* introduces the
appeal to meditators. The instrumental *avidyayā* tells us what conditions all three kinds of meditator.

```nltk-fcfg
% start S
# tokens: dvaidhordhva-vṛtteḥ na ataḥ anyau catvāri eva iti bāhyakāḥ tṛṣṇā-dṛk-māna-mohāḥ te dhyāyitṛ-tvāt avidyayā
S[SEM=<(?a & ?b & ?c)>] -> EXCLUSIONS[SEM=?a] REPORT[SEM=?b] REASON[SEM=?c]
EXCLUSIONS[SEM=<(?m & ?e)>] -> REASONS[CASE=abl,SEM=?m] NEG HENCE TWO[NUM=du,SEM=?e]
REPORT[SEM=<(Count(?s,?k) & ?l(?s))>] -> FOUR[GEN=n,SEM=?k] ONLY QUOTE SPEAKERS[NUM=pl,SEM=?s] LIST[NUM=?n,GEN=?g,SEM=?l] THOSE[NUM=?n,GEN=?g]
REASON[SEM=<Under(?m,?p)>] -> WHY[CASE=abl,SEM=?m] POWER[CASE=ins,SEM=?p]
REASONS[CASE=abl,SEM=<(Moves(doubt,divided) & Moves(conceit,upward))>] -> 'dvaidhordhva-vṛtteḥ'
NEG -> 'na'
HENCE -> 'ataḥ'
TWO[NUM=du,SEM=<(-Accepts(kashmira,doubt) & -Accepts(kashmira,conceit))>] -> 'anyau'
FOUR[NUM=pl,GEN=n,SEM=<four>] -> 'catvāri'
ONLY -> 'eva'
QUOTE -> 'iti'
SPEAKERS[NUM=pl,SEM=<others>] -> 'bāhyakāḥ'
LIST[NUM=pl,GEN=m,SEM=<\s.(Accepts(s,craving) & Accepts(s,view) & Accepts(s,conceit) & Accepts(s,ignorance))>] -> 'tṛṣṇā-dṛk-māna-mohāḥ'
THOSE[NUM=pl,GEN=m] -> 'te'
WHY[CASE=abl,SEM=<meditators>] -> 'dhyāyitṛ-tvāt'
POWER[CASE=ins,SEM=<ignorance>] -> 'avidyayā'
```

```nltk-dep
'anyau' -> 'dvaidhordhva-vṛtteḥ' | 'na' | 'ataḥ' | 'bāhyakāḥ'
'bāhyakāḥ' -> 'catvāri' | 'tṛṣṇā-dṛk-māna-mohāḥ'
'catvāri' -> 'eva' | 'iti'
'tṛṣṇā-dṛk-māna-mohāḥ' -> 'te' | 'dhyāyitṛ-tvāt'
'dhyāyitṛ-tvāt' -> 'avidyayā'
```

## 5. Translation

### Literal Translation

> The other two are therefore excluded, owing to divided and upward movement.
> “Just four,” say the outside teachers. Those four are craving, view, conceit
> and delusion, on account of the meditators under the power of ignorance.

### Bhāṣya-informed study translation

> Doubt and conceit are excluded as roots because doubt moves in two
> directions and conceit moves upward. The other teachers count just four
> ethically indeterminate roots, craving, view, conceit and ignorance. They
> distinguish three kinds of meditator under the power of ignorance.

## 6. Philosophical Translation

> A root is not every factor that precedes or influences another. On one
> account, roothood belongs to a determination whose inner form is stable and
> grounding: doubt fails because it oscillates, and conceit fails because it
> elevates. The competing account points to three kinds of meditator,
> distinguished by whether craving, view, or conceit predominates, and says
> all three arise under ignorance. This offers a different ground for its
> four-root list without explaining that ground by the stability analogy.

The disagreement concerns the criterion of ground:

```text
inner form
    what is stable enough to support a field?

meditator classification
    which factors predominate in practitioners, and under what common power?
```

The two arguments are related, but the text does not make them equivalent.

## 7. Technical Vocabulary

**`Dvaidha-vṛtti` — divided movement**

Doubt alternates between opposed possibilities. The Bhāṣya makes its
`calatva`, instability, the reason it is unfit to serve as a root on the
Kāśmīra criterion.

**`Ūrdhva-vṛtti` — upward movement**

Conceit has `unnati`, self-elevation, as its defining mark. That direction is
contrasted with the downward-growing support characteristic of a root.

**`Sthira` and `adho-vṛtti` — stable and downward-moving**

The secure predicates in the Bhāṣya's ordinary-world root analogy. The
surrounding transmitted phrase is textually difficult, so no stronger
philological reconstruction is imposed here.

**`Bāhyakāḥ` — outside authorities**

Teachers outside the immediately defended Kāśmīra position. This passage does
not securely identify a more specific school, so the attribution remains
cautious.

**The four alternative roots**

```text
indeterminate craving
indeterminate view
indeterminate conceit
indeterminate ignorance
```

The verse's `te` points to the named four. The Bhāṣya's following prose
specifies their indeterminate instances, although its introductory `sa ity`
does not match the verse's pronoun exactly in the working witness.

**`Dhyāyin` — meditator**

The alternative school appeals to three manifested types: the meditator
dominated by craving, by view, or by conceit.

**`Avidyā-vaśa` — under the power of ignorance**

Ignorance is both one member of the four-root list and the common governing
condition of the other three practitioner-types. Its role is therefore not
merely serial or additive.

## 8. Logical Determination

Can conceit be a root? The first account asks how a root behaves. A root
holds steady and extends downward. Doubt wavers. Conceit elevates Consciousness,
even in someone who says “I am inferior” [as in 5.10](VAK_5.10.md#8-logical-determination).

The other teachers begin with the person meditating. What predominates in
this meditator, craving, view or conceit? Ignorance conditions all three.
That gives a fourth root without a fourth kind of meditator.

Try adding conceit to the Kāśmīra three. The total comes out right, but the
list still contains Prajñā and lacks view. Keep the speaker attached to each
claim.

```nltk-sem
exclusions : (Moves(doubt,divided) & Moves(conceit,upward) & -Accepts(kashmira,doubt) & -Accepts(kashmira,conceit))
report : (Count(others,four) & Accepts(others,craving) & Accepts(others,view) & Accepts(others,conceit) & Accepts(others,ignorance))
reason : Under(meditators,ignorance)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Moves(doubt,divided) & Moves(conceit,upward) & -Accepts(kashmira,doubt) & -Accepts(kashmira,conceit) & Count(others,four) & Accepts(others,craving) & Accepts(others,view) & Accepts(others,conceit) & Accepts(others,ignorance) & Under(meditators,ignorance))

# THEORY first
# EXPECT first T
all x.(Accepts(kashmira,x) <-> ((x = craving) | (x = ignorance) | (x = prajna)))

# THEORY add_one
# EXPECT add_one F
all x.(Accepts(others,x) <-> (Accepts(kashmira,x) | (x = conceit)))

# THEORY dispute
# EXPECT dispute T
Accepts(others,conceit) & -Accepts(kashmira,conceit)

# THEORY shared
# EXPECT shared T
all x.all y.(Dominant(x,y) -> (Under(x,ignorance) & Accepts(others,y)))

# THEORY fourth_kind
# EXPECT fourth_kind F
exists x.Dominant(x,ignorance)
```

```nltk-valuation
conceit => conceit
craving => craving
divided => divided
doubt => doubt
four => four
ignorance => ignorance
kashmira => kashmira
meditators => meditators
others => others
prajna => prajna
upward => upward
view => view
Moves => {(doubt,divided), (conceit,upward)}
Count => {(others,four)}
Accepts => {(kashmira,craving), (kashmira,ignorance), (kashmira,prajna), (others,craving), (others,view), (others,conceit), (others,ignorance)}
Under => {(meditators,ignorance), (first,ignorance), (second,ignorance), (third,ignorance)}
Dominant => {(first,craving), (second,view), (third,conceit)}
```

## 9. Interpretive Note

VAK 5.21 gives an unexpectedly exact form to the distinction between Path in
itself and Path in appearance. The Kāśmīra account looks toward the inner form
of ground: stability and supporting direction. The outside authorities point
to meditators in whom craving, view, or conceit predominates under ignorance.

```text
Path in itself
    internal organization determining the function of each moment

Path in appearance
    practitioner- and bhūmi-forms in which organization appears
```

But the verse also supplies the necessary warning: an appearing meditator is
not therefore an appearance of the true Path. Higher meditation can be
organized by craving, view, or conceit under the power of ignorance. Bhūmi as
mere attained state is insufficient; it becomes a Path-bhūmi only when its
manifest form expresses the internally adequate articulation of Path.

This makes the Aṣṭāṅga relation indispensable:

```text
Aṣṭāṅga
    supplies the inner criterion by which an aṅga has Path-function

Bhūmi
    exhibits whether that function has become achieved actuality

false meditative appearance
    exhibits attainment whose governing root is not the Path
```

The complete determination must join both tests. Inner form without appearance
has not become actual; appearance without the inner form may be an organized
product of ignorance. The Concrete Path is the identity of its rational
organization with its adequate manifestation.

The fourfold circuit is the Organon's proposed way to test that identity:

```text
hetu
    the governing root or inner generative determination

phala
    the result of practice, to be established rather than inferred merely
    from the name of a meditator type

āśraya
    Basis in which the practice is established

ālambana
    Support taken in meditation; its relation to the Condition is distinct
```

A meditative `phala` alone does not prove an adequate `hetu`. The study must
also determine the Basis, Support, and Condition of practice; here the source
specifically says that the three named meditator types arise under ignorance. Path
Objectivity must therefore validate the whole circuit.

This is Organon–Yoga reconstruction. Its textual ground is the opposition
between the Kāśmīra structural criterion and the alternative appeal to
meditator types, together with the Bhāṣya's statement that all three
types operate under ignorance.

## 10. OWL++ Seed

```ttl
vak:VAK_5_21 a vak:Karika ;
    rdfs:label "VAK 5.21" ;
    vak:continues vak:VAK_5_20 ;
    vak:hasTopic vak:CriterionOfRoothood,
                 vak:MeditatorTypeEvidence .

vak:KashmiraRootCriterion
    a vak:AttributedDoctrine ;
    vak:requires vak:Stability,
                 vak:DownwardGroundingMovement ;
    vak:excludes vak:Doubt,
                 vak:Conceit .

vak:AlternativeFourRootDoctrine
    a vak:AttributedDoctrine ;
    vak:attributedTo vak:OutsideAuthorities ;
    vak:includes vak:IndeterminateCraving,
                 vak:IndeterminateView,
                 vak:IndeterminateConceit,
                 vak:IndeterminateIgnorance ;
    vak:cites vak:ThreeAfflictedMeditatorTypes .

vak:ThreeAfflictedMeditatorTypes
    vak:includes vak:CravingDominatedMeditator,
                 vak:ViewDominatedMeditator,
                 vak:ConceitDominatedMeditator ;
    vak:governedBy vak:Ignorance .

vak:ConcretePathValidation
    vak:evaluates vak:HetuFunction,
                  vak:PhalaFunction,
                  vak:AsrayaFunction,
                  vak:AlambanaFunction ;
    vak:requiresIdentityOf vak:PathInItself,
                           vak:AdequatePathAppearance .
```

The seed preserves the two rival criteria of roothood and prevents meditative
attainment from being inferred to be Path merely from its appearance.
