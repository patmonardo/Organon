# VAK_3.41 — Present Maintenance and Future Production

## 1. Sanskrit (Devanāgarī)

```sanskrit
इह पुष्ट्यर्थमाश्रयाश्रितयोर्द्वयम् ।
द्वयमन्यभवाक्षेपनिर्वृत्त्यर्थं यथाक्रमम् ॥ ३.४१ ॥
```

## 2. Sanskrit (IAST)

```text
iha puṣṭyartham āśrayāśritayor dvayam /
dvayam anyabhavākṣepanirvṛttyarthaṃ yathākramam // 3.41 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| iha | adverb | here; in already-arisen existence |
| puṣṭyartham | accusative neuter singular purpose compound | for the sake of nourishment or strengthening |
| āśrayāśritayoḥ | genitive dual compound | of the Basis and that which is supported |
| dvayam | nominative/accusative neuter singular | a pair; the first two nutriments |
| anyabhava | compound member | another becoming; renewed existence not yet arisen |
| ākṣepa | compound member | projection / throwing forward |
| nirvṛtti | compound member | production, realization, or emergence |
| artham | accusative neuter singular used for purpose | for the sake of |
| yathākramam | indeclinable adverb | respectively, in the stated order |

The research witness's initial `nirvṛttiś ca` belongs to the preceding
explanation of intermediate existence and is not part of this Kārikā. The
Bhāṣya also fixes the final compound as `ākṣepa-nirvṛtti`, projection and
production—not `ākṣepa-nivṛtti`, projection and cessation.

**Grammar tokens.** The compounds are opened with editorial hyphens; the
transmitted verse remains unchanged. The two occurrences of `dvayam` remain
two tokens, one for each pair.

```text
# tokens: iha puṣṭi-artham āśraya-āśritayoḥ dvayam dvayam anya-bhava-ākṣepa-nirvṛtti-artham yathā-kramam
```

## 4. Grammar

The first hemistich assigns the first pair of nutriments to present existence:

```text
iha
    āśraya-āśritayoḥ
    puṣṭi-artham
    dvayam

here [in already-arisen existence],
    for the nourishment
    of the Basis and what depends on it,
    [there is] a pair
```

The second hemistich assigns the latter pair to future existence:

```text
dvayam
    anya-bhava-ākṣepa-nirvṛtti-artham
    yathā-kramam

[the other] pair is
    for projecting and producing another becoming,
    respectively
