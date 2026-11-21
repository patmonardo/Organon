# VAK_3.43 — The Final Mind and the Locus of Death

## 1. Sanskrit (Devanāgarī)

```sanskrit
नैकाग्राचित्तयोरेतौ निर्वात्यव्याकृतद्वये ।
क्रमच्युतौ पादनाभिहृदयेषु मनश्च्युतिः ॥ ३.४३ ॥
```

## 2. Sanskrit (IAST)

```text
naikāgrācittayor etau nirvāty avyākṛtadvaye /
kramacyutau pādanābhihṛdayeṣu manaścyutiḥ // 3.43 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| na | negative particle | excludes two cognitive conditions |
| ekāgrācittayoḥ | locative dual compound | in concentrated consciousness and in a mindless state |
| etau | nominative masculine dual pronoun | these two, death and arising from 3.42 |
| nirvāti | third-person singular present | becomes extinguished; here the arhat's final extinction |
| avyākṛtadvaye | locative neuter singular compound | in one of two indeterminate minds |
| kramacyutau | locative singular compound | in gradual falling-away / gradual death |
| pāda | first member of locative coordination | feet; cessation locus for one going to a lower destination |
| nābhi | second member | navel; cessation locus for one going to human birth |
| hṛdaya | third member | heart; cessation locus for one going to deva birth and, in the principal account, an arhat |
| manaścyutiḥ | nominative feminine singular compound | cessation or falling-away of mind |

The compound `ekāgrācittayoḥ` is resolved as `ekāgra-acittayoḥ`, not as one
undivided category. `Etau` carries forward death and arising from the preceding
verse.

**Grammar tokens.** Sandhi is opened in verse order: `naikāgrācittayor`
becomes `na ekāgra-acittayoḥ`, `nirvāty avyākṛtadvaye` becomes `nirvāti
avyākṛta-dvaye`, and `manaścyutiḥ` becomes `manaḥ-cyutiḥ`. Editorial
hyphens expose selected compounds; the transmitted verse remains unchanged.

```text
# tokens: na ekāgra-acittayoḥ etau nirvāti avyākṛta-dvaye krama-cyutau pāda-nābhi-hṛdayeṣu manaḥ-cyutiḥ
```

## 4. Grammar

The opening is grammatically dependent upon 3.42:

```text
etau [cyutodbhavau]
    na ekāgra-acittayoḥ

these two [death and arising]
    [occur] neither in concentrated consciousness
    nor in a mindless state
```

The next clause has the arhat as its contextually supplied subject:

```text
arhan
    avyākṛta-dvaye
    nirvāti

the arhat
    becomes finally extinguished
    in one of two indeterminate minds
```

The last hemistich states a bodily-locus classification:

```text
krama-cyutau
    pāda-nābhi-hṛdayeṣu
    manaḥ-cyutiḥ

in gradual death,
    cessation of mind occurs
    at the feet, navel, or heart
