# VAK_3.22 — From Name-and-Form to Contact

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्राक् षडायतनोत्पादात् तत्पूर्वं त्रिकसंगमात् ।
स्पर्शः प्राक्सुखदुःखादिकारणज्ञानशक्तितः ॥ ३.२२ ॥
```

## 2. Sanskrit (IAST)

```text
prāk ṣaḍāyatanotpādāt tatpūrvaṃ trikasaṃgamāt /
sparśaḥ prāk sukhaduḥkhādikāraṇajñānaśaktitaḥ // 3.22 //
```

The first phrase completes the definition of Name-and-Form begun in VAK
3.21.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| prāk | indeclinable governing an ablative | before; marks the stage's terminal boundary |
| ṣaṭ-āyatana-utpādāt | ablative singular compound | before the arising of the six Essences |
| tat-pūrvam | adverbial expression | before that; marks the preceding boundary of the six-Essence stage |
| trika-saṃgamāt | ablative singular compound | before the conjunction of the triad |
| sparśaḥ | nominative masculine singular | Contact, the stage arising from the triad's conjunction |
| sukhaduḥkha-ādi | compound members | pleasure, pain, and the other kind of Feeling |
| kāraṇa-jñāna-śaktitaḥ | ablative singular compound | before the capacity to know the causes |

The Bhāṣya identifies the triad as Faculty, Condition, and Discriminative
Cognition. It explains the final compound through the capacity to
discriminate the causes of the three Feelings.

**Grammar tokens.** Sandhi is opened in verse order; compounds remain single tokens. The two occurrences of `prāk` are preserved separately. The Sanskrit witness above remains unchanged. The first two stage subjects are recovered from 3.21 and the Bhāṣya; the triad is identified by the Bhāṣya.

```text
# tokens: prāk ṣaḍ-āyatana-utpādāt tat-pūrvam trika-saṃgamāt sparśaḥ prāk sukha-duḥkha-ādi-kāraṇa-jñāna-śaktitaḥ
```

## 4. Grammar

The first phrase completes the definition begun in 3.21: **Name-and-Form** is the stage after the junction and before the six Essences arise. The Bhāṣya says the sixfold designation applies because the whole sixfold organization is established at that point; it raises a four-versus-six question without naming which four newly arise.

The next phrase carries the newly established six-Essence stage forward **until before the conjunction of the triad**. The Bhāṣya names the three terms as Faculty, Condition (*viṣaya*), and Discriminative Cognition (*vijñāna*). From their conjunction Contact arises. Contact is the resulting relation, not a fourth member inserted into the triad.

The final phrase names **Contact** and gives its upper boundary: before the capacity to discriminate the causes of pleasant, painful, and the other Feeling. These are successive stage-designations in this Bhāṣya's three-birth account; the endpoints are not a claim that every person's experience must follow the same development in all contexts.

The feature grammar follows verse order. `CASE=abl` marks the three boundary expressions; `REF` keeps the two recovered stage subjects in their proper places. `SUPPLIED=prose` marks those subjects and the interpretation of the triad. `SEM` expresses each boundary as `UntilBefore(stage,event)`—a relation in the proposed model, not a numerical duration or a general theory of time. The triad's members and the arising of Contact are analyzed separately in §8.

```nltk-fcfg
% start S
# tokens: prāk ṣaḍ-āyatana-utpādāt tat-pūrvam trika-saṃgamāt sparśaḥ prāk sukha-duḥkha-ādi-kāraṇa-jñāna-śaktitaḥ
S[SEM=<(?nameform & ?essences & ?contact)>] -> NAME_FORM[SEM=?nameform] SIX_ESSENCES[SEM=?essences] CONTACT[SEM=?contact]
NAME_FORM[SUPPLIED=prose, REF=name_form, SEM=<?before(?boundary,name_form_stage)>] -> BEFORE[SEM=?before] SIX_ARISING[CASE=abl, SEM=?boundary]
BEFORE[SEM=<\e s.UntilBefore(s,e)>] -> 'prāk'
SIX_ARISING[CASE=abl, SEM=<six_essences_arise>] -> 'ṣaḍ-āyatana-utpādāt'
SIX_ESSENCES[SUPPLIED=prose, REF=six_essences, SEM=<?before(?boundary,six_essence_stage)>] -> BEFORE_THAT[SEM=?before] TRIAD_CONJUNCTION[CASE=abl, SEM=?boundary]
BEFORE_THAT[SEM=<\e s.UntilBefore(s,e)>] -> 'tat-pūrvam'
TRIAD_CONJUNCTION[CASE=abl, SEM=<triad_conjunction>] -> 'trika-saṃgamāt'
CONTACT[SEM=<(?name(?stage) & ?before(?capacity,?stage))>] -> CONTACT_NOUN[CASE=nom, NUM=sg, GENDER=masc, SEM=?stage, NAME=?name] BEFORE[SEM=?before] CAPACITY[CASE=abl, SEM=?capacity]
CONTACT_NOUN[CASE=nom, NUM=sg, GENDER=masc, SEM=<contact_stage>, NAME=<\s.ContactStage(s)>] -> 'sparśaḥ'
CAPACITY[CASE=abl, SEM=<feeling_cause_capacity>] -> 'sukha-duḥkha-ādi-kāraṇa-jñāna-śaktitaḥ'
```

```nltk-dep
'sparśaḥ' -> 'prāk' | 'ṣaḍ-āyatana-utpādāt' | 'tat-pūrvam' | 'trika-saṃgamāt' | 'sukha-duḥkha-ādi-kāraṇa-jñāna-śaktitaḥ'
```

**Feature chart checkpoints.** `NAME_FORM` spans [0, 2), `SIX_ESSENCES` [2, 4), `CONTACT` [4, 7), and the root [0, 7). The two earlier stage subjects are supplied as contextual constants; `REF` labels their distinct roles and is not a pronoun-resolution algorithm. The dependency block covers token vocabulary, not each occurrence of `prāk`, and does not derive a second semantics.

## 5. Translation

### Literal Translation
> [Name-and-Form extends] until before the arising of the six Essences;
> [the six-Essence stage extends] until before the conjunction of the triad.
> Contact [extends] until before the capacity to know the causes
> of pleasure, pain, and the other Feeling.

### Bhāṣya-informed study translation

> Name-and-Form lasts until the six Essences arise; the six-Essence stage
> lasts until the triad converges. Contact lasts until the capacity to know
> the causes of pleasant, painful, and other Feeling arises.

## 6. Philosophical Translation

> Name-and-Form extends until the six Essences arise. The six-Essence stage
> extends until Faculty, Condition, and Discriminative Cognition come
> together. From that conjunction Contact arises; the Contact-stage extends
> until there is capacity to know the causes of pleasure, pain, and
> the other Feelings.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this passage |
|---|---|---|
| `prāk` | before / up to before | marks the boundary of a stage |
| `ṣaḍāyatana` | six Essences | the full sixfold organization used to designate the stage |
| `trika` | triad | Faculty, Condition, and Discriminative Cognition, as specified by the Bhāṣya |
| `saṃgama` | conjunction | the meeting from which Contact arises |
| `sparśa` | Contact | the relation arising from conjunction, and the stage before cause-discrimination capacity |
| `sukha-duḥkha-ādi` | pleasure, pain, and the other Feelings | the objects of the relevant cause-discrimination |
| `jñāna-śakti` | capacity for knowledge | here, capacity to know the causes of the three Feelings |

## 8. Logical Determination

**Reading the verse formula.** Name-and-Form lasts until before the arising of the six Essences. The six-Essence stage lasts until before the triad's conjunction. The Contact stage lasts until before the capacity to discriminate causes of Feeling. `UntilBefore` names the boundary relation selected for this reading; the model does not calculate durations or independently establish the stages.

```nltk-sem
boundary : \e s.UntilBefore(s,e)
name_form : UntilBefore(name_form_stage,six_essences_arise)
six_essences : UntilBefore(six_essence_stage,triad_conjunction)
contact : ContactStage(contact_stage) & UntilBefore(contact_stage,feeling_cause_capacity)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
UntilBefore(name_form_stage,six_essences_arise) & UntilBefore(six_essence_stage,triad_conjunction) & (ContactStage(contact_stage) & UntilBefore(contact_stage,feeling_cause_capacity))

