# VAK_4.71 — Completion Root and Objective Basis

## 1. Sanskrit (Devanāgarī)

```sanskrit
मिथ्यादृष्टेस्तु मोहेन शेषाणां त्रिभिरिष्यते ।
सत्त्वभोगावधिष्ठानं नामरूपं च नाम च ॥ ४.७१ ॥
```

## 2. Sanskrit (IAST)

```iast
mithyādṛṣṭes tu mohena śeṣāṇāṃ tribhir iṣyate /
sattva-bhogāv adhiṣṭhānaṃ nāmarūpaṃ ca nāma ca // 4.71 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `mithyā-dṛṣṭeḥ` | genitive feminine singular | of false view |
| `tu` | adversative or transitional particle | but; however |
| `mohena` | instrumental masculine singular | through delusion |
| `śeṣāṇām` | genitive masculine plural | of the remaining courses |
| `tribhiḥ` | instrumental masculine plural | through the three roots |
| `iṣyate` | third-person singular present passive of `√iṣ` | is held; is accepted |
| `sattva-bhogau` | nominative masculine dual | living being and possession or object of enjoyment |
| `adhiṣṭhānam` | nominative neuter singular, collective predicate | basis; that upon which a course operates |
| `nāma-rūpam` | nominative neuter singular | name-and-form |
| `ca ... ca` | correlative conjunctions | and ... and |
| `nāma` | nominative neuter singular | name; linguistic designation |

**The remainder**

`Śeṣāṇām` is determined by subtraction from the ten courses. Six were named
in VAK 4.70, and false view is assigned here. The three remaining courses are:

```text
mṛṣāvāda             false speech
paiśunya              divisive speech
saṃbhinnapralāpa      disordered speech
```

**Four bases**

The verse names:

```text
sattva        living being
bhoga         possession or object of enjoyment
nāmarūpa      name-and-form
nāma          name
```

The Bhāṣya specifies the last as `nāmakāya`, a name-complex rather than an
isolated word.

```text
# tokens: mithyā-dṛṣṭeḥ tu mohena śeṣāṇām tribhiḥ iṣyate sattva-bhogau adhiṣṭhānam nāma-rūpam ca nāma ca
```

## 4. Grammar

**Completion through delusion**

```text
mithyā-dṛṣṭeḥ tu
    [niṣṭhā]
    mohena [bhavati]
```

> False view, however, reaches completion through delusion.

`Niṣṭhā` or `samāpanam` is understood from VAK 4.70. The genitive identifies
the course whose completion is being classified; the instrumental identifies
its completion-root.

**The variable-root remainder**

```text
śeṣāṇām
    [niṣṭhā]
    tribhiḥ iṣyate
```

> The completion of the remaining courses is held to be through the three.

The Bhāṣya expands `tribhiḥ` as greed, hatred, or delusion. It does not require
all three roots to be simultaneously present.

**The fourfold distribution of bases**

```text
sattva-bhogau
nāmarūpam ca
nāma ca
    adhiṣṭhānam [bhavanti]