```

The destination-specific correlation is supplied by the continuing Bhāṣya;
the three loci are alternatives, not successive stations in every death.

The chart keeps the dual `etau`, referring back to death and arising,
separate from the arhat supplied as the singular subject of `nirvāti`.
The two locatives of the final clause describe gradual death and the listed
loci. `SUPPLIED=prose` marks the Bhāṣya's referents and its correlation of
loci with destinations. The semantic predicate `ListedLoci` records the
three-place expression without interpreting it as a sequence.

```nltk-fcfg
% start S
# tokens: na ekāgra-acittayoḥ etau nirvāti avyākṛta-dvaye krama-cyutau pāda-nābhi-hṛdayeṣu manaḥ-cyutiḥ
S[SEM=<(?exclusion & ?arhat & ?gradual)>] -> EXCLUSION[SEM=?exclusion] ARHAT_CLAUSE[SEM=?arhat] GRADUAL_CLAUSE[SEM=?gradual]
EXCLUSION[SUPPLIED=prose, SEM=<(?neither(?pair) & ?absent(?pair))>] -> NOT TWO_STATES[CASE=loc, NUM=dual, SEM=?neither, PRED=?absent] THESE_TWO[CASE=nom, NUM=dual, GENDER=masc, SEM=?pair]
NOT -> 'na'
TWO_STATES[CASE=loc, NUM=dual, SEM=<\p.NotInConcentration(p)>, PRED=<\p.NotInMindlessness(p)>] -> 'ekāgra-acittayoḥ'
THESE_TWO[CASE=nom, NUM=dual, GENDER=masc, SEM=<death_arising_pair>] -> 'etau'
ARHAT_CLAUSE[SUPPLIED=prose, SEM=<(?extinction(arhat) & ?minds(arhat))>] -> EXTINGUISHES[NUM=sg, SEM=?extinction] INDETERMINATE_PAIR[CASE=loc, NUM=sg, SEM=?minds]
EXTINGUISHES[NUM=sg, SEM=<\x.FinalExtinction(x)>] -> 'nirvāti'
INDETERMINATE_PAIR[CASE=loc, NUM=sg, SEM=<\x.OneOfTwoIndeterminateMinds(x)>] -> 'avyākṛta-dvaye'
GRADUAL_CLAUSE[SUPPLIED=prose, SEM=<(?gradual(?event) & ?loci(?event) & ?cessation(?event))>] -> GRADUAL[CASE=loc, NUM=sg, SEM=?event, PRED=?gradual] LOCI[CASE=loc, NUM=pl, SEM=?loci] MIND_CESSATION[CASE=nom, NUM=sg, GENDER=fem, SEM=?cessation]
GRADUAL[CASE=loc, NUM=sg, SEM=<gradual_death>, PRED=<\e.GradualDeath(e)>] -> 'krama-cyutau'
LOCI[CASE=loc, NUM=pl, SEM=<\e.ListedLoci(e)>] -> 'pāda-nābhi-hṛdayeṣu'
MIND_CESSATION[CASE=nom, NUM=sg, GENDER=fem, SEM=<\e.MindCessation(e)>] -> 'manaḥ-cyutiḥ'
```

```nltk-dep
'etau' -> 'na' | 'ekāgra-acittayoḥ' | 'nirvāti' | 'manaḥ-cyutiḥ'
'nirvāti' -> 'avyākṛta-dvaye'
'manaḥ-cyutiḥ' -> 'krama-cyutau' | 'pāda-nābhi-hṛdayeṣu'
```

The chart root spans eight normalized tokens. The dependency block is a
proposed structure, not a second derivation of the Bhāṣya's mapping.

## 5. Translation

### Literal Translation
> These two [death and arising] occur neither in concentrated consciousness nor
> in a mindless state. The [arhat] becomes extinguished in one of two
> indeterminate minds. In gradual death, cessation of mind occurs at the feet,
> navel, or heart.

### Bhāṣya-informed study translation

> These two occur neither in one-pointed consciousness nor in a mindless
> state. The arhat enters final extinction in one of two indeterminate
> [states]; in gradual death, Mind ceases at the feet, navel, or heart.

## 6. Philosophical Translation

> Embodiment does not terminate through concentration or through the bare
> absence of mind. At the boundary, Basis-bound consciousness must become
> operative and then cease. For the liberated one, final extinction occurs in
> a weak, indeterminate cognitive register suited to termination. Where death
> is gradual, the bodily Faculty withdraws progressively and differentiated
> cognition ceases at a destination-correlated locus. The World System thus
> maps departure as an embodied operation with determinate cognitive, ethical,
> and somatic conditions.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| ekāgra | one-pointed / concentrated | state in which death and rebirth do not occur |
| samāhitacitta | consciousness collected in samādhi | Bhāṣya gloss of concentrated consciousness |
| acitta | mindless state | second excluded condition |
| āśrayapratibaddhacitta | consciousness bound to its Basis | must manifest before death when bodily Basis begins fatal change |
| nirvā | become extinguished | verb used of the arhat's final extinction |
| avyākṛta | indeterminate | neither wholesome nor unwholesome cognitive status |
| airyāpathikacitta | deportment-associated consciousness | first possible final mind of the arhat |
| vipākacitta | maturation-result consciousness | second possible final mind of the arhat |
| cittacchedānukūla | favorable to cutting the conscious series | function attributed to weak indeterminate consciousness |
| durbala | weak | reason indeterminate consciousness suits termination |
| sakṛnmaraṇa | sudden death | bodily Faculty and mind disappear abruptly |
| kramacyuti | gradual falling-away / gradual death | progressive withdrawal of bodily Faculty |
| manaścyuti | cessation of mind | terminal cognitive event in gradual death |
| adhoga | one going downward | one destined for a lower mode; locus at the feet |
| nṛga | one going to humans | locus at the navel |
| suraga | one going to devas | locus at the heart |
| aja | one not born again | arhat; locus at heart, or crown according to another opinion |
| mūrdhan | crown of the head | alternative locus proposed for the arhat |
| kāyendriya | bodily Faculty | withdraws progressively in gradual death |
| marman | vital point | bodily region whose severe impairment causes death |
| marmaccheda | impairment or “cutting” of vital points | common condition of gradual death in the Bhāṣya |

The destination mapping is:

```text
lower destination   → feet
human destination   → navel
deva destination    → heart
no further birth    → heart
                      crown in an alternative opinion
