# VAK_5.18 — Support and Association as Distinct Adherence

## 1. Sanskrit (Devanāgarī)

```sanskrit
नानास्रवोर्ध्वविषयाः अस्वीकाराद् विपक्षतः ।
येन यः संप्रयुक्तस्तु स तस्मिन् संप्रयोगतः ॥ ५.१८ ॥
```

## 2. Sanskrit (IAST)

```text
nānāsravordhva-viṣayāḥ asvīkārād vipakṣataḥ |
yena yaḥ saṃprayuktas tu sa tasmin saṃprayogataḥ || 5.18 ||
```

The verse states exceptions to VAK 5.17's general rule of adherence through
Support and then establishes adherence through conjunction as a second,
distinct relation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `na` | negative particle | not [adhere through Support] |
| `anāsrava-ūrdhva-viṣayāḥ` | nominative plural masculine compound | those whose Conditions are uncontaminated or higher |
| `a-svīkārāt` | ablative singular | because of non-appropriation |
| `vipakṣataḥ` | ablative used causally | because of being opposed or counteractive |
| `yena` | instrumental singular correlative pronoun | with whichever [dharma] |
| `yaḥ` | nominative singular masculine | whichever [anuśaya] |
| `saṃprayuktaḥ` | nominative singular masculine past participle | conjoined, associated |
| `tu` | adversative or restrictive particle | but; with a qualification |
| `saḥ` | nominative singular masculine correlative pronoun | that [anuśaya] |
| `tasmin` | locative singular | in that [dharma] |
| `saṃprayogataḥ` | ablative used adverbially | by way of conjunction |

Padaccheda: `na | anāsrava-ūrdhva-viṣayāḥ | a-svīkārāt |
vipakṣataḥ | yena | yaḥ | saṃprayuktaḥ | tu | saḥ | tasmin |
saṃprayogataḥ`. The opening `nānāsrava-` is the sandhi of
`na + anāsrava-`; the verb `anuśerate` continues from 5.17.

The initial sandhi resolves as `na + anāsrava`, not as an independent word
`nānā`. The verb `anuśerate`, “adhere,” is carried forward from VAK 5.17.

```text
# tokens: na anāsrava-ūrdhva-viṣayāḥ a-svīkārāt vipakṣataḥ yena yaḥ saṃprayuktaḥ tu saḥ tasmin saṃprayogataḥ
```

## 4. Grammar

Separate *na* from *anāsrava*. Supply *anuśerate* and *ālambanataḥ* from
5.17. The negation falls on adherence through Support. The anuśaya still
takes the higher or uncontaminated Condition as Support. *Asvīkārāt* and
*vipakṣataḥ* give the two reasons it finds no footing there.

Follow two pronouns at a time. *Yaḥ … saḥ* picks out the anuśaya. *Yena …
tasmin* picks out the dharma, first in the instrumental with *saṃprayuktaḥ*,
then in the locative with the understood singular *anuśete*. The Bhāṣya
reads *tu* as a restriction, “as long as it remains unabandoned.”

```nltk-fcfg
% start S
# tokens: na anāsrava-ūrdhva-viṣayāḥ a-svīkārāt vipakṣataḥ yena yaḥ saṃprayuktaḥ tu saḥ tasmin saṃprayogataḥ
S[SEM=<(?a & ?b)>] -> EXCLUSION[SEM=?a] RULE[SEM=?b]
EXCLUSION[SEM=<(?x & Ground(?a) & Ground(?b))>] -> NEG EXCEPT[NUM=pl,SEM=?x] FIRST[CASE=abl,SEM=?a] SECOND[SEM=?b]
RULE[SEM=<all x.all y.((?j(x,y) & Remains(x)) -> ?m(x,y))>] -> WITH[CASE=ins,NUM=?d] WHICH[CASE=nom,NUM=?n] JOINED[NUM=?n,SEM=?j] BUT THAT[NUM=?n,CASE=nom] THERE[NUM=?d,CASE=loc] THROUGH[SEM=?m]
NEG -> 'na'
EXCEPT[NUM=pl,SEM=<(Excluded(pure) & Excluded(higher))>] -> 'anāsrava-ūrdhva-viṣayāḥ'
FIRST[CASE=abl,SEM=<unappropriated>] -> 'a-svīkārāt'
SECOND[SEM=<opposed>] -> 'vipakṣataḥ'
WITH[CASE=ins,NUM=sg] -> 'yena'
WHICH[CASE=nom,NUM=sg] -> 'yaḥ'
JOINED[NUM=sg,SEM=<Joined>] -> 'saṃprayuktaḥ'
BUT -> 'tu'
THAT[CASE=nom,NUM=sg] -> 'saḥ'
THERE[CASE=loc,NUM=sg] -> 'tasmin'
THROUGH[SEM=<ByConjunction>] -> 'saṃprayogataḥ'
```