```

> Living being and possession, name-and-form, and name are the bases.

The dual `sattva-bhogau` is coordinated with the two neuter singulars and
predicated collectively as `adhiṣṭhānam`. The exact correspondence is not
expressed syntactically in the verse alone; the Bhāṣya distributes the four
bases successively across the four groups of courses.

Restore completion from IV.70. *Śeṣāṇām* leaves three verbal courses. Distribute
the four bases over the groups in the order established across the two verses.

```nltk-fcfg
% start S
# tokens: mithyā-dṛṣṭeḥ tu mohena śeṣāṇām tribhiḥ iṣyate sattva-bhogau adhiṣṭhānam nāma-rūpam ca nāma ca
S[SEM=<(?view & ?remainder & ?bases)>] -> VIEW[SEM=?view, FALSE_VIEW=?ref_false_view, DELUSION=?ref_delusion] REMAINDER[SEM=?remainder, DELUSION=?ref_delusion, OTHER_SPEECH=?ref_other_speech] BASES[SEM=?bases, FALSE_VIEW=?ref_false_view, OTHER_SPEECH=?ref_other_speech]
VIEW[SEM=<(CompletesWith(?false_view,?delusion))>, FALSE_VIEW=?false_view, DELUSION=?delusion] -> VIEWPOINT[CASE=gen, NUM=sg, SEM=?false_view] TURN[FORM=particle] ROOT[CASE=ins, NUM=sg, SEM=?delusion]
VIEWPOINT[CASE=gen, NUM=sg, SEM=<false_view>] -> 'mithyā-dṛṣṭeḥ'
TURN[FORM=particle] -> 'tu'
ROOT[CASE=ins, NUM=sg, SEM=<delusion>] -> 'mohena'
REMAINDER[SEM=<(CompletesWith(?other_speech,?greed) & CompletesWith(?other_speech,?hatred) & CompletesWith(?other_speech,?delusion))>, DELUSION=?delusion, OTHER_SPEECH=?other_speech] -> REST[CASE=gen, NUM=pl, SEM=?other_speech] ROOTS[CASE=ins, NUM=pl, SEM=?greed, SECOND=?hatred, THIRD=?delusion] HELD[FORM=passive]
REST[CASE=gen, NUM=pl, SEM=<other_speech>] -> 'śeṣāṇām'
ROOTS[CASE=ins, NUM=pl, SEM=<greed>, SECOND=<hatred>, THIRD=<delusion>] -> 'tribhiḥ'
HELD[FORM=passive] -> 'iṣyate'
BASES[SEM=<(Basis(hatred_group,?being) & Basis(greed_group,?possession) & Basis(?false_view,?name_form) & Basis(?other_speech,?name))>, FALSE_VIEW=?false_view, OTHER_SPEECH=?other_speech] -> PAIR[CASE=nom, NUM=dual, SEM=?being, SECOND=?possession] BASE[CASE=nom, NUM=sg] COMPOUND[CASE=nom, NUM=sg, SEM=?name_form] AND[FORM=particle] LAST[CASE=nom, NUM=sg, SEM=?name] PLUS[FORM=particle]
PAIR[CASE=nom, NUM=dual, SEM=<being>, SECOND=<possession>] -> 'sattva-bhogau'
BASE[CASE=nom, NUM=sg] -> 'adhiṣṭhānam'
COMPOUND[CASE=nom, NUM=sg, SEM=<name_form>] -> 'nāma-rūpam'
AND[FORM=particle] -> 'ca'
LAST[CASE=nom, NUM=sg, SEM=<name>] -> 'nāma'
PLUS[FORM=particle] -> 'ca'
```

```nltk-dep
'mohena' -> 'mithyā-dṛṣṭeḥ' | 'tu' | 'iṣyate' | 'adhiṣṭhānam'
'iṣyate' -> 'śeṣāṇām' | 'tribhiḥ'
'adhiṣṭhānam' -> 'sattva-bhogau' | 'nāma-rūpam' | 'ca' | 'nāma'
```

## 5. Translation

### Literal Translation
> False view, however, reaches completion through delusion; the remaining
> courses are held to reach completion through the three. Living being and
> possession, name-and-form, and name are the bases.

### Bhāṣya-informed study translation

> False view reaches completion through delusion; the remaining courses are
> held to reach completion through the three. Living being and object of
> enjoyment, name-and-form, and name are their respective bases.

## 6. Philosophical Translation

> False view, however, reaches completion through delusion; the remaining courses are held to reach completion through the three. Living being and possession, name-and-form, and name are the bases.

## 7. Technical Vocabulary

**`Mithyādṛṣṭi` — false view**

A determinate denial or distortion of the morally causal order. It is not
identical with `moha`: delusion is the completing root, while false view is the
specific mental karmapatha brought to culmination.

**`Adhimātra` — intensified**

The Bhāṣya says delusion become intense (`adhimātrabhūta`) brings false view
to completion. Bare association with delusion is therefore not yet the full
completion claim.

**`Śeṣa` — remainder**

False speech, divisive speech, and disordered speech. They are structurally
variable with respect to completion-root:

```text
greed      for acquisition or advantage
hatred     for injury or division
delusion   through confused determination
```

The examples in this display clarify the functional possibilities; the
Bhāṣya itself establishes the three-root alternative.

**`Adhiṣṭhāna` — objective basis**

That upon which a karmapatha operates or is established. It gives the
objective side of the course without turning that basis into an isolated
substance or generic object.

**`Sattva` — living being**

The basis of killing, hostility, and harsh speech. These courses are completed
in practical relation to a sentient being.

**`Bhoga` — possession or object of enjoyment**

The basis of sexual misconduct, covetousness, and taking what is not given.
The translation preserves both possession and access-to-enjoyment rather than
reducing `bhoga` to an abstract experience.

**`Nāmarūpa` — name-and-form**

The basis assigned to false view. The text states this allocation but does not
here give a further analysis of how false view takes name-and-form as its
basis; that interpretive question should remain open rather than be filled by
a project doctrine.

**`Nāmakāya` — name-complex**

The Bhāṣya's specification of the Kārikā's `nāma`: the structured linguistic
complex serving as the basis of false, divisive, and disordered speech. It is
more determinate than an isolated lexical item.

## 8. Logical Determination

**Completion-root map concluded**

```text
DVEṢA
    killing
    hostility
    harsh speech

