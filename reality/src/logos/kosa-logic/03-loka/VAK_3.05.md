# VAK_3.05 — Configurations of Body and Perception

## 1. Sanskrit (Devanāgarī)

```sanskrit
नानात्वकायसंज्ञाश्च नानाकायैकसंज्ञिनः ।
विपर्ययाच्चैककायसंज्ञाश्चारूपिणस्त्रयः ॥ ३.५ ॥
```

## 2. Sanskrit (IAST)

```text
nānātvakāyasaṃjñāś ca nānākāyaikasaṃjñinaḥ /
viparyayāc caikakāyasaṃjñāś cārūpiṇas trayaḥ // 3.5 //
```

### Textual note

The working e-text transmits the final sequence as `cārūpiṇasrayaḥ`. The
reading `ca ārūpiṇaḥ trayaḥ`, “and the three formless [classes],” is adopted
because the Bhāṣya explicitly completes the classification with three
formless stations and VAK 3.06 names the resulting seven. This is a marked
source decision, not a silent normalization.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| nānātva-kāya-saṃjñāḥ | nominative plural compressed expression | those having diversity of body and perception |
| nānā-kāya-eka-saṃjñinaḥ | nominative masculine plural compound | those having diverse bodies and one perception |
| viparyayāt | ablative singular of `viparyaya` | by reversal of the preceding combinations |
| eka-kāya-saṃjñāḥ | nominative plural compressed expression | those having one body with the corresponding diverse and single perceptions |
| ārūpiṇaḥ | nominative masculine plural | the formless ones |
| trayaḥ | nominative masculine plural numeral | three |

The compressed verse does not restate both one-body combinations in full.
The Bhāṣya supplies them: one body with diverse perceptions and one body with
one perception.

**Grammar tokens.** Sandhi is opened in verse order, and compounds remain single tokens. `caikakāya` and the adopted `cārūpiṇas trayaḥ` are opened as `ca eka-kāya` and `ca ārūpiṇaḥ trayaḥ`. The working witness and the disclosed repair remain in §1–2.

```text
# tokens: nānātva-kāya-saṃjñāḥ ca nānā-kāya-eka-saṃjñinaḥ viparyayāt ca eka-kāya-saṃjñāḥ ca ārūpiṇaḥ trayaḥ
```

## 4. Grammar

The verse varies body (*kāya*) and perception or recognition (*saṃjñā*) together. First it names beings with diverse bodies and diverse perceptions; then beings with diverse bodies and one perception. *Viparyayāt*, “by reversal,” opens the two cases with one body: one body with diverse perceptions, and one body with one perception. The Bhāṣya supplies this completed fourfold classification. The final expression adds three formless classes; it is based on the explicitly disclosed repair in §2.

“One body” here means sameness of relevant bodily characteristics within a class, not that many beings literally share one body. “One perception” likewise names a common perceptual determination, not one numerically shared act. The Bhāṣya's examples and its two accounts of perceptual diversity belong to the commentary, not to the verse's words.

The feature grammar follows the normalized verse order. `BODY` and `PERCEPTION` expose the contrasting values, and `BODY` connects the diverse-body clauses with the reversal. `SUPPLIED=prose` marks the recovered two one-body cases. The semantic expression states the four configurations and the added threefold formless group; the names of the four configurations are labels for classes, not individual beings. The grammar does not derive their count by arithmetic.

```nltk-fcfg
% start S
# tokens: nānātva-kāya-saṃjñāḥ ca nānā-kāya-eka-saṃjñinaḥ viparyayāt ca eka-kāya-saṃjñāḥ ca ārūpiṇaḥ trayaḥ
S[SEM=<(?first & ?second & ?reverse & ?formless)>] -> FIRST[BODY=?b, PERCEPTION=diverse, SEM=?first] AND SECOND[BODY=?b, PERCEPTION=one, SEM=?second] REVERSAL[FROM=?b, TO=?other] AND REVERSED[BODY=?other, SUPPLIED=prose, SEM=?reverse] AND FORMLESS[SEM=?formless]
FIRST[BODY=diverse, PERCEPTION=diverse, SEM=<(DiverseBody(class_dd) & DiversePerception(class_dd))>] -> 'nānātva-kāya-saṃjñāḥ'
AND -> 'ca'
SECOND[BODY=diverse, PERCEPTION=one, SEM=<(DiverseBody(class_do) & OnePerception(class_do))>] -> 'nānā-kāya-eka-saṃjñinaḥ'
REVERSAL[FROM=diverse, TO=one] -> 'viparyayāt'
REVERSED[BODY=one, SUPPLIED=prose, SEM=<(OneBody(class_od) & DiversePerception(class_od) & OneBody(class_oo) & OnePerception(class_oo))>] -> 'eka-kāya-saṃjñāḥ'
FORMLESS[SEM=<?count(?group)>] -> FORMLESS_GROUP[SEM=?group] THREE[SEM=?count]
FORMLESS_GROUP[SEM=<formless_group>] -> 'ārūpiṇaḥ'
THREE[SEM=<\g.ThreeFormlessClasses(g)>] -> 'trayaḥ'
```