```

## 8. Logical Determination

**Reading the verse formula.** The two events carried over from 3.42, death
and arising, do not occur in concentration or mindlessness. An arhat's final
extinction occurs in one of two indeterminate minds; for gradual death the
verse names feet, navel, and heart as loci of cessation. The Bhāṣya supplies
the referent of `etau`, the arhat, and the destination–locus correlation.

```nltk-sem
exclusion : NotInConcentration(death_arising_pair) & NotInMindlessness(death_arising_pair)
arhat : FinalExtinction(arhat) & OneOfTwoIndeterminateMinds(arhat)
gradual : GradualDeath(gradual_death) & ListedLoci(gradual_death) & MindCessation(gradual_death)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(NotInConcentration(death_arising_pair) & NotInMindlessness(death_arising_pair)) & (FinalExtinction(arhat) & OneOfTwoIndeterminateMinds(arhat)) & (GradualDeath(gradual_death) & ListedLoci(gradual_death) & MindCessation(gradual_death))

# THEORY excluded_states
# EXPECT excluded_states T
all x.(Transition(x) -> (-InState(x,concentrated_state) & -InState(x,mindless_state)))

# THEORY arhat_final_mind
# EXPECT arhat_final_mind T
FinalMindOf(final_mind,arhat) & Indeterminate(final_mind) & (DeportmentMind(final_mind) | MaturationMind(final_mind))

# THEORY principal_destination_loci
# EXPECT principal_destination_loci T
PrincipalLocus(lower_destination,feet) & PrincipalLocus(human_destination,navel) & PrincipalLocus(deva_destination,heart) & PrincipalLocus(arhat,heart)

# THEORY alternative_arhat_locus
# EXPECT alternative_arhat_locus T
ReportsCrownForArhat(other_teachers) & PrincipalLocus(arhat,heart)

# THEORY loci_are_universal_sequence
# EXPECT loci_are_universal_sequence F
all x.(Destination(x) -> (PrincipalLocus(x,feet) & PrincipalLocus(x,navel) & PrincipalLocus(x,heart)))