LOBHA
    sexual misconduct
    covetousness
    taking what is not given

MOHA
    false view

LOBHA / DVEṢA / MOHA
    false speech
    divisive speech
    disordered speech
```

The first two groups belong to VAK 4.70. VAK 4.71 states the latter two, with
the Bhāṣya identifying the remainder.

**Objective-basis map**

```text
3 courses                       ADHIṢṬHĀNA
killing                         living being
hostility                       (sattva)
harsh speech

3 courses                       ADHIṢṬHĀNA
sexual misconduct              possession / object of enjoyment
covetousness                    (bhoga)
taking what is not given

1 course                        ADHIṢṬHĀNA
false view                      name-and-form
                                (nāmarūpa)

3 courses                       ADHIṢṬHĀNA
false speech                    name-complex
divisive speech                 (nāmakāya)
disordered speech
```

**Three non-interchangeable dimensions**

```text
root
    afflictive ground of completion

course
    determinate practical form

basis
    that upon which the course operates
```

Therefore:

```text
root ≠ course ≠ basis
```

Yet they are not detached classifications. A completed karmapatha is the
one genetic relation articulated through all three.

**Speech as flexible mediation**

The three speech-courses have one kind of basis, `nāmakāya`, while allowing
three different completion-roots. Their linguistic medium remains constant as
their afflictive function varies.

Harsh speech was already assigned in IV.70. Test whether it can return as one of
the three remaining verbal courses. These three allow alternative completing
roots.

```nltk-sem
view : CompletesWith(false_view,delusion)
remainder : CompletesWith(other_speech,greed) & CompletesWith(other_speech,hatred) & CompletesWith(other_speech,delusion)
bases : Basis(hatred_group,being) & Basis(greed_group,possession) & Basis(false_view,name_form) & Basis(other_speech,name)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CompletesWith(false_view,delusion)) & (CompletesWith(other_speech,greed) & CompletesWith(other_speech,hatred) & CompletesWith(other_speech,delusion)) & (Basis(hatred_group,being) & Basis(greed_group,possession) & Basis(false_view,name_form) & Basis(other_speech,name))

# THEORY different_bases
# EXPECT different_bases T
exists x y.(InGroup(harsh,x) & Basis(x,being) & InGroup(false_speech,y) & Basis(y,name))

