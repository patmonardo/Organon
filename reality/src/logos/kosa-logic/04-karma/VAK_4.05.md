# VAK_4.05 — Karma and Its Great-Element Support

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्वानि भूतान्युपादाय कायवाक्कर्म सास्रवम् ।
अनास्रवं यत्र जातोऽविज्ञप्तिरनुपात्तिका ॥ ४.५ ॥
```

## 2. Sanskrit (IAST)

```text
svāni bhūtāny upādāya kāyavākkarma sāsravam /
anāsravaṃ yatra jāto 'vijñaptir anupāttikā // 4.5 //
```

VAK 4.04 distinguished the past producing basis from the present sustaining
support of desire realm `avijñapti`. VAK 4.05 now asks which Great Elements
support bodily and verbal karma at each level. It crosses two
independent classifications:

```text
karmic status
    sāsrava / anāsrava

level of support
    Desire Realm or dhyāna-level Great Elements
```

The Bhāṣya resolves the compressed `yatra jātaḥ`: it refers to the practitioner
who, born in a given level, produces uncontaminated bodily or verbal karma.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| svāni bhūtāni | accusative neuter plural | its own Great Elements; the Bhāṣya specifies those of the same level |
| upādāya | absolutive of `upa-ā-√dā` | depending upon; taking as basis |
| kāyavākkarma | nominative neuter singular compound | bodily and verbal karma |
| sāsravam | nominative neuter singular adjective | with influx; contaminated |
| anāsravam | nominative neuter singular adjective | without influx; uncontaminated |
| yatra jātaḥ | relative adverb and nominative masculine participle | where the producer is born, as specified by the Bhāṣya |
| avijñaptiḥ | nominative feminine singular | non-disclosing continuity |
| anupāttikā | nominative feminine singular adjective | non-appropriated |

```text
# tokens: svāni bhūtāni upādāya kāya-vāk-karma sāsravam anāsravam yatra jātaḥ avijñaptiḥ anupāttikā
```

## 4. Grammar

The first pāda predicates `sāsravam` of `kāya-vāk-karma`; `svāni bhūtāni upādāya` is its dependent absolutive phrase. The second pāda gives `anāsravam` as an elliptical further predication of bodily and verbal action, followed by the relative phrase `yatra jātaḥ`. It closes with the nominal predication `avijñaptiḥ anupāttikā`. Bracketed words in the close translation supply the understood action, producer, and Great Elements from the Bhāṣya.

Carry *upādāya* into the second clause. Its second object is supplied from the birthplace relative. The feminine predicate of the last clause describes avijñapti itself.

```nltk-fcfg
% start S
# tokens: svāni bhūtāni upādāya kāya-vāk-karma sāsravam anāsravam yatra jātaḥ avijñaptiḥ anupāttikā
S[SEM=<(?impure & ?pure & ?status)>] -> IMPURE[SEM=?impure] PURE[SEM=?pure] STATUS[SEM=?status]
IMPURE[SEM=<(ElementLevel(?impure,?own_level))>] -> OWN[CASE=acc, NUM=pl, SEM=?own_level] ELEMENTS[CASE=acc, NUM=pl] DEPENDS[FORM=absolutive] ACT[CASE=nom, NUM=sg] IMPUREACT[CASE=nom, NUM=sg, SEM=?impure]
OWN[CASE=acc, NUM=pl, SEM=<own_level>] -> 'svāni'
ELEMENTS[CASE=acc, NUM=pl] -> 'bhūtāni'
DEPENDS[FORM=absolutive] -> 'upādāya'
ACT[CASE=nom, NUM=sg] -> 'kāya-vāk-karma'
IMPUREACT[CASE=nom, NUM=sg, SEM=<impure>] -> 'sāsravam'
PURE[SEM=<(ElementLevel(?pure,?birth_level))>] -> PUREACT[CASE=nom, NUM=sg, SEM=?pure] WHERE[FORM=relative] BORN[CASE=nom, NUM=sg, SEM=?birth_level]
PUREACT[CASE=nom, NUM=sg, SEM=<pure>] -> 'anāsravam'
WHERE[FORM=relative] -> 'yatra'
BORN[CASE=nom, NUM=sg, SEM=<birth_level>] -> 'jātaḥ'
STATUS[SEM=<(-Appropriated(?continuity))>] -> CONTINUITY[CASE=nom, NUM=sg, SEM=?continuity] UNCLAIMED[CASE=nom, NUM=sg]
CONTINUITY[CASE=nom, NUM=sg, SEM=<continuity>] -> 'avijñaptiḥ'
UNCLAIMED[CASE=nom, NUM=sg] -> 'anupāttikā'
```

```nltk-dep
'upādāya' -> 'svāni' | 'bhūtāni' | 'kāya-vāk-karma' | 'sāsravam' | 'anāsravam' | 'anupāttikā'
'anāsravam' -> 'yatra' | 'jātaḥ'
'anupāttikā' -> 'avijñaptiḥ'
```

## 5. Translation

### Literal Translation
> Impure bodily and verbal action depends upon its own Great Elements.
> Pure [action depends upon the Great Elements of the level] where
> [its producer] is born. Non-disclosing continuity is non-appropriated.

### Bhāṣya-informed study translation

> Impure bodily and verbal action depends on its own Great Elements.
> Pure bodily and verbal action depends on the Great Elements of the
> level where one is born. Non-disclosing continuity is non-appropriated.

## 6. Philosophical Translation

> Impure bodily and verbal action depends upon its own Great Elements. Pure [action depends upon the Great Elements of the level] where [its producer] is born. Non-disclosing continuity is non-appropriated.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| mahābhūta | Great Element | basis supporting bodily and verbal karma |
| svāni bhūtāni | its own Great Elements | same-level support of contaminated bodily/verbal karma |
| upādāya | depending upon; taking as basis | dependence upon a basis, not identity with it |
| kāya-karma | bodily karma | may be in the mode of manifestation or non-disclosing continuity |
| vāk-karma | verbal karma | may be in the mode of manifestation or non-disclosing continuity |
| sāsrava | Impure; with influx | action classified by the presence of influx |
| anāsrava | Pure; without influx | action classified by the absence of influx |
| bhūmi | level | locus whose Great Elements support the karma produced there |
| tadbhūmika | belonging to that level | Bhāṣya term specifying the level correspondence |
| dhātvapatitatva | not included within a Realm | reason uncontaminated Dharmas do not belong to the three Realms |
| anāsrava-bhūta-abhāva | absence of uncontaminated Great Elements | no separate uncontaminated Great-Element basis exists |
| tadbalena utpatti | arising through their force | karma arises through the Great Elements of that level |
| vijñapti | manifestation; disclosure | bodily or verbal karma in its disclosive mode |
| avijñapti | non-disclosing continuity | non-disclosing mode of karma; classified as Form in the Vaibhāṣika account |
| upātta | appropriated | taken into the living bodily support |
| anupāttika | non-appropriated | not appropriated as a living bodily constituent |

The decisive distinctions are:

```text
anāsrava
    ≠ belonging to a separate uncontaminated Great-Element level

