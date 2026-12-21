# VAK_6.42 — Intermingled Dhyāna and the Grain of Completion

## 1. Sanskrit (Devanāgarī)

```sanskrit
आकीर्यते चतुर्थं प्राक् निष्पत्तिः क्षणमिश्रणात् ।
उपपत्तिविहारार्थं क्लेशभीरुतयापि च ॥ ६.४२ ॥
```

## 2. Sanskrit (IAST)

```text
ākīryate caturthaṃ prāk niṣpattiḥ kṣaṇa-miśraṇāt |
upapatti-vihārārthaṃ kleśa-bhīrutayāpi ca || 6.42 ||
```

Return to the condition attached to Akaniṣṭha in 6.37. What precisely must one
be able to do for dhyāna to count as intermingled?

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1088–1089.
Compare [Pradhan, pp. 362–363](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=191) and [Gokhale, p. 94, VI.43](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Supply the two final nasals in *caturthaṃ* and *vihārārthaṃ* with the running
quotation. The study separates *niṣpattiḥ* from the ablative and supplies the
visarga.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **ākīryate** | present passive third-person singular of ā-√kṝ | is intermingled or mixed |
| **caturtham** | neuter nominative singular | the fourth, namely the fourth dhyāna |
| **prāk** | indeclinable | first, beforehand |
| **niṣpattiḥ** | feminine nominative singular | completion, accomplished state |
| **kṣaṇa-miśraṇāt** | neuter ablative singular compound | through the mixing of moments |
| **upapatti-vihāra-artham** | neuter accusative singular adverbial compound | for the sake of rebirth and abiding |
| **kleśa-bhīrutayā** | feminine instrumental singular | because of fear or wariness of affliction |
| **api ca** | indeclinables | and also |

```text
# tokens: ākīryate caturtham prāk niṣpattiḥ kṣaṇa-miśraṇāt upapatti-vihāra-artham kleśa-bhīrutayā api ca
```

## 4. Grammar

In *ākīryate caturtham* the passive leaves the practitioner unexpressed. Supply
neuter *dhyānam*. Read *niṣpattiḥ* as the subject of a second, verbless clause
with a causal ablative. The purposive accusative in *-artham* gathers two ends.
The instrumental *bhīrutayā* adds a motive. In the grammar *FirstMixed* includes
*prāk*.

```nltk-fcfg
% start S
# tokens: ākīryate caturtham prāk niṣpattiḥ kṣaṇa-miśraṇāt upapatti-vihāra-artham kleśa-bhīrutayā api ca
S[SEM=<(?order & ?criterion & ?purposes)>] -> ORDER[SEM=?order] CRITERION[SEM=?criterion] PURPOSES[SEM=?purposes]
ORDER[SEM=<?mix(?fourth)>] -> MIX[VOICE=pass,NUM=?n,SEM=?mix] FOURTH[CASE=nom,NUM=?n,GEN=neut,SEM=?fourth] FIRST
CRITERION[SEM=<?how(?end)>] -> END[CASE=nom,NUM=sg,SEM=?end] HOW[CASE=abl,NUM=sg,SEM=?how]
PURPOSES[SEM=<(?for(mixing)&?fear(mixing))>] -> FOR[CASE=acc,NUM=sg,SEM=?for] FEAR[CASE=ins,NUM=sg,SEM=?fear] ALSO AND
MIX[VOICE=pass,NUM=sg,SEM=<\x.FirstMixed(x)>] -> 'ākīryate'
FOURTH[CASE=nom,NUM=sg,GEN=neut,SEM=<fourth>] -> 'caturtham'
FIRST -> 'prāk'
END[CASE=nom,NUM=sg,SEM=<completion>] -> 'niṣpattiḥ'
HOW[CASE=abl,NUM=sg,SEM=<\x.ByMoments(x)>] -> 'kṣaṇa-miśraṇāt'
FOR[CASE=acc,NUM=sg,SEM=<\x.(Purpose(x,rebirth) & Purpose(x,abiding))>] -> 'upapatti-vihāra-artham'
FEAR[CASE=ins,NUM=sg,SEM=<\x.Motive(x,wariness)>] -> 'kleśa-bhīrutayā'
ALSO -> 'api'
AND -> 'ca'
```

```nltk-dep
'ākīryate' -> 'caturtham' | 'prāk' | 'niṣpattiḥ' | 'upapatti-vihāra-artham' | 'kleśa-bhīrutayā'
'niṣpattiḥ' -> 'kṣaṇa-miśraṇāt'
'kleśa-bhīrutayā' -> 'api' | 'ca'
```

## 5. Translation

### Literal Translation

> The fourth is intermingled first. Completion comes from mixing moments. For
> rebirth and abiding, and also out of wariness of affliction.

### Bhāṣya-informed study translation

> The fourth dhyāna is intermingled first. In the account stated in the verse,
> intermingling is accomplished by mixing individual moments. Its purposes are
> rebirth and pleasant abiding here, with wariness of affliction as a further
> motive.

## 6. Philosophical Translation

What would mastery of the sequence amount to? The order stays the same in both
accounts. The dispute concerns what a practitioner can freely initiate, a single
moment or a whole stream. *Icchātaḥ*, at will, is decisive for the second
answer.

## 7. Technical Vocabulary

**`Caturtha-dhyāna` — the fourth dhyāna mixed first**

The Bhāṣya describes the fourth dhyāna as a samādhi capable of every function
because it is supreme among pleasant modes of practice. Once it has been mixed,
the other dhyānas can be mixed through its power.

```text
fourth dhyāna mixed first
    → enabling basis established
    → other dhyānas become mixable through its strength
```

**`Vyavakiraṇa` — intermingling**

Mixed dhyāna alternates uncontaminated and contaminated forms of the same
attainment. Both the Vaibhāṣika account and Vasubandhu's preferred account
preserve this ordered alternation:

```text
anāsrava
    → sāsrava
    → anāsrava
```

The disagreement concerns the controllable temporal resolution of that structure.

**`Kṣaṇa-miśraṇa` — the Vaibhāṣika moment account**

The reported preparation begins with continuous streams and progressively shortens them:

```text
continuous uncontaminated fourth dhyāna
    → continuous contaminated fourth dhyāna
    → continuous uncontaminated fourth dhyāna

then preparatory compression:
    2 uncontaminated moments
    → 2 contaminated moments
    → 2 uncontaminated moments

claimed completion:
    1 uncontaminated moment
    → 1 contaminated moment
    → 1 uncontaminated moment
```

The Vaibhāṣikas compare the first two moments with uninterrupted Paths and the
third moment with a liberation Path. This imports the severance–release form
into the analysis of meditative construction.

**`Pravāha-traya-samāpatti` — mastery of three streams**

Vasubandhu responds that moment-by-moment intermingling is impossible for anyone
other than a Buddha. He understands completion instead as the ability to enter
the three larger streams at will:

```text
formal microscopic analysis
    ≠ ordinarily realizable cognitive control

voluntary mastery of three streams
    = practicable completion
```

He does not reject alternation; he rejects attributing Buddha-level temporal
control to an ordinary practitioner.

**`Upapatti` — rebirth purpose**

For the sharp-faculty non-returner, mixed dhyāna conditions rebirth in the Pure
Abodes. Meditative formation thereby becomes a causal preparation of a later
existential domain.

**`Vihāra` — present abiding**

For sharp-faculty non-returners and arhats, the practice also serves pleasant
abiding in the presently experienced life. The same operation can therefore have
a present experiential function as well as a future rebirth function.

**`Kleśa-bhīrutā` — wariness of affliction**

The mild-faculty non-returner or arhat additionally cultivates mixed
dhyāna from wariness of affliction. It distances samādhi associated
with savoring and protects against falling away. Read *āsvādanā* with
*saṃprayukta*, associated with savoring. This is technically directed
caution appropriate to a less stable faculty.

**`Indriya / phala / upapatti-vihārārtham` — faculty, fruit, and stated purposes**

The operation does not possess one purpose in isolation:

```text
same mixed dhyāna
    + non-returner or arhat status
    + sharp or mild faculty
    → rebirth function
    or present abiding
    or protection against regression
```

Thus its practical Meaning emerges from its relation to Path-person, Indriya, and End.

## 8. Logical Determination

`ByMoments` records the verse. The two `Criterion` entries attribute
interpretations to speakers. The list of purposes belongs to the practice as a
whole. It does not require that an arhat seek another birth.

```nltk-sem
order : FirstMixed(fourth)
criterion : ByMoments(completion)
purposes : (Purpose(mixing,rebirth) & Purpose(mixing,abiding) & Motive(mixing,wariness))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FirstMixed(fourth) & ByMoments(completion) & (Purpose(mixing,rebirth) & Purpose(mixing,abiding) & Motive(mixing,wariness)))
# THEORY contrast
# EXPECT contrast T
(Criterion(vaibhasika,moments) & Criterion(author,streams))
# THEORY agreement
# EXPECT agreement F
(Criterion(author,moments) & Criterion(vaibhasika,moments))
```

```nltk-valuation
fourth => fourth
completion => completion
mixing => mixing
rebirth => rebirth
abiding => abiding
wariness => wariness
vaibhasika => vaibhasika
moments => moments
author => author
streams => streams
FirstMixed => {fourth}
ByMoments => {completion}
Purpose => {(mixing,rebirth),(mixing,abiding)}
Motive => {(mixing,wariness)}
Criterion => {(vaibhasika,moments),(author,streams)}
```

## 9. Interpretive Note

The first two moments in the Vaibhāṣika comparison are uncontaminated then
contaminated. The third, again uncontaminated, is compared to the liberation
Path. The comparison groups the moments by function.

## 10. OWL++ Seed

```text
Class: FourthDhyana
Class: MixedDhyana
  SanskritLabel: vyavakīrṇadhyāna
Class: UncontaminatedStream
Class: ContaminatedStream
Class: MomentMixing
  SanskritLabel: kṣaṇavyavakiraṇa
Class: StreamMixing
Class: PureAbodeRebirth
Class: PresentPleasantAbiding
Class: ProtectionAgainstRegression
Class: SharpFaculty
Class: MildFaculty

ObjectProperty: mixedBefore
ObjectProperty: alternatesWith
ObjectProperty: completedThrough
ObjectProperty: exceedsCapacityOf
ObjectProperty: cultivatedFor
ObjectProperty: functionDeterminedBy
ObjectProperty: enables

FourthDhyana mixedBefore OtherDhyana
MixedDhyana alternatesWith ContaminatedAndUncontaminatedStates
VaibhasikaAccount completedThrough MomentMixing
MomentMixing exceedsCapacityOf NonBuddhaPractitioner
VasubandhuAccount completedThrough StreamMixing
MixedDhyana cultivatedFor PureAbodeRebirth
MixedDhyana cultivatedFor PresentPleasantAbiding
MixedDhyana cultivatedFor ProtectionAgainstRegression
MixedDhyana functionDeterminedBy FacultyAndPathStatus

KārikāRule: Fourth dhyāna is mixed first and cultivated for rebirth, abiding, and fear of affliction.
BhāṣyaRule: Exact moment-mixing is the Vaibhāṣika account and is possible only for a Buddha.
BhāṣyaRule: Vasubandhu accepts completion through voluntary mastery of the three streams.
```
