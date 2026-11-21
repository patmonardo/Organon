# VAK_3.31 — Feeling-Bearing Contact

## 1. Sanskrit (Devanāgarī)


```sanskrit
विद्याविद्येतरस्पर्शाः अमलक्लिष्टशेषिताः ।
व्यापादानुनयस्पर्शौ सुखवेद्यादयस्त्रयः ॥ ३.३१ ॥
```

## 2. Sanskrit (IAST)


```text
vidyāvidyetarasparśāḥ amalakliṣṭaśeṣitāḥ /
vyāpādānunayasparśau sukhavedyādayas trayaḥ // 3.31 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| vidyāsparśa | nominative masculine singular within coordinated compound | Contact associated with knowledge |
| avidyāsparśa | nominative masculine singular within coordinated compound | Contact associated with ignorance |
| itarasparśa | nominative masculine singular within coordinated compound | other Contact; explicitly neither-vidyā-nor-avidyā in the Bhāṣya |
| amala | predicate adjective within coordinated compound | stainless; glossed as without Influx (`anāsrava`) |
| kliṣṭa | predicate adjective | afflicted; associated with avidyā |
| śeṣita | predicate adjective | remaining; neither of the first two classes |
| vyāpādasparśa | nominative masculine singular within dual compound | Contact associated with ill-will |
| anunayasparśa | nominative masculine singular within dual compound | Contact associated with attachment |
| sukhavedya | nominative masculine singular | Contact bearing or conducive to pleasant feeling |
| ādayaḥ | nominative masculine plural | those beginning with; includes painful and neutral feeling-bearing Contacts |
| trayaḥ | nominative masculine plural numeral | three feeling-bearing classes |

The Kārikā superimposes several classifications upon the same contact-field;
it does not state a new temporal sequence.

**Grammar tokens.** The compounds are opened with editorial hyphens; the
transmitted verse above is unchanged. `ādayaḥ` says “beginning with”; the
other two Feeling classes are supplied by the Bhāṣya.

```text
# tokens: vidyā-avidyā-itara-sparśāḥ amala-kliṣṭa-śeṣitāḥ vyāpāda-anunaya-sparśau sukha-vedya-ādayaḥ trayaḥ
```

## 4. Grammar


The first line correlates two threefold classifications:

```text
vidyā-sparśaḥ
    amalaḥ

avidyā-sparśaḥ
    kliṣṭaḥ

itara-sparśaḥ
    śeṣitaḥ
```

> Knowledge-Contact, ignorance-Contact, and other Contact are respectively
> stainless, afflicted, and remaining.

The second line adds a dual and a triple classification:

```text
vyāpāda-sparśaḥ
anunaya-sparśaḥ
    [dvau]

sukha-vedya-ādayaḥ
    trayaḥ
