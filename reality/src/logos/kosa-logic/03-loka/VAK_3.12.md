# VAK_3.12 — Scriptural Proof and Contested Transmission

## 1. Sanskrit (Devanāgarī)

```sanskrit
सहैकत्र द्वयाभावात् असन्तानाद् द्वयोदयात् ।
कण्ठोक्तेश्चास्ति गन्धर्वात् पञ्चोक्तेः गतिसूत्रतः ॥ ३.१२ ॥
```

## 2. Sanskrit (IAST)

```text
sahaikatra dvayābhāvāt asantānād dvayodayāt /
kaṇṭhokteś cāsti gandharvāt pañcokteḥ gatisūtrataḥ // 3.12 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saha | indeclinable | together; simultaneously |
| ekatra | indeclinable | in one place |
| dvayābhāvāt | ablative singular compound | because the pair is absent |
| asantānāt | ablative singular | because it is not of the same continuity |
| dvayodayāt | ablative singular compound | because it arises from two [causes] |
| kaṇṭhokteḥ | ablative singular compound | because of explicit statement |
| asti | third-person singular present of √as | there is; exists |
| gandharvāt | ablative singular | because of the gandharva [passage] |
| pañcokteḥ | ablative singular compound | because five are stated |
| gatisūtrataḥ | ablative singular | because of the discourse on courses |

The verse crosses an argumentative boundary at `kaṇṭhokteś cāsti`. The first
three ablatives complete the rejection of reflection begun in VAK 3.11; the
remaining ablatives give textual grounds for `asti [antarābhavaḥ]`.

**Grammar tokens.** Sandhi is opened in verse order: `sahaikatra` becomes `saha ekatra`, and `cāsti` becomes `ca asti`. Compounds remain single tokens; the Sanskrit witness above remains unchanged. The first half carries its omitted subject and conclusion forward from 3.11; the second has the understood subject “intermediate existence.”

```text
# tokens: saha ekatra dvaya-abhāvāt asantānāt dvaya-udayāt kaṇṭha-ukteḥ ca asti gandharvāt pañca-ukteḥ gati-sūtrataḥ
```

## 4. Grammar

The verse crosses an argumentative boundary. Its first five tokens continue 3.11's objection to reflection: the two are not together in one place, the reflection is not in the same continuity, and it arises from two causes. The subject “reflection” and the conclusion “not a valid example” are understood from the preceding verse. The Bhāṣya discusses the mirror and reflected image in the first reason; it does not simply say that an original and its reflection cannot coexist.

*Kaṇṭhokteḥ* begins the scriptural argument; *ca asti*, “and there is,” supplies the predicate for intermediate existence. Three further ablatives name the gandharva passage, the teaching of five, and the discourse on courses. The first three reasons in the verse belong to the reflection argument; the final four belong to the appeal to teachings.

The feature grammar preserves normalized verse order and marks the reason phrases as ablative. `SUPPLIED=previous` records the carried-forward reflection and conclusion; `SUPPLIED=prose` records the understood intermediate-existence subject and the commentary's identification of witnesses. `SEM` represents the reasons and citations as stated claims. It does not turn a citation into a proof by itself, or formalize the different readings of the sūtras.

```nltk-fcfg
% start S
# tokens: saha ekatra dvaya-abhāvāt asantānāt dvaya-udayāt kaṇṭha-ukteḥ ca asti gandharvāt pañca-ukteḥ gati-sūtrataḥ
S[SEM=<(?reflection & ?testimony)>] -> REFLECTION[SUPPLIED=previous, SEM=?reflection] TESTIMONY[SUPPLIED=prose, SEM=?testimony]
REFLECTION[SUPPLIED=previous, SEM=<(?place(reflection) & ?series(reflection) & ?two(reflection) & NotProbativeExample(reflection))>] -> TOGETHER PLACE ABSENCE[CASE=abl, SEM=?place] NO_SERIES[CASE=abl, SEM=?series] TWO_CAUSES[CASE=abl, SEM=?two]
TOGETHER -> 'saha'
PLACE -> 'ekatra'
ABSENCE[CASE=abl, SEM=<\x.NoPairTogetherInOnePlace(x)>] -> 'dvaya-abhāvāt'
NO_SERIES[CASE=abl, SEM=<\x.NotSameContinuityAsOriginal(x)>] -> 'asantānāt'
TWO_CAUSES[CASE=abl, SEM=<\x.AriseFromTwoCauses(x)>] -> 'dvaya-udayāt'
TESTIMONY[SUPPLIED=prose, SEM=<(?explicit(intermediate_existence) & ?exists(intermediate_existence) & ?gandharva(intermediate_existence) & ?five(intermediate_existence) & ?courses(intermediate_existence))>] -> EXPLICIT[CASE=abl, SEM=?explicit] AND EXISTS[PERS=third, NUM=sg, SEM=?exists] GANDHARVA[CASE=abl, SEM=?gandharva] FIVE[CASE=abl, SEM=?five] COURSES[CASE=abl, SEM=?courses]
EXPLICIT[CASE=abl, SEM=<\x.CitedFor(explicit_statement,x)>] -> 'kaṇṭha-ukteḥ'
AND -> 'ca'
EXISTS[PERS=third, NUM=sg, SEM=<\x.Exists(x)>] -> 'asti'
GANDHARVA[CASE=abl, SEM=<\x.CitedFor(gandharva_passage,x)>] -> 'gandharvāt'
FIVE[CASE=abl, SEM=<\x.CitedFor(five_teaching,x)>] -> 'pañca-ukteḥ'
COURSES[CASE=abl, SEM=<\x.CitedFor(courses_discourse,x)>] -> 'gati-sūtrataḥ'
```

```nltk-dep
'dvaya-abhāvāt' -> 'saha' | 'ekatra' | 'asantānāt' | 'dvaya-udayāt' | 'asti'
'asti' -> 'kaṇṭha-ukteḥ' | 'ca' | 'gandharvāt' | 'pañca-ukteḥ' | 'gati-sūtrataḥ'
```

**Feature chart checkpoints.** `REFLECTION` spans [0, 5), `TESTIMONY` [5, 11), and the root [0, 11). No overt token is added for either supplied subject. The dependency block records token coverage and a proposed analysis, not a second semantic derivation; it does not itself express the carried-over subject.

## 5. Translation

### Literal Translation
> [Reflection is not a valid example,] because the two are not together in one
> place, because it is not [of the same] continuity, and because it arises from
> two [causes]. And intermediate existence exists because of explicit
> statement, because of the gandharva, because five are stated, and because of
> the discourse on courses.

### Bhāṣya-informed study translation

> [Reflection is not a valid example] because the two are not together in
> one place, because it is not of the same continuity, and because it arises
> from two causes. Intermediate existence exists because of explicit statement,
> the gandharva, the teaching of five, and the discourse on courses.

## 6. Philosophical Translation

> A causal model must match the relation it is invoked to prove. Reflection
> fails because it is neither a successor within its source's continuum nor
> produced by the same causal structure as rebirth. The intermediate phase is
> then tested against the received corpus: independent teachings explicitly
> name it or require it to make their classifications and descriptions
> coherent.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| saha ekatra | together in one place | spatial test concerning two forms within the analysis of reflection |
| dvayābhāva | absence of the pair | the pair of forms is not established as coexisting in one locus; the Bhāṣya discusses the mirror and the image |
| asantāna | not of the same continuity | reflection is not a successor-member of the original's series |
| dvayodaya | arising from two | reflection depends upon original and mirror |
| kaṇṭhokti | explicit statement | first form of authoritative textual warrant |
| āgama | authoritative teaching | second proof-standard announced in VAK 3.10 and exercised here |
| āmnāya | received recitation | Bhāṣya term for a school's transmitted textual corpus |
| gandharva | gandharva present at conception | interpreted by Vasubandhu as intermediate existence rather than mythological ornament |
| garbhāvakrānti | descent into the womb | conception-event requiring three conditions in the cited teaching |
| pañcokti | statement of five | enumeration of five kinds of non-returner |
| antarāparinirvāyin | one attaining parinirvāṇa in the intermediate state | classification unintelligible if no intermediate state exists |
| gati-sūtra | discourse on courses | teaching of seven courses of good persons |
| satpuruṣagati | course of a good person | Bhāṣya-cited framework containing three intermediate attainments |
| skandhabheda | dissolution of the Bases | opponent's alternative reading in place of `gandharva` |

The working Bhāṣya e-text contains visible corruptions, including `skndhabheda`
and `paṭhacyate`. The argument can be established, but its quoted witness is
not silently regularized into a critical text.

## 8. Logical Determination

**Reading the verse formula.** The first conjunction records the three reasons offered against reflection as an example, together with the conclusion carried over from 3.11. The second states that intermediate existence exists and records four kinds of teaching cited for it. `CitedFor` means “cited in support of”; it does not mean that every school accepts the witness or that the citation proves the conclusion independently.

```nltk-sem
reflection_reasons : NoPairTogetherInOnePlace(reflection) & NotSameContinuityAsOriginal(reflection) & AriseFromTwoCauses(reflection)
existence_claim : Exists(intermediate_existence)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(NoPairTogetherInOnePlace(reflection) & NotSameContinuityAsOriginal(reflection) & AriseFromTwoCauses(reflection) & NotProbativeExample(reflection)) & (CitedFor(explicit_statement,intermediate_existence) & Exists(intermediate_existence) & CitedFor(gandharva_passage,intermediate_existence) & CitedFor(five_teaching,intermediate_existence) & CitedFor(courses_discourse,intermediate_existence))

