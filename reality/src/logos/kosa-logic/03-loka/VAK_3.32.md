# VAK_3.32 — Feeling and Mental Ranging

## 1. Sanskrit (Devanāgarī)


```sanskrit
तज्जाः षड्वेदनाः पञ्च कायिकी चैतसी परा ।
पुनश्चाष्टादशविधा सा मनोपविचारतः ॥ ३.३२ ॥
```

## 2. Sanskrit (IAST)


```text
tajjāḥ ṣaḍvedanāḥ pañca kāyikī caitasī parā /
punaścāṣṭādaśavidhā sā manopavicārataḥ // 3.32 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| tajjāḥ | nominative feminine plural; `tad` + `ja` | born from those, namely the six contacts of 3.30 |
| ṣaḍvedanāḥ | nominative feminine plural | six feelings |
| pañca | nominative feminine plural numeral | five |
| kāyikī | nominative feminine singular, collective predicate | bodily; supported by the five Form Faculties |
| caitasī | nominative feminine singular | mental; supported by consciousness (*citta*) alone |
| parā | nominative feminine singular | the other, the remaining one |
| punaḥ | adverb | again; introducing a further classification |
| aṣṭādaśavidhā | nominative feminine singular | having eighteen divisions |
| sā | nominative feminine singular pronoun | that, namely mental feeling |
| manopavicārataḥ | ablative singular used as ground of classification | according to mental ranging; by the determination of the mental traversals |

The sixfold division follows the source in Contact. The five-and-one division
follows support. The eighteenfold division follows mental ranging across six
Conditions in three affective modes.

**Grammar tokens.** Sandhi is opened in verse order: `ṣaḍvedanāḥ` is
split into `ṣaṭ vedanāḥ`, and `punaścāṣṭādaśavidhā` into `punaḥ ca
aṣṭādaśavidhā`. The transmitted verse remains unchanged.

```text
# tokens: tajjāḥ ṣaṭ vedanāḥ pañca kāyikī caitasī parā punaḥ ca aṣṭādaśavidhā sā manopavicārataḥ
```

## 4. Grammar


The first hemistich states the production and then divides the result:

```text
tajjāḥ ṣaḍ vedanāḥ
    = from those [six contacts], six feelings

pañca kāyikī
    = five [constitute] bodily [feeling]

parā caitasī
    = the other [is] mental
```

`Kāyikī` is singular because it names one class containing the first five
Feelings. `Parā` identifies the sixth, Mind-Contact-born Feeling, as the other
class.

The second hemistich subjects that mental feeling to a further division:

```text
sā punaḥ aṣṭādaśavidhā
    manopavicārataḥ

that [mental feeling] is again eighteenfold
    according to mental ranging
