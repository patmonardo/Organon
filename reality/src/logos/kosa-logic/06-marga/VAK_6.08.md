# VAK_6.08 — Livelihood and Work, “Mine” and “I”

## 1. Sanskrit (Devanāgarī)

```sanskrit
कर्मान्तेन त्रिभिर्वृत्तिस्तृष्णोत्पादविपक्षतः ।
ममाहंकारवस्त्विच्छातत्कालात्यन्तशान्तये ॥ ६.८ ॥
```

## 2. Sanskrit (IAST)

```text
karmāntena tribhir vṛttis tṛṣṇotpāda-vipakṣataḥ |
mamāhaṃkāra-vastv-icchā-tatkālātyanta-śāntaye || 6.8 ||
```

[6.07](VAK_6.07.md#8-logical-determination) ended with a question
about the fourth noble lineage. How can delight in abandonment and
cultivation have non-greed as its nature? Here the [Bhāṣya](VAK_6.08_bhasya.md#3-continuous-translation)
asks what the Blessed One showed through **all four** lineages.
The first word of the reply puts the fourth first.

**Textual note.** Both electronic texts and
[Pradhan, p. 336 n. 2](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=178)
give *karmāntena*. [Gokhale, p. 93, VI.8](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12)
prints *karmāntyena*. Read *karma antena* here, *karma antyena*
in Gokhale. Both readings give “work by the last.”

In the second line the local texts have *mamāha kāra-*.
[Pradhan, p. 337](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=178)
also lacks a visible nasal in the verse at the manuscript division.
The study retains the nasal on the evidence of Gokhale's *mamā’haṅkāra-*
and the prose *ahaṃkāra-vastu*. The line runs through *icchā* to
the one dative ending *-śāntaye*.

## 3. Lexical Analysis

| Pada or member | Morphology | Force in this passage |
|---|---|---|
| *karma* | neuter nominative singular of *karman* | the work shown to the disciples |
| *antena* | instrumental singular of *anta* | by the last of the four lineages |
| *tribhiḥ* | instrumental plural of *tri*, here with masculine *āryavaṃśaiḥ* | by the three just identified as forms of contentment |
| *vṛttiḥ* | feminine nominative singular | livelihood, how one sustains oneself |
| *tṛṣṇā-utpāda-vipakṣataḥ* | adverbial formation in *-tas* with causal force | because the lineages counter the arising of thirst |
| *mama-ahaṃkāra* | compressed coordination, expanded as *mamakāra* and *ahaṃkāra* | making “mine” and making “I” |
| *vastu* | neuter stem within the compound | that with respect to which either determination is made |
| *icchā* | feminine stem within the compound | desire, glossed here as *tṛṣṇā* |
| *tat-kāla* | compound member | for the time being |
| *atyanta* | compound member | definitively, to completion |
| *śāntaye* | feminine dative singular of *śānti* | for the pacification of that desire |

```text
# tokens: karma antena tribhiḥ vṛttiḥ tṛṣṇā-utpāda-vipakṣataḥ mama-ahaṃkāra vastu icchā tat-kāla atyanta śāntaye
```

## 4. Grammar

**What does the first long *ā* join?** In *karma + antena* the
two short vowels coalesce. The result looks exactly like the
instrumental of *karmānta*, “occupation.” The noun *karmānta*
occurs in the very next sentence, when the commentary speaks of
the livelihood and occupation the disciples have given up. Read
on to the distribution at [336|16] before dividing the verse.

| Order | First assignment | Second assignment |
|---|---|---|
| Verse | *karma antena* | *tribhiḥ vṛttiḥ* |
| Prose | *tribhir āryavaṃśair vṛttiḥ* | *caturthena karma* |

The first pāda places the two nominatives at its outer ends
and the two instrumentals together in the middle. The prose
reverses the order of the assignments. It gives *caturthena*
for *antena* and leaves *karma* as a nominative. The predicate comes
from *kiṃ darśitaṃ bhagavatā*, “what was shown by the Blessed One?” In continuous recitation *tribhiḥ* gives
*tribhir* before *v*, and *vṛttiḥ* gives *vṛttis* before *t*.

**Why prescribe these two?** *Kasmāt* [336|17–18] asks for the
reason. The answer ends in *-taḥ*. Resolve *tṛṣṇotpāda* as
*tṛṣṇā + utpāda*. The prose recasts *vipakṣataḥ* as *eṣāṃ
pratipakṣeṇa*, “as a counterforce to these,” after enumerating
the four occasions on which thirst arises.

**What governs the entire second line?** Work back from *śāntaye*,
“for the pacification.” The intervening members answer three
questions. What is to be pacified? Desire. Desire concerning
what? What is taken as “mine” and what is taken as “I.” To what
extent? For the time being or definitively.

In *mamāhaṃkāra* the junction is *mama + ahaṃkāra*. The prose
repeats *-kāra-vastu* for each member. In *vastv-icchā* the
*u* of *vastu* becomes *v* before *i*. The long *ā* of *icchā*
is part of its stem. The prose makes the relation explicit with
the genitive *mamakāra-vastv-icchāyāḥ*, “of desire concerning
what is made mine.” The members *tatkāla* and *atyanta* join
to form *tatkālātyanta*.

The last word needed to distribute the purposes occurs in the
prose, *ubhaya*, “both,” in *ubhayecchātyantaśāntaye*. The
grammar uses this gloss in applying the final purpose to **both**
desires. The tokens separate compound members for analysis. Only
the head *śāntaye* bears the dative.

```nltk-fcfg
% start S
# tokens: karma antena tribhiḥ vṛttiḥ tṛṣṇā-utpāda-vipakṣataḥ mama-ahaṃkāra vastu icchā tat-kāla atyanta śāntaye
S[SEM=<(?roles & ?reason & ?purpose(?three,?last))>] -> ROLES[THREE=?three,LAST=?last,SEM=?roles] REASON[FORM=tas,SEM=?reason] PURPOSE[CASE=dat,NUM=sg,GEN=f,SEM=?purpose]
ROLES[THREE=?three,LAST=?last,SEM=<(Shows(?last,?work) & Shows(?three,?life))>] -> WORK[CASE=nom,NUM=sg,GEN=n,SEM=?work] LAST[CASE=ins,NUM=sg,SEM=?last] THREE[CASE=ins,NUM=pl,SEM=?three] LIFE[CASE=nom,NUM=sg,GEN=f,SEM=?life]
PURPOSE[CASE=?case,NUM=?n,GEN=?g,SEM=<\x y.(?aim(x,?mine,?now) & ?aim(y,?mine,?end) & ?aim(y,?self,?end))>] -> DESIRES[MINE=?mine,SELF=?self] TIME[FORM=stem,SEM=?now] EXTENT[FORM=stem,SEM=?end] PEACE[CASE=?case,NUM=?n,GEN=?g,SEM=?aim]
DESIRES[MINE=<?desire(?base(?m))>,SELF=<?desire(?base(?i))>] -> MAKING[FORM=stem,MINE=?m,SELF=?i] BASE[FORM=stem,SEM=?base] DESIRE[FORM=stem,SEM=?desire]
WORK[CASE=nom,NUM=sg,GEN=n,SEM=<work>] -> 'karma'
LAST[CASE=ins,NUM=sg,SEM=<fourth>] -> 'antena'
THREE[CASE=ins,NUM=pl,SEM=<firstthree>] -> 'tribhiḥ'
LIFE[CASE=nom,NUM=sg,GEN=f,SEM=<livelihood>] -> 'vṛttiḥ'
REASON[FORM=tas,SEM=<Counters(four,thirstarising)>] -> 'tṛṣṇā-utpāda-vipakṣataḥ'
MAKING[FORM=stem,MINE=<mine>,SELF=<self>] -> 'mama-ahaṃkāra'
BASE[FORM=stem,SEM=<\x y.BasisOf(y,x)>] -> 'vastu'
DESIRE[FORM=stem,SEM=<\P x.exists y.(P(y) & DesireFor(x,y))>] -> 'icchā'
TIME[FORM=stem,SEM=<temporary>] -> 'tat-kāla'
EXTENT[FORM=stem,SEM=<final>] -> 'atyanta'
PEACE[CASE=dat,NUM=sg,GEN=f,SEM=<\x P y.((exists u.P(u)) & (all z.(P(z) -> AimsToQuiet(x,z,y))))>] -> 'śāntaye'
```

```nltk-dep
'karma' -> 'antena' | 'vṛttiḥ' | 'tṛṣṇā-utpāda-vipakṣataḥ' | 'śāntaye'
'vṛttiḥ' -> 'tribhiḥ'
'śāntaye' -> 'icchā' | 'tat-kāla' | 'atyanta'
'icchā' -> 'vastu'
'vastu' -> 'mama-ahaṃkāra'
```

## 5. Translation

### Literal Translation

> Work by the last, livelihood by the three,
> because they counter the arising of thirst,
> for the temporary and final pacification of desire
> concerning the bases of mine-making and I-making.

### Bhāṣya-informed study translation

> The last lineage shows the work to be done, the first three
> how to sustain oneself. All four counter the arising of thirst.
> The three aim to quiet for a time the desire for what one takes
> as “mine.” The fourth aims to quiet once and for all both that
> desire and the desire for what one takes as “I.”

## 6. Philosophical Translation

> I have given up my former livelihood and occupation. How shall
> I live, and what shall I do? Contentment with robes, food and
> lodging answers the first question. The fourth lineage gives me
> work to do. In doing it I return to the very desire that was
> quiet for a time. I must also attend to the one I take myself to be.

This Organon reading follows the change from *anayā vṛttyā*,
“by this livelihood,” to *idaṃ karma*, “this work.” What sustains
an activity and what the activity is for come into view together.

## 7. Technical Vocabulary

**Vṛtti and karma — livelihood and work.** The prose calls the
two together *dvayam*. In *anayā vṛttyedaṃ karma kurvāṇāḥ*,
*vṛttyā* is instrumental and *idaṃ karma* is the accusative
object of “doing.” The neuter *karma* looks the same as the
nominative in the verse. The construction tells us its role.

**Tṛṣṇotpāda — arising of thirst.** The quoted sūtra names
robes, alms-food, lodging and the pair *bhava-vibhava*,
existence and non-existence. This last pair occupies one place
in the enumeration. The first example follows thirst as it
arises, becomes established and takes hold.

**Mamakāra-vastu and ahaṃkāra-vastu.** Robes and the like furnish
what one takes as “mine.” *Ātmabhāva*, one's own embodied existence,
furnishes what one takes as “I.” Here *vastu* names what is taken
up in each determination. The question concerns desire directed
toward it. The prose expressly identifies that desire with thirst,
*tatra icchā tṛṣṇā*, “here desire is thirst.”

**Tatkāla and atyanta.** The three lineages address possessive
desire for the time being. The fourth takes up the same desire
again along with the desire concerning one's own existence.
*Atyanta* specifies the completeness of the intended pacification.

## 8. Logical Determination

**Does “the last” mean “the last item only”?** The quoted sūtra
lists four occasions for the arising of thirst. Read in that order,
the fourth lineage answers to the fourth occasion. But when the
commentary explains the purpose of that lineage it says *ubhaya*,
“both.” We need two questions to understand the same teaching.

| Question | First three lineages | Fourth lineage |
|---|---|---|
| With what occasion for thirst is each paired? | Respectively robes, alms-food and lodging | Existence and non-existence |
| Which desires is the practice intended to quiet? | Those concerning what is taken as “mine” | Those concerning **both** “mine” and “I” |
| To what extent? | For the time being | Definitively |

Consider the desire for a robe. It has one place in the sūtra's
enumeration and two places in the explanation of purpose. To
delete its second occurrence would leave the four counterforces
perfectly paired and lose the force of *ubhaya*.

**How the test works.** *Counters* records the common reason for
teaching all four. *PairedWith* represents the ordered reading of
the four occasions. *BasisOf* and *DesireFor* keep the robe, the
act of making it mine and the desire concerning it distinct.
*mine* and *self* in the model name the two determinations. The
example takes three desires of the first kind and one of the second.

Each purpose requires an example of the relevant kind and covers
every such desire in the model. The positive verse formula leaves
open whether there are additional purposes. *stated_scope* tests
the narrower question of which purposes are expressly assigned in
this passage. *AimsToQuiet* records the dative of purpose. We can
know what was prescribed without knowing whether a particular
disciple has accomplished it.

```nltk-sem
assignments_and_reason : (Shows(fourth,work) & Shows(firstthree,livelihood) & Counters(four,thirstarising))
temporary_mine : ((exists u y.(BasisOf(y,mine) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,mine) & DesireFor(z,y))) -> AimsToQuiet(firstthree,z,temporary))))
final_mine : ((exists u y.(BasisOf(y,mine) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,mine) & DesireFor(z,y))) -> AimsToQuiet(fourth,z,final))))
final_self : ((exists u y.(BasisOf(y,self) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,self) & DesireFor(z,y))) -> AimsToQuiet(fourth,z,final))))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Shows(fourth,work) & Shows(firstthree,livelihood) & Counters(four,thirstarising) & ((exists u y.(BasisOf(y,mine) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,mine) & DesireFor(z,y))) -> AimsToQuiet(firstthree,z,temporary)))) & ((exists u y.(BasisOf(y,mine) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,mine) & DesireFor(z,y))) -> AimsToQuiet(fourth,z,final)))) & ((exists u y.(BasisOf(y,self) & DesireFor(u,y))) & (all z.((exists y.(BasisOf(y,self) & DesireFor(z,y))) -> AimsToQuiet(fourth,z,final)))))

# THEORY livelihood_and_work
# EXPECT livelihood_and_work T
Sustains(livelihood,work) & DirectedTo(work,liberation) & -(livelihood=work)

# THEORY four_occasions
# EXPECT four_occasions T
PairedWith(robecontentment,robe) & PairedWith(foodcontentment,food) & PairedWith(lodgingcontentment,lodging) & PairedWith(fourth,existencepair)
Includes(existencepair,existence) & Includes(existencepair,nonexistence)

# THEORY bases
# EXPECT bases T
all y.(BasisOf(y,mine) <-> ((y=robe) | (y=food) | (y=lodging)))
all y.(BasisOf(y,self) <-> (y=embodiedexistence))

# THEORY desire_here
# EXPECT desire_here T
all x.((exists y.(DesireFor(x,y) & (BasisOf(y,mine) | BasisOf(y,self)))) -> Thirst(x))

# THEORY stated_scope
# EXPECT stated_scope T
all z.(AimsToQuiet(firstthree,z,temporary) <-> exists y.(BasisOf(y,mine) & DesireFor(z,y)))
all z.(AimsToQuiet(fourth,z,final) <-> exists y.((BasisOf(y,mine) | BasisOf(y,self)) & DesireFor(z,y)))
all z.(-AimsToQuiet(firstthree,z,final) & -AimsToQuiet(fourth,z,temporary))

# THEORY disjoint_targets
# EXPECT disjoint_targets F
all z.(AimsToQuiet(firstthree,z,temporary) -> -AimsToQuiet(fourth,z,final))

# THEORY fourth_only_self
# EXPECT fourth_only_self F
all z.(AimsToQuiet(fourth,z,final) -> DesireFor(z,embodiedexistence))

# THEORY purpose_guarantees_result
# EXPECT purpose_guarantees_result F
all z.(AimsToQuiet(fourth,z,final) -> AlreadyQuiet(z))
```

```nltk-valuation
fourth => fourth
firstthree => firstthree
four => four
work => work
livelihood => livelihood
liberation => liberation
thirstarising => thirstarising
mine => mine
self => self
temporary => temporary
final => final
robecontentment => robecontentment
foodcontentment => foodcontentment
lodgingcontentment => lodgingcontentment
robe => robe
food => food
lodging => lodging
existencepair => existencepair
existence => existence
nonexistence => nonexistence
embodiedexistence => embodiedexistence
Shows => {(fourth,work), (firstthree,livelihood)}
Counters => {(four,thirstarising)}
Sustains => {(livelihood,work)}
DirectedTo => {(work,liberation)}
PairedWith => {(robecontentment,robe), (foodcontentment,food), (lodgingcontentment,lodging), (fourth,existencepair)}
Includes => {(existencepair,existence), (existencepair,nonexistence)}
BasisOf => {(robe,mine), (food,mine), (lodging,mine), (embodiedexistence,self)}
DesireFor => {(wantrobe,robe), (wantfood,food), (wantlodging,lodging), (wantself,embodiedexistence)}
Thirst => {wantrobe, wantfood, wantlodging, wantself}
AimsToQuiet => {(firstthree,wantrobe,temporary), (firstthree,wantfood,temporary), (firstthree,wantlodging,temporary), (fourth,wantrobe,final), (fourth,wantfood,final), (fourth,wantlodging,final), (fourth,wantself,final)}
AlreadyQuiet => {}
```

## 9. Interpretive Note

**The closing words reach back to [6.06](VAK_6.06_bhasya.md#3-continuous-translation).**
The question there was *kathaṃ bhāvanā saṃpadyate*, “how does
cultivation succeed?” Here *bhāvanā saṃpadyate* recurs at the end
of the reply. We have followed the practitioner through withdrawal,
contentment and fewness of desires to a form of life in which there
is work to do.

**Organon reading.** The Agent takes up the conditions of its own
activity in the activity itself. The robe makes it possible to
continue the work. My relation to that same robe becomes a concern
of the work. The fourth lineage goes further still by bringing
within its scope the desire concerning the very one who says
“mine.” The word *ubhaya* is what calls for this return to the
first three.

## 10. OWL++ Seed

```text
Class: NobleLineage
Class: MaterialSupportLineage
    SubClassOf: NobleLineage
Class: RobeContentmentLineage
    SubClassOf: MaterialSupportLineage
Class: AlmsFoodContentmentLineage
    SubClassOf: MaterialSupportLineage
Class: LodgingContentmentLineage
    SubClassOf: MaterialSupportLineage
Class: LiberatingWorkLineage
    SubClassOf: NobleLineage
Class: Livelihood
Class: BoundedLivelihood
    SubClassOf: Livelihood
Class: LiberatingWork
Class: AbandonmentAndCultivation
    SubClassOf: LiberatingWork
Class: ThirstProduction
Class: ThirstForRobes
    SubClassOf: ThirstProduction
Class: ThirstForFood
    SubClassOf: ThirstProduction
Class: ThirstForLodging
    SubClassOf: ThirstProduction
Class: ThirstForExistenceOrNonexistence
    SubClassOf: ThirstProduction
Class: Appropriation
Class: MineMaking
    SubClassOf: Appropriation
Class: IMaking
    SubClassOf: Appropriation
Class: DesireConcerningAppropriation
Class: DesireConcerningMineMaking
    SubClassOf: DesireConcerningAppropriation
Class: DesireConcerningIMaking
    SubClassOf: DesireConcerningAppropriation
Class: Pacification
Class: PresentPacification
    SubClassOf: Pacification
Class: FinalPacification
    SubClassOf: Pacification

ObjectProperty: providesLivelihood
    Domain: NobleLineage
    Range: Livelihood

ObjectProperty: prescribesWork
    Domain: NobleLineage
    Range: LiberatingWork

ObjectProperty: counteracts
    Domain: NobleLineage
    Range: ThirstProduction

ObjectProperty: aimsToPacify
    Domain: NobleLineage
    Range: DesireConcerningAppropriation

ObjectProperty: hasPacificationScope
    Domain: NobleLineage
    Range: Pacification

ObjectProperty: enables
    Domain: Livelihood
    Range: LiberatingWork

Assertion: RobeContentmentLineage counteracts ThirstForRobes
Assertion: AlmsFoodContentmentLineage counteracts ThirstForFood
Assertion: LodgingContentmentLineage counteracts ThirstForLodging
Assertion: LiberatingWorkLineage counteracts ThirstForExistenceOrNonexistence

Assertion: MaterialSupportLineage providesLivelihood BoundedLivelihood
Assertion: LiberatingWorkLineage prescribesWork AbandonmentAndCultivation
Assertion: BoundedLivelihood enables AbandonmentAndCultivation

Assertion: MaterialSupportLineage aimsToPacify DesireConcerningMineMaking
Assertion: MaterialSupportLineage hasPacificationScope PresentPacification
Assertion: LiberatingWorkLineage aimsToPacify DesireConcerningMineMaking
Assertion: LiberatingWorkLineage aimsToPacify DesireConcerningIMaking
Assertion: LiberatingWorkLineage hasPacificationScope FinalPacification

Constraint: BoundedLivelihood
    doesNotEntail LiberatingWork

View: NobleLineagePracticalEconomy
    Preserves: LineageIdentity, SupportType, LivelihoodFunction,
               WorkFunction, ThirstProduction, AppropriationType,
               PacificationScope, PathTelos,
               SourceAttribution, SourceProvenance
```

The seed preserves the three-plus-one structure and distinguishes livelihood,
liberating work, mine-making, I-making, present pacification, and final
pacification.