```

> There are Contacts of ill-will and attachment, and three beginning with
> pleasant-feeling-bearing Contact.

The Bhāṣya expands the latter three as pleasant, painful, and
neither-painful-nor-pleasant feeling-bearing contact.

The feature chart keeps the two plural compounds, the dual Contact
compound, and the plural Feeling expression distinct. `NUM` and `GENDER`
connect the Feeling expression with its numeral. `SUPPLIED=prose` marks the
respective correlation interpreted through the Bhāṣya. The semantic
predicates describe kinds of Contact; the group-level `ThreeFeelingKinds`
does not itself enumerate the three kinds.

```nltk-fcfg
% start S
# tokens: vidyā-avidyā-itara-sparśāḥ amala-kliṣṭa-śeṣitāḥ vyāpāda-anunaya-sparśau sukha-vedya-ādayaḥ trayaḥ
S[SEM=<(?association & ?orientation & ?feeling)>] -> ASSOCIATION[SEM=?association] ORIENTATION[SEM=?orientation] FEELING[SEM=?feeling]
ASSOCIATION[SUPPLIED=prose, SEM=<(?classes & ?statuses)>] -> CLASSES[CASE=nom, NUM=pl, GENDER=masc, SEM=?classes] STATUSES[CASE=nom, NUM=pl, GENDER=masc, SEM=?statuses]
CLASSES[CASE=nom, NUM=pl, GENDER=masc, SEM=<(KnowledgeKind(knowledge_kind) & IgnoranceKind(ignorance_kind) & NeitherKind(neither_kind))>] -> 'vidyā-avidyā-itara-sparśāḥ'
STATUSES[CASE=nom, NUM=pl, GENDER=masc, SEM=<(WithoutInflux(knowledge_kind) & Afflicted(ignorance_kind) & Remaining(neither_kind))>] -> 'amala-kliṣṭa-śeṣitāḥ'
ORIENTATION[CASE=nom, NUM=dual, GENDER=masc, SEM=<(IllWillKind(ill_will_kind) & AttachmentKind(attachment_kind))>] -> 'vyāpāda-anunaya-sparśau'
FEELING[SEM=<?count(?group)>] -> FEELING_WORD[CASE=nom, NUM=?n, GENDER=?g, SEM=?group] THREE[CASE=nom, NUM=?n, GENDER=?g, SEM=?count]
FEELING_WORD[CASE=nom, NUM=pl, GENDER=masc, SEM=<feeling_group>] -> 'sukha-vedya-ādayaḥ'
THREE[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.(ThreeFeelingKinds(g) & BeginsWithPleasant(g))>] -> 'trayaḥ'
```

```nltk-dep
'vidyā-avidyā-itara-sparśāḥ' -> 'amala-kliṣṭa-śeṣitāḥ' | 'vyāpāda-anunaya-sparśau' | 'sukha-vedya-ādayaḥ'
'sukha-vedya-ādayaḥ' -> 'trayaḥ'
```

The chart root covers all five normalized tokens. The grammar represents the
respective mapping as a selected reading; it does not independently recover
that correspondence from Sanskrit word order. The dependency block is a
structural proposal, not a second semantic derivation.

## 5. Translation


### Literal Translation
> Contacts associated with knowledge, ignorance, and neither are respectively
> stainless, afflicted, and remaining. There are also Contacts of ill-will
> and attachment, and three beginning with pleasant-feeling-bearing Contact.

### Bhāṣya-informed study translation

> Contacts with knowledge, with ignorance, and with neither are, respectively,
> without Influx, afflicted, and remaining. There are Contacts of ill-will and
> attachment, and three beginning with pleasant-feeling-bearing Contact.

## 6. Philosophical Translation

The same Contact field receives determinations by association, Influx,
afflictive orientation, and Feeling. These are intersecting classifications,
not sixteen successive events. The Bhāṣya closes the Contact exposition with
`uktaḥ sparśaḥ`; the next Kārikā opens the separate exposition of Feeling.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| vidyāsaṃsparśa | knowledge-Contact | Contact associated with vidyā; identified as without Influx |
| avidyāsaṃsparśa | ignorance-Contact | Contact associated with avidyā; identified as afflicted |
| naivavidyānāvidyāsaṃsparśa | neither-knowledge-nor-ignorance Contact | Bhāṣya's explicit expansion of `itara` |
| amala | stainless | Kārikā term glossed through `anāsrava` |
| anāsrava | without Influx | exact Bhāṣya determination of knowledge-Contact |
| kliṣṭa | afflicted | Contact associated with avidyā |
| śeṣa / śeṣita | remainder / remaining | third field not associated with either vidyā or avidyā |
| kuśala-sāsrava | wholesome-with-Influx | one component of the remainder |
| anivṛta-avyākṛta | non-obstructive-indeterminate | other component of the remainder |
| abhīkṣṇasamudācārin | frequently manifesting | qualifies the portion of ignorance-Contact further divided below |
| vyāpāda | ill-will | afflictive orientation of Contact |
| anunaya | attachment | afflictive orientation of Contact |
| sarvasaṃgraha | comprehensive gathering | Bhāṣya signal for classifying all Contacts by feeling |
| vedanīya | feeling-bearing / experienced | Contact determined through its relation to a kind of feeling |
| sukhavedanīya | pleasant-feeling-bearing | Contact bearing or conducive to pleasure |
| duḥkhavedanīya | painful-feeling-bearing | Contact bearing or conducive to pain |
| aduḥkhāsukhavedanīya | neither-painful-nor-pleasant-feeling-bearing | Contact bearing neither pain nor pleasure |

The third class is essential:

```text
vidyā-Contact
    = anāsrava
      without Influx

