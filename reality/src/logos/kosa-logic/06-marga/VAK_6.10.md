# VAK_6.10 — Expansion, Return and Attention to the Remainder

## 1. Sanskrit (Devanāgarī)

```sanskrit
आसमुद्रास्थिविस्तारसंक्षेपादादिकर्मिकः ।
पादास्थ्न आकपालार्धत्यागात् कृतजयः स्मृतः ॥ ६.१० ॥
```

## 2. Sanskrit (IAST)

```text
āsamudrāsthi-vistāra-saṃkṣepād ādikarmikaḥ |
pādāsthna ākapālārdha-tyāgāt kṛtajayaḥ smṛtaḥ || 6.10 ||
```

[6.09](VAK_6.09_bhasya.md#6-the-common-support-and-the-particular-ones)
ended with a common Support, the chain of bones. What does the
practitioner do with it? The [Bhāṣya](VAK_6.10_bhasya.md#3-continuous-translation)
distinguishes three degrees of practice. The first two are here.
The striking point is how much the **beginner** already does.

**Textual note.** The separate kārikā and
[Gokhale, p. 93, VI.10](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
give *kapālārdha*, “half the skull,” where the running transcription
[338|12] has *kapālārtha*. The prose settles the issue by repeating
*ardham* twice. The two occurrences refer to different halves.
For *pādāsthna* the study retains the transmitted vowels. The
analysis below restores the case ending before sandhi.

## 3. Lexical Analysis

| Pada or member | Morphology | Force in this passage |
|---|---|---|
| *ā-samudra* | limit expressed with *ā* in composition | as far as the ocean |
| *asthi* | neuter stem within the compound | bone, here the represented chain of bones |
| *vistāra* | nominal stem in composition | extension of the presentation |
| *saṃkṣepāt* | ablative singular ending the first compound | by drawing it back, paired with extension |
| *ādikarmikaḥ* | masculine nominative singular | one beginning the practice |
| *pāda-asthnaḥ* | ablative singular of neuter *pādāsthi*, in the reading adopted here | from the foot bone |
| *ā* | limit marker | as far as, up to and including |
| *kapāla-ardha* | compound member | one half of the skull |
| *tyāgāt* | masculine ablative singular at the end of the compound | by setting aside |
| *kṛta-jayaḥ* | masculine nominative singular possessive compound | one who has gained mastery |
| *smṛtaḥ* | masculine nominative singular past passive participle of √*smṛ* | is reckoned, is held to be |

```text
# tokens: ā-samudra asthi vistāra saṃkṣepāt ādikarmikaḥ pāda-asthnaḥ ā kapāla-ardha tyāgāt kṛta-jayaḥ smṛtaḥ
```

## 4. Grammar

**What is being classified?** *Sa punar ayam aśubhāṃ bhāvayan
yogācāras trividha ucyate*, “this practitioner cultivating the
impure is said to be of three kinds.” It is the practitioner,
*yogācāraḥ*, whom the verse calls *ādikarmikaḥ* and *kṛtajayaḥ*.
The masculine singular *smṛtaḥ* agrees with the person so described.
The grammar carries its force back into the first half.

| Ground of the designation | Designation | Predicate |
|---|---|---|
| *… vistāra-saṃkṣepāt* | *ādikarmikaḥ* | [*smṛtaḥ*] |
| *… tyāgāt* | *kṛtajayaḥ* | *smṛtaḥ* |

**The first ablative covers two movements.** Resolve
*āsamudrāsthi-* as *ā-samudra + asthi*. The *a* at the end of
*samudra* joins the initial *a* of *asthi*. The ending of
*saṃkṣepāt* belongs to the compound as a whole. Before the vowel
of *ādikarmikaḥ* the final *t* is voiced to *d*. The prose tells
us which way each movement runs. *Samudra-paryantām* qualifies
*pṛthivīm*, the earth bounded by the ocean. Then *punaś ca
saṃkṣipan*, “and drawing in again,” introduces the return.

**Why does *pādāsthna* end in a short vowel?** Read *pāda +
asthnaḥ* from the weak stem *asthn-* of *asthi*. Before the
following long *ā*, *-aḥ* loses the visarga and the vowels stay
separate. Thus *pādāsthnaḥ + ā* gives *pādāsthna ā*. The
[visarga rule](https://ayi.info/philosophie/sanskrit-und-devanagari/sandhi/visarga-im-auslaut)
accounts for the surface form. The ending alone permits genitive
or ablative singular. The paired limits and the prose favor the
ablative of departure here.

| Form | Question answered |
|---|---|
| *pādāsthnaḥ* | Where does the setting aside begin? |
| *ā kapālārdha-* | How far does it proceed? |
| *-tyāgāt* | By what operation is the practitioner reckoned to have mastery? |

The prose recasts the starting point as an accusative plural,
*pādāsthīni hitvā*, “having set aside the foot bones.” At the
other end *kapāla + ardha* gives *kapālārdha*. The prose expands
the endpoint into a complete act.

> *kapālasyārdhaṃ hitvā ’rdhaṃ manasi karoti*
>
> Having set aside half of the skull, one attends to the other half.

In *kapālasya + ardham* the first *a* of *ardham* joins the final
*a* of the genitive. In *hitvā + ardham* it joins the long *ā*.
The first *ardham* goes with the absolutive *hitvā*. The second
goes with the finite *manasi karoti*. The same practitioner carries
out both acts. The two accusatives have the same form and refer
to complementary parts.

The chart distinguishes the two ablatives giving grounds from the
ablative giving the starting point. It shares the predicate across
the two designations. The commentary's account of what remains
under attention is tested separately in §8.

```nltk-fcfg
% start S
# tokens: ā-samudra asthi vistāra saṃkṣepāt ādikarmikaḥ pāda-asthnaḥ ā kapāla-ardha tyāgāt kṛta-jayaḥ smṛtaḥ
S[SEM=<(?first(?name,?a) & ?second(?name,?b))>] -> CYCLE[CASE=abl,NUM=sg,SEM=?first] BEGINNER[CASE=nom,NUM=?n,GEN=?g,SEM=?a] REMOVAL[CASE=abl,NUM=sg,SEM=?second] MASTER[CASE=nom,NUM=?n,GEN=?g,SEM=?b] RECKONED[CASE=nom,NUM=?n,GEN=?g,SEM=?name]
CYCLE[CASE=?c,NUM=?n,SEM=<\P x.(P(x,?out) & P(x,?back) & ExtendsTo(?out,?what,?limit))>] -> LIMIT[FORM=member,SEM=?limit] BONE[FORM=stem,SEM=?what] EXTEND[FORM=stem,SEM=?out] CONTRACT[CASE=?c,NUM=?n,SEM=?back]
REMOVAL[CASE=?c,NUM=?n,SEM=<\P x.(P(x,?act) & StartsFrom(?act,?start) & ?to(?act,?end))>] -> START[CASE=abl,NUM=sg,GEN=n,SEM=?start] TO[FORM=particle,SEM=?to] HALF[FORM=member,SEM=?end] LEAVE[CASE=?c,NUM=?n,SEM=?act]
LIMIT[FORM=member,SEM=<ocean>] -> 'ā-samudra'
BONE[FORM=stem,SEM=<skeleton>] -> 'asthi'
EXTEND[FORM=stem,SEM=<expansion>] -> 'vistāra'
CONTRACT[CASE=abl,NUM=sg,SEM=<contraction>] -> 'saṃkṣepāt'
BEGINNER[CASE=nom,NUM=sg,GEN=m,SEM=<beginner>] -> 'ādikarmikaḥ'
START[CASE=abl,NUM=sg,GEN=n,SEM=<footbones>] -> 'pāda-asthnaḥ'
TO[FORM=particle,SEM=<\x y.Reaches(x,y)>] -> 'ā'
HALF[FORM=member,SEM=<halfskull>] -> 'kapāla-ardha'
LEAVE[CASE=abl,NUM=sg,SEM=<relinquishment>] -> 'tyāgāt'
MASTER[CASE=nom,NUM=sg,GEN=m,SEM=<mastery>] -> 'kṛta-jayaḥ'
RECKONED[CASE=nom,NUM=sg,GEN=m,SEM=<\x y.MarkedBy(x,y)>] -> 'smṛtaḥ'
```

```nltk-dep
'smṛtaḥ' -> 'ādikarmikaḥ' | 'kṛta-jayaḥ'
'ādikarmikaḥ' -> 'saṃkṣepāt'
'saṃkṣepāt' -> 'vistāra'
'vistāra' -> 'ā-samudra' | 'asthi'
'kṛta-jayaḥ' -> 'tyāgāt'
'tyāgāt' -> 'pāda-asthnaḥ' | 'kapāla-ardha'
'kapāla-ardha' -> 'ā'
```

## 5. Translation

### Literal Translation

> By extending the bones as far as the ocean and drawing them
> back, one is [reckoned] a beginner. By setting aside [the bones]
> from the foot bone through half the skull, one is reckoned
> to have gained mastery.

### Bhāṣya-informed study translation

> The beginner extends the presentation of skeletons as far as
> the ocean and draws it back to the single skeleton of their
> own body. One is reckoned to have gained mastery when, setting
> aside the bones in order from the feet through half the skull,
> one attends to the remaining half.

## 6. Philosophical Translation

> I begin with my own body. I can extend what I see there to the
> limits of the earth and gather it back to this one body. Now I
> leave out the bones of the feet. What remains is what I attend
> to. How much of the change lies in what I see, and how much in
> what I have learned to do?

This Organon reading takes the two appearances of one's own
skeleton seriously. The Support at the return is already familiar.
What has changed is the practitioner's capacity to extend the
presentation and gather it again.

## 7. Technical Vocabulary

**Yogācāra and ādikarmika — the practitioner and the beginner.**
The present participle *bhāvayan* identifies what this person is
doing, cultivating *aśubhā*. The beginner's designation covers
both the outward movement and the return.

**Adhimucyate and adhimokṣa — resolving upon a presentation and
the power of resolve.** The prose first says *paśyati*, “sees,”
of the complete skeleton. It then repeats *adhimucyate* as the
practitioner brings a second skeleton to mind, extends the
presentation and gathers it again. Expansion is expressly for
increasing *adhimokṣa*.

**Saṃkṣepa and citta-saṃkṣepa.** The practitioner contracts what
is presented for the purpose of gathering Consciousness. In the
next phase *viśeṣa* marks a further refinement of that gathering.
The change of scope and its purpose have different grammatical
expressions.

**Tyāga, hitvā and śeṣa.** The verse names the operation of
setting aside. The prose expresses it by *hitvā*, “having left
aside,” and makes *śeṣam*, “the remainder,” the object of attention.

**Kṛtajaya and kṛtaparijaya.** The verse says “one who has gained
mastery.” The opening prose gives the fuller designation for one
who has become practiced in the exercise. The third designation,
*atikrāntamanaskāra*, is named here and explained in [6.11](VAK_6.11.md).

## 8. Logical Determination

**Can one recognize the beginner from a single presentation?**
Consider two moments. At the first the practitioner sees the whole
skeleton of their own body. At the second the practitioner has
drawn the presentation back from the ocean to just that skeleton.
A description of the Support alone gives the same answer twice.
The second moment completes an exercise that has yet to occur at
the first.

The distinction becomes clearer if we follow the purposes given
in the [Bhāṣya](VAK_6.10_bhasya.md#6-operations-and-functions).

| Operation | What changes in the presentation | What is being exercised |
|---|---|---|
| Expansion | One skeleton, a second, then the earth as far as the ocean filled with them | Increasing the power of resolve |
| Contraction | The many are gathered back to the practitioner's own complete skeleton | Gathering Consciousness |
| Successive setting aside | Within that single skeleton, parts are left out in order | A finer gathering of Consciousness |

**Which half?** At the last step of 6.10 the practitioner leaves
half the skull out of consideration and attends to half the skull.
A record containing only the words “half the skull” could reverse
the two acts without anyone noticing. The model uses *halfa* and
*halfb* for two complementary portions. Either can be set aside.
The text gives no preference for a particular side.

The first theory reuses the two designations derived in §4.
The next theories test the prose. *Next* connects selected
moments in the account, with intermediate extensions omitted.
*Returned* records whether the outward and return movements have
been completed. The names *initial* and *back* refer to moments
in one person's practice.

For the two examples of setting aside, *Given* lists the parts
under consideration at the start of that step. *Leaves* records
the part set aside. *Attends* must then contain exactly the parts
that remain. The examples record the first and last steps. The
prose supplies *krameṇa*, “in order,” without listing every
intermediate part.

```nltk-sem
first : (MarkedBy(beginner,expansion) & MarkedBy(beginner,contraction) & ExtendsTo(expansion,skeleton,ocean))
second : (MarkedBy(mastery,relinquishment) & StartsFrom(relinquishment,footbones) & Reaches(relinquishment,halfskull))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MarkedBy(beginner,expansion) & MarkedBy(beginner,contraction) & ExtendsTo(expansion,skeleton,ocean) & MarkedBy(mastery,relinquishment) & StartsFrom(relinquishment,footbones) & Reaches(relinquishment,halfskull))

# THEORY sequence
# EXPECT sequence T
Next(initial,second) & Next(second,extent) & Next(extent,back)
Shows(initial,own) & Shows(second,another) & Shows(extent,many) & Shows(back,own)
-Returned(initial) & Returned(back)
all x.(Returned(x) <-> (Shows(x,own) & exists y.(Next(y,x) & Shows(y,many))))

# THEORY support_suffices
# EXPECT support_suffices F
all x.(Shows(x,own) -> Returned(x))

# THEORY purposes
# EXPECT purposes T
Aim(expansion,strengthenresolve) & Aim(contraction,gather) & Aim(relinquishment,refine)

# THEORY begin_setting_aside
# EXPECT begin_setting_aside T
Given(startcut,footbones) & Given(startcut,rest) & Leaves(startcut,footbones) & -Leaves(startcut,rest)

# THEORY last_step
# EXPECT last_step T
Given(lastcut,halfa) & Given(lastcut,halfb) & -(halfa=halfb)
(Leaves(lastcut,halfa) <-> -Leaves(lastcut,halfb))

# THEORY remainder
# EXPECT remainder T
all x y.(Attends(x,y) <-> (Given(x,y) & -Leaves(x,y)))
all x y.(Leaves(x,y) -> Given(x,y))

# THEORY attends_to_removed_part
# EXPECT attends_to_removed_part F
exists x y.(Leaves(x,y) & Attends(x,y))

# THEORY nothing_left
# EXPECT nothing_left F
-exists y.Attends(lastcut,y)

# THEORY enumeration
# EXPECT enumeration T
Mentioned(beginner) & Mentioned(mastery) & Mentioned(third)

# THEORY third_already_defined
# EXPECT third_already_defined F
Mentioned(third) & (exists x.MarkedBy(third,x))
```

```nltk-valuation
beginner => beginner
mastery => mastery
third => third
expansion => expansion
contraction => contraction
relinquishment => relinquishment
skeleton => skeleton
ocean => ocean
footbones => footbones
halfskull => halfskull
initial => initial
second => second
extent => extent
back => back
own => own
another => another
many => many
strengthenresolve => strengthenresolve
gather => gather
refine => refine
startcut => startcut
lastcut => lastcut
rest => rest
halfa => halfa
halfb => halfb
Mentioned => {beginner, mastery, third}
MarkedBy => {(beginner,expansion), (beginner,contraction), (mastery,relinquishment)}
ExtendsTo => {(expansion,skeleton,ocean)}
StartsFrom => {(relinquishment,footbones)}
Reaches => {(relinquishment,halfskull)}
Next => {(initial,second), (second,extent), (extent,back)}
Shows => {(initial,own), (second,another), (extent,many), (back,own)}
Returned => {back}
Aim => {(expansion,strengthenresolve), (contraction,gather), (relinquishment,refine)}
Given => {(startcut,footbones), (startcut,rest), (lastcut,halfa), (lastcut,halfb)}
Leaves => {(startcut,footbones), (lastcut,halfa)}
Attends => {(startcut,rest), (lastcut,halfb)}
```

## 9. Interpretive Note

**The same person, the same Support, a new capacity.** In
[6.09](VAK_6.09.md#9-interpretive-note) the question was which
practice suits this individual. The first movement of 6.10
returns the individual to a Support already seen. Now the
practitioner can arrive there by gathering into one what they
have themselves extended to many.

**Organon reading.** There is a practical difference between
finding one's attention confined to a single thing and being
able to gather it there. The outward movement gives the return
its significance. Even in the second exercise, setting aside
something is only half the description. The other half says
what the practitioner can still attend to.

The scope of *jaya* here is mastery of the exercise. The limit
on the abandonment of affliction at the end of 6.09 still applies.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: AsubhaPractitioner
    SubClassOf: Practitioner
Class: BeginnerAsubhaPractitioner
    SubClassOf: AsubhaPractitioner
Class: MasteredAsubhaPractitioner
    SubClassOf: AsubhaPractitioner
Class: AtikrantamanaskaraPractitioner
    SubClassOf: AsubhaPractitioner
Class: CognitiveRepresentation
Class: SkeletonRepresentation
    SubClassOf: CognitiveRepresentation
Class: CompleteSkeletonRepresentation
    SubClassOf: SkeletonRepresentation
Class: ExpandedSkeletonField
    SubClassOf: SkeletonRepresentation
Class: HalfSkullRepresentation
    SubClassOf: SkeletonRepresentation
Class: CognitiveOperation
Class: LocalFixation
    SubClassOf: CognitiveOperation
Class: CoveringRemoval
    SubClassOf: CognitiveOperation
Class: Expansion
    SubClassOf: CognitiveOperation
Class: Contraction
    SubClassOf: CognitiveOperation
Class: ProgressiveRelinquishment
    SubClassOf: CognitiveOperation
Class: CognitiveCapacity
Class: DeterminateResolution
    SubClassOf: CognitiveCapacity
Class: CittaGathering
    SubClassOf: CognitiveCapacity
Class: FinerCittaGathering
    SubClassOf: CittaGathering
Class: RepresentationMastery
    SubClassOf: CognitiveCapacity

ObjectProperty: performsOperation
    Domain: Practitioner
    Range: CognitiveOperation

ObjectProperty: transformsRepresentation
    Domain: CognitiveOperation
    Range: CognitiveRepresentation

ObjectProperty: trainsCapacity
    Domain: CognitiveOperation
    Range: CognitiveCapacity

ObjectProperty: resultsIn
    Domain: CognitiveOperation
    Range: CognitiveRepresentation

ObjectProperty: hasPracticeStage
    Domain: Practitioner
    Range: PractitionerStage

Assertion: Expansion trainsCapacity DeterminateResolution
Assertion: Expansion resultsIn ExpandedSkeletonField
Assertion: Contraction trainsCapacity CittaGathering
Assertion: Contraction resultsIn CompleteSkeletonRepresentation
Assertion: ProgressiveRelinquishment trainsCapacity FinerCittaGathering
Assertion: ProgressiveRelinquishment resultsIn HalfSkullRepresentation

Rule: performsOperation(?person, Expansion)
      AND performsOperation(?person, Contraction)
      AND returnsToOwnSkeleton(?person, Contraction)
    -> BeginnerAsubhaPractitioner(?person)

Rule: performsOperation(?person, ProgressiveRelinquishment)
      AND leavesRemainder(?person, HalfSkullRepresentation)
      AND attendsToRemainder(?person, HalfSkullRepresentation)
    -> MasteredAsubhaPractitioner(?person)

Constraint: SkeletonRepresentation
    hasFunction TherapeuticCounterSupport
    doesNotEntail UltimateBodyDescription

Constraint: RepresentationMastery
    doesNotEntail DefinitiveAbandonment

View: AsubhaRepresentationTraining
    Preserves: PractitionerStage, StartingSupport,
               OperationType, RepresentationScope,
               IntendedFunction, RemainingSupport,
               EffectBoundary, SourceAttribution,
               SourceProvenance
```

The seed distinguishes extension, concentration, and relinquishment, and keeps
mastery over a therapeutic representation separate from definitive abandonment.