```

The Bhāṣya supplies the matrix presupposed by `aṣṭādaśavidhā`: gladness,
distress, and equanimity, each ranging through the six Conditions.

The chart preserves the plural Feeling and origin expression, the singular
bodily and mental class terms, and the singular feminine agreement of `sā`
with `aṣṭādaśavidhā`. `REF` connects that pronoun with mental Feeling, not
the six Feelings as a whole. The reference to the six preceding Contacts
and the collective interpretation of the five are supplied from the Bhāṣya.
The grammar records the verse's group-level claims; §8 models named cases
and the eighteenfold classification separately.

```nltk-fcfg
% start S
# tokens: tajjāḥ ṣaṭ vedanāḥ pañca kāyikī caitasī parā punaḥ ca aṣṭādaśavidhā sā manopavicārataḥ
S[SEM=<(?origin & ?division & ?ranging)>] -> ORIGIN[SEM=?origin] DIVISION[REF=?r, SEM=?division] RANGING[REF=?r, SEM=?ranging]
ORIGIN[SUPPLIED=prose, SEM=<(?count(?group) & ?born(?group))>] -> BORN[CASE=nom, NUM=pl, GENDER=fem, SEM=?born] SIX[SEM=?count] FEELINGS[CASE=nom, NUM=pl, GENDER=fem, SEM=?group]
BORN[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.BornFromContacts(g)>] -> 'tajjāḥ'
SIX[SEM=<\g.SixFeelings(g)>] -> 'ṣaṭ'
FEELINGS[CASE=nom, NUM=pl, GENDER=fem, SEM=<feeling_group>] -> 'vedanāḥ'
DIVISION[SUPPLIED=prose, REF=mental, SEM=<(?bodily(feeling_group) & ?mental(mental_feeling))>] -> FIVE BODILY[CASE=nom, NUM=sg, GENDER=fem, SEM=?bodily] MENTAL[CASE=nom, NUM=sg, GENDER=fem, REF=mental, SEM=?mental] OTHER[CASE=nom, NUM=sg, GENDER=fem]
FIVE -> 'pañca'
BODILY[CASE=nom, NUM=sg, GENDER=fem, SEM=<\g.FiveBodilyFeelings(g)>] -> 'kāyikī'
MENTAL[CASE=nom, NUM=sg, GENDER=fem, REF=mental, SEM=<\g.MentalFeeling(g)>] -> 'caitasī'
OTHER[CASE=nom, NUM=sg, GENDER=fem] -> 'parā'
RANGING[REF=?r, SEM=<(?eighteen(?referent) & ?by(?referent))>] -> AGAIN AND EIGHTEEN[CASE=nom, NUM=?n, GENDER=?g, SEM=?eighteen] THAT[CASE=nom, NUM=?n, GENDER=?g, REF=?r, SEM=?referent] BY_RANGING[SEM=?by]
AGAIN -> 'punaḥ'
AND -> 'ca'
EIGHTEEN[CASE=nom, NUM=sg, GENDER=fem, SEM=<\g.Eighteenfold(g)>] -> 'aṣṭādaśavidhā'
THAT[CASE=nom, NUM=sg, GENDER=fem, REF=mental, SEM=<mental_feeling>] -> 'sā'
BY_RANGING[SEM=<\g.ByMentalRanging(g)>] -> 'manopavicārataḥ'
```

```nltk-dep
'vedanāḥ' -> 'tajjāḥ' | 'ṣaṭ' | 'kāyikī' | 'caitasī' | 'aṣṭādaśavidhā'
'kāyikī' -> 'pañca'
'caitasī' -> 'parā'
'aṣṭādaśavidhā' -> 'punaḥ' | 'ca' | 'sā' | 'manopavicārataḥ'
```

The root spans all twelve tokens. The dependency analysis is a proposed
structural reading, not a second derivation of the semantics.

## 5. Translation


### Literal Translation
> Born from those [contacts] are six feelings. Five are bodily; the other is
> mental. That [mental feeling] is again eighteenfold according to mental
> ranging.

### Bhāṣya-informed study translation

> Six feelings are born from those [Contacts]; five are bodily, the other
> mental. That [mental feeling] is again eighteenfold according to mental
> ranging.

## 6. Philosophical Translation

The six Contact-born Feelings are classified by their support into five
bodily Feelings grounded in Form Faculties and one mental Feeling grounded
in consciousness (*citta*) alone. The mental Feeling then ranges in three
modes across six Conditions. The Bhāṣya offers two explanations of `manopavicāra`: the Feeling modes range through Conditions in dependence on Mind, or they make Mind range repeatedly through Conditions.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| tajjā | born from those | relates the six Feelings to the preceding six Contacts |
| vedanā | Feeling | the felt determination arising with or following Contact; temporal relation disputed |
| kāyikī vedanā | bodily Feeling | collective class of the five Feelings supported by Form Faculties |
| rūpīndriyāśrita | supported by a Form Faculty | Bhāṣya's ground for calling the first five bodily |
| caitasikī vedanā | mental Feeling | Feeling born from Mind-Contact |
| cittamātrāśrita | supported by consciousness (*citta*) alone | Bhāṣya's ground for calling the sixth mental |
| samānakāla | simultaneous | Vaibhāṣika account of contact and feeling |
| sahabhūhetu | coexistent cause | Vaibhāṣika causal relation invoked for simultaneous factors |
| uttarakāla | at a subsequent time | rival account according to which feeling follows contact |
| sūtrapramāṇaka | one for whom sūtra is authoritative | Vasubandhu's declared evidential discipline in the dispute |
| manopavicāra | Mental Ranging | repeated ranging of Mind through Conditions under the force of Feeling |
| saumanasya | gladness | first of the three mental-feeling modes |
| daurmanasya | distress | second of the three mental-feeling modes |
| upekṣā | equanimity | third of the three mental-feeling modes |
| viṣaya | Condition | the specific Condition through which Mind ranges |
| ālambana | cognitive Condition / support | basis of the six-Condition classification |
| citta | consciousness | support for the sixth, mental Feeling; distinct from Mind |
| manas | Mind | source term in Mind-Contact and Mental Ranging |
| avikalpaka | non-discriminative | reason bodily Feeling is excluded from Mental Ranging |

`Manopavicāra` is not bare occurrence in mind:

```text
vedanā-vaśena
    manasaḥ
        viṣayeṣu
            punaḥ punaḥ vicaraṇam

