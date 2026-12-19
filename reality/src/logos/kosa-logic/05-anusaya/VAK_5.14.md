# VAK_5.14 — Six With Uncontaminated Supports

## 1. Sanskrit (Devanāgarī)

```sanskrit
मिथ्यादृग्विमती ताभ्यां युक्ताविद्याथ केवला ।
निरोधमार्गदृग्घेयाः षडनास्रवगोचराः ॥ ५.१४ ॥
```

## 2. Sanskrit (IAST)

```text
mithyādṛg-vimatī tābhyāṃ yuktāvidyātha kevalā |
nirodha-mārga-dṛg-gheyāḥ ṣaḍ anāsrava-gocarāḥ || 5.14 ||
```

The verse introduces a new axis for classifying the ninety-eight anuśayas:
whether their cognitive field is contaminated or uncontaminated.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `mithyādṛg-vimatī` | nominative dual feminine compound | false view and doubt |
| `tābhyām` | instrumental dual feminine | with those two [false view and doubt] |
| `yuktā` | nominative singular feminine | conjoined, associated |
| `avidyā` | nominative singular feminine | ignorance |
| `atha` | indeclinable connective | and further, and then |
| `kevalā` | nominative singular feminine | alone, independent |
| `nirodha-mārga-dṛk-heyāḥ` | nominative plural masculine | abandoned through seeing cessation and path |
| `ṣaṭ` | cardinal numeral | six |
| `anāsrava-gocarāḥ` | nominative plural masculine | having an uncontaminated range or cognitive field |

Padaccheda: `mithyādṛg-vimatī | tābhyām | yuktā | avidyā |
atha | kevalā | nirodha-mārga-dṛk-heyāḥ | ṣaṭ |
anāsrava-gocarāḥ`. The opening pair is expressed by a dual compound;
`tābhyām` refers back to its two members. The Bhāṣya's ignorance
sentence has damaged punctuation, so its exact Sanskrit syntax remains
provisional.

`Dṛk-heya` compresses “to be abandoned through seeing.” `Gocara` denotes the
field over which cognition ranges and is functionally parallel here to the
Bhāṣya's `ālambana` vocabulary.

```text
# tokens: mithyādṛg-vimatī tābhyām yuktā avidyā atha kevalā nirodha-mārga-dṛk-heyāḥ ṣaṭ anāsrava-gocarāḥ
```

## 4. Grammar

Hear the dual ending of *mithyādṛg-vimatī*. Two terms share it, false view
and doubt. The instrumental dual *tābhyām* picks them up again with *yuktā*.
Both *yuktā* and *kevalā* are feminine singular. Supply *avidyā* a second
time after *atha*.

The plural *nirodha-mārga-dṛg-heyāḥ* takes us back to the implied
*anuśayāḥ*. Distribute the three names first over cessation, then over the
Path. Now *ṣaṭ* has its count.

```nltk-fcfg
% start S
# tokens: mithyādṛg-vimatī tābhyām yuktā avidyā atha kevalā nirodha-mārga-dṛk-heyāḥ ṣaṭ anāsrava-gocarāḥ
S[SEM=<(?p & ?i & ?s)>] -> PAIR[NUM=?n,SEM=?p] MODES[REF=?n,SEM=?i] SCOPE[SEM=?s]
MODES[REF=?r,SEM=<(Named(?x) & ConjoinedWith(?x,?p) & CanStandAlone(?x))>] -> BOTH[CASE=ins,NUM=?r,SEM=?p] JOINED[NUM=?n,GEN=?g] IGN[NUM=?n,GEN=?g,SEM=?x] NEXT ALONE[NUM=?n,GEN=?g]
SCOPE[SEM=<RangeOf(?t,?c,?r)>] -> LIMIT[NUM=?n,SEM=?t] COUNT[SEM=?c] RANGE[NUM=?n,SEM=?r]
PAIR[NUM=du,SEM=<(Named(denial) & Named(doubt))>] -> 'mithyādṛg-vimatī'
BOTH[CASE=ins,NUM=du,SEM=<pair>] -> 'tābhyām'
JOINED[NUM=sg,GEN=f] -> 'yuktā'
IGN[NUM=sg,GEN=f,SEM=<ignorance>] -> 'avidyā'
NEXT -> 'atha'
ALONE[NUM=sg,GEN=f] -> 'kevalā'
LIMIT[NUM=pl,SEM=<last_two>] -> 'nirodha-mārga-dṛk-heyāḥ'
COUNT[SEM=<six>] -> 'ṣaṭ'
RANGE[NUM=pl,SEM=<uncontaminated>] -> 'anāsrava-gocarāḥ'
```