```nltk-dep
'anāsrava-ūrdhva-viṣayāḥ' -> 'na' | 'a-svīkārāt' | 'vipakṣataḥ' | 'saṃprayuktaḥ'
'saṃprayuktaḥ' -> 'yena' | 'yaḥ' | 'tu' | 'saḥ'
'saḥ' -> 'tasmin' | 'saṃprayogataḥ'
```

## 5. Translation

### Literal Translation

> Those whose Conditions are uncontaminated or higher do not [adhere in them],
> because of non-appropriation and because [those Conditions] stand opposed.
> But whichever [anuśaya] is conjoined with a [dharma], it adheres in that
> [dharma] by conjunction.

### Bhāṣya-informed study translation

> Anuśayas that take an uncontaminated or higher Condition as Support do not
> adhere there through Support. Those Conditions are unappropriated and oppose
> the afflictions. An anuśaya adheres through conjunction to the dharma with
> which it is conjoined for as long as it remains unabandoned.

## 6. Philosophical Translation

> To cognize a Support is not necessarily to establish oneself within it.
> An affliction can refer to nirvāṇa, path, or a higher level while failing to
> appropriate that Support as a field in which it can reproduce itself. Such a
> Support opposes the affliction and denies it footing. Conjunction is different:
> an unabandoned affliction belongs internally to the dharmas with which it
> co-arises, not because it takes them as its Support, but because together they
> constitute one afflicted event.

The verse differentiates:

```text
reference
    what cognition takes as Support

appropriation
    what affliction can incorporate as its field

conjunction
    what co-constitutes the afflicted event
```

The text specifically denies that reference alone entails afflictive footing;
conjunction is established by a different relation.

## 7. Technical Vocabulary

**`Anāsrava-viṣaya` — having an uncontaminated Condition**

False view, doubt, or ignorance may take nirvāṇa or Path as Condition. Yet the
affliction does not thereby adhere in the uncontaminated Condition. VAK 5.18 thus
distinguishes having an `ālambana` from finding afflictive footing in it.

**`Ūrdhva-viṣaya` — having a higher level as Condition**

A lower-level cognition may be directed toward a higher `bhūmi`. Aspiration
toward that level is wholesome `dharmacchanda`, not necessarily attachment;
the higher level remains opposed to lower-level affliction.

**`Svīkāra / asvīkāra` — appropriation / non-appropriation**

The Bhāṣya says that self-view and craving appropriate a Thing, allowing
other anuśayas to follow and settle there like dust on damp cloth.
Uncontaminated dharmas and higher levels do not enter this appropriative
structure.

**`Vipakṣa` — counteragent or opposing factor**

Nirvāṇa and path oppose the afflictions directed toward them; a higher level
opposes afflictions of a lower level. A Support can therefore be cognitively
present while functionally preventing the affliction's establishment.

**`Pratiṣṭhā` — footing or establishment**

The Bhāṣya's image is that the afflictions gain no footing on these Supports,
as feet gain no footing on a heated stone. Objective direction is compatible
with failure of inherence.

**`Ānuguṇya` — conformity or congeniality**

An alternative explanation, attributed only to “others,” reads `anuśaya` here
through congeniality: the uncontaminated and higher Supports are not congenial
to the relevant afflictions.

**`Saṃprayogataḥ anuśayana` — adherence through conjunction**

An unabandoned anuśaya adheres to the dharma with which it is conjoined. This
is an internal event-relation rather than an intentional relation toward a
Support.

**`Visabhāgadhātu / visabhāgabhūmi` — different domain / different level**

The closing question excludes anuśayas universally ranging toward a different
domain, then answers with universally ranging anuśayas directed toward a
different level. The distinction is stated in the Sanskrit and corroborated
by the Chinese parallel; because the Sanskrit is compressed, the exact scope
of the implied same-domain case remains an inference.

## 8. Logical Determination

Return to the view in 5.17. Suppose it arises at the first meditation and
takes the second as Support. Both belong to the Form Realm. The level has
changed even though the realm has stayed the same. The view does not adhere
through Support to that higher level. While unabandoned it does adhere
through conjunction to the Feeling arising with it.

Try substituting the Support for the conjoined dharma. That puts the
adherence in the wrong place. The model also tests the force of *tu* by
asking whether a record of conjunction suffices after abandonment.