under the force of feeling,
    mind's repeated ranging
        through Conditions
```

## 8. Logical Determination

**Reading the verse formula.** Six Feelings are Contact-born; five are
bodily and the remaining one mental. That mental Feeling is eighteenfold
through Mental Ranging. The predicates for six, five, and eighteen record
the claims at group level; they do not derive their cardinalities.

```nltk-sem
origin : SixFeelings(feeling_group) & BornFromContacts(feeling_group)
division : FiveBodilyFeelings(feeling_group) & MentalFeeling(mental_feeling)
ranging : Eighteenfold(mental_feeling) & ByMentalRanging(mental_feeling)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(SixFeelings(feeling_group) & BornFromContacts(feeling_group)) & (FiveBodilyFeelings(feeling_group) & MentalFeeling(mental_feeling)) & (Eighteenfold(mental_feeling) & ByMentalRanging(mental_feeling))

# THEORY feeling_supports
# EXPECT feeling_supports T
all x.(Feeling(x) -> (Bodily(x) | MentalFeeling(x))) & all x.-(Bodily(x) & MentalFeeling(x)) & all x.(Bodily(x) -> FormFacultySupported(x)) & all x.(MentalFeeling(x) -> ConsciousnessAloneSupported(x))

# THEORY six_origins
# EXPECT six_origins T
BornFrom(eye_feeling,eye_contact) & BornFrom(ear_feeling,ear_contact) & BornFrom(nose_feeling,nose_contact) & BornFrom(tongue_feeling,tongue_contact) & BornFrom(body_feeling,body_contact) & BornFrom(mental_feeling,mind_contact)

# THEORY modes_and_conditions
# EXPECT modes_and_conditions T
all x.all y.(RangingBy(x,y) <-> (FeelingMode(x) & CognitiveCondition(y)))

# THEORY example_neutral_dharma
# EXPECT example_neutral_dharma T
FeelingMode(neutral_mode) & RangingBy(neutral_mode,dharma_condition)

# THEORY opposing_temporal_accounts
# EXPECT opposing_temporal_accounts T
ReportsSimultaneous(vaibhasika) & ReportsSuccessive(other_teachers)

