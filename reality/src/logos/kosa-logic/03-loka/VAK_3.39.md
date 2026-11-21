# VAK_3.39 — Morsel Nutriment and Sustaining Efficacy

## 1. Sanskrit (Devanāgarī)

```sanskrit
कवडीकार आहारः कामे त्र्यायतनात्मकः ।
न रूपायतनं तेन स्वाक्षमुक्ताननुग्रहात् ॥ ३.३९ ॥
```

## 2. Sanskrit (IAST)

```text
kavaḍīkāra āhāraḥ kāme tryāyatanātmakaḥ /
na rūpāyatanaṃ tena svākṣamuktānanugrahāt // 3.39 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| kavaḍīkāra | nominative masculine singular in compound relation | morsel-making; material nutriment taken in gross or subtle form |
| āhāraḥ | nominative masculine singular | nutriment; that which sustains |
| kāme | locative singular | in the desire realm |
| tryāyatanātmakaḥ | nominative masculine singular compound adjective | constituted by three Essences |
| na | negative particle | excludes visible Form from nutriment |
| rūpāyatanam | nominative neuter singular | the visible-Form Essence |
| tena | instrumental singular pronoun used consequentially | therefore / for that reason |
| svākṣa | compound member; `sva` + `akṣa` | its own Faculty, namely the eye |
| mukta | compound member | the liberated; specified as non-returners and arhats in the Bhāṣya |
| ananugrahāt | ablative singular of negative abstract | because of not supporting or benefiting |

The three Essences are not named in the Kārikā. The Bhāṣya specifies them as
odor, taste, and tangible. It also controls the dense final compound through
the functional criterion of `anugraha`, sustaining support.

**Grammar tokens.** The compounds are opened with editorial hyphens; the
transmitted verse remains unchanged. The final compound is kept together so
the chart does not hide its interpretive difficulty.

```text
# tokens: kavaḍīkāra āhāraḥ kāme tri-āyatana-ātmakaḥ na rūpa-āyatanam tena sva-akṣa-mukta-an-anugrahāt
```

## 4. Grammar

The first hemistich defines the realm and constitution of morsel nutriment:

```text
kavaḍīkāraḥ āhāraḥ
    kāme
    tri-āyatana-ātmakaḥ

morsel nutriment
    [exists] in the desire realm
    and is constituted by three Essences
```

The second hemistich excludes a plausible fourth sphere:

```text
rūpa-āyatanam [āhāraḥ] na
    = the visible-Form Essence is not nutriment

tena sva-akṣa-mukta-an-anugrahāt
    = because it does not provide the relevant support
      to its own Faculty or to the liberated