# THEORY bhashya_triad
# EXPECT bhashya_triad T
TriadMember(triad_conjunction,faculty) & TriadMember(triad_conjunction,condition) & TriadMember(triad_conjunction,cognition) & ArisesFrom(contact_event,triad_conjunction)

# THEORY exactly_named_triad
# EXPECT exactly_named_triad T
all x.(TriadMember(triad_conjunction,x) <-> (x = faculty | x = condition | x = cognition))

# THEORY rejected_contact_as_triad_member
# EXPECT rejected_contact_as_triad_member F
TriadMember(triad_conjunction,contact_event) & ArisesFrom(contact_event,triad_conjunction)

# THEORY rejected_boundary_interchange
# EXPECT rejected_boundary_interchange F
UntilBefore(name_form_stage,triad_conjunction) & UntilBefore(six_essence_stage,six_essences_arise)
```

```nltk-valuation
name_form_stage => name_form_period
six_essence_stage => six_essence_period
contact_stage => contact_period
six_essences_arise => sixfold_arising
triad_conjunction => triad_meeting
feeling_cause_capacity => cause_discrimination
faculty => faculty_term
condition => condition_term
cognition => cognition_term
contact_event => contact_occurrence
UntilBefore => {(name_form_period,sixfold_arising),(six_essence_period,triad_meeting),(contact_period,cause_discrimination)}
ContactStage => {contact_period}
TriadMember => {(triad_meeting,faculty_term),(triad_meeting,condition_term),(triad_meeting,cognition_term)}
ArisesFrom => {(contact_occurrence,triad_meeting)}
```

**What the checks say.** The model keeps the three boundaries distinct. The Bhāṣya names exactly three members of the cognitive triad: Faculty, Condition, and Discriminative Cognition. In this representation, Contact arises from their conjunction; it is not a member of that triad. The two false readings check the deliberately selected membership and boundaries; they do not independently prove the Sanskrit construal.

The formula uses a Contact **stage** and a Contact **occurrence** as separate constants to make their different roles readable; it does not state a full theory connecting the two. Nor does `ArisesFrom` derive a general causal law or settle the wider meaning of Vijñāna. The source-specific triad preserves Vijñāna as its own term alongside Faculty and Condition. It leaves room for the project's inquiry into Vijñāna and Nāmarūpa without reducing that inquiry to a Skandha label.

The Bhāṣya's four-versus-six remark concerns the designation of the established sixfold organization. The valuation does not enumerate the six Essences or guess the four at issue. The boundary concerning the causes of the three Feelings is the limit of the Contact stage; the Feeling-stage begins in 3.23.

## 9. Interpretive Note

**Translation note.** Here *viṣaya* is **Condition**, a specific moment of the Seen and the
playground of the Faculties—not Object, the comprehended truth of Vastu.
The local triad also keeps Discriminative Cognition distinct from
consciousness (*citta*) and Mind (*manas*).

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_22
    a vak:Karika ;
    vak:continues vak:VAK_3_21 ;
    vak:definesStage vak:NameAndFormStage, vak:SixEssenceStage,
        vak:ContactStage ;
    vak:definesRelation vak:CognitiveTriad .

vak:NameAndFormStage
    a vak:TemporalStage ;
    vak:endsBefore vak:SixEssencesArise .

vak:SixEssenceStage
    a vak:TemporalStage ;
    vak:endsBefore vak:CognitiveTriadConjunction .

vak:CognitiveTriad
    a organon:CognitiveRelation ;
    vak:hasMember vak:Faculty, vak:Condition, vak:Vijnana ;
    vak:conjunctionProduces vak:Contact .

vak:ContactStage
    a vak:TemporalStage ;
    vak:beginsAt vak:CognitiveTriadConjunction ;
    vak:endsBefore vak:CauseKnowledgeCapacity .

vak:CauseKnowledgeCapacity
    a organon:DiscriminativeCapacity ;
    vak:concerns vak:ThreeFeelingsCauses .
```