# THEORY temporal_dispute_resolved_by_formula
# EXPECT temporal_dispute_resolved_by_formula F
ReportsSimultaneous(other_teachers) & ReportsSuccessive(vaibhasika)
```

```nltk-valuation
feeling_group => group_d
eye_feeling => eye_feeling_d
ear_feeling => ear_feeling_d
nose_feeling => nose_feeling_d
tongue_feeling => tongue_feeling_d
body_feeling => body_feeling_d
mental_feeling => mental_feeling_d
eye_contact => eye_contact_d
ear_contact => ear_contact_d
nose_contact => nose_contact_d
tongue_contact => tongue_contact_d
body_contact => body_contact_d
mind_contact => mind_contact_d
neutral_mode => equanimity_d
dharma_condition => dharma_d
vaibhasika => vaibhasika_d
other_teachers => others_d
SixFeelings => {group_d}
BornFromContacts => {group_d}
FiveBodilyFeelings => {group_d}
MentalFeeling => {mental_feeling_d}
Eighteenfold => {mental_feeling_d}
ByMentalRanging => {mental_feeling_d}
Feeling => {eye_feeling_d,ear_feeling_d,nose_feeling_d,tongue_feeling_d,body_feeling_d,mental_feeling_d}
Bodily => {eye_feeling_d,ear_feeling_d,nose_feeling_d,tongue_feeling_d,body_feeling_d}
FormFacultySupported => {eye_feeling_d,ear_feeling_d,nose_feeling_d,tongue_feeling_d,body_feeling_d}
ConsciousnessAloneSupported => {mental_feeling_d}
BornFrom => {(eye_feeling_d,eye_contact_d),(ear_feeling_d,ear_contact_d),(nose_feeling_d,nose_contact_d),(tongue_feeling_d,tongue_contact_d),(body_feeling_d,body_contact_d),(mental_feeling_d,mind_contact_d)}
FeelingMode => {gladness_d,distress_d,equanimity_d}
CognitiveCondition => {form_d,sound_d,smell_d,taste_d,tangible_d,dharma_d}
RangingBy => {(gladness_d,form_d),(gladness_d,sound_d),(gladness_d,smell_d),(gladness_d,taste_d),(gladness_d,tangible_d),(gladness_d,dharma_d),(distress_d,form_d),(distress_d,sound_d),(distress_d,smell_d),(distress_d,taste_d),(distress_d,tangible_d),(distress_d,dharma_d),(equanimity_d,form_d),(equanimity_d,sound_d),(equanimity_d,smell_d),(equanimity_d,taste_d),(equanimity_d,tangible_d),(equanimity_d,dharma_d)}
ReportsSimultaneous => {vaibhasika_d}
ReportsSuccessive => {others_d}
```

**What the checks say.** The valuation names six Contact-born Feelings;
five are bodily and supported by Form Faculties, and the sixth is mental
and supported by consciousness alone. These are stipulated examples of the
Bhāṣya's classification, not deductions from the grammar.

The `RangingBy` relation pairs each of three Feeling modes—gladness,
distress, and equanimity—with each of six cognitive Conditions: Form, Sound,
Smell, Taste, Tangible, and Dharma. The finite valuation contains 18 pairs;
the biconditional checks the product relation, while its actual count comes
from the three- and six-member extensions. All are associated with Mind;
the axes do not establish that all eighteen occur in one moment or that
any one mode predominates empirically. The Bhāṣya further distinguishes the
fifteen Form-through-Tangible rangings, whose Conditions are specifically
fixed and unmixed, from the three Dharma rangings, which may be mixed or
unmixed; that distinction is not encoded in this relation.

The two temporal predicates record positions in the debate, not facts
settling it. The Vaibhāṣikas argue for simultaneous Contact and Feeling;
other teachers argue for succession. The Bhāṣya's closing argument favors
Contact wherever Cognition occurs and Feeling co-arisen with Contact, while
the preceding exchange preserves the objections and scriptural questions.
Causal origin in the verse formula does not by itself decide temporal order.

## 9. Interpretive Note


**Translation note.** The six feelings correspond to eye-, ear-, nose-, tongue-,
body-, and mind-Contact. The five bodily feelings are supported by Form Faculties,
while mental feeling is supported by consciousness (*citta*) alone. The eighteen
Mental Rangings comprise six each of gladness, distress, and equanimity, correlated
with the six Conditions: Form, Sound, Smell, Taste, Tangible, and Dharma. The
Form-Faculty and consciousness (*citta*) support relations, as well as the internal
`3 × 6` construction of the eighteen Mental Rangings, are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_32
    a vak:Karika ;
    vak:continues vak:VAK_3_31 ;
    vak:derives vak:SixFeelingsFromSixContacts ;
    vak:classifies vak:BodilyFeeling, vak:MentalFeeling ;
    vak:establishes vak:EighteenMentalRangings .

vak:BodilyFeeling
    vak:hasCardinality 5 ;
    vak:hasSupport vak:FormFaculty ;
    vak:hasCharacter vak:NonDiscriminative .

vak:MentalFeeling
    vak:hasCardinality 1 ;
    vak:hasSupport vak:ConsciousnessAlone ;
    vak:hasDivision vak:EighteenMentalRangings .

vak:EighteenMentalRangings
    a organon:ProductClassification ;
    vak:hasAffectiveAxis vak:Gladness, vak:Distress, vak:Equanimity ;
    vak:hasConditionAxis vak:FormCondition, vak:SoundCondition,
        vak:SmellCondition, vak:TasteCondition, vak:TangibleCondition,
        vak:DharmaCondition ;
    organon:hasProductCardinality 18 .

vak:ContactFeelingTemporalRelation
    a vak:DoctrinalDispute ;
    vak:hasPosition vak:CoexistentCausality,
        vak:SuccessiveMomentCausality ;
    vak:constrainedBy vak:SutraEvidence .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