```

The Bhāṣya explains the causal phrase by first defining nutriment as what
supports the Faculties and their Great Elements, and then testing visible Form
against that definition.

The chart connects `āhāraḥ` with its masculine singular three-Essence
predicate, and retains the locative desire-realm term. The final compound is
one ablative token; `SUPPLIED=prose` marks the Bhāṣya's two tests—own Faculty
and liberated persons—rather than pretending that the grammar has resolved
its difficult internal structure. `TOPIC` keeps the visible-Form exclusion
and its supplied reasons together. The Bhāṣya, not the verse alone, names
the three Essences.

```nltk-fcfg
% start S
# tokens: kavaḍīkāra āhāraḥ kāme tri-āyatana-ātmakaḥ na rūpa-āyatanam tena sva-akṣa-mukta-an-anugrahāt
S[SEM=<(?morsel & ?exclusion)>] -> MORSEL[SEM=?morsel] EXCLUSION[TOPIC=?t, SEM=?exclusion]
MORSEL[SUPPLIED=prose, SEM=<(?morsel(?subject) & ?realm(?subject) & ?three(?subject))>] -> MORSEL_WORD[FORM=transmitted] NUTRIMENT[CASE=nom, NUM=?n, GENDER=?g, SEM=?subject, PRED=?morsel] DESIRE[CASE=loc, NUM=sg, SEM=?realm] THREE_ESSENCES[CASE=nom, NUM=?n, GENDER=?g, SEM=?three]
MORSEL_WORD[FORM=transmitted] -> 'kavaḍīkāra'
NUTRIMENT[CASE=nom, NUM=sg, GENDER=masc, SEM=<morsel_group>, PRED=<\x.MorselNutriment(x)>] -> 'āhāraḥ'
DESIRE[CASE=loc, NUM=sg, SEM=<\x.InDesireRealm(x)>] -> 'kāme'
THREE_ESSENCES[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.ThreeEssences(x)>] -> 'tri-āyatana-ātmakaḥ'
EXCLUSION[TOPIC=?t, SUPPLIED=prose, SEM=<( -MorselNutriment(?form) & ?reason(?form))>] -> NOT FORM_ESSENCE[CASE=nom, NUM=sg, GENDER=neut, TOPIC=?t, SEM=?form] THEREFORE REASON[CASE=abl, NUM=sg, SEM=?reason]
NOT -> 'na'
FORM_ESSENCE[CASE=nom, NUM=sg, GENDER=neut, TOPIC=visible_form, SEM=<visible_form_essence>] -> 'rūpa-āyatanam'
THEREFORE -> 'tena'
REASON[CASE=abl, NUM=sg, SEM=<\x.(NoOwnFacultyBenefit(x) & NoLiberatedBenefit(x))>] -> 'sva-akṣa-mukta-an-anugrahāt'
```

```nltk-dep
'āhāraḥ' -> 'kavaḍīkāra' | 'kāme' | 'tri-āyatana-ātmakaḥ' | 'rūpa-āyatanam'
'rūpa-āyatanam' -> 'na' | 'tena' | 'sva-akṣa-mukta-an-anugrahāt'
```

The root spans all eight tokens. The dependency analysis is a structural
proposal, not an independent resolution of the final compound.

## 5. Translation

### Literal Translation
> Morsel nutriment in the desire realm is constituted by three Essences. The
> visible-Form Essence is not [nutriment], because it does not support its own
> Faculty or the liberated.

### Bhāṣya-informed study translation

> In the desire realm, morsel nutriment consists of three Essences. It is not
> the Form Essence, because [it] does not nourish its own Faculty or the
> liberated.

## 6. Philosophical Translation

> Nutriment is determined by sustaining efficacy, not by appearance or by the
> ordinary name “food.” Odor, taste, and tangible enter the material economy
> of Desire Realm embodiment; visible Form does not. Even when an appearance
> delights, the operative support lies in the contact through which it is felt.
> The World persists not by consuming images of things, but through determinate
> relations that actually maintain its embodied Faculties and their ground.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| kavaḍīkārāhāra | morsel nutriment | first of the four nutriments; gross or subtle material support |
| audārika | gross / coarse | ordinary form of morsel nutriment |
| sūkṣma | subtle | sustaining material influence not necessarily coarsely swallowed |
| kāmadhātu | desire realm | sole realm in which morsel nutriment occurs |
| tryāyatanātmaka | constituted by three Essences | odor, taste, and tangible |
| gandhāyatana | odor Essence | first constituent of morsel nutriment |
| rasāyatana | taste Essence | second constituent of morsel nutriment |
| spraṣṭavyāyatana | tangible Essence | third constituent of morsel nutriment |
| rūpāyatana | visible-Form Essence | explicitly excluded from nutriment |
| abhyavaharaṇa | ingestion / taking in | ordinary operation associated with morsel nutriment |
| gandhāhāra | subsisting on odor | explanation of subtle nutriment for intermediate beings |
| niḥṣyanda | residual outflow | said to be absent for gods and primordial beings receiving subtle nutriment |
| anugraha | sustaining support / benefit | decisive criterion for technical nutriment |
| indriya | Faculty | one class of structures sustained by nutriment |
| mahābhūta | Great Element | material basis sustained together with the Faculties |
| sukhavedanīya sparśa | pleasant-feeling-producing contact | actual nutriment when attractive appearance occasions pleasure |
| ālambana | Support | role of visible Form relative to pleasant Contact |
| mukta | liberated person | non-returner or arhat used to test the alleged sustaining power of appearance |

The definition is functional:

```text
āhāra
    = yad indriya-mahābhūtānām anugrahāya saṃvartate

nutriment
    = what conduces to sustaining the Faculties and Great Elements
```

## 8. Logical Determination

**Reading the verse formula.** Morsel nutriment is in the desire realm and
constituted by three Essences; visible Form is excluded, with reasons
compressed in the final compound. The predicates for the two tests encode the
paired Bhāṣya's reading, which remains provisional.

```nltk-sem
morsel : MorselNutriment(morsel_group) & InDesireRealm(morsel_group) & ThreeEssences(morsel_group)
exclusion : -MorselNutriment(visible_form_essence) & (NoOwnFacultyBenefit(visible_form_essence) & NoLiberatedBenefit(visible_form_essence))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MorselNutriment(morsel_group) & InDesireRealm(morsel_group) & ThreeEssences(morsel_group)) & (-MorselNutriment(visible_form_essence) & (NoOwnFacultyBenefit(visible_form_essence) & NoLiberatedBenefit(visible_form_essence)))

# THEORY named_constituents
# EXPECT named_constituents T
all x.(ConstituentOf(x,morsel_group) <-> (x = odor_essence | x = taste_essence | x = tangible_essence))

# THEORY visible_form_excluded
# EXPECT visible_form_excluded T
-ConstituentOf(visible_form_essence,morsel_group) & -MorselNutriment(visible_form_essence)

