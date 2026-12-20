# VAK_6.09 — Who Enters Cultivation by Which Means?

## 1. Sanskrit (Devanāgarī)

```sanskrit
तत्रावतारोऽशुभया चानापानस्मृतेन च ।
अधिरागवितर्काणां शङ्कला सर्वरागिणाम् ॥ ६.९ ॥
```

## 2. Sanskrit (IAST)

```text
tatrāvatāro ’śubhayā cānāpānasmṛtena ca |
adhirāgavitarkāṇāṃ śaṅkalā sarvarāgiṇām || 6.9 ||
```

At the end of [6.08](VAK_6.08_bhasya.md#3-continuous-translation)
we learned what the practitioner must be like for cultivation to
succeed. The [Bhāṣya](VAK_6.09_bhasya.md#3-continuous-translation)
resumes that person with *tasya*, “for that very one.” The question
has changed. How does this person enter cultivation?

**Textual note.** The separate electronic kārikā has *śaṃkalā
sarvārāgiṇām*. The running verse [337|20] and
[Gokhale, p. 93, VI.9](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
give *śaṅkalā sarvarāgiṇām*. The nasal spellings *ṃ* and *ṅ*
before *k* represent the same sound here. The short *a* in
*sarva-rāgiṇām* matters for the division of the compound.
[Pradhan, p. 337 n. 4](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=178)
also records variation between initial *ś* and *s*. The prose
*asthi-saṃkalā*, “chain of bones,” identifies the intended Support.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *tatra* | locative adverb | there, in the cultivation just discussed |
| *avatāraḥ* | masculine nominative singular | entry, subject of the supplied *bhavati* |
| *aśubhayā* | instrumental singular of feminine *aśubhā* | by contemplation of the impure |
| *ca* | first of two coordinating particles | marks the first means |
| *ānāpāna-smṛtena* | instrumental singular of neuter *ānāpāna-smṛta* | by recollection of inhalation and exhalation |
| *ca* | second coordinating particle | completes the pair of means |
| *adhi-rāga-vitarkāṇām* | genitive plural of a compound describing persons | for those in whom attachment or discursive thought predominates |
| *śaṅkalā* | feminine nominative singular | the skeletal framework, subject of *śasyate* in the prose |
| *sarva-rāgiṇām* | masculine genitive plural of *sarva-rāgin* | for all those subject to the forms of attachment in question |

```text
# tokens: tatra avatāraḥ aśubhayā ca ānāpāna-smṛtena ca adhi-rāga-vitarkāṇām śaṅkalā sarva-rāgiṇām
```

## 4. Grammar

**Two words in the question determine the first two words of the
verse.** The commentary asks *tasya … kathaṃ tasyāṃ bhāvanāyām
avatāro bhavati?* The genitive *tasya* picks out the practitioner.
The feminine locative *tasyām* agrees with *bhāvanāyām*. The
verse resumes that locative with *tatra*. Its nominative
*avatāraḥ* takes *bhavati* from the question.

Read *tatra + avatāraḥ + aśubhayā* in *tatrāvatāro ’śubhayā*.
Final *a* and initial *a* coalesce. Before initial *a*, final *-aḥ*
becomes *-o* and the avagraha marks the lost *a*. In *cānāpāna-*
the junction is *ca + ānāpāna-*.

**Why *smṛtena*?** The commentator interrupts the verse after the
second *ca* to say *smṛtir eva smṛtam*, “*smṛtam* is precisely
*smṛti*.” He then asks the question again with the ordinary
feminine instrumental *smṛtyā*. The verse's neuter form survives
in the grammar. The two expressions designate the same practice.

**Who goes with which instrumental?** *Ca … ca* coordinates two
means. The prose asks *keṣāṃ punar aśubhayā, keṣām ānāpānasmṛtyā*,
“for whom by the first, for whom by the second?” It answers
*yathākramam*, “in the order given,” just before quoting the genitive
plural. The gloss *adhiko rāgo vitarkaś caiṣām* explains *adhi-*
by *adhika*, predominant. Then the commentary returns to the
singular twice.

| Relative clause | Correlative answer | Entry |
|---|---|---|
| *yo … rāgacaritaḥ* | *tasya aśubhayā* | For one in whom attachment predominates, by contemplation of the impure |
| *yo … vitarkacaritaḥ* | *tasya ānāpānasmṛtyā* | For one in whom discursive thought predominates, by recollection of breathing |

**A new nominative changes the question.** Before the final pāda
the prose supplies *abhedena tu śasyate*, “but [one thing] is
recommended without distinction.” *Śaṅkalā* is what is recommended.
*Sarvarāgiṇām* gives the people for whom it is recommended. In
*adhirāgavitarkāṇāṃ śaṅkalā* the anusvāra represents the preceding
genitive's final *-m* before *ś*.

The grammar pairs the two means by position. The last clause
quantifies over practitioners exhibiting the attachment just
discussed. Its verb comes from *śasyate*. The relation of the
skeleton to *aśubhā* as a Support is explained separately in §8.

The two particles have the same spelling. The dependency grammar
alone also admits both under the second instrumental. The feature
grammar requires a *ca* after each means, and the dependency test
checks that each particle follows its own head.

```nltk-fcfg
% start S
# tokens: tatra avatāraḥ aśubhayā ca ānāpāna-smṛtena ca adhi-rāga-vitarkāṇām śaṅkalā sarva-rāgiṇām
S[SEM=<(?entry & ?common)>] -> ENTRY[SEM=?entry] COMMON[SEM=?common]
ENTRY[SEM=<(?enter(?a,?one,?where) & ?enter(?b,?two,?where))>] -> THERE[FORM=adv,SEM=?where] ENTRYHEAD[CASE=nom,NUM=sg,GEN=m,SEM=?enter] MEANS[FIRST=?one,SECOND=?two] PERSONS[CASE=gen,NUM=pl,FIRST=?a,SECOND=?b]
MEANS[FIRST=?one,SECOND=?two] -> IMPURE[CASE=ins,NUM=sg,GEN=f,SEM=?one] AND BREATH[CASE=ins,NUM=sg,GEN=n,SEM=?two] AND
COMMON[SEM=<?all(?what)>] -> FRAME[CASE=nom,NUM=sg,GEN=f,SEM=?what] RECIPIENTS[CASE=gen,NUM=pl,GEN=m,SEM=?all]
THERE[FORM=adv,SEM=<cultivation>] -> 'tatra'
ENTRYHEAD[CASE=nom,NUM=sg,GEN=m,SEM=<\x y z.EntryBy(x,y,z)>] -> 'avatāraḥ'
IMPURE[CASE=ins,NUM=sg,GEN=f,SEM=<asubha>] -> 'aśubhayā'
AND -> 'ca'
BREATH[CASE=ins,NUM=sg,GEN=n,SEM=<breath>] -> 'ānāpāna-smṛtena'
PERSONS[CASE=gen,NUM=pl,FIRST=<attachment>,SECOND=<discursiveness>] -> 'adhi-rāga-vitarkāṇām'
FRAME[CASE=nom,NUM=sg,GEN=f,SEM=<skeleton>] -> 'śaṅkalā'
RECIPIENTS[CASE=gen,NUM=pl,GEN=m,SEM=<\y.all x.(Attached(x) -> Recommended(y,x))>] -> 'sarva-rāgiṇām'
```

```nltk-dep
'avatāraḥ' -> 'tatra' | 'aśubhayā' | 'ānāpāna-smṛtena' | 'adhi-rāga-vitarkāṇām' | 'śaṅkalā'
'aśubhayā' -> 'ca'
'ānāpāna-smṛtena' -> 'ca'
'śaṅkalā' -> 'sarva-rāgiṇām'
```

## 5. Translation

### Literal Translation

> Entry there is by contemplation of the impure and by recollection
> of inhalation and exhalation, for those in whom attachment and
> discursive thought predominate [respectively]. For all those
> subject to attachment the skeletal framework [is recommended].

### Bhāṣya-informed study translation

> One in whom attachment predominates enters cultivation by
> contemplating the impure. One in whom discursive thought
> predominates enters by recollecting the breath. For all four
> kinds of bodily attachment the skeleton is recommended as a
> common Support.

## 6. Philosophical Translation

> I have learned what the work is. How do I enter it? What
> continually occupies me matters here. The very differences of
> bodily form that help one person examine an attachment may
> give another person more to think about.

This Organon reading follows the first explanation reported in
the Bhāṣya. The same capacity of a practice to bring differences
to attention can matter in opposite ways to two practitioners.

## 7. Technical Vocabulary

**Pātrībhūta and avatāra — becoming fit and entering.** The
practitioner has become a suitable vessel for cultivation. The
question of how this person enters the work still has to be asked.

**Aśubhā and ānāpānasmṛti.** We follow the
[Mārga vocabulary](../essays/technical-expressions-vol-iii.md)
in rendering these “contemplation of the impure” and “recollection
of breathing.” In the first practice the particular aspect of
the body that attracts the practitioner matters to the choice
of Support. The second practice is named here by *smṛti*.

**Rāga and vitarka.** Attachment and discursive thought are
distinguished here by what predominates in the person. Compare
the unqualified use of *vitarka* here with *akuśala-vitarka*,
“unskillful thought,” in [6.06](VAK_6.06.md#7-technical-vocabulary).
The present question concerns its predominance.

**Ālambana and viṣaya — Support and Condition.** One explanation
compares the Supports of the two practices. Another compares the
orientation of attention. In the latter, the Condition of
eye-Cognition is what contemplation of the impure closely examines.

**Śaṅkalā — skeletal framework.** The prose makes the reference
to bones explicit. *Abhedena*, “without distinction,” applies to
the recommendation across the four forms of attachment. The
preceding distinctions remain available when selecting a particular
Support.

**Adhimukti and prādeśika.** The final compound characterizes
the attention (*manaskāra*) exercised in *aśubhā*. A practitioner
resolves upon a particular presentation and attends to a limited
aspect. The closing statement distinguishes suppression
(*viṣkambhaṇa*) from abandonment of affliction (*kleśa-prahāṇa*).

## 8. Logical Determination

**What does the change from *keṣām* to *tasya* accomplish?** We
have two assignments in the verse. The prose applies them to a
person. Suppose a practitioner is attracted to someone's bearing
and is also given to discursive thought. Learning that this person
experiences attachment tells us why the skeleton is relevant. We
still need to ask which tendency predominates to apply the rule
about entry.

The model distinguishes the following questions.

| Question | Relation | What fixes the answer |
|---|---|---|
| Which means of entry goes with which predominance? | *EntryBy* | The order supplied by *yathākramam* |
| Which means suits this person in the example? | *Suited* | The person's predominant tendency together with that order |
| For whom is the skeleton recommended? | *Recommended* | *Sarva-rāgiṇām* read with *abhedena* |
| What role does it play? | *SupportOf* | It supplies a presentation within *aśubhā* |
| What does that practice accomplish here? | *Suppresses* and *Abandons* | The final contrast at [338\|01–02] |

**The example.** Four people illustrate attachment to complexion,
configuration, touch and bearing. The fourth also illustrates
predominant discursive thought. A fifth illustrates discursive
thought alone. These are constructed cases. The model makes no
general rule about ties or about a person's character remaining
the same through time.

Keep the four particular presentations distinct from the skeleton
common to all four. *DiscussedWith* records the sequence of the
commentary. This permits us to test the associations while leaving
the [verb at 337|17](VAK_6.09_bhasya.md#5-translation-and-interpretation)
open. Likewise, *Cites* keeps the two reported explanations for
breath recollection separate. Either can be removed from the model
without changing the grammar of entry.

```nltk-sem
ordered : (EntryBy(attachment,asubha,cultivation) & EntryBy(discursiveness,breath,cultivation))
common : all x.(Attached(x) -> Recommended(skeleton,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(EntryBy(attachment,asubha,cultivation) & EntryBy(discursiveness,breath,cultivation) & (all x.(Attached(x) -> Recommended(skeleton,x))))

# THEORY distribution
# EXPECT distribution T
all x y.(Suited(x,y) <-> exists z.(Predominant(x,z) & EntryBy(z,y,cultivation)))

# THEORY both_for_everyone
# EXPECT both_for_everyone F
all x.(Practitioner(x) -> (Suited(x,asubha) & Suited(x,breath)))

# THEORY four_kinds
# EXPECT four_kinds T
all x.(Attached(x) <-> (DrawnTo(x,complexion) | DrawnTo(x,configuration) | DrawnTo(x,touch) | DrawnTo(x,bearing)))
exists x.DrawnTo(x,complexion)
exists x.DrawnTo(x,configuration)
exists x.DrawnTo(x,touch)
exists x.DrawnTo(x,bearing)

# THEORY particular_presentations
# EXPECT particular_presentations T
DiscussedWith(complexion,discoloration) & DiscussedWith(configuration,scattering) & DiscussedWith(touch,decay) & DiscussedWith(bearing,stillness)

# THEORY common_support
# EXPECT common_support T
SupportOf(skeleton,asubha) & -(exists x.EntryBy(x,skeleton,cultivation))

# THEORY recommendation_fixes_entry
# EXPECT recommendation_fixes_entry F
all x.(Recommended(skeleton,x) -> Suited(x,asubha))

# THEORY first_account
# EXPECT first_account T
Cites(firstgroup,breath,unvaried) & Cites(firstgroup,asubha,particularshape)

# THEORY second_account
# EXPECT second_account T
Cites(others,breath,notoutward) & Cites(others,asubha,outward)

# THEORY limit
# EXPECT limit T
Resolutive(asubha) & Limited(asubha) & Suppresses(asubha,affliction) & -Abandons(asubha,affliction)

# THEORY suppression_suffices
# EXPECT suppression_suffices F
all x.(Suppresses(x,affliction) -> Abandons(x,affliction))
```

```nltk-valuation
attachment => attachment
discursiveness => discursiveness
asubha => asubha
breath => breath
cultivation => cultivation
skeleton => skeleton
complexion => complexion
configuration => configuration
touch => touch
bearing => bearing
discoloration => discoloration
scattering => scattering
decay => decay
stillness => stillness
firstgroup => firstgroup
others => others
unvaried => unvaried
particularshape => particularshape
notoutward => notoutward
outward => outward
affliction => affliction
Practitioner => {one, two, three, four, five}
EntryBy => {(attachment,asubha,cultivation), (discursiveness,breath,cultivation)}
Predominant => {(one,attachment), (two,attachment), (three,attachment), (four,discursiveness), (five,discursiveness)}
Suited => {(one,asubha), (two,asubha), (three,asubha), (four,breath), (five,breath)}
Attached => {one, two, three, four}
DrawnTo => {(one,complexion), (two,configuration), (three,touch), (four,bearing)}
Recommended => {(skeleton,one), (skeleton,two), (skeleton,three), (skeleton,four)}
DiscussedWith => {(complexion,discoloration), (configuration,scattering), (touch,decay), (bearing,stillness)}
SupportOf => {(skeleton,asubha)}
Cites => {(firstgroup,breath,unvaried), (firstgroup,asubha,particularshape), (others,breath,notoutward), (others,asubha,outward)}
Resolutive => {asubha}
Limited => {asubha}
Suppresses => {(asubha,affliction)}
Abandons => {}
```

## 9. Interpretive Note

**The reach of *sarva*.** The skeleton is recommended across
all four forms of bodily attachment. Does that give the practice
the power to abandon the affliction? The final sentence denies
precisely that inference. The range of persons for whom a Support
is useful and the extent of its efficacy are independent questions.

**Organon reading.** In [6.08](VAK_6.08.md#9-interpretive-note)
the practitioner received work to do. Here the question “for whom?”
enters into the determination of the work itself. In the first
reported account a very precise presentation of bodily configuration
may give discursive thought something further to work on. The
living individual matters to the choice of means because the
individual is already active in taking up the Support.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: PractitionerCharacter
Class: DesireDominantCharacter
    SubClassOf: PractitionerCharacter
Class: DiscursiveThoughtDominantCharacter
    SubClassOf: PractitionerCharacter
Class: PathEntryPractice
Class: AsubhaCultivation
    SubClassOf: PathEntryPractice
Class: BreathRecollection
    SubClassOf: PathEntryPractice
Class: PredominantTendency
Class: Affliction
Class: Desire
    SubClassOf: PredominantTendency
    SubClassOf: Affliction
Class: DiscursiveThought
    SubClassOf: PredominantTendency
Class: DesireSubtype
Class: ColorDesire
    SubClassOf: DesireSubtype
Class: ConfigurationDesire
    SubClassOf: DesireSubtype
Class: TouchDesire
    SubClassOf: DesireSubtype
Class: BehaviorPresentationDesire
    SubClassOf: DesireSubtype
Class: CognitiveSupport
Class: UnattractiveSupport
    SubClassOf: CognitiveSupport
Class: SkeletonRepresentation
    SubClassOf: UnattractiveSupport
Class: BreathingProcess
    SubClassOf: CognitiveSupport
Class: PathEffect
Class: Suppression
    SubClassOf: PathEffect
Class: DefinitiveAbandonment
    SubClassOf: PathEffect

ObjectProperty: hasPredominantCharacter
    Domain: Practitioner
    Range: PractitionerCharacter

ObjectProperty: selectsPractice
    Domain: PractitionerCharacter
    Range: PathEntryPractice

ObjectProperty: counteracts
    Domain: PathEntryPractice
    Range: PredominantTendency

ObjectProperty: takesSupport
    Domain: PathEntryPractice
    Range: CognitiveSupport

ObjectProperty: producesEffect
    Domain: PathEntryPractice
    Range: PathEffect

ObjectProperty: operatesOn
    Domain: PathEntryPractice
    Range: InterventionSite

Assertion: DesireDominantCharacter selectsPractice AsubhaCultivation
Assertion: DiscursiveThoughtDominantCharacter selectsPractice BreathRecollection
Assertion: AsubhaCultivation counteracts Desire
Assertion: AsubhaCultivation operatesOn RepresentedBody
Reported: BreathRecollection counteracts DiscursiveThought
Assertion: BreathRecollection operatesOn CognitiveProcess
Assertion: AsubhaCultivation takesSupport SkeletonRepresentation
Assertion: BreathRecollection takesSupport BreathingProcess
Assertion: AsubhaCultivation producesEffect Suppression

Constraint: AsubhaCultivation
    doesNotProduce DefinitiveAbandonment

View: DiagnosticPathEntry
    Preserves: PractitionerIdentity, PredominantCharacter,
               AfflictionSubtype, SelectedPractice,
               CognitiveSupport, InterventionSite,
               EffectType, EffectScope,
               SourceAttribution, SourceProvenance
```

The seed records diagnostic selection, differentiated intervention sites, and
the exact effect boundary between suppression and definitive abandonment.