avidyā-Contact
    = kliṣṭa
      afflicted

neither-Contact
    = kuśala-sāsrava
      and anivṛta-avyākṛta
```

The field is not exhaustively divided into knowledge and ignorance.

## 8. Logical Determination

**Reading the verse formula.** The first three kinds are correlated with
without-Influx, afflicted, and remaining; the dual adds ill-will and
attachment, and the final phrase speaks of three kinds beginning with
pleasant-feeling-bearing Contact. The correspondence and the expansion of
“beginning with” depend on the Bhāṣya.

```nltk-sem
association : (KnowledgeKind(knowledge_kind) & IgnoranceKind(ignorance_kind) & NeitherKind(neither_kind)) & (WithoutInflux(knowledge_kind) & Afflicted(ignorance_kind) & Remaining(neither_kind))
orientation : IllWillKind(ill_will_kind) & AttachmentKind(attachment_kind)
feeling : ThreeFeelingKinds(feeling_group) & BeginsWithPleasant(feeling_group)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((KnowledgeKind(knowledge_kind) & IgnoranceKind(ignorance_kind) & NeitherKind(neither_kind)) & (WithoutInflux(knowledge_kind) & Afflicted(ignorance_kind) & Remaining(neither_kind))) & (IllWillKind(ill_will_kind) & AttachmentKind(attachment_kind)) & (ThreeFeelingKinds(feeling_group) & BeginsWithPleasant(feeling_group))

# THEORY association_status
# EXPECT association_status T
all x.(Contact(x) -> ((KnowledgeContact(x) <-> WithoutInflux(x)) & (IgnoranceContact(x) <-> Afflicted(x)) & (NeitherContact(x) <-> Remaining(x))))

# THEORY neither_association
# EXPECT neither_association T
NeitherContact(other_case) & -AssociatedKnowledge(other_case) & -AssociatedIgnorance(other_case)

# THEORY false_binary
# EXPECT false_binary F
all x.((Contact(x) & -AssociatedKnowledge(x)) -> AssociatedIgnorance(x))

# THEORY restricted_orientation
# EXPECT restricted_orientation T
IllWillContact(ill_case) & AttachmentContact(attachment_case) & FrequentIgnorancePortion(ill_case) & FrequentIgnorancePortion(attachment_case) & all x.(FrequentIgnorancePortion(x) -> IgnoranceContact(x))

# THEORY all_ignorance_is_ill_will
# EXPECT all_ignorance_is_ill_will F
all x.(IgnoranceContact(x) -> IllWillContact(x))

# THEORY cross_classification
# EXPECT cross_classification T
IgnoranceContact(ill_case) & IllWillContact(ill_case) & BearsFeelingKind(ill_case,painful_feeling)