```nltk-dep
'nānātva-kāya-saṃjñāḥ' -> 'ca' | 'nānā-kāya-eka-saṃjñinaḥ' | 'viparyayāt' | 'eka-kāya-saṃjñāḥ' | 'ārūpiṇaḥ'
'ārūpiṇaḥ' -> 'trayaḥ'
```

**Feature chart checkpoints.** The first class spans [0, 1), the second [2, 3), the reversal and one-body expression [3, 6), the formless group [7, 9), and the root [0, 9). The feature link requires the two overt classes to have the body value that the reversal takes as its starting point. The one-body cases and their perceptual values are supplied together by the `REVERSED` rule; the grammar does not independently calculate the reversal of each value. The dependency check covers vocabulary, not each occurrence of the repeated `ca`, and does not derive semantics.

## 5. Translation

### Literal Translation
> Those with diverse bodies and diverse perceptions; those with diverse
> bodies and one perception; by reversal, those with one body and [diverse or
> one] perception; and the three formless [classes].

### Bhāṣya-informed study translation

> There are those with diverse bodies and diverse perceptions, those with
> diverse bodies and one perception, and, by reversal, those with one body
> and diverse or one perception, together with the three formless [classes].

## 6. Philosophical Translation

> The World System is further articulated through configurations of
> embodiment and perception. Bodily unity does not guarantee perceptual unity,
> nor bodily diversity perceptual diversity. Their independent variation
> generates four embodied modes, to which three formless modes are added as
> distinct establishments of Cognition.

The verse thus moves beyond the destination occupied by a being to the formal
configuration through which a world is embodied and recognized.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| kāya | body / embodiment-configuration | bodily complex classified by color, sex-characteristics, and configuration in the Bhāṣya |
| saṃjñā | perception / recognition | recognitional determination through which pleasure, pain, neutrality, danger, or safety is apprehended |
| nānā / nānātva | diverse / diversity | differentiated feature-value of either body or perception |
| eka / ekatva | one / unity | common or non-different feature-value of either body or perception |
| viparyaya | reversal | instruction to invert the preceding feature combinations; no developed doctrine of epistemic error is asserted here |
| dhātu | Principle generally; Domain in generic classification; Realm in the named Realm compounds | *ārūpyadhātu* is the Formless Realm |
| ārūpin | formless one | a class belonging to the Formless Realm |
| vijñānasthiti | station of Cognition | Bhāṣya and VAK 3.06 name for the completed sevenfold classification |
| abhinirvṛtta | newly arisen / produced | Bhāṣya term distinguishing newly arisen from long-established members of a class |
| saṃvartanīkuśala | knowledgeable about contraction | Bhāṣya term explaining one perceptual response to a cosmic event |
| vivartanīkuśala | knowledgeable about expansion | corresponding knowledge of the cosmic cycle |

The four embodied classes are exemplified in the Bhāṣya as follows:

| Configuration | Exemplary beings | Bhāṣya criterion |
|---|---|---|
| diverse body, diverse perception | humans and certain devas | bodily differences and perceptions of pleasure, pain, or neutrality |
| diverse body, one perception | newly arisen Brahmakāyikas | diverse bodies with a common perception |
| one body, diverse perception | Ābhāsvaras | common bodily form but fear or non-fear before the cosmic fire |
| one body, one perception | Śubhakṛtsnas | common bodily characteristics and common perception of pleasure |

These examples belong to the commentary. They are not names present in VAK
3.05 itself.

## 8. Logical Determination

**Reading the verse formula.** The four class labels represent the combinations: diverse body and diverse perception (`class_dd`); diverse body and one perception (`class_do`); one body and diverse perception (`class_od`); and one body and one perception (`class_oo`). A separate predicate records the three formless classes. The last two embodied combinations are read with the Bhāṣya, and the final phrase uses the disclosed repair.

```nltk-sem
first : DiverseBody(class_dd) & DiversePerception(class_dd)
second : DiverseBody(class_do) & OnePerception(class_do)
reversal : OneBody(class_od) & DiversePerception(class_od) & OneBody(class_oo) & OnePerception(class_oo)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(DiverseBody(class_dd) & DiversePerception(class_dd)) & (DiverseBody(class_do) & OnePerception(class_do)) & (OneBody(class_od) & DiversePerception(class_od) & OneBody(class_oo) & OnePerception(class_oo)) & ThreeFormlessClasses(formless_group)

# THEORY same_body_different_perception
# EXPECT same_body_different_perception T
OneBody(class_od) & DiversePerception(class_od) & OneBody(class_oo) & OnePerception(class_oo)

# THEORY rejected_one_body_always_one_perception
# EXPECT rejected_one_body_always_one_perception F
all x.(OneBody(x) -> OnePerception(x))

# THEORY diverse_body_different_perception
# EXPECT diverse_body_different_perception T
DiverseBody(class_dd) & DiversePerception(class_dd) & DiverseBody(class_do) & OnePerception(class_do)

# THEORY rejected_diverse_body_always_diverse_perception
# EXPECT rejected_diverse_body_always_diverse_perception F
all x.(DiverseBody(x) -> DiversePerception(x))
```