```

`Yathākramam` governs both ordered pairings. The exact four correspondences
are supplied by the Bhāṣya.

The chart keeps the two occurrences of `dvayam` separate: `PAIR=first`
connects nourishment to the Basis and dependent, and `PAIR=second` connects
projection and production to another Becoming. The genitive dual records the
Basis–dependent pair; `yathā-kramam` marks ordered correspondence. The
Bhāṣya supplies the four nutriments and their respective functions. Its
opening Vaibhāṣika thesis also says that all four can serve both present and
future purposes; the ordered assignments are **predominant** functions, not
exclusive ones.

```nltk-fcfg
% start S
# tokens: iha puṣṭi-artham āśraya-āśritayoḥ dvayam dvayam anya-bhava-ākṣepa-nirvṛtti-artham yathā-kramam
S[SEM=<(?present & ?future)>] -> PRESENT[SEM=?present] FUTURE[SEM=?future]
PRESENT[PAIR=first, SUPPLIED=prose, SEM=<(?basis(?pair) & ?dependent(?pair))>] -> HERE NOURISHMENT BASIS_DEPENDENT[CASE=gen, NUM=dual, SEM=?basis, PRED=?dependent] FIRST_PAIR[CASE=nom, NUM=sg, GENDER=neut, SEM=?pair]
HERE -> 'iha'
NOURISHMENT -> 'puṣṭi-artham'
BASIS_DEPENDENT[CASE=gen, NUM=dual, SEM=<\p.PredominantlyNourishesBasis(p)>, PRED=<\p.PredominantlyNourishesDependent(p)>] -> 'āśraya-āśritayoḥ'
FIRST_PAIR[CASE=nom, NUM=sg, GENDER=neut, SEM=<first_pair>] -> 'dvayam'
FUTURE[PAIR=second, SUPPLIED=prose, SEM=<(?projection(?pair) & ?production(?pair))>] -> SECOND_PAIR[CASE=nom, NUM=sg, GENDER=neut, SEM=?pair] FUTURE_PURPOSE[SEM=?projection, PRED=?production] RESPECTIVELY
SECOND_PAIR[CASE=nom, NUM=sg, GENDER=neut, SEM=<second_pair>] -> 'dvayam'
FUTURE_PURPOSE[SEM=<\p.PredominantlyProjectsBecoming(p)>, PRED=<\p.PredominantlyProducesBecoming(p)>] -> 'anya-bhava-ākṣepa-nirvṛtti-artham'
RESPECTIVELY -> 'yathā-kramam'
```

```nltk-dep
'dvayam' -> 'iha' | 'puṣṭi-artham' | 'āśraya-āśritayoḥ' | 'anya-bhava-ākṣepa-nirvṛtti-artham'
'anya-bhava-ākṣepa-nirvṛtti-artham' -> 'dvayam' | 'yathā-kramam'
```

The chart root spans seven tokens. Since the dependency notation identifies
words by spelling, its two `dvayam` occurrences cannot be indexed separately;
it is a sketch, while the chart distinguishes their roles.

## 5. Translation

### Literal Translation
> Here, a pair [serves] to nourish the Basis and what depends on it. The
> [other] pair [serves] respectively to project and produce another becoming.

### Bhāṣya-informed study translation

> Here, a pair [of nutriments serves] to nourish the Basis and what depends
> on it; the other pair serves, respectively, to project and bring about
> another becoming.

## 6. Philosophical Translation

> The World System must both maintain what is actual and generate what is not
> yet actual. Its present embodiment has a Basis—the body with Faculties—and
> a supported conscious life—the citta-caitta complex. Material nutriment
> sustains the former; contact sustains the latter. Its future embodiment is
> likewise divided between direction and realization: volition throws another
> becoming forward, while karma-conditioned Cognition brings
> the projected station into emergence. Maintenance and generation are thus
> reciprocally ordered without being confused.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| prādhānya | predominance / principal efficacy | explains why these four are singled out among conditioned nourishers |
| puṣṭi | nourishment / strengthening | maintenance of already-arisen existence |
| poṣaṇa | fostering / nourishment | Bhāṣya term for the same present-maintenance function |
| āśraya | Basis | body endowed with Faculties |
| sendriyakāya | body endowed with Faculties | Bhāṣya's exact determination of bodily Basis |
| āśrita | dependent / based upon | consciousness and associated mental factors |
| citta-caitta | consciousness and associated mental operations | supported conscious complex nourished by contact |
| kavaḍīkārāhāra | morsel nutriment | nourishes the bodily Basis |
| sparśa | contact | nourishes the dependent citta-caitta complex |
| manaḥsaṃcetanā | mental volition | projects renewed becoming |
| punarbhava | renewed becoming | future existence projected by volition |
| ākṣepa | projection / throwing forward | operation of mental volition upon future becoming |
| vijñānabīja | differentiated-cognition seed | basis from which projected existence emerges |
| karmaparibhāvita | conditioned / impregnated by karma | qualifies the cognition-seed |
| nirvṛtti / abhinirvṛtti | production / emergence | realization of projected becoming from the conditioned seed |
| anutpanna bhava | becoming not yet arisen | object of the latter pair's generative work |
| dhātrīsthānīya | analogous to a nurse | first pair, maintaining what has been born |
| mātṛsthānīya | analogous to a mother | latter pair, generating what is to be born |
| catuṣkoṭika | four-cornered analysis | distinguishes ordinary morsel from technical nutriment |
| āhārakṛtya | nutritive function | operative criterion for nutriment |

The four ordered determinations are:

```text
kavaḍīkāra   → nourishment of āśraya
sparśa        → nourishment of āśrita
saṃcetanā     → projection of another bhava
vijñāna       → production of the projected bhava
```

## 8. Logical Determination

**Reading the verse formula.** The first pair predominantly nourishes the
Basis and what depends on it; the latter pair predominantly projects and
produces another Becoming. “Predominantly” is supplied by the Bhāṣya. The
formula records pair-level functions, while the named assignments below
come from its explanation.

```nltk-sem
present : PredominantlyNourishesBasis(first_pair) & PredominantlyNourishesDependent(first_pair)
future : PredominantlyProjectsBecoming(second_pair) & PredominantlyProducesBecoming(second_pair)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(PredominantlyNourishesBasis(first_pair) & PredominantlyNourishesDependent(first_pair)) & (PredominantlyProjectsBecoming(second_pair) & PredominantlyProducesBecoming(second_pair))

# THEORY ordered_assignments
# EXPECT ordered_assignments T
NourishesBasis(morsel,body_with_faculties) & NourishesDependent(contact,citta_caitta) & Projects(volition,other_becoming) & ProducesFromSeed(cognition_seed,other_becoming) & ConditionedBy(cognition_seed,karma)

# THEORY all_four_can_serve_both
# EXPECT all_four_can_serve_both T
all x.(NutrimentKind(x) -> (CanContributeTo(x,present_maintenance) & CanContributeTo(x,future_becoming)))

# THEORY predominance_is_exclusive
# EXPECT predominance_is_exclusive F
all x.(NourishesBasis(x,body_with_faculties) -> -CanContributeTo(x,future_becoming))

