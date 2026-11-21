# VAK_3.30 — Name, Conjunction, and Designation-Contact

## 1. Sanskrit (Devanāgarī)


```sanskrit
नाम त्वरूपिणः स्कन्धाः स्पर्शाः षट् संनिपातजाः ।
पञ्चप्रतिघसंस्पर्शः षष्ठोऽधिवचनाह्वयः ॥ ३.३० ॥
```

## 2. Sanskrit (IAST)


```text
nāma tv arūpiṇaḥ skandhāḥ sparśāḥ ṣaṭ saṃnipātajāḥ /
pañcapratighasaṃsparśaḥ ṣaṣṭho 'dhivacanāhvayaḥ // 3.30 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| nāma | nominative neuter singular | Name; the four Bases other than Form Base |
| tu | adversative/explanatory particle | but; now distinguishes nāma from rūpa |
| arūpiṇaḥ | nominative masculine plural adjective | not consisting in Form |
| skandhāḥ | nominative masculine plural | Bases; Feeling, Recognition, Formations, and Cognition |
| sparśāḥ | nominative masculine plural | Contacts |
| ṣaṭ | nominative plural numeral | six; the six Contacts |
| saṃnipātajāḥ | nominative masculine plural compound | arising from conjunction |
| pañca | nominative plural numeral | the five resistance-Contacts |
| pratighasaṃsparśāḥ | nominative masculine plural compound | the five resistance-Contacts |
| ṣaṣṭhaḥ | nominative masculine singular ordinal | the sixth Contact |
| adhivacanāhvayaḥ | nominative masculine singular compound | called designation-Contact |

The supplied Devanāgarī/IAST compresses `pañca-pratigha-saṃsparśāḥ`; the
plural predicate is understood from `pañca`, as confirmed by the Bhāṣya.

**Grammar tokens.** Sandhi is opened in verse order: `tv arūpiṇaḥ` becomes `tu arūpiṇaḥ`, and `ṣaṣṭho ’dhivacanāhvayaḥ` becomes `ṣaṣṭhaḥ adhivacana-āhvayaḥ`. The compound `pañcapratighasaṃsparśaḥ` is opened at `pañca`; its transmitted singular ending remains visible as `pratigha-saṃsparśaḥ`. The Bhāṣya interprets it as five Contacts. The Sanskrit witness above is unchanged.

```text
# tokens: nāma tu arūpiṇaḥ skandhāḥ sparśāḥ ṣaṭ saṃnipātajāḥ pañca pratigha-saṃsparśaḥ ṣaṣṭhaḥ adhivacana-āhvayaḥ
```

## 4. Grammar

The first clause says that **Name** is the non-Form Bases. The Bhāṣya identifies those four as Feeling, Recognition, Formations, and Cognition; Form is the other side of Name-and-Form. This is the general classification stated here. In 3.25, the single-moment analysis instead calls the four Bases *co-arising with Vijñāna* Nāmarūpa. The two formulations must be studied in their contexts; neither should silently replace the other.

The second clause says that there are six Contacts, born of conjunction. The Bhāṣya names the three terms of the conjunction as Faculty, Meaning, and Discriminative Cognition. It then records a dispute: some teachers take Contact to be the conjunction itself; others take it to be a distinct Dharma associated with Consciousness. The excursus is set aside without a final resolution of that dispute.

The final clause classifies five Contacts as resistance-Contacts and the sixth as designation-Contact. The verse's transmitted `pratigha-saṃsparśaḥ` is singular in form; the Bhāṣya explicitly interprets the five as plural Contacts. The grammar retains the transmitted token and models the fivefold classification, rather than silently changing the witness's ending.

The feature grammar follows normalized verse order. `CASE`, `NUM`, and `GENDER` connect the non-Form adjective with the Bases and the six Contacts with “born of conjunction.” The singular neuter *nāma* and plural masculine *skandhāḥ* retain their different features. `REF` ties the count and classifications to the same Contact group. `SUPPLIED=prose` marks the Bhāṣya-informed reading of the five and sixth. `SEM` records the selected group-level claims; §8 models the individual names and the competing views separately.

```nltk-fcfg
% start S
# tokens: nāma tu arūpiṇaḥ skandhāḥ sparśāḥ ṣaṭ saṃnipātajāḥ pañca pratigha-saṃsparśaḥ ṣaṣṭhaḥ adhivacana-āhvayaḥ
S[SEM=<(?name & ?contacts & ?classification)>] -> NAME[SEM=?name] CONTACTS[REF=?r, SEM=?contacts] CLASSIFICATION[REF=?r, SEM=?classification]
NAME[SUPPLIED=prose, SEM=<?bases(?group)>] -> NAME_WORD[CASE=nom, NUM=sg, GENDER=neut, SEM=?group] CONTRAST NONFORM[CASE=nom, NUM=pl, GENDER=masc] BASES[CASE=nom, NUM=pl, GENDER=masc, SEM=?bases]
NAME_WORD[CASE=nom, NUM=sg, GENDER=neut, SEM=<name_group>] -> 'nāma'
CONTRAST -> 'tu'
NONFORM[CASE=nom, NUM=pl, GENDER=masc] -> 'arūpiṇaḥ'
BASES[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.NameIsNonFormBases(g)>] -> 'skandhāḥ'
CONTACTS[SEM=<(?count(?group) & ?origin(?group))>, REF=?r] -> CONTACT_NOUN[CASE=nom, NUM=pl, GENDER=masc, REF=?r, SEM=?group] SIX[SEM=?count] CONJUNCTION_BORN[CASE=nom, NUM=pl, GENDER=masc, SEM=?origin]
CONTACT_NOUN[CASE=nom, NUM=pl, GENDER=masc, REF=six_contacts, SEM=<contact_group>] -> 'sparśāḥ'
SIX[SEM=<\g.SixContacts(g)>] -> 'ṣaṭ'
CONJUNCTION_BORN[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.BornFromConjunction(g)>] -> 'saṃnipātajāḥ'
CLASSIFICATION[SUPPLIED=prose, REF=six_contacts, SEM=<(?five(contact_group) & ?sixth(contact_group))>] -> FIVE RESISTANCE[CASE=nom, NUM=sg, GENDER=masc, SEM=?five] SIXTH[CASE=nom, NUM=sg, GENDER=masc] DESIGNATION[CASE=nom, NUM=sg, GENDER=masc, SEM=?sixth]
FIVE -> 'pañca'
RESISTANCE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\g.FiveResistanceContacts(g)>] -> 'pratigha-saṃsparśaḥ'
SIXTH[CASE=nom, NUM=sg, GENDER=masc] -> 'ṣaṣṭhaḥ'
DESIGNATION[CASE=nom, NUM=sg, GENDER=masc, SEM=<\g.SixthDesignationContact(g)>] -> 'adhivacana-āhvayaḥ'
```

```nltk-dep
'nāma' -> 'tu' | 'skandhāḥ' | 'sparśāḥ'
'skandhāḥ' -> 'arūpiṇaḥ'
'sparśāḥ' -> 'ṣaṭ' | 'saṃnipātajāḥ' | 'pratigha-saṃsparśaḥ' | 'adhivacana-āhvayaḥ'
'pratigha-saṃsparśaḥ' -> 'pañca'
'adhivacana-āhvayaḥ' -> 'ṣaṣṭhaḥ'
```

**Feature chart checkpoints.** `NAME` spans [0, 4), `CONTACTS` [4, 7), `CLASSIFICATION` [7, 11), and the root [0, 11). `REF` connects the final classification with the six Contacts. The retained singular `pratigha-saṃsparśaḥ` is interpreted collectively through the Bhāṣya; the parser does not establish a plural Sanskrit form. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation


### Literal Translation
> Name, however, is the non-Form Bases. Contacts are six, born of
> conjunction; five are resistance-Contacts, and the sixth is called
> designation-Contact.

### Bhāṣya-informed study translation

> Name comprises the non-Form Bases; Contacts are six, born of conjunction.
> Five are Contacts with resistance; the sixth is called designation-Contact.

## 6. Philosophical Translation

The kārikā describes Form and Name within the appearing field and explains
the sixfold Contact relation. In the Organon's inner-instrument Techne, the
cognitive factor in the Faculty–Meaning–Cognition triad remains
distinct from consciousness (*citta*) and Mind (*manas*). The Bhāṣya's
dispute over whether Contact is the conjunction itself or a further
associated Dharma remains unresolved.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| nāma | Name | comprises the four Bases other than Form Base |
| arūpin | not consisting in Form | distinguishes these four Bases from Form Base |
| rūpa | Form | the Form side of Name-and-Form |
| vedanā | Feeling | included in Name |
| saṃjñā | Recognition | included in Name |
| saṃskāra | Formations | included in Name |
| vijñāna | Cognition | included in Name and participating in Contact |
| nam / naman | bending / inclining | Bhāṣya's etymological operation proposed for `nāma` |
| pratyāyaka | indicator / that which makes known | function of ordinary names relative to their meanings |
| upapattyantara | another rebirth | endpoint toward which nāma inclines in an alternative explanation |
| sparśa | Contact | sixfold relation arising from conjunction |
| saṃnipāta | conjunction | the effective configuration of Faculty, Meaning, and Cognition |
| kāryakāraṇabhāva | cause-effect relation | one explanation of conjunction in the mental case |
| ekakāryārtha | orientation toward one common effect | alternative explanation of functional conjunction |
| pratigha | resistance | classification of the five Contacts |
| adhivacana | designation / name-expression | additional semantic determination available to mental cognition |
| āśraya-prabhāvita | determined by support | mode determining the five resistant contacts |
| ālambana-prabhāvita | Condition-determined | one account of designation-Contact |
| saṃprayoga-prabhāvita | determined by association | alternative account of designation-contact |

The Bhāṣya identifies the four non-Form Bases in this general classification:

```text
nāma
    = vedanā
    + saṃjñā
    + saṃskāra
    + vijñāna
