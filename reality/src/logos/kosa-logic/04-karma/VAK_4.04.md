# VAK_4.04 — Is Avijñapti a Distinct Dharma?

## 1. Sanskrit (Devanāgarī)

```sanskrit
त्रिविधामलरूपोक्तिवृद्ध्यकुर्वत्पथादिभिः ।
क्षणादूर्ध्वमविज्ञप्तिः कामाप्तातीतभूतजा ॥ ४.४ ॥
```

## 2. Sanskrit (IAST)

```text
trividhāmalarūpoktivṛddhyakurvatpathādibhiḥ /
kṣaṇād ūrdhvam avijñaptiḥ kāmāptātītabhūtajā // 4.4 //
```

The first pāda is a compressed Vaibhāṣika proof-dossier for the real existence
of `avijñapti`. It invokes scriptural classifications of Form, the continuing
increase of merit, the completion of an action-path by one not personally
performing the final deed, and further related grounds. The Bhāṣya gives the Sautrāntika
reply, which cites meditation practitioners (*yogācārāḥ*) on Form born
from concentration. The term alone leaves their school affiliation open.

The second pāda turns from proof to material genealogy. It specifies how
desire realm `avijñapti` is generated after its first moment.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| trividhāmalarūpokti | compound member within an instrumental proof-list | teaching of threefold Form and uncontaminated Form |
| trividha | compound member | threefold; the three scriptural classes of Form |
| amala | compound member | stainless / uncontaminated; Bhāṣya interprets through `anāsrava` Form |
| rūpa | compound member | Form |
| ukti | compound member | statement or scriptural teaching |
| vṛddhi | compound member | increase; here continued increase of merit |
| akurvat | present active participle with privative prefix | one not personally performing the relevant final act |
| patha | compound member | path; Bhāṣya resolves it as `karmapatha`, course of action |
| ādibhiḥ | instrumental plural | by these and further grounds |
| kṣaṇāt | ablative singular | after or beyond the moment |
| ūrdhvam | adverb | subsequently; from then onward |
| avijñaptiḥ | nominative feminine singular | non-disclosing continuity; its status is disputed in the Bhāṣya |
| kāmāpta | compound adjective | belonging to or included in the desire realm |
| atīta | compound member | past |
| bhūta | compound member | Element; `mahābhūta` is supplied by the Bhāṣya |
| jā | feminine nominative singular compound ending | born from / generated from |

The first compound does not mean one undifferentiated “threefold pure Form.”
The Bhāṣya separates two scriptural claims:

```text
trividha-rūpa-ukti
    teaching of three kinds of Form

amala / anāsrava-rūpa-ukti
    teaching of Pure Form
```

The final compound is likewise commentary-resolved:

```text
kāmāpta avijñapti
    desire realm avijñapti

atīta-mahābhūta-jā
    generated from past Great Elements
```