# THEORY deva_signs_attributed
# EXPECT deva_signs_attributed T
ReportsFallibleSigns(commentary,preliminary_signs) & ReportsUnfailingSigns(commentary,death_signs)
```

```nltk-valuation
death_arising_pair => transition_pair_d
arhat => arhat_d
gradual_death => gradual_death_d
concentrated_state => concentrated_d
mindless_state => mindless_d
final_mind => final_mind_d
lower_destination => lower_d
human_destination => human_d
deva_destination => deva_d
feet => feet_d
navel => navel_d
heart => heart_d
other_teachers => others_d
commentary => commentary_d
preliminary_signs => preliminary_d
death_signs => death_signs_d
NotInConcentration => {transition_pair_d}
NotInMindlessness => {transition_pair_d}
FinalExtinction => {arhat_d}
OneOfTwoIndeterminateMinds => {arhat_d}
GradualDeath => {gradual_death_d}
ListedLoci => {gradual_death_d}
MindCessation => {gradual_death_d}
Transition => {death_d,arising_d}
InState => {(death_d,manifest_d),(arising_d,manifest_d)}
FinalMindOf => {(final_mind_d,arhat_d)}
Indeterminate => {final_mind_d}
DeportmentMind => {final_mind_d}
MaturationMind => {maturation_mind_d}
Destination => {lower_d,human_d,deva_d}
PrincipalLocus => {(lower_d,feet_d),(human_d,navel_d),(deva_d,heart_d),(arhat_d,heart_d)}
ReportsCrownForArhat => {others_d}
ReportsFallibleSigns => {(commentary_d,preliminary_d)}
ReportsUnfailingSigns => {(commentary_d,death_signs_d)}
```

**What the checks say.** The finite interpretation illustrates the two
excluded states and selects a deportment-associated final mind as one example;
it does not exclude the maturation-result alternative. The principal
correlation assigns feet, navel, and heart to lower, human, and deva
destinations respectively. These are alternatives indexed by destination,
not successive stages through which every dying being passes.

For the arhat, the principal account assigns the heart; other teachers give
the crown. The latter is represented as a **report**, rather than made
identical with the principal assignment. The Bhāṣya also distinguishes
sudden from gradual death, discusses impairment of vital points, and gives
two groups of five deva signs. It says the first group is fallible and the
second unfailing. The model records those as reported classifications, not
as independently established observations.

The Bhāṣya's interpretation of Basis-bound consciousness after a mindless
state and its medical account of the Elements remain doctrinal claims of
this unit. The exact force of several Sanskrit terms and the sharp-weapon
comparison remain provisional in the paired study. Neither the verse formula
nor the finite valuation adjudicates them.

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains the two indeterminate states for an arhat
as consciousness associated with ordinary bodily deportment or maturation-result
Cognition. Death and rebirth do not occur in one-pointed concentration or absent
Mind. In sudden death the Faculty and Mind disappear abruptly; in gradual death, the
final cessation of Cognition is at the feet for a lower destiny, the navel for human
birth, or the heart for deva birth. The principal account also assigns the heart to
an arhat; another opinion gives the crown of the head. The arhat as supplied
subject, the two indeterminate minds, the distinction between sudden and gradual
death, and the destination–locus mapping are Bhāṣya determinations.

The Bhāṣya distinguishes sudden from gradual termination, correlates the gradual departure-locus with destination, and preserves alternatives where the Arhat's locus is disputed. These bodily loci are not a universal ascent sequence; that comparison would exceed the source.

## 10. OWL++ Seed
```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_43
    a vak:Karika ;
    vak:continues vak:VAK_3_42 ;
    vak:excludesTransitionState vak:ConcentratedConsciousness,
        vak:MindlessState ;
    vak:classifies vak:SuddenDeath, vak:GradualDeath ;
    vak:maps vak:DestinationToCessationLocus .

vak:ArhatFinalExtinction
    vak:hasCognitiveStatus vak:Indeterminate ;
    vak:mayOccurIn vak:DeportmentAssociatedConsciousness,
        vak:MaturationResultConsciousness ;
    vak:hasPrincipalLocus vak:Heart ;
    vak:hasAlternativeLocus vak:Crown .

vak:GradualDeath
    vak:hasOperation vak:ProgressiveWithdrawalOfBodilyFaculty ;
    vak:hasTerminalEvent vak:CessationOfDifferentiatedCognition .

vak:LowerDestination
    vak:hasCessationLocus vak:Feet .

vak:HumanDestination
    vak:hasCessationLocus vak:Navel .

vak:DevaDestination
    vak:hasCessationLocus vak:Heart .

organon:EmbodimentRelease
    a organon:ProjectInterpretation ;
    organon:preserves organon:DestinationLocusCorrelation,
        organon:AuthorityProvenance ;
    organon:rejects organon:UniversalFeetNavelHeartSequence .
```