```nltk-dep
'anāsrava-gocarāḥ' -> 'mithyādṛg-vimatī' | 'avidyā' | 'nirodha-mārga-dṛk-heyāḥ' | 'ṣaṭ'
'yuktā' -> 'tābhyām'
'avidyā' -> 'yuktā' | 'kevalā'
'kevalā' -> 'atha'
```

## 5. Translation

### Literal Translation

> False view and doubt, ignorance joined with the two or else independent. The
> six to be abandoned through Seeing cessation and the Path have an
> uncontaminated range.

### Bhāṣya-informed study translation

> False view, doubt and ignorance, whether conjoined with either or
> independent, are each abandoned through Seeing cessation or through Seeing
> the Path. These six have uncontaminated Supports.

## 6. Philosophical Translation

> An afflicted cognition need not have an afflicted object. Cessation and the
> path remain uncontaminated even when they are denied, doubted, or not known.
> The defect belongs to the cognitive determination of the truth-field, not to
> that field's own status. Liberation therefore requires more than the mere
> presence of a true or liberative content: the relation to it must itself
> become adequate through seeing.

The verse fixes the structure of this error:

```text
uncontaminated truth-field
    + afflicted mode of determination
        = afflicted cognition of an uncontaminated object
```

The object is not falsified in itself; it is falsely determined, doubted, or
left unknown.

## 7. Technical Vocabulary

**`Anāsrava-gocara` — ranging over an uncontaminated field**

This compound qualifies the six anuśayas relationally. It does not declare
the anuśayas themselves uncontaminated. Their `gocara`—cessation or path—is
without contamination.

**`Sāsrava-ālambana` — having a Support with outflows**

The Bhāṣya says the remainder have Supports with outflows. The six
count the three kinds under each of two Truths. [5.15](VAK_5.15.md)
then distributes their Supports by level and realm.

**`Mithyādṛṣṭi` — false view**

Here false view denies or misconstrues cessation or path. It is abandoned by
seeing the very truth-field toward which its defective determination was
directed.

**`Vimati / vicikitsā` — doubt**

The kārikā's `vimati` is glossed by the Bhāṣya as `vicikitsā`. Its object may
be uncontaminated while its undecided cognitive relation remains afflicted.

**Associated and independent `avidyā`**

Associated ignorance accompanies false view or doubt. Independent ignorance
is not reducible to either conjunction. These are two modes of ignorance, but
`avidyā` remains one of the three anuśaya species counted for cessation and
one of the three counted for path.

**`Nirodha` — cessation**

The uncontaminated truth of cessation. False view, doubt, and ignorance
concerning it are abandoned through seeing cessation.

**`Mārga` — path**

The uncontaminated truth of the path. It is distinct from cessation as the
effective course is distinct from the cessation realized through it.

## 8. Logical Determination

Suppose someone doubts that cessation is possible. What is uncontaminated
here? Cessation, the Support of doubt. The doubt remains an affliction. Try
transferring the quality of the Support to what takes it.

The same three kinds occur under each of the last two Truths. Giving conjoined and independent ignorance separate places under each
Truth would yield eight where the Bhāṣya counts six.