# THEORY disputed_recension
# EXPECT disputed_recension T
AcceptedBy(expository_school,explicit_statement) & -AcceptedBy(opponent_school,explicit_statement) & CitedFor(explicit_statement,intermediate_existence)

# THEORY rejected_shared_acceptance
# EXPECT rejected_shared_acceptance F
AcceptedBy(expository_school,explicit_statement) & AcceptedBy(opponent_school,explicit_statement)

# THEORY opposed_reading
# EXPECT opposed_reading T
ReportsReading(opponent_school,bases_dissolution) & ReportsReading(expository_school,gandharva_passage)
```

```nltk-valuation
reflection => reflection_example
intermediate_existence => intermediate_phase
explicit_statement => seven_existence_text
gandharva_passage => gandharva_text
five_teaching => five_nonreturners_text
courses_discourse => good_persons_text
expository_school => cited_tradition
opponent_school => opposing_tradition
bases_dissolution => dissolution_reading
NoPairTogetherInOnePlace => {reflection_example}
NotSameContinuityAsOriginal => {reflection_example}
AriseFromTwoCauses => {reflection_example}
NotProbativeExample => {reflection_example}
CitedFor => {(seven_existence_text,intermediate_phase),(gandharva_text,intermediate_phase),(five_nonreturners_text,intermediate_phase),(good_persons_text,intermediate_phase)}
Exists => {intermediate_phase}
AcceptedBy => {(cited_tradition,seven_existence_text)}
ReportsReading => {(opposing_tradition,dissolution_reading),(cited_tradition,gandharva_text)}
```

**What the checks say.** The constructed model distinguishes a teaching being cited from its being accepted by both parties. The opposing transmission does not accept the explicit seven-existence witness in this model; the Bhāṣya then adduces other passages and examines rival readings. The acceptance and non-acceptance values are stipulated for that example, not inferred merely from the presence or absence of a citation.

`NoPairTogetherInOnePlace` is a compact label for the disputed optical reason, not a formal theory of bodies or mirrors. The three reasons and four citations are predicates in the verse projection; the model does not derive the rejection or existence claim from them. Nor does it decide whether the transmissions or interpretations are correct.

The Bhāṣya's conclusion from *āgama* is explicitly conditional on accepting the relevant transmission as authoritative. It also discusses countertexts concerning Dūṣī Māra, immediate rebirth, and the absence of lodging in between, and says the final text admits competing readings. Those arguments are not compressed into the verse formula. The authoritative-teaching inquiry ends at this unit's boundary; 3.13 begins the form of the intermediate being.

## 9. Interpretive Note

**Translation note.** The original-plus-mirror analysis and the identities of the cited teachings
are determinations supplied by the Bhāṣya.

VAK 3.12 is as much proof-theory as World System. The transition-phase is not
accepted because one vivid picture makes it imaginable. Its causal structure
must withstand `yukti`, and its doctrinal determination must withstand
adversarial comparison among transmitted teachings.

```text
Representation
    offers a possible picture

