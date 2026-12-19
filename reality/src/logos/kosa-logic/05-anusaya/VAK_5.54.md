# VAK_5.54 — Afflictions by Cognitive Basis

## 1. Sanskrit (Devanāgarī)

```sanskrit
समानसिद्धा दृग्घेया मनोविज्ञानभूमिकाः ।
उपक्लेशाः स्वतन्त्राश्च षड्विज्ञानाश्रयाः परे ॥ ५.५४ ॥
```

## 2. Sanskrit (IAST)

```text
samānasiddhā dṛg-gheyā manovijñāna-bhūmikāḥ |
upakleśāḥ svatantrāś ca ṣaḍ-vijñānāśrayāḥ pare || 5.54 ||
```

VAK 5.54 begins a new distribution of the afflictive field by cognitive
Basis: factors restricted to the mental-Cognition plane and factors
capable of occurring with the six Cognition groups.

**Textual caution.** The working e-text reads `samānasiddhā` in the kārikā and
`saha mānasiddhābhyāṃ` in the prose. The prose securely indicates two
additional cultivation-abandoned factors that are wholly mental-plane, but
their names are not safely recoverable from this non-critical witness. No
silent normalization is introduced here.
The [Chinese Kośa parallel (T1558)](https://buddhism.lib.ntu.edu.tw/FULLTEXT/sutra/chi_pdf/sutra12/T29n1558.pdf)
names conceit and sleepiness. This parallel informs identification without
emending the local Sanskrit.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sa-māna-middhāḥ` | nominative plural masculine, comparative reading | together with conceit and sleepiness |
| `dṛk-heyāḥ` | nominative plural masculine compound | to be abandoned through seeing |
| `manas-vijñāna-bhūmikāḥ` | nominative plural masculine compound | belonging to the plane of mental Cognition |
| `upakleśāḥ` | nominative plural masculine | secondary afflictions |
| `sva-tantrāḥ` | nominative plural masculine | independently classified |
| `ca` | conjunction | and, likewise |
| `ṣaṭ-vijñāna-āśrayāḥ` | nominative plural masculine compound | having the six Cognitions as Basis |
| `pare` | nominative plural masculine | the others, the remaining cases |

The verse contrasts two ranges of cognitive Basis. `Bhūmi` locates a factor on the
mental-Cognition plane; `āśraya` names the Cognition group upon which
an afflictive occurrence depends.

[Gokhale, p. 92, V.55](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12) reads *samānamiddhā* before *dṛggheyā*. The analysis follows that reading. Sections 1–2 retain the local text.

```text
# tokens: sa-māna-middhāḥ dṛg-gheyāḥ manas-vijñāna-bhūmikāḥ upakleśāḥ sva-tantrāḥ ca ṣaṭ-vijñāna-āśrayāḥ pare
```

## 4. Grammar

**Where does *sa-* end?** Read *sa-māna-middhāḥ* with the printed parallel
cited below the verse. The first syllable means “together with.” The last
two members name conceit and sleepiness. Compare the prose construction
*saha* with an instrumental dual. The plural ending of the verse belongs
with the class described by *dṛg-gheyāḥ*.

Carry *manovijñāna-bhūmikāḥ* forward to *upakleśāḥ svatantrāḥ*. Only *pare*
changes the predicate. Its compound ends in *-āśrayāḥ*, “having as Basis.”

```nltk-fcfg
% start S
# tokens: sa-māna-middhāḥ dṛg-gheyāḥ manas-vijñāna-bhūmikāḥ upakleśāḥ sva-tantrāḥ ca ṣaṭ-vijñāna-āśrayāḥ pare
S[SEM=<(?s0 & ?s1 & ?s2)>] -> MENTAL[SEM=?s0] FURTHER[SEM=?s1] OTHERS[SEM=?s2]
MENTAL[SEM=<(MentalOnly(?seeing) & MentalOnly(conceit) & MentalOnly(sleepiness))>] -> WITHPAIR[CASE=nom,NUM=pl] ABANDONABLE[CASE=nom,NUM=pl,SEM=?seeing] MENTALPLANE[CASE=nom,NUM=pl]
FURTHER[SEM=<MentalOnly(?independent)>] -> SECONDARY[CASE=nom,NUM=pl] INDEPENDENT[CASE=nom,NUM=pl,SEM=?independent] AND
OTHERS[SEM=<SixBases(?others)>] -> BASIS[CASE=nom,NUM=pl] REST[CASE=nom,NUM=pl,SEM=?others]
WITHPAIR[CASE=nom,NUM=pl] -> 'sa-māna-middhāḥ'
ABANDONABLE[CASE=nom,NUM=pl,SEM=<seeing>] -> 'dṛg-gheyāḥ'
MENTALPLANE[CASE=nom,NUM=pl] -> 'manas-vijñāna-bhūmikāḥ'
SECONDARY[CASE=nom,NUM=pl] -> 'upakleśāḥ'
INDEPENDENT[CASE=nom,NUM=pl,SEM=<independent>] -> 'sva-tantrāḥ'
AND -> 'ca'
BASIS[CASE=nom,NUM=pl] -> 'ṣaṭ-vijñāna-āśrayāḥ'
REST[CASE=nom,NUM=pl,SEM=<others>] -> 'pare'
```

```nltk-dep
'manas-vijñāna-bhūmikāḥ' -> 'upakleśāḥ' | 'ṣaṭ-vijñāna-āśrayāḥ' | 'sa-māna-middhāḥ' | 'dṛg-gheyāḥ'
'upakleśāḥ' -> 'sva-tantrāḥ' | 'ca'
'ṣaṭ-vijñāna-āśrayāḥ' -> 'pare'
```

## 5. Translation

### Literal Translation

> Those abandoned through Seeing, together with conceit and sleepiness,
> belong to the plane of mental Cognition. So do independent secondary
> afflictions. The rest have the six Cognitions as Basis.

### Bhāṣya-informed study translation

> All afflictions abandoned through Seeing belong to mental Cognition alone.
> So do conceit and sleepiness even when abandoned through Cultivation, and
> all independent secondary afflictions. The others have the six Cognitions
> as their Basis.

## 6. Philosophical Translation

> Realm, origin, abandonment, and cognitive Basis answer different
> questions. An affliction may be cultivation-abandoned yet restricted to
> mental Cognition, as the independent upakleśas show. Conversely, other
> cultivation-abandoned factors can occur with sensory as well as mental
> Cognition. Basis specifies the cognitive field in which an afflictive
> event becomes possible; it does not identify the event's genetic root or
> dictate its Path-status. Complete determination therefore requires a matrix
> of relations rather than a single hierarchy.

The comparative reading in section 3 supplies the names for this distinction.

## 7. Technical Vocabulary

**`Manovijñāna-bhūmika` — belonging to the mental-Cognition plane**

A factor restricted to occurrence with mental Cognition. The Bhāṣya
categorically places all seeing-abandoned afflictions in this class.

**`Dṛg-heya` / `darśana-prahātavya` — abandoned through seeing**

One Path-classification of affliction. VAK 5.54 assigns its entire extension
to mental Cognition without making cognitive Basis identical to mode of
abandonment.

**The additional pair in the parallel**

The prose indicates two factors that are cultivation-abandoned yet wholly
mental-plane. The transmitted `samānasiddhā` / `mānasiddhābhyām` does not
permit their secure lexical identification in this provisional edition.
Gokhale’s Sanskrit and the Chinese parallel agree on conceit and sleepiness.

**`Svatantra upakleśa` — independent upakleśa**

Every factor bearing this status is mental-only. From VAK 5.52 the category
includes the five remaining paryavasthānas and the six kleśa-malas; its
independence remains classificatory and relationally grounded.

**`Ṣaḍvijñāna-āśraya` — having the six Cognitions as Basis**

Capable of occurrence with the eye-, ear-, nose-, tongue-, body-, or mental-
Cognition group. The Bhāṣya also uses `ṣaḍvijñāna-bhūmika` and
`ṣaḍvijñāna-kāyika` for this range.

**The remaining kleśas**

```text
bhāvanā-prahātavya rāga
bhāvanā-prahātavya pratigha
bhāvanā-prahātavya avidyā
```

These cultivation-abandoned forms have a six-Cognition Basis range.

**Associated upakleśas in the remainder**

The Bhāṣya names shamelessness, lack of moral concern, torpor, excitation, and
factors previously classified among the `kleśa-mahābhūmikas`.

**`Kleśa-mahābhūmika` — earlier afflictive factor class**

An earlier Chapter 2 classification invoked here to complete the
six-Cognition remainder. The present verse does not re-enumerate
or redefine that class.

**`Āśraya` — Basis**

The cognitive Basis of an occurrence. It must not be confused with
`niḥṣyanda` source, object-Support (`ālambana`), realm-range, or mode of
abandonment.

## 8. Logical Determination

**Does Cultivation decide the Basis?** Compare conceit with attachment,
taking the Cultivation case of each. Conceit remains on the mental plane.
Attachment can occur with sensory Cognition too. The mode of abandonment
alone gives no answer.

The six are five sensory Cognitions and mental Cognition. A range of six
tells us which kinds can furnish a Basis across cases. It does not require
six simultaneous acts of Cognition.

```nltk-sem
mental : (MentalOnly(seeing) & MentalOnly(conceit) & MentalOnly(sleepiness))
further : MentalOnly(independent)
others : SixBases(others)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((MentalOnly(seeing) & MentalOnly(conceit) & MentalOnly(sleepiness)) & MentalOnly(independent) & SixBases(others))

# THEORY contrast
# EXPECT contrast T
Cultivated(conceit) & MentalOnly(conceit) & Cultivated(attachment) & SixBases(attachment)

# THEORY all_six
# EXPECT all_six F
all x.(Cultivated(x) -> SixBases(x))
```

```nltk-valuation
attachment => attachment
conceit => conceit
independent => independent
others => others
seeing => seeing
sleepiness => sleepiness
MentalOnly => {seeing, conceit, sleepiness, independent}
SixBases => {others, attachment, hostility, ignorance}
Cultivated => {conceit, sleepiness, attachment}
```

## 9. Interpretive Note

**Source determination.** After closing the upakleśa block by realm, the
Bhāṣya asks how many anuśayas belong to the mental plane and how many to the
six Cognition groups. The answer divides the field by cognitive Basis.

**Textual restraint.** The two extra cultivation-abandoned cases are real
members of the argument, but their names are not secure in the available
e-text. The printed Sanskrit gives a reading that can be checked against the Chinese parallel.

**Basis and origin.** The Cognition group named by `āśraya` and the
genetic source named by `niḥṣyanda` are separate determinations.

**Basis and abandonment.** Some cultivation-abandoned factors are
mental-only, while others have a six-Cognition Basis range. The same Path-status
therefore does not determine one cognitive range.

**Organon interpretation.** The Dataset could model a Basis assertion with
its own provenance:

```text
CognitiveBasisAssertion
    concernsFactor
    hasBasisRange
    hasAbandonmentContext
    hasTextualCertainty
    supportedBy SourceSpan
```

Record the source of the two names alongside the spellings of the local witness.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Klesa
Class: Upaklesa
Class: CognitionGroup
Class: MentalCognition
    SubClassOf: CognitionGroup
Class: SensoryCognition
    SubClassOf: CognitionGroup
Class: CognitiveBasisAssertion
Class: TextualCertainty
Class: ParallelReading

ObjectProperty: concernsFactor
    Domain: CognitiveSupportAssertion
    Range: AfflictiveFactor

ObjectProperty: hasCognitiveBasis
    Domain: CognitiveBasisAssertion
    Range: CognitionGroup

ObjectProperty: hasTextualCertainty
    Domain: CognitiveBasisAssertion
    Range: TextualCertainty

DataProperty: isMentalOnly
    Domain: AfflictiveFactor
    Range: Boolean

Rule: SeeingAbandonedAffliction(?x)
    -> isMentalOnly(?x, true)

Rule: IndependentUpaklesa(?x)
    -> isMentalOnly(?x, true)

Rule: RemainingSixfoldAffliction(?x)
    -> MayHaveBasis(?x, EyeCognition)
    AND MayHaveBasis(?x, EarCognition)
    AND MayHaveBasis(?x, NoseCognition)
    AND MayHaveBasis(?x, TongueCognition)
    AND MayHaveBasis(?x, BodyCognition)
    AND MayHaveBasis(?x, MentalCognition)

Constraint: CultivationAbandoned(?x)
    doesNotEntail isMentalOnly(?x, false)

Constraint: MentalOnlyPair(?group)
    hasMemberCount 2
    AND hasMembers Conceit, Sleepiness

View: AfflictionCognitiveBasisMatrix
    Preserves: FactorIdentity, CognitionRange, AbandonmentMode,
               IndependenceStatus, TextualUncertainty, SourceProvenance
```

The seed treats cognitive Basis as an independent classificatory axis and
records the pair on the evidence of the printed parallel.