```nltk-sem
pair : (Named(denial) & Named(doubt))
modes : (Named(ignorance) & ConjoinedWith(ignorance,pair) & CanStandAlone(ignorance))
scope : RangeOf(last_two,six,uncontaminated)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Named(denial) & Named(doubt) & Named(ignorance) & ConjoinedWith(ignorance,pair) & CanStandAlone(ignorance) & RangeOf(last_two,six,uncontaminated))

# THEORY six
# EXPECT six T
all x.all y.(Slot(x,y) <-> (((x = cessation) | (x = path)) & Named(y)))

# THEORY example
# EXPECT example T
Takes(doubt,cessation) & Pure(cessation) & Afflicted(doubt)

# THEORY transfer
# EXPECT transfer F
all x.all y.((Takes(x,y) & Pure(y)) -> Pure(x))
```

```nltk-valuation
cessation => cessation
denial => denial
doubt => doubt
ignorance => ignorance
last_two => last_two
pair => pair
path => path
six => six
uncontaminated => uncontaminated
Named => {denial, doubt, ignorance}
ConjoinedWith => {(ignorance,pair)}
CanStandAlone => {ignorance}
RangeOf => {(last_two,six,uncontaminated)}
Slot => {(cessation,denial), (cessation,doubt), (cessation,ignorance), (path,denial), (path,doubt), (path,ignorance)}
Takes => {(doubt,cessation)}
Pure => {cessation, path}
Afflicted => {denial, doubt, ignorance}
```

## 9. Interpretive Note

VAK 5.14 gives us perhaps the clearest evidence yet that `ālambana` cannot be
reduced to a ready-made external object. Cessation and path are objective
truth-fields, but their presence does not determine the quality of the
cognitive act. The relation must itself be typed:

```text
status of the objective field
status of the cognitive relation
status of the resulting cognition
```

This clarifies the transactional manifestation of Reason. The Product can
contain a valid determination—cessation or path—while the Subject's relation
to that determination remains denial, indecision, or ignorance. Concrete
Existence is therefore not divided into a pure object on one side and an
afflicted subject on the other. The determinate result is their relation:

```text
Support(Cessation or Path)
    × CognitiveMode(FalseView, Doubt, or Ignorance)
        → concrete afflicted cognition
```

The truth-field remains what it is throughout this defective transaction.
What must be transformed is the form in which the Subject determines it.
Seeing is consequently not an abstract cancellation of error. It is the
production of an adequate relation to the same determinate truth that had
been denied, doubted, or obscured.

The distinction between cessation and path is also essential to the Product.
Cessation determines the achieved end; path determines the effective process.
One may acknowledge an end while misconceiving its means, or propose a means
while failing to comprehend genuine cessation. The twofold objective display
must therefore preserve both Telos and Way.

This is Organon reconstruction. Its textual ground is the kārikā's
`anāsrava-gocara` and the Bhāṣya's explicit distinction between the afflicted
anuśaya and the uncontaminated status of its Support.

## 10. OWL++ Seed

```ttl
vak:VAK_5_14 a vak:Karika ;
    rdfs:label "VAK 5.14" ;
    vak:continues vak:VAK_5_13 ;
    vak:hasTopic vak:UncontaminatedSupportAnusaya,
                 vak:CognitionSupportStatusDistinction .

vak:SixUncontaminatedSupportAnusayas
    vak:generatedFrom vak:ThreeAfflictedModes,
                      vak:TwoUncontaminatedTruthFields ;
    vak:memberCount 6 .

vak:ThreeAfflictedModes
    vak:includes vak:FalseView,
                 vak:Doubt,
                 vak:Ignorance .

vak:TwoUncontaminatedTruthFields
    vak:includes vak:Cessation,
                 vak:Path .

vak:Cessation a vak:UncontaminatedSupport .
vak:Path a vak:UncontaminatedSupport .

vak:UncontaminatedSupport
    owl:distinctFrom vak:UnafflictedCognition .

vak:RemainingNinetyTwoAnusayas
    vak:hasSupportType vak:SupportWithOutflows .

vak:AdequateSeeingRule a vak:TransformationRule ;
    vak:transforms vak:AfflictedCognitiveRelation ;
    vak:preserves vak:TruthFieldIdentity ;
    vak:produces vak:AdequateRelationToTruth .
```

The seed types cognition, cognitive relation, and objective support
separately. It does not infer the status of one from the status of another.