# THEORY four_corners
# EXPECT four_corners T
Morsel(non_nourishing_morsel) & -Nutriment(non_nourishing_morsel) & -Morsel(contact) & Nutriment(contact) & Morsel(nourishing_morsel) & Nutriment(nourishing_morsel) & -Morsel(neither_case) & -Nutriment(neither_case)
```

```nltk-valuation
first_pair => first_pair_d
second_pair => second_pair_d
morsel => morsel_d
contact => contact_d
volition => volition_d
cognition_seed => cognition_seed_d
body_with_faculties => body_d
citta_caitta => citta_caitta_d
other_becoming => other_becoming_d
karma => karma_d
present_maintenance => present_d
future_becoming => future_d
non_nourishing_morsel => bad_morsel_d
nourishing_morsel => good_morsel_d
neither_case => neither_d
PredominantlyNourishesBasis => {first_pair_d}
PredominantlyNourishesDependent => {first_pair_d}
PredominantlyProjectsBecoming => {second_pair_d}
PredominantlyProducesBecoming => {second_pair_d}
NourishesBasis => {(morsel_d,body_d)}
NourishesDependent => {(contact_d,citta_caitta_d)}
Projects => {(volition_d,other_becoming_d)}
ProducesFromSeed => {(cognition_seed_d,other_becoming_d)}
ConditionedBy => {(cognition_seed_d,karma_d)}
NutrimentKind => {morsel_d,contact_d,volition_d,cognition_seed_d}
CanContributeTo => {(morsel_d,present_d),(morsel_d,future_d),(contact_d,present_d),(contact_d,future_d),(volition_d,present_d),(volition_d,future_d),(cognition_seed_d,present_d),(cognition_seed_d,future_d)}
Morsel => {bad_morsel_d,good_morsel_d}
Nutriment => {contact_d,good_morsel_d}
```

**What the checks say.** The ordered relations make four different
functions visible: morsel nutriment nourishes the body endowed with
Faculties as **Basis** (*āśraya*); Contact nourishes the dependent
*citta-caitta* factors; mental volition projects renewed Becoming; and the
projected Becoming emerges from a Vijñāna-seed conditioned by Karma. The
model treats those as relations among stipulated examples, not as a proof
that a projection must be realized.

The opening Vaibhāṣika thesis says all four can contribute to both present
maintenance and the support of birth-seeking beings. The verse's ordered
functions are stated by predominance. The counterexample shows why we should
not turn predominance into an exclusive partition. The Bhāṣya offers stories
of expectation and competing explanations of recollection to explore the
broader functions; the model does not establish those narratives as empirical
facts.

The four-cornered example separates being a morsel from performing a
nutritive function. Each corner has one illustrative case; the valuation
does not settle the Bhāṣya's later debate about harmful intake, initial
benefit, or nutriment of decrease. Nor does it resolve the Jambū-grove debate
that follows in the same natural unit. The reconstructed wording and
interpretation of those discussions remain provisional in the paired study.

## 9. Interpretive Note

**Translation note.** The first pair maintains existence already arisen: morsel
nutriment nourishes the body endowed with Faculties, and Contact nourishes
consciousness and associated mental operations. The other pair brings about
existence not yet arisen: mental volition projects renewed becoming, and the seed of
Cognition conditioned by action produces that projected becoming. The order is
bodily maintenance, mental maintenance, projection, then production. The
identifications of Basis and dependent, the four exact assignments, and the
karma-conditioned `vijñāna`-seed are Bhāṣya determinations.

At the project level, the four nutriments distinguish support for present embodied and mental operations from conditions that project future Becoming. Human Dharma and the Citta–Caitta economy are project formulations; the Bhāṣya's categories remain morsel nutriment, Contact, mental volition, and Cognition.

## 10. OWL++ Seed
```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_41
    a vak:Karika ;
    vak:continues vak:VAK_3_40 ;
    vak:assignsFunctionTo vak:FourNutriments ;
    vak:distinguishes vak:PresentMaintenance,
        vak:FutureGeneration .

vak:PresentMaintenance
    vak:hasBasis vak:BodyWithFaculties ;
    vak:hasSupported vak:CittaCaittaComplex ;
    vak:hasBodilyNutriment vak:MorselNutriment ;
    vak:hasMentalNutriment vak:ContactNutriment .

vak:FutureGeneration
    vak:hasProjectionCause vak:MentalVolition ;
    vak:hasProductionCause vak:KarmaConditionedVijnanaSeed ;
    vak:hasPossibleResult vak:AnotherBecoming .

vak:FirstNutrimentPair
    vak:hasAnalogy vak:Nurse ;
    vak:hasFunction vak:NourishmentOfAlreadyArisenBecoming .

vak:SecondNutrimentPair
    vak:hasAnalogy vak:Mother ;
    vak:hasFunction vak:ProductionOfNotYetArisenBecoming .

organon:HumanDharmaToAbhidharma
    a organon:ProjectInterpretation ;
    organon:beginsFrom organon:LivedEmbodiedMaintenance ;
    organon:discriminates organon:Basis,
        organon:SupportedOperation, organon:Projection,
        organon:Production .
```