# THEORY feeling_classes
# EXPECT feeling_classes T
FeelingKind(pleasant_feeling) & FeelingKind(painful_feeling) & FeelingKind(neutral_feeling)
```

```nltk-valuation
knowledge_kind => knowledge_kind_d
ignorance_kind => ignorance_kind_d
neither_kind => neither_kind_d
ill_will_kind => ill_will_kind_d
attachment_kind => attachment_kind_d
feeling_group => feeling_group_d
other_case => other_d
ill_case => ill_d
attachment_case => attachment_d
pleasant_feeling => pleasant_d
painful_feeling => painful_d
neutral_feeling => neutral_d
KnowledgeKind => {knowledge_kind_d}
IgnoranceKind => {ignorance_kind_d}
NeitherKind => {neither_kind_d}
IllWillKind => {ill_will_kind_d}
AttachmentKind => {attachment_kind_d}
ThreeFeelingKinds => {feeling_group_d}
BeginsWithPleasant => {feeling_group_d}
Contact => {knowledge_d,ignorance_d,other_d,ill_d,attachment_d}
KnowledgeContact => {knowledge_d}
IgnoranceContact => {ignorance_d,ill_d,attachment_d}
NeitherContact => {other_d}
WithoutInflux => {knowledge_kind_d,knowledge_d}
Afflicted => {ignorance_kind_d,ignorance_d,ill_d,attachment_d}
Remaining => {neither_kind_d,other_d}
AssociatedKnowledge => {knowledge_d}
AssociatedIgnorance => {ignorance_d,ill_d,attachment_d}
IllWillContact => {ill_d}
AttachmentContact => {attachment_d}
FrequentIgnorancePortion => {ill_d,attachment_d}
FeelingKind => {pleasant_d,painful_d,neutral_d}
BearsFeelingKind => {(knowledge_d,pleasant_d),(ill_d,painful_d),(other_d,neutral_d)}
```

**What the checks say.** The verse formula speaks of kinds; the other
formulas use illustrative Contact instances. Their finite valuation makes
other Contact a counterexample to the false binary: absence of association
with knowledge does not force association with ignorance. The ill-will
example belongs to ignorance-Contact and also bears a Feeling classification;
this illustrates intersecting classifications, not a sequence. The example
with ignorance but without ill-will prevents the model from turning the
Bhāṣya's frequently occurring portion into all ignorance-Contact.

`ThreeFeelingKinds` is a stipulated group-level predicate, not a proof of
exactly three distinct kinds. The Bhāṣya supplies pleasant, painful, and
neither-painful-nor-pleasant; its two explanations are that Contact is
conducive to the corresponding Feeling or that the Feeling is experienced in
that Contact. The model does not settle between those explanations, identify
Feeling with Contact, or derive the sample assignments from the text.

The sixteen counted classifications gather six Faculty Contacts, three
knowledge/ignorance/neither, two ill-will/attachment, three Feeling-bearing,
and two resistance/designation. Their sum counts classifications, not
sixteen necessarily distinct instances or successive events. Feeling itself
is taken up in 3.32.

## 9. Interpretive Note


**Translation note.** The Bhāṣya identifies the remainder as wholesome-with-Influx
and non-obstructive-indeterminate Contact. Ill-will and attachment Contacts are
differentiated within a frequently occurring portion of Ignorance-Contact. The three
final classes are grouped by the feeling borne or occasioned: pleasant, painful, and
neither-painful-nor-pleasant. The exact determination of the remainder, the
restricted source of the ill-will/attachment pair, and the derivation of `vedanīya`
are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_31
    a vak:Karika ;
    vak:continues vak:VAK_3_30 ;
    vak:classifies vak:ContactFieldByAssociation,
        vak:ContactFieldByInflux,
        vak:ContactFieldByOrientation,
        vak:ContactFieldByFeeling .

vak:ContactFieldByAssociation
    a organon:GroundedView ;
    vak:hasClass vak:VidyaContact, vak:AvidyaContact,
        vak:NeitherVidyaNorAvidyaContact .

vak:VidyaContact
    vak:hasInfluxRelation vak:WithoutInflux .

vak:AvidyaContact
    vak:hasInfluxRelation vak:Afflicted .

vak:NeitherVidyaNorAvidyaContact
    vak:hasClass vak:WholesomeWithInflux,
        vak:NonObstructiveIndeterminate .

vak:ContactFieldByInflux
    a organon:GroundedView ;
    vak:hasClass vak:WithoutInflux, vak:Afflicted,
        vak:RemainingContact .

vak:ContactFieldByOrientation
    a organon:GroundedView ;
    vak:hasClass vak:IllWillContact, vak:AttachmentContact .

vak:ContactFieldByFeeling
    a organon:GroundedView ;
    vak:hasClass vak:PleasantFeelingBearingContact,
        vak:PainfulFeelingBearingContact,
        vak:NeitherPainfulNorPleasantFeelingBearingContact .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