supported by Great Elements
    ≠ identical with those Great Elements

Form-classified
    ≠ necessarily appropriated bodily support
```

## 8. Logical Determination

Contaminated bodily and verbal action → its own Elements; the second pāda qualifies uncontaminated action by its level of arising and names non-disclosing continuity as non-appropriated.

The model indexes the two rules by the source of the Elements. The Bhāṣya excludes Pure Great Elements and 4.06 supplies bodily manifestation as a positive contrast for appropriation.

```nltk-sem
impure : ElementLevel(impure,own_level)
pure : ElementLevel(pure,birth_level)
status : -Appropriated(continuity)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ElementLevel(impure,own_level)) & (ElementLevel(pure,birth_level)) & (-Appropriated(continuity))

# THEORY no_pure_elements
# EXPECT no_pure_elements T
all x.(GreatElement(x) -> -Pure(x))

# THEORY purity_transfers
# EXPECT purity_transfers F
Pure(pure) & Pure(earth)
```

```nltk-valuation
impure => impure_d
own_level => own_level_d
pure => pure_d
birth_level => birth_level_d
bodily_disclosure => bodily_disclosure_d
earth => earth_d
continuity => continuity_d
ElementLevel => {(impure_d,own_level_d), (pure_d,birth_level_d)}
Appropriated => {bodily_disclosure_d}
GreatElement => {earth_d}
Pure => {pure_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya establishes the same-level series through the fourth dhyāna and says that no uncontaminated Great Elements exist. It specifies that *jātaḥ* refers to the person born at the level, and that uncontaminated action arises by the force of that level's Great Elements.

The Bhāṣya distinguishes the level of the karma from the level of the Great
Elements that support it. It then states that `avijñapti` is
non-appropriated, without explaining this property further in the present
unit.

### Interpretation

For contaminated bodily and verbal karma, the Bhāṣya matches the karma's level
with the Great Elements supporting it. Uncontaminated karma has no separate
uncontaminated Great Elements; it is produced through the Great Elements
of the level in which its producer is born. The passage distinguishes the
status of the karma from the level of its support. It then states that
`avijñapti`—non-disclosing continuity—is non-appropriated, without explaining
that classification further here.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix logic: <http://127.0.0.1:3000/logic#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

vak:VAK_4_05
    a vak:Karika ;
    rdfs:label "VAK 4.05" ;
    vak:continues vak:VAK_4_04 ;
    vak:belongsTo karma:AbhidharmaKarmaSection ;
    vak:hasTopic karma:LevelSpecificGreatElementSupport,
        karma:UncontaminatedAction,
        karma:NonAppropriatedAvijnapti .

karma:ContaminatedBodySpeechKarma
    logic:hasMaterialBasis karma:GreatElementsOfSameLevel .

karma:UncontaminatedBodySpeechKarma
    logic:hasSoteriologicalStatus karma:WithoutOutflows ;
    logic:hasMaterialBasis karma:GreatElementsOfPractitionerLevel ;
    logic:doesNotRequire karma:UncontaminatedGreatElements .

karma:Avijnapti
    a karma:DerivedFormDetermination ;
    logic:hasAppropriationStatus karma:NonAppropriated .
```
