# VAK_3.17 — The Grounds of Lucid Womb-Descent

## 1. Sanskrit (Devanāgarī)

```sanskrit
गर्भावक्रान्तयस्तिस्रश्चक्रवर्त्तिस्वयम्भुवाम् ।
कर्मज्ञानोभयेषां वा विशदत्वाद् यथाक्रमम् ॥ ३.१७ ॥
```

## 2. Sanskrit (IAST)

```text
garbhāvakrāntayas tisraś cakravartti-svayaṃbhuvām /
karma-jñānobhayeṣāṃ vā viśadatvād yathākramam // 3.17 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| garbhāvakrāntayaḥ | nominative feminine plural | descents or entries into the womb |
| tisraḥ | nominative feminine plural numeral | three |
| cakravartti | compound member | wheel-turning ruler |
| svayaṃbhuvām | genitive plural | of the independently awakened ones; unpacked by the Bhāṣya as Pratyekabuddha and Samyaksaṃbuddha |
| karma | compound member | action and its formative efficacy |
| jñāna | compound member | knowledge |
| ubhayeṣām | genitive plural | of both |
| vā | alternative or explanatory particle | or; introduces a second explanatory axis |
| viśadatvāt | ablative singular abstract noun | because of clarity or lucidity |
| yathākramam | indeclinable | in the stated order; respectively |

The compound `cakravartti-svayaṃbhuvām` compresses three exceptional types.
The Bhāṣya resolves it as the cakravartin and two independently awakened
ones: the Pratyekabuddha and the Samyaksaṃbuddha.

**Grammar tokens.** Sandhi is opened in verse order: `garbhāvakrāntayas tisraś` becomes `garbhāvakrāntayaḥ tisraḥ`, and `karma-jñānobhayeṣāṃ` is normalized as `karma-jñāna-ubhayeṣām`. Compounds remain single tokens; the Sanskrit witness above remains unchanged. The three individual referents and the ordered grounds follow the Bhāṣya.

```text
# tokens: garbhāvakrāntayaḥ tisraḥ cakravartti-svayaṃbhuvām karma-jñāna-ubhayeṣām vā viśadatvāt yathākramam
```

## 4. Grammar

The verse continues the three clear-awareness profiles of 3.16. It assigns them, in order, to the wheel-turning ruler and the two self-arisen ones. The Bhāṣya identifies the latter as the Pratyekabuddha and the perfectly awakened Buddha. These names are **prospective**: they describe what the beings will become in the life being entered, not attainments already exercised in the womb.

The second half gives clarity of karma, of knowledge, and of both as the corresponding grounds. *Yathākramam*, “respectively,” orders the two sequences: ruler with clear karma, Pratyekabuddha with clear knowledge, and Buddha with both. The commentary reads the particle *vā* as introducing this explanatory formulation; it fits the same three persons to the three grounds.

The feature grammar follows the normalized verse order. Nominative feminine plural features connect the number three with “womb-descents”; `CASE=gen` marks the persons and the threefold grounds, and `CASE=abl` marks clarity as the stated reason. `SUPPLIED=prose` identifies the two self-arisen ones and their ordered assignments. `SEM` combines a group count with two mappings: each descent to its named type, and each descent to its stated ground. The count is a predicate, not arithmetic computed by the parser.

```nltk-fcfg
% start S
# tokens: garbhāvakrāntayaḥ tisraḥ cakravartti-svayaṃbhuvām karma-jñāna-ubhayeṣām vā viśadatvāt yathākramam
S[SEM=<(?persons & ?grounds)>] -> PERSONS[REF=?r, SEM=?persons] GROUNDS[REF=?r, SEM=?grounds]
PERSONS[REF=?r, SUPPLIED=prose, SEM=<(?count(?group) & ?assignment(?group))>] -> DESCENTS[CASE=nom, NUM=pl, GENDER=fem, REF=?r, SEM=?group] THREE[CASE=nom, NUM=pl, GENDER=fem, SEM=?count] TYPES[CASE=gen, SEM=?assignment]
DESCENTS[CASE=nom, NUM=pl, GENDER=fem, REF=profiles, SEM=<descent_group>] -> 'garbhāvakrāntayaḥ'
THREE[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.ThreeDescents(g)>] -> 'tisraḥ'
TYPES[CASE=gen, SEM=<\g.(MemberOf(descent_one,g) & MemberOf(descent_two,g) & MemberOf(descent_three,g) & DescentOf(descent_one,wheel_ruler) & DescentOf(descent_two,pratyekabuddha) & DescentOf(descent_three,buddha))>] -> 'cakravartti-svayaṃbhuvām'
GROUNDS[REF=profiles, SUPPLIED=prose, SEM=<?clarity(?ordered)>] -> GROUND_WORDS[CASE=gen, SEM=?ordered] ALTERNATIVE CLARITY[CASE=abl, SEM=?clarity] RESPECTIVELY
GROUND_WORDS[CASE=gen, SEM=<\g.(GroundOf(descent_one,clear_karma) & GroundOf(descent_two,clear_knowledge) & GroundOf(descent_three,clear_karma) & GroundOf(descent_three,clear_knowledge))>] -> 'karma-jñāna-ubhayeṣām'
ALTERNATIVE -> 'vā'
CLARITY[CASE=abl, SEM=<\P.P(descent_group)>] -> 'viśadatvāt'
RESPECTIVELY -> 'yathākramam'
```

```nltk-dep
'garbhāvakrāntayaḥ' -> 'tisraḥ' | 'cakravartti-svayaṃbhuvām' | 'viśadatvāt'
'viśadatvāt' -> 'karma-jñāna-ubhayeṣām' | 'vā' | 'yathākramam'
```

**Feature chart checkpoints.** `PERSONS` spans [0, 3), `GROUNDS` [3, 7), and the root [0, 7). The `REF` feature links the two ordered accounts to the same descent group. The mappings are explicitly supplied in the semantic functions: `yathākramam` signals order, but the parser does not independently calculate the pairing. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> The three womb-descents belong to the wheel-turning ruler and the
> independently awakened ones—or, respectively, [they occur] because of the
> clarity of karma, of knowledge, and of both.

### Bhāṣya-informed study translation

> The three womb-descents belong respectively to the wheel-turning ruler,
> the Pratyekabuddha, and the perfectly awakened Buddha: through clarity of
> karma, of knowledge, and of both.

## 6. Philosophical Translation

> Clarity during embodiment is not an isolated flash. Its extent expresses the
> quality of the formations that ground the transition. Exalted karmic
> formation clarifies entry; extensively cultivated knowledge
> sustains clarity through residence; their conjunction sustains clarity
> through emergence. The World System thus carries prior ethical and cognitive
> formation into the very manner in which embodiment is undergone.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| garbhāvakrānti | womb-descent / womb-entry | embodiment-process classified by the extent and ground of clear awareness |
| cakravartin | wheel-turning ruler | first exceptional type; clear upon entry |
| svayaṃbhū | independently awakened one | collective Kārikā designation unpacked as Pratyekabuddha and Samyaksaṃbuddha |
| pratyekabuddha | independently awakened Buddha | second exceptional type; clear through entry and residence |
| samyaksaṃbuddha | perfectly awakened Buddha | third exceptional type; clear through entry, residence, and emergence |
| karma | karma / formative action | clarified through exalted meritorious activity in the first profile |
| jñāna | knowledge | clarified through extensive learning and practiced discrimination |
| ubhaya | both | conjunction of clarified karma and clarified knowledge |
| viśadatva | clarity / lucidity | quality of the determining formation expressed in transition-awareness |
| udāra-puṇya-kriyā | exalted meritorious activity | Bhāṣya specification of clarified karma |
| bāhuśrutya | extensive learning | first Bhāṣya specification of clarified knowledge |
| kṛta-pravicaya | practiced discrimination | second Bhāṣya specification of clarified knowledge |
| bhāvinī saṃjñā | prospective designation | applies the future attainment-name during womb-entry |
| yathākramam | respectively | orders both exceptional types and their grounds of clarity |

`Jñāna` retains the controlled rendering “knowledge.” In this passage
its clarity is concretely grounded in learning and practiced discrimination;
it is not substituted for `prajñā`, discriminative comprehension.

The natural Bhāṣya unit ends after assigning the fourth, deluded mode to the
remaining beings. The next prose sentence opens the distinct dispute taken up
in VAK 3.18 and is not absorbed here.

## 8. Logical Determination

**Reading the verse formula.** Three descent profiles belong respectively to a future wheel-turning ruler, Pratyekabuddha, and Buddha. Their stated grounds are clarity of karma, clarity of knowledge, and clarity of both. The formula uses `descent_one`, `descent_two`, and `descent_three` as labels for the three profiles; `GroundOf` records the stated explanatory attribution, not a causal mechanism independently proven by the model.

```nltk-sem
persons : \g.(DescentOf(descent_one,wheel_ruler) & DescentOf(descent_two,pratyekabuddha) & DescentOf(descent_three,buddha))
grounds : GroundOf(descent_one,clear_karma) & GroundOf(descent_two,clear_knowledge) & GroundOf(descent_three,clear_karma) & GroundOf(descent_three,clear_knowledge)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ThreeDescents(descent_group) & (MemberOf(descent_one,descent_group) & MemberOf(descent_two,descent_group) & MemberOf(descent_three,descent_group) & DescentOf(descent_one,wheel_ruler) & DescentOf(descent_two,pratyekabuddha) & DescentOf(descent_three,buddha))) & (GroundOf(descent_one,clear_karma) & GroundOf(descent_two,clear_knowledge) & GroundOf(descent_three,clear_karma) & GroundOf(descent_three,clear_knowledge))