The grammar follows the running Bhāṣya at [196|08], which has
`vṛddhyakurvat` where the separate kārikā file has `vṛddhayakurvat`.
The [prose on increase](VAK_4.04_bhasya.md#L52-L58) supplies *vṛddhi*.
The chart expands this juncture to *vṛddhi-akurvat* inside the compound.

```text
# tokens: trividha-amala-rūpa-ukti-vṛddhi-akurvat-patha-ādibhiḥ kṣaṇāt ūrdhvam avijñaptiḥ kāma-āpta-atīta-bhūta-jā
```

## 4. Grammar

The first pāda is a compressed compound governed by the instrumental plural
ending `-ādibhiḥ`; the Bhāṣya separates its grounds as teachings, increase,
the completed action-path, and further reasons. It does not print separate
`-uktyā` or `-vṛddhyā` endings. The second is a nominal predication:
`avijñaptiḥ` is qualified by `kāmāptā` and `atītabhūtajā`, with
`kṣaṇād ūrdhvam` marking the temporal frame.

The instrumental plural ends a single proof list. Its grounds support a reported thesis. The second half restricts its material account to the Desire Realm after the initial moment.

```nltk-fcfg
% start S
# tokens: trividha-amala-rūpa-ukti-vṛddhi-akurvat-patha-ādibhiḥ kṣaṇāt ūrdhvam avijñaptiḥ kāma-āpta-atīta-bhūta-jā
S[SEM=<(?proofs & ?basis)>] -> PROOFS[SEM=?proofs] BASIS[SEM=?basis]
PROOFS[SEM=<(Cites(vaibhasika,?three_forms) & Cites(vaibhasika,?pure_form) & Cites(vaibhasika,?increase) & Cites(vaibhasika,?commission) & Posits(vaibhasika,distinct_form))>] -> GROUNDS[CASE=ins, NUM=pl, SEM=?three_forms, SECOND=?pure_form, THIRD=?increase, FOURTH=?commission]
GROUNDS[CASE=ins, NUM=pl, SEM=<three_forms>, SECOND=<pure_form>, THIRD=<increase>, FOURTH=<commission>] -> 'trividha-amala-rūpa-ukti-vṛddhi-akurvat-patha-ādibhiḥ'
BASIS[SEM=<(InitiatedBy(?desire_continuity,?after_first,?past_elements))>] -> MOMENT[CASE=abl, NUM=sg] AFTER[FORM=adverb, SEM=?after_first] CONTINUITY[CASE=nom, NUM=sg, SEM=?desire_continuity] ORIGIN[CASE=nom, NUM=sg, SEM=?past_elements]
MOMENT[CASE=abl, NUM=sg] -> 'kṣaṇāt'
AFTER[FORM=adverb, SEM=<after_first>] -> 'ūrdhvam'
CONTINUITY[CASE=nom, NUM=sg, SEM=<desire_continuity>] -> 'avijñaptiḥ'
ORIGIN[CASE=nom, NUM=sg, SEM=<past_elements>] -> 'kāma-āpta-atīta-bhūta-jā'
```

```nltk-dep
'kāma-āpta-atīta-bhūta-jā' -> 'kṣaṇāt' | 'ūrdhvam' | 'avijñaptiḥ'
'trividha-amala-rūpa-ukti-vṛddhi-akurvat-patha-ādibhiḥ' -> 'kāma-āpta-atīta-bhūta-jā'
```

## 5. Translation

### Literal Translation
> [Its existence is argued] from the teaching of threefold and Pure
> Form, from increase, from the action-path of one not personally acting, and
> from further grounds. Beyond the first moment, desire realm `avijñapti` is
> born from past Great Elements.

### Bhāṣya-informed study translation

> The Vaibhāṣikas establish *avijñapti* as a distinct real Form Dharma from
> teachings on three kinds of Form and on Pure Form, the increase of
> merit, action-paths completed through another's agency, and other grounds.
> Beyond its first moment, Desire Realm *avijñapti* is born from past Great
> Elements.

## 6. Philosophical Translation

> [Existence is argued] from the teaching of threefold and Pure Form, from increase, from the action-path of one not personally acting, and from further grounds. Beyond the first moment, Desire Realm non-disclosing continuity is born from past Great Elements.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| avijñapti | non-disclosing continuity | Vaibhāṣika: distinct Form Dharma continuing beyond manifestation; Sautrāntika: no separate real entity |
| dravyataḥ | as an independently real entity | status denied by Sautrāntikas and affirmed by Vaibhāṣikas |
| dravyāntara | another distinct real entity | exact ontological commitment of the Vaibhāṣika conclusion |
| trividha-rūpa | threefold Form | visible-resistant, invisible-resistant, and invisible-non-resistant Form |
| anāsrava-rūpa | Pure Form | scriptural category claimed by Vaibhāṣikas for `avijñapti` and reinterpreted through concentration-generated Form by meditation practitioners |
| anidarśana | invisible / not visually manifest | not an object of the eye faculty |
| apratigha | non-resistant | not spatially obstructive |
| vṛddhi | increase | continuous growth of merit even while the donor's consciousness is otherwise directed |
| puṇyakriyāvastu | Thing occasioning meritorious action | a gift or other meritorious occasion whose efficacy is said to continue increasing; not the technical Basis (*āśraya*) |
| akurvat-patha | action-path of one not personally acting | completed karmapatha of an instigator after another performs the commissioned deed |
| ājñāpana-vijñapti | manifestation consisting in a command | initiating expression distinguished from the completed principal action-course |
| saṃtati-pariṇāma-viśeṣa | specific transformation of the continuum | Sautrāntika explanation of continuing karmic capacity |
| bhāvita-saṃtati | cultivated or conditioned continuum | continuum transformed by prior volition |
| kārye kāraṇopacāra | application of the cause-name to the effect | explains designation of the transformed continuum as `karmapatha` |
| āśaya | disposition / orientation | acquired Path-determination governing later conduct |
| āśraya | Basis | here the past Great Elements initiating Desire Realm `avijñapti`; also a Path Basis in the earlier debate |
| saṃniśraya | sustaining Basis | present bodily Great Elements sustaining continuation; distinct from cognitive Support (*ālambana*) |
| pravṛtti | initiation | first causal production of the non-manifest stream |
| anuvṛtti | continuation | persistence supported after initiation |
| samyagvāk | right speech | Path-member absent as present speech during samāpatti |
| samyakkarmānta | right action | Path-member absent as present bodily performance during samāpatti |
| samyagājīva | right livelihood | Path-member absent as present livelihood-activity during samāpatti |
| prātimokṣasaṃvara | disciplinary restraint | continuing restraint used as evidence in the dispute |
| setu | bridge / barrier | scriptural image of restraint preventing misconduct |

`Saṃtati-pariṇāma-viśeṣa` is not a denial of real consequence. It says:

```text
the prior action does not remain numerically identical;

the continuum is now differently capable
because that action occurred.
```

The Vaibhāṣika model is also causally articulated rather than inert: the past
producing basis and present sustaining support perform different functions.

## 8. Logical Determination

An instrumental series names the stated grounds; the second pāda predicates Desire Realm and past-Great-Element origin of non-disclosing continuity beyond the moment.

The donor and the instigator raise a common question about delayed efficacy. The schools disagree about a distinct Form dharma. The final Vaibhāṣika account also distinguishes an initiating Basis from a sustaining one.

```nltk-sem
proofs : Cites(vaibhasika,three_forms) & Cites(vaibhasika,pure_form) & Cites(vaibhasika,increase) & Cites(vaibhasika,commission) & Posits(vaibhasika,distinct_form)
basis : InitiatedBy(desire_continuity,after_first,past_elements)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Cites(vaibhasika,three_forms) & Cites(vaibhasika,pure_form) & Cites(vaibhasika,increase) & Cites(vaibhasika,commission) & Posits(vaibhasika,distinct_form)) & (InitiatedBy(desire_continuity,after_first,past_elements))

# THEORY two_accounts
# EXPECT two_accounts T
Posits(vaibhasika,distinct_form) & Posits(sautrantika,changed_continuum)

# THEORY efficacy_requires_separate_form
# EXPECT efficacy_requires_separate_form F
all x.(Accepts(x,efficacy) -> Posits(x,distinct_form))

# THEORY belief_completes_deed
# EXPECT belief_completes_deed F
all x.(Believed(x) -> Completed(x))

# THEORY sustaining_basis
# EXPECT sustaining_basis T
SustainedBy(desire_continuity,present_elements) & -SustainedBy(desire_continuity,past_elements)
```

```nltk-valuation
vaibhasika => vaibhasika_d
three_forms => three_forms_d
pure_form => pure_form_d
increase => increase_d
commission => commission_d
desire_continuity => desire_continuity_d
after_first => after_first_d
past_elements => past_elements_d
present_elements => present_elements_d
efficacy => efficacy_d
sautrantika => sautrantika_d
distinct_form => distinct_form_d
changed_continuum => changed_continuum_d
commissioned_deed => commissioned_deed_d
mistaken_case => mistaken_case_d
Cites => {(vaibhasika_d,three_forms_d), (vaibhasika_d,pure_form_d), (vaibhasika_d,increase_d), (vaibhasika_d,commission_d)}
InitiatedBy => {(desire_continuity_d,after_first_d,past_elements_d)}
SustainedBy => {(desire_continuity_d,present_elements_d)}
Accepts => {(vaibhasika_d,efficacy_d), (sautrantika_d,efficacy_d)}
Posits => {(vaibhasika_d,distinct_form_d), (sautrantika_d,changed_continuum_d)}
Completed => {commissioned_deed_d}
Believed => {mistaken_case_d,commissioned_deed_d}
```

## 9. Interpretive Note

**Translation note.** The attribution to the Vaibhāṣikas is explicit in the Bhāṣya, which argues for *avijñapti* as a distinct real Form Dharma. Further examples include restraint and the completeness of the Noble Eightfold Path. In the material genealogy, the Bhāṣya distinguishes past Great Elements as the initiating Basis from present bodily Great Elements as the sustaining Basis. The bracketed conclusion, the separation of the two Form teachings, the reference of `patha` to an action-path, and the expansion of `bhūta` to Great Elements are supplied by the Bhāṣya.

The Bhāṣya presents two explanations of continuity. The Vaibhāṣikas defend
`avijñapti` as a distinct real Form Dharma; the Sautrāntikas explain the
cited cases through a specific transformation of the continuum. The Path,
restraint, merit, and commissioned-action examples are arguments within this
dispute, not a general claim that one account applies to every kind of action.

### Bhāṣya-Based Synthesis

The first pāda records the Vaibhāṣika grounds for affirming `avijñapti`;
the Bhāṣya then gives the Sautrāntika replies and their account of continuum
transformation. The second pāda states the Vaibhāṣika account of the
Desire Realm `avijñapti`: past Great Elements initiate it, while present
bodily Great Elements sustain its continuation. The cited Path and
restraint examples test how the schools explain conduct when no corresponding
bodily or verbal action is presently performed.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix path: <http://127.0.0.1:3000/path#> .
@prefix logic: <http://127.0.0.1:3000/logic#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

vak:VAK_4_04
    a vak:Karika ;
    rdfs:label "VAK 4.04" ;
    vak:continues vak:VAK_4_03 ;
    vak:belongsTo karma:AbhidharmaKarmaSection ;
    vak:hasTopic karma:AvijnaptiExistenceControversy,
        karma:ContinuumTransformation,
        path:EightfoldPathCompleteness .

karma:VaibhasikaAvijnapti
    a karma:DistinctNonManifestMaterialDharma ;
    logic:explains karma:MeritIncrease,
        karma:CommissionedActionPath,
        karma:RestraintContinuity,
        path:EightfoldPathCompleteness .

karma:SautrantikaContinuity
    a logic:GeneticContinuityModel ;
    logic:hasOperation karma:SpecificContinuumTransformation ;
    logic:doesNotRequire karma:DistinctNonManifestMaterialDharma .

karma:SpecificContinuumTransformation
    logic:modifies karma:FutureProducingCapacity .

path:PathEntry
    logic:transforms path:Disposition,
        path:Basis ;
    logic:governs path:FutureRightSpeech,
        path:FutureRightAction,
        path:FutureRightLivelihood .

karma:DesireDomainAvijnapti
    logic:hasProducingBasis karma:PastGreatPrinciples ;
    logic:hasSustainingSupport karma:PresentBodilyGreatPrinciples .

organon:AvijnaptiTrial
    a organon:InterpretiveModel ;
    logic:contrasts karma:DistinctNonManifestMaterialDharma,
        karma:SpecificContinuumTransformation ;
    organon:isNotPrimaryDoctrine true .
```