Yukti
    tests causal and relational fitness

Āgama
    tests convergent textual warrant

Abhidharma discrimination
    tests readings against coherence and consequence
```

This is Transcendental Technē in our project characterization: the World
System exposes not only a transition protocol but the controls by which that
protocol earns systematic standing. Authority is not left opaque. Variant
recitations are acknowledged, compared, and rationally assessed.

The `gandharva` passage brings the hidden transition directly to embodiment:

```text
intermediate sentient continuity
    becomes present at the conception-complex
        ↓
garbhāvakrānti
    descent into the womb
        ↓
new embodied station
```

For our Rational Moral Agent, this is an initial technical account of how a
continuity approaches and takes up a body. It is not yet the **Siva Trademark**
mastery of freely selecting and withdrawing embodiments; it is conditioned
entry governed by the World System. Rudra remains the higher project horizon,
not an unmarked speaker inside the Kārikā.

The direct Bhāṣya study remains indispensable. We have established the load-
bearing distinctions and identified its textual witnesses, but have not
exhausted its detailed reflection physics, recension disputes, or the three
fire similes for intermediate parinirvāṇa.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_12 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:completes organon:YuktiProofOfAntarabhava ;
    vak:exercises organon:AgamaProofOfAntarabhava .

loka:ReflectionCountermodel a organon:RejectedExample ;
    organon:hasDefect organon:PairAbsentInOneLocus,
        organon:DifferentContinuity,
        organon:TwoCauseStructure ;
    organon:cannotEstablish loka:DiscontinuousRebirth .

organon:AgamaProofOfAntarabhava a organon:CumulativeProof ;
    organon:hasWitness organon:ExplicitSevenBhavaStatement,
        organon:GandharvaAtConception,
        organon:FiveNonReturners,
        organon:SevenCoursesOfGoodPersons ;
    organon:establishes loka:IntermediateExistence .

organon:GandharvaAtConception a organon:TextualWitness ;
    organon:presupposes loka:IntermediateSentientContinuity ;
    organon:precedes loka:DescentIntoWomb .

organon:AdversarialTextualDiscrimination a organon:ValidationMethod ;
    organon:compares organon:VariantRecitations ;
    organon:tests organon:Coherence, organon:Consequences .
```