```nltk-valuation
class_dd => diverse_diverse
class_do => diverse_one
class_od => one_diverse
class_oo => one_one
formless_group => formless_classes
DiverseBody => {diverse_diverse,diverse_one}
OneBody => {one_diverse,one_one}
DiversePerception => {diverse_diverse,one_diverse}
OnePerception => {diverse_one,one_one}
ThreeFormlessClasses => {formless_classes}
```

**What the checks say.** In the constructed model, the four stated combinations hold. The class with one-body characteristics and diverse perceptions is a counterexample to the rule that one body always entails one perception; the diverse-body, one-perception class similarly counters the second proposed rule. These are checks of the formalized classifications, not a proof that every possible type of embodiment has been classified.

`ThreeFormlessClasses` records the threefold addition but does not enumerate those classes. Nor does the formula assert that the four labels are distinct or that the seven exhaust all possibilities; the matrix and total are a Bhāṣya-informed reading, not a cardinality theorem produced by this model. The verse also does not itself use the name `vijñānasthiti`; the Bhāṣya and the opening of 3.06 supply it.

The Bhāṣya gives the Ābhāsvaras as an example of one body and diverse perceptions. It presents a pleasure/equanimity explanation and then a sūtra account in which the same cosmic flame is recognized differently by newly arisen and long-established beings; the closing sentence favors the latter. These are distinct commentarial accounts, not formulas generated by the verse grammar. The Organon account of embodied world and recognition remains in §9.

## 9. Interpretive Note

**Translation note.** The matrix completion and identification with seven `vijñānasthiti` are
Bhāṣya-informed. They clarify the elliptical Kārikā rather than adding a new
primary claim to it.

VAK 3.05 supplies an interface schema for the World System. A sentient
continuity is not adequately determined merely by saying where it has arrived.
Its embodiment and mode of recognition must also be specified.

```text
AgentAppearance {
    domain,
    destiny,
    bodyConfiguration,
    perceptionConfiguration,
    cognitionStation
}
```

This is an Organon reconstruction, not an Abhidharma data structure. Yet it is
earned by the Kārikā's matrix: `kāya` and `saṃjñā` vary independently, and
their lawful combinations determine distinguishable world-modes.

The hidden embodiment process remains a live hypothesis:

```text
Subtle Transition Process
    relinquishes one embodied configuration
    mediates antarābhava
    installs another body-perception interface

Empirical Agent
    ordinarily encounters the installed configuration
    without cognizing the transition machinery
```

VAK 3.05 does not reveal that machinery. It tells us what must be configured
on the embodied side: body and perception. The preceding verse distinguished
transition from destination; this verse begins specifying the interface that
a destination exhibits.

This is where the playful **Siva Trademark** can remain philosophically alive
without becoming textual attribution. If “picking up and disposing of bodies”
names a divine-level operation, the Kośa has not given us that code here. It
has given a disciplined schema of the configurations upon which such an
operation would have to act. Any relation to Siva or to Sankara's own teaching
must be developed from their sources in a separate comparative layer.

The strongest immediate result is neither mythological nor reductively
physical:

```text
World appearance
    is embodied
    but is not determined by body alone

Perception
    is configured with embodiment
    but is not mechanically identical to bodily sameness

Cognition-station
    is the determinate relation of a sentient continuity
    to a mode of World
```

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_05 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:constructs loka:SevenCognitionStationClasses ;
    vak:isNamedBy vak:VAK_3_06 .

loka:BodyValue a organon:FeatureType .
loka:PerceptionValue a organon:FeatureType .

loka:DiverseBody a loka:BodyValue .
loka:OneBody a loka:BodyValue .
loka:DiversePerception a loka:PerceptionValue .
loka:OnePerception a loka:PerceptionValue .

loka:DiverseBodyDiversePerception a organon:EmbodiedConfiguration ;
    organon:hasBodyValue loka:DiverseBody ;
    organon:hasPerceptionValue loka:DiversePerception .

loka:DiverseBodyOnePerception a organon:EmbodiedConfiguration ;
    organon:hasBodyValue loka:DiverseBody ;
    organon:hasPerceptionValue loka:OnePerception .

loka:OneBodyDiversePerception a organon:EmbodiedConfiguration ;
    organon:hasBodyValue loka:OneBody ;
    organon:hasPerceptionValue loka:DiversePerception .

loka:OneBodyOnePerception a organon:EmbodiedConfiguration ;
    organon:hasBodyValue loka:OneBody ;
    organon:hasPerceptionValue loka:OnePerception .

organon:SameBodyDoesNotEntailSamePerception
    a organon:NonEntailmentConstraint .

organon:AgentAppearanceSchema a organon:Schema ;
    organon:requires organon:Domain,
        organon:Destiny,
        organon:BodyConfiguration,
        organon:PerceptionConfiguration,
        organon:CognitionStation .
```