# THEORY bhashya_awareness_profiles
# EXPECT bhashya_awareness_profiles T
ClearAt(descent_one,entry) & -ClearAt(descent_one,residence) & -ClearAt(descent_one,emergence) & ClearAt(descent_two,entry) & ClearAt(descent_two,residence) & ClearAt(descent_three,entry) & ClearAt(descent_three,residence) & ClearAt(descent_three,emergence)

# THEORY rejected_reversed_assignment
# EXPECT rejected_reversed_assignment F
DescentOf(descent_one,buddha) & DescentOf(descent_three,wheel_ruler)

# THEORY both_for_third
# EXPECT both_for_third T
GroundOf(descent_three,clear_karma) & GroundOf(descent_three,clear_knowledge)
```

```nltk-valuation
descent_group => descent_group_d
descent_one => first_descent
descent_two => second_descent
descent_three => third_descent
wheel_ruler => future_ruler
pratyekabuddha => future_pratyekabuddha
buddha => future_buddha
clear_karma => karma_clarity
clear_knowledge => knowledge_clarity
entry => entry_stage
residence => residence_stage
emergence => emergence_stage
ThreeDescents => {descent_group_d}
MemberOf => {(first_descent,descent_group_d),(second_descent,descent_group_d),(third_descent,descent_group_d)}
DescentOf => {(first_descent,future_ruler),(second_descent,future_pratyekabuddha),(third_descent,future_buddha)}
GroundOf => {(first_descent,karma_clarity),(second_descent,knowledge_clarity),(third_descent,karma_clarity),(third_descent,knowledge_clarity)}
ClearAt => {(first_descent,entry_stage),(second_descent,entry_stage),(second_descent,residence_stage),(third_descent,entry_stage),(third_descent,residence_stage),(third_descent,emergence_stage)}
```

**What the checks say.** The model witnesses the ordered assignments and the Bhāṣya's cumulative awareness profiles; swapping the first and third persons is false in this model. The Buddha's profile has both grounds. The formula does not say that the ruler has no knowledge or that the Pratyekabuddha has no karma: it records the ground emphasized for each profile.

`ThreeDescents` is stipulated; the model provides three members but does not prove their distinctness, cardinality, or exhaustiveness. The awareness assignments are a Bhāṣya-informed continuation of 3.16, not consequences derived by the verse grammar. The prose says the fourth, fully deluded mode belongs to the remaining beings; that remainder claim is not formalized by this model.

The Bhāṣya glosses clear karma through exalted meritorious activity, and clear knowledge through extensive learning and practiced discrimination. These are textual explanations of the grounds; model satisfaction does not establish their causal efficacy. The source's prospective designations and the provisional reading of the compact karma expression remain important to the interpretation.

## 9. Interpretive Note

**Translation note.** The identification of the two `svayaṃbhūs`, the cumulative extents of
awareness, and the precise correlations with karma and knowing are Bhāṣya
determinations.

VAK 3.17 completes the cognition-profile of womb-entry. The clarity visible at
the transition is the manifested result of a previously cultivated field:

```text
ethical formation
    becomes clarity of entry