```

Thus `saṃskāra` is indeed a constituent of nāma. Its formative retention may
be compared with memory-function, but it is broader than recollective memory.

## 8. Logical Determination

**Reading the verse formula.** Name is the non-Form Bases. Six Contacts are born of conjunction; five are resistance-Contacts and the sixth is designation-Contact. The formula records these as group-level claims. The Bhāṣya's named Bases, six named Contacts, and accounts of conjunction are represented separately below.

```nltk-sem
name : NameIsNonFormBases(name_group)
contacts : SixContacts(contact_group) & BornFromConjunction(contact_group)
classification : FiveResistanceContacts(contact_group) & SixthDesignationContact(contact_group)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
NameIsNonFormBases(name_group) & (SixContacts(contact_group) & BornFromConjunction(contact_group)) & (FiveResistanceContacts(contact_group) & SixthDesignationContact(contact_group))

# THEORY bhashya_name_bases
# EXPECT bhashya_name_bases T
NameBase(feeling_base) & NameBase(recognition_base) & NameBase(formations_base) & NameBase(cognition_base) & -NameBase(form_base)

# THEORY exactly_named_nonform_bases
# EXPECT exactly_named_nonform_bases T
all x.(NameBase(x) <-> (x = feeling_base | x = recognition_base | x = formations_base | x = cognition_base))