# THEORY support_and_nutriment
# EXPECT support_and_nutriment T
TakesAsSupport(pleasant_contact,visible_form) & Nutriment(pleasant_contact) & -Nutriment(visible_form)

# THEORY support_implies_nutriment
# EXPECT support_implies_nutriment F
all x.all y.(TakesAsSupport(x,y) -> Nutriment(y))

# THEORY example_liberated
# EXPECT example_liberated T
Liberated(viewer) & Sees(viewer,pleasing_food) & -ReceivesAffectiveBenefit(viewer,pleasing_food)
```

```nltk-valuation
morsel_group => morsel_group_d
visible_form_essence => visible_essence_d
odor_essence => odor_d
taste_essence => taste_d
tangible_essence => tangible_d
pleasant_contact => pleasant_contact_d
visible_form => visible_form_d
viewer => viewer_d
pleasing_food => pleasing_food_d
MorselNutriment => {morsel_group_d}
InDesireRealm => {morsel_group_d}
ThreeEssences => {morsel_group_d}
NoOwnFacultyBenefit => {visible_essence_d}
NoLiberatedBenefit => {visible_essence_d}
ConstituentOf => {(odor_d,morsel_group_d),(taste_d,morsel_group_d),(tangible_d,morsel_group_d)}
TakesAsSupport => {(pleasant_contact_d,visible_form_d)}
Nutriment => {morsel_group_d,pleasant_contact_d}
Liberated => {viewer_d}
Sees => {(viewer_d,pleasing_food_d)}
ReceivesAffectiveBenefit => {(other_viewer_d,pleasing_food_d)}
```

**What the checks say.** The valuation explicitly lists odor, taste, and
tangible as the three constituent Essences and excludes visible Form. The
biconditional tests the list in this finite model; the verse's
`ThreeEssences` predicate is stipulated rather than derived by the grammar.
The Bhāṣya's gross/subtle examples and its function-based account are source
claims being modeled, not empirical measurements established by the model.

The illustrative Contact takes visible Form as **Support** (*ālambana*),
while the Contact is the nutriment in that explanation. A Support of an
operation is not thereby identical to its nourishing factor. In particular,
Contact is the second of the four nutriments; the example does not treat it
as a constituent of morsel nutriment. The liberated viewer is a stipulated
example of the Bhāṣya's test, not a claim that liberated persons need no
material nutriment.

The Bhāṣya enumerates morsel nutriment, Contact, mental volition, and
Vijñāna as the four nutriments, but this unit develops only the first. Its
pleasure clause and the final compound's precise interpretation remain
provisional in the paired study.

## 9. Interpretive Note

**Translation note.** The three Essences are smell, taste, and tangible, and morsel
nutriment occurs only in the desire realm; it may be gross or subtle, including
sustaining influences not literally swallowed. Visible Form is not nutriment because
it does not support even its own Faculty, the eye, in ingestion. If attractive food
occasions pleasure through seeing, the nourishing factor is
pleasant-feeling-producing Contact taking that Form as Support, not visible Form
itself; the liberated may see pleasing food without receiving that sustaining
benefit. The identification of the three Essences, the gross/subtle distinction, the
functional definition of nutriment, and the contact analysis are Bhāṣya
determinations.

The verse distinguishes the visible Support of pleasant
Contact from the factors that materially or affectively sustain life. Visible
appearance alone is not nutriment; the Bhāṣya's criterion is sustaining
function. This project-level reading treats the analysis as role-sensitive
discrimination, not as a software theory supplied by the source.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_39
    a vak:Karika ;
    vak:continues vak:VAK_3_38 ;
    vak:defines vak:MorselNutriment ;
    vak:excludes vak:VisibleFormFromMorselNutriment .

vak:MorselNutriment
    vak:hasRealm vak:DesireRealm ;
    vak:hasConstituentEssence vak:OdorEssence,
        vak:TasteEssence, vak:TangibleEssence ;
    vak:mayHaveMode vak:Gross, vak:Subtle ;
    vak:hasFunction vak:SustainingFacultiesAndGreatElements .

vak:VisibleForm
    vak:hasRole vak:Support ;
    vak:lacksFunction vak:SustainingOwnFaculty ;
    vak:isNot vak:MorselNutriment .

vak:PleasantFeelingProducingContact
    vak:mayHaveSupport vak:VisibleForm ;
    vak:mayHaveFunction vak:AffectiveNutriment .

organon:FunctionalNutrimentDiscrimination
    a organon:ProjectInterpretation ;
    organon:distinguishes organon:DisplayedContent,
        organon:Support, organon:NourishingOperation,
        organon:SustainingEffect ;
    organon:rejects organon:SurfaceNounAsFinalSemanticClassification .
```