# THEORY fourth_member
# EXPECT fourth_member F
InGroup(harsh,other_speech) & InGroup(divisive,other_speech)
```

```nltk-valuation
false_view => false_view_d
delusion => delusion_d
other_speech => other_speech_d
greed => greed_d
hatred => hatred_d
hatred_group => hatred_group_d
being => being_d
greed_group => greed_group_d
possession => possession_d
name_form => name_form_d
name => name_d
false_speech => false_speech_d
divisive => divisive_d
disordered => disordered_d
harsh => harsh_d
CompletesWith => {(false_view_d,delusion_d), (other_speech_d,greed_d), (other_speech_d,hatred_d), (other_speech_d,delusion_d)}
Basis => {(hatred_group_d,being_d), (greed_group_d,possession_d), (false_view_d,name_form_d), (other_speech_d,name_d)}
InGroup => {(false_speech_d,other_speech_d), (divisive_d,other_speech_d), (disordered_d,other_speech_d), (harsh_d,hatred_group_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya says intensified delusion brings false view to completion, and
identifies the remaining courses as false speech, divisive speech, and
disordered speech, each completable through greed, hatred, or delusion. It
distributes the ten courses into four groups—three, three, one, and three—
with living being, object of enjoyment, name-and-form, and name-complex as
their respective bases.

The identities of the remainder, the intensified-delusion explanation, and
the exact `3 + 3 + 1 + 3` distribution are supplied by the Bhāṣya.

**From internal root to objective determination**

The introduction of `adhiṣṭhāna` prevents the analysis from remaining an
inward psychology of motive:

```text
subjective root
    → determinate karmapatha
    → objective basis
```

The root becomes objectively effective only through a course operating upon a
determinate field. Conversely, the basis does not determine the ethical act by
itself; it becomes the basis of this course through the rooted activity
directed upon it. In the Organon reading, this is the genetic movement
**Principle → Essence → Base**: the root is its governing Principle, the
determinate course-form its Essence, and the field on which it operates its
Base. The whole karmapatha is this articulated action, rather than only its
middle term. `Adhiṣṭhāna` remains “basis” in the source translation; the
capitalized Base belongs to this project determination.

**The name-complex is a practical medium**

The Bhāṣya's `nāmakāya` matters because speech does not operate upon isolated
dictionary items. Falsehood, division, and disorder work through structured
linguistic designation within a communicative relation. Language can mediate
acquisition, hostility, or deluded determination precisely because its
practical function is not exhausted by reference.

**The limit concerning `nāmarūpa`**

The assignment of false view to name-and-form is textually clear, but its
full rationale is not developed in this immediate unit. The official study
therefore preserves the allocation without treating `nāmarūpa` as a finished
external object or importing a later Organon architecture into the Bhāṣya.

This is the Organon contact. The completion mappings, four bases, and exact
group distribution belong to the Kārikā and Bhāṣya; the account of their unity
as relational Practical Form is the project synthesis.

**Former Philosophical Translation.**
> A course of action is determined neither by inward affliction alone nor by
> an outward event considered in isolation. An afflictive root becomes
> determinate as a particular karmapatha, and that course realizes its
> practical character upon a specific basis: a living being, a possession,
> name-and-form, or a linguistic complex. The completed course is therefore a
> structured relation among root, practical form, and objective basis.

`Objective basis` does not mean a self-standing object abstracted from the
course. `Adhiṣṭhāna` names that upon which this particular karmic determination
is established or directed.

## 10. OWL++ Seed

```text
Class: UnwholesomeKarmicCourse
Class: CompletionRoot
Class: ObjectiveBasis
Class: LivingBeingBasis
Class: PossessionBasis
Class: NameAndFormBasis
Class: NameComplexBasis
Class: FalseView
Class: FalseSpeech
Class: DivisiveSpeech
Class: DisorderedSpeech

ObjectProperty: hasCompletionRoot
ObjectProperty: hasObjectiveBasis
ObjectProperty: operatesUpon
ObjectProperty: completedThrough

LivingBeingBasis SubClassOf ObjectiveBasis
PossessionBasis SubClassOf ObjectiveBasis
NameAndFormBasis SubClassOf ObjectiveBasis
NameComplexBasis SubClassOf ObjectiveBasis

Rule: FalseViewCompletion
    FalseView(?c)
    -> hasCompletionRoot(?c, Delusion)
       and hasObjectiveBasis(?c, NameAndFormBasis)

Rule: VariableRootSpeechCourses
    FalseSpeech(?c) or DivisiveSpeech(?c) or DisorderedSpeech(?c)
    -> hasCompletionRoot(?c, Greed)
       or hasCompletionRoot(?c, Hatred)
       or hasCompletionRoot(?c, Delusion)

Rule: SpeechCoursesHaveNameComplexBasis
    FalseSpeech(?c) or DivisiveSpeech(?c) or DisorderedSpeech(?c)
    -> hasObjectiveBasis(?c, NameComplexBasis)

Rule: HatredTriadHasLivingBeingBasis
    Killing(?c) or Hostility(?c) or HarshSpeech(?c)
    -> hasObjectiveBasis(?c, LivingBeingBasis)

Rule: GreedTriadHasPossessionBasis
    SexualMisconduct(?c) or Covetousness(?c) or TakingWhatIsNotGiven(?c)
    -> hasObjectiveBasis(?c, PossessionBasis)

Constraint: RootCourseAndBasisRemainDistinct
    CompletionRoot,
    UnwholesomeKarmicCourse,
    and ObjectiveBasis
    are separately representable determinations
```