# THEORY contact_partition
# EXPECT contact_partition T
all x.(ContactMember(x) <-> (ResistanceContact(x) | DesignationContact(x)))
all x.-(ResistanceContact(x) & DesignationContact(x))

# THEORY bhashya_cognitive_triad
# EXPECT bhashya_cognitive_triad T
ConjunctionMember(conjunction,faculty) & ConjunctionMember(conjunction,meaning) & ConjunctionMember(conjunction,cognition)

# THEORY alternative_contact_accounts
# EXPECT alternative_contact_accounts T
ReportsContactAsConjunction(first_teachers) & ReportsContactAsDistinctDharma(other_teachers)

# THEORY blue_example
# EXPECT blue_example T
EyeCognizes(blue_form) & -EyeCognizes(blue_word) & MindCognizes(blue_form) & MindCognizes(blue_word)

# THEORY rejected_mind_as_resistance_contact
# EXPECT rejected_mind_as_resistance_contact F
DesignationContact(mind_contact) & ResistanceContact(mind_contact)
```

```nltk-valuation
name_group => nonform_base_group
contact_group => six_contact_group
feeling_base => feeling_d
recognition_base => recognition_d
formations_base => formations_d
cognition_base => cognition_base_d
form_base => form_d
conjunction => triad_d
faculty => faculty_d
meaning => meaning_d
cognition => cognition_d
first_teachers => conjunction_teachers
other_teachers => distinct_dharma_teachers
blue_form => blue_percept
blue_word => blue_designation
eye_contact => eye_contact_d
ear_contact => ear_contact_d
nose_contact => nose_contact_d
tongue_contact => tongue_contact_d
body_contact => body_contact_d
mind_contact => mind_contact_d
NameIsNonFormBases => {nonform_base_group}
SixContacts => {six_contact_group}
BornFromConjunction => {six_contact_group}
FiveResistanceContacts => {six_contact_group}
SixthDesignationContact => {six_contact_group}
NameBase => {feeling_d,recognition_d,formations_d,cognition_base_d}
ContactMember => {eye_contact_d,ear_contact_d,nose_contact_d,tongue_contact_d,body_contact_d,mind_contact_d}
ResistanceContact => {eye_contact_d,ear_contact_d,nose_contact_d,tongue_contact_d,body_contact_d}
DesignationContact => {mind_contact_d}
ConjunctionMember => {(triad_d,faculty_d),(triad_d,meaning_d),(triad_d,cognition_d)}
ReportsContactAsConjunction => {conjunction_teachers}
ReportsContactAsDistinctDharma => {distinct_dharma_teachers}
EyeCognizes => {blue_percept}
MindCognizes => {blue_percept,blue_designation}
```

**What the checks say.** In this Bhāṣya's general classification, the model assigns Feeling, Recognition, Formations, and the Cognition Base to Name, and excludes the Form Base. This is a statement of the local classification; it does not equate every use of *vijñāna* with the Cognition Base or settle the project's Vijñāna : Nāmarūpa inquiry. The 3.25 single-moment account of the four Bases co-arising with Vijñāna is a distinct formulation.

The Contact partition has five resistance-Contacts and one designation-Contact in the valuation. Separate extension-count checks verify those finite counts. The FOL partition formulas check non-overlap and coverage but do not by themselves state exact cardinalities. The group-level count predicates in the verse formula are stipulated; they are not derived by the grammar.

The two views of Contact are **reports**: one identifies it with conjunction, the other treats it as a distinct Consciousness-associated Dharma. The model does not decide between them. Likewise, it records the Bhāṣya's blue example: eye-Cognition cognizes blue, while Mind-Cognition cognizes blue and its designation. The negative example is local to that contrast, not a universal claim that eyes cannot perceive written words.

The commentary also gives two explanations of designation-Contact and a further division of the same six Contacts into Knowledge, Ignorance, and neither. Those discussions remain in the paired Bhāṣya rather than being collapsed into a single semantic rule here. In particular, the difficult `nāmendriyārthavaśena` compound and the cause-effect wording are provisionally read in that study; the model does not adjudicate their textual form.

## 9. Interpretive Note


**Translation note.** The Bhāṣya specifies Name as Feeling, Recognition, Formations,
and Cognition, the four Bases other than Form Base. Contact arises through Faculty,
cognitive Condition, and Cognition; the first five are classed by resistance and
Faculty support, while the sixth is Mind-Contact. It reports two explanations of
designation-Contact: designation may be an additional Condition for Mind-Cognition,
or Mind-Cognition may proceed through words. It further classifies Contacts by
association with knowledge, Ignorance, or neither, and discusses ill-will and
attachment Contacts as a frequently occurring portion of Ignorance-Contact. The
fourfold content of nāma, the relevant triad, and the competing explanations of
contact and designation are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_30
    a vak:Karika ;
    vak:continues vak:VAK_3_29 ;
    vak:defines vak:Nama ;
    vak:classifies vak:SixContacts .

vak:Nama
    a vak:FourNonFormBases ;
    vak:hasBase vak:FeelingBase, vak:RecognitionBase,
        vak:FormationsBase, vak:CognitionBase .

vak:SixContacts
    a vak:ContactClassification ;
    vak:arisesFrom vak:EffectiveConjunction ;
    vak:hasSensoryContactCount 5 ;
    vak:hasMentalContactCount 1 .

vak:ResistantContact
    a vak:ContactType ;
    vak:determinedBy vak:ResistantFacultySupport .

vak:DesignationContact
    a vak:ContactType ;
    vak:hasFaculty vak:MindFaculty ;
    vak:mayTakeCondition vak:PresentedContent,
        vak:DesignationOfContent .

vak:SixContacts
    vak:hasFurtherClassification vak:ContactWithKnowledge,
        vak:ContactWithIgnorance, vak:ContactWithNeither .

vak:IgnoranceContact
    vak:hasFrequentSubtypes vak:IllWillContact, vak:AttachmentContact .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