```nltk-sem
exclusion : (Excluded(pure) & Excluded(higher) & Ground(unappropriated) & Ground(opposed))
rule : all x y.((Joined(x,y) & Remains(x)) -> ByConjunction(x,y))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Excluded(pure) & Excluded(higher) & Ground(unappropriated) & Ground(opposed) & all x y.((Joined(x,y) & Remains(x)) -> ByConjunction(x,y)))

# THEORY exceptions
# EXPECT exceptions T
all x.all y.((Takes(x,y) & Excluded(y)) -> -BySupport(x,y))

# THEORY same_realm
# EXPECT same_realm T
InRealm(first,form) & InRealm(higher,form) & At(view,first) & Takes(view,higher)

# THEORY transfer
# EXPECT transfer F
all x.all y.(Takes(x,y) -> BySupport(x,y))

# THEORY wrong_place
# EXPECT wrong_place F
ByConjunction(view,higher) & Joined(view,feeling)

# THEORY qualification
# EXPECT qualification F
all x.all y.(Joined(x,y) -> ByConjunction(x,y))
```

```nltk-valuation
feeling => feeling
first => first
form => form
higher => higher
opposed => opposed
pure => pure
unappropriated => unappropriated
view => view
Excluded => {pure, higher}
Ground => {unappropriated, opposed}
Takes => {(view,higher), (doubt,pure), (attachment,ordinary)}
BySupport => {(attachment,ordinary)}
InRealm => {(first,form), (higher,form)}
At => {(view,first)}
Joined => {(view,feeling), (abandoned,former_feeling)}
Remains => {view}
ByConjunction => {(view,feeling)}
```

## 9. Interpretive Note

VAK 5.18 clarifies the higher Objectivity of Path more forcefully than an
image of ascent alone could do. A higher Path-bhūmi is not merely a more remote
Condition represented from below. It has achieved actuality as `vipakṣa`: its
determinate form actively excludes the lower affliction from establishing
itself there.

```text
lower affliction
    can refer to higher Objectivity

higher Objectivity
    cannot be appropriated as the affliction's dwelling
    because it is the counteragent to that affliction
```

This is why `ālambana` and `āśraya` cannot be collapsed. Path can be the
Support of an afflicted cognition without becoming the concrete
Basis in which that affliction inheres. The distinction is not the old
external opposition of Subject and Object. It is an internal discrimination
within the Product between objective reference and achieved ground.

All four determinations are present in this higher Path relation:

```text
hetu
    Path as counteracting reason that prevents afflicted establishment

phala
    non-adherence of the affliction and the possible higher determination

āśraya
    higher bhūmi as achieved Basis, unavailable as a Basis for lower affliction

ālambana
    that same Path or higher level as objectively apprehended truth-field
```

The same determination can therefore stand as `ālambana` for the lower
cognition while refusing to serve as its `āśraya`. In its own achieved
actuality it functions as counteracting `hetu`, whose `phala` is the failure of
affliction to gain footing and the opening of wholesome aspiration.

Conjunction adds the complementary side. When an unabandoned anuśaya is
conjoined with dharmas, it becomes immanent in their event-complex. Thus the
Product contains both outward objective reference and inward constitutive
participation, but the two are governed by different relations.

This is Organon reconstruction. Its textual ground is the distinction between
`ālambanataḥ` and `saṃprayogataḥ`, the Bhāṣya's account of appropriation and
counteragency, and its restriction to the unabandoned anuśaya.

## 10. OWL++ Seed

```ttl
vak:VAK_5_18 a vak:Karika ;
    rdfs:label "VAK 5.18" ;
    vak:continues vak:VAK_5_17 ;
    vak:hasTopic vak:SupportAdherenceException,
                 vak:ConjunctiveAdherence .

vak:ConditionRelation a owl:ObjectProperty .
vak:SupportReference a owl:ObjectProperty .
vak:AfflictiveAppropriation a owl:ObjectProperty .
vak:EventConjunction a owl:ObjectProperty .

vak:UncontaminatedOrHigherSupport
    vak:counteragentTo vak:RelevantAffliction ;
    vak:notAppropriableBy vak:RelevantAffliction .

vak:SupportAdherenceExceptionRule a vak:ExceptionRule ;
    vak:requires vak:UncontaminatedOrHigherSupport,
                 vak:NonAppropriation,
                 vak:CounteragentRelation ;
    vak:produces vak:NoAfflictiveFooting .

vak:DifferentLevelUniversalAnusaya
    vak:classifiedApartFrom vak:DifferentDomainUniversalAnusaya ;
    vak:canAdhereBy vak:EventConjunction ;
    vak:doesNotAdhereBy vak:SupportAdherence .

vak:ConjunctiveAdherenceRule a vak:RelationRule ;
    vak:requires vak:EventConjunction,
                 vak:UnabandonedAnusaya ;
    vak:produces vak:ConjunctiveAdherence .

vak:HigherPathObjectivity
    vak:articulates vak:HetuFunction,
                    vak:PhalaFunction,
                    vak:AsrayaFunction,
                    vak:AlambanaFunction .
```

The seed keeps Condition, Support, appropriation, and conjunction distinct. It permits
Path to be an afflicted cognition's Support without treating Path as the Basis
in which that affliction is established.