learned discriminative formation
    becomes sustained clarity

their conjunction
    becomes complete transition-clarity
```

This is Transcendental Technē as our project characterization. Embodiment is
not only a destination event; it is an execution of accumulated ethical and
cognitive formation. What the Agent has made clear in karma and knowing
becomes the clarity with which the Agent enters its platform.

The passage therefore gives rigorous content to the Rational Savior. Higher
clarity is not theatrical privilege. The Bhāṣya grounds it in exalted
meritorious activity, extensive learning, and performed discrimination.

```text
clarity
    is prepared
    is formed
    is carried into transition
    becomes operative across embodiment
```

The Buddha's complete clarity through entry, residence, and emergence is the
conjunction of both streams. Karma supplies a clarified course; achieved
knowing supplies discriminative lucidity. Their unity renders the whole
embodiment-process transparent.

For the project telos:

```text
discriminative comprehension may become Known among Embodied Agents
    when ethical formation and knowledge
    have prepared a cognition-platform
    able to remain clear through embodiment itself
```

This is our synthesis, not the Kārikā's wording. Textually, the verse has
earned the correlation among three exceptional beings, three extents of
awareness, and three grounds of clarity.

VAK 3.18 will introduce its own direct dispute. Nothing from that next unit is
used here as a defensive frame; 3.17 stands positively as the doctrine of
clarified womb-entry.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_17 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:ClarifiedWombEntrySchema .

loka:ClarifiedWombEntrySchema a organon:CorrelatedClassification ;
    organon:maps loka:CakravartinEntry to loka:ClearKarma ;
    organon:maps loka:PratyekabuddhaEntry to loka:ClearKnowledge ;
    organon:maps loka:BuddhaEntry to loka:ClearKarmaAndKnowledge .

loka:CakravartinEntry a organon:TransitionProfile ;
    organon:clearAt loka:Entry .

loka:PratyekabuddhaEntry a organon:TransitionProfile ;
    organon:clearAt loka:Entry,
        loka:Residence .

loka:BuddhaEntry a organon:TransitionProfile ;
    organon:clearAt loka:Entry,
        loka:Residence,
        loka:Exit .

loka:ClearKnowledge a organon:CultivatedClarity ;
    organon:groundedIn loka:ExtensiveLearning,
        loka:PracticedDiscrimination .
```
