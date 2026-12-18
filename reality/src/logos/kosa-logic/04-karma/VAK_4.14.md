# VAK_4.14 — Eight Names, Four Restraint-Types, and Compatibility

## 1. Sanskrit (Devanāgarī)

```sanskrit
अष्टधा प्रातिमोक्षाख्यो द्रव्यतस्तु चतुर्विधः ।
लिङ्गतो नामसंचारात् पृथक् ते चाविरोधिनः ॥ ४.१४ ॥
```

## 2. Sanskrit (IAST)

```text
aṣṭadhā prātimokṣākhyo dravyatas tu caturvidhaḥ /
liṅgato nāmasaṃcārāt pṛthak te cāvirodhinaḥ // 4.14 //
```

VAK 4.13 distinguishes restraint, non-restraint, and a third class that is
neither. This verse does not explain that third class. It follows the
restraint branch and examines *prātimokṣa*: eight disciplinary names, four
restraint-types, and the relation between successively undertaken restraints.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| aṣṭadhā | indeclinable adverb | in eight ways |
| prātimokṣa-ākhyaḥ | nominative masculine singular compound adjective | called *prātimokṣa* |
| dravyataḥ | ablatival adverb | by distinct restraint-type |
| tu | contrastive particle | but |
| caturvidhaḥ | nominative masculine singular adjective | fourfold |
| liṅgataḥ | ablatival adverb | according to *liṅga*, specified by the Bhāṣya |
| nāma-saṃcārāt | ablative singular compound | because disciplinary names transfer |
| pṛthak | indeclinable adverb | separately |
| te | nominative masculine plural pronoun | those restraints, specified by the Bhāṣya |
| avirodhinaḥ | nominative masculine plural adjective | mutually compatible |

The Bhāṣya identifies *liṅga* here with the sex-characteristic that governs
the disciplinary names in its classification. Its referent for *te* is the
successively undertaken lay, novice, and monastic restraints.

```text
# tokens: aṣṭadhā prātimokṣa-ākhyaḥ dravyataḥ tu caturvidhaḥ liṅgataḥ nāma-saṃcārāt pṛthak te ca avirodhinaḥ
```

## 4. Grammar

The first pāda predicates `aṣṭadhā` and `caturvidhaḥ` of the understood restraint, contrasting `nāmatas` with `dravyataḥ`. In the second, `liṅgataḥ nāmasaṃcārāt` gives the causal relation; `pṛthak` and `avirodhinaḥ` predicate of `te`.

The first count concerns names. *Dravyataḥ* changes the criterion for counting. The plural *te* introduces the compatibility of successively acquired restraints.

```nltk-fcfg
% start S
# tokens: aṣṭadhā prātimokṣa-ākhyaḥ dravyataḥ tu caturvidhaḥ liṅgataḥ nāma-saṃcārāt pṛthak te ca avirodhinaḥ
S[SEM=<(?counts & ?reason & ?status)>] -> COUNTS[SEM=?counts] REASON[SEM=?reason] STATUS[SEM=?status]
COUNTS[SEM=<(NameCount(?discipline,?eight) & KindCount(?discipline,?four))>] -> EIGHT[FORM=adverb, SEM=?eight] DISCIPLINE[CASE=nom, NUM=sg, SEM=?discipline] ASREAL[FORM=adverb] BUT[FORM=particle] FOUR[CASE=nom, NUM=sg, SEM=?four]
EIGHT[FORM=adverb, SEM=<eight>] -> 'aṣṭadhā'
DISCIPLINE[CASE=nom, NUM=sg, SEM=<discipline>] -> 'prātimokṣa-ākhyaḥ'
ASREAL[FORM=adverb] -> 'dravyataḥ'
BUT[FORM=particle] -> 'tu'
FOUR[CASE=nom, NUM=sg, SEM=<four>] -> 'caturvidhaḥ'
REASON[SEM=<(TransfersWith(?name,?mark))>] -> MARK[FORM=adverb, SEM=?mark] TRANSFER[CASE=abl, NUM=sg, SEM=?name]
MARK[FORM=adverb, SEM=<mark>] -> 'liṅgataḥ'
TRANSFER[CASE=abl, NUM=sg, SEM=<name>] -> 'nāma-saṃcārāt'
STATUS[SEM=<(Separate(?successive) & Compatible(?successive))>] -> APART[FORM=adverb] PLURAL[CASE=nom, NUM=pl, SEM=?successive] AND[FORM=particle] COMPATIBLE[CASE=nom, NUM=pl]
APART[FORM=adverb] -> 'pṛthak'
PLURAL[CASE=nom, NUM=pl, SEM=<successive>] -> 'te'
AND[FORM=particle] -> 'ca'
COMPATIBLE[CASE=nom, NUM=pl] -> 'avirodhinaḥ'
```

```nltk-dep
'prātimokṣa-ākhyaḥ' -> 'aṣṭadhā' | 'dravyataḥ' | 'tu' | 'caturvidhaḥ' | 'nāma-saṃcārāt' | 'avirodhinaḥ'
'nāma-saṃcārāt' -> 'liṅgataḥ'
'avirodhinaḥ' -> 'pṛthak' | 'te' | 'ca'
```

## 5. Translation

### Literal Translation
> *Prātimokṣa* restraint is eightfold by designation, but fourfold by
> distinct restraint-type. Because names transfer according to *liṅga*,
> those [successively undertaken restraints] are separate and also
> compatible.

### Bhāṣya-informed study translation

> Prātimokṣa restraint is eightfold by name, but fourfold by distinct
> restraint-type, since names transfer with *liṅga*. Those [successively
> undertaken restraints] arise separately and remain compatible.

## 6. Philosophical Translation

> Prātimokṣa restraint is eightfold by designation, but fourfold by distinct restraint-type. Because names transfer according to sex, those [successively undertaken restraints] are separate and also compatible.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `prātimokṣa-saṃvara` | *prātimokṣa* restraint | eight named disciplines, four distinct restraint-types |
| `nāmataḥ / dravyataḥ` | by name / by distinct restraint-type | two grounds of counting, not two competing inventories |
| `liṅga / vyañjana` | sex-characteristic / distinguishing mark | the Bhāṣya's ground for transfer of disciplinary names without transfer of restraint |
| `virati` | abstention | separately present within successively undertaken restraints |
| `nidāna-viśeṣa` | difference in causal grounds | explains why corresponding abstentions remain distinct |
| `pṛthak / avirodhin` | separate / compatible | distinct restraints can coexist |

## 8. Logical Determination

Eight designations → four restraint-types: the four parallel designations
share the natures of three of those types, while fasting-observance restraint
is the fourth. Transfer of a disciplinary name does not by itself alter the
restraint. Successively undertaken lay, novice, and monastic restraints
arise separately through different causal grounds and can coexist.

Leaving the monastic undertaking tests whether the earlier lay restraint was absorbed. The model represents the same person before and after that relinquishment.

```nltk-sem
counts : NameCount(discipline,eight) & KindCount(discipline,four)
reason : TransfersWith(name,mark)
status : Separate(successive) & Compatible(successive)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(NameCount(discipline,eight) & KindCount(discipline,four)) & (TransfersWith(name,mark)) & (Separate(successive) & Compatible(successive))

# THEORY lay_remains
# EXPECT lay_remains T
Holds(after,lay) & -Holds(after,monastic)

# THEORY same_counts
# EXPECT same_counts F
all x.(NameCount(discipline,x) -> KindCount(discipline,x))
```

```nltk-valuation
discipline => discipline_d
eight => eight_d
four => four_d
name => name_d
mark => mark_d
successive => successive_d
before => before_d
lay => lay_d
monastic => monastic_d
after => after_d
NameCount => {(discipline_d,eight_d)}
KindCount => {(discipline_d,four_d)}
TransfersWith => {(name_d,mark_d)}
Separate => {successive_d}
Compatible => {successive_d}
Holds => {(before_d,lay_d), (before_d,monastic_d), (after_d,lay_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains that some designations transfer when the sex-characteristic changes, without abandonment of an existing restraint or acquisition of a new one. Successively undertaken lay, novice, and monastic restraints arise separately from different causes but can coexist; undertaking a later one does not abandon an earlier one.

### Textual Notes

The Bhāṣya unit is introduced by `tatra punaḥ` at [205|18] and runs
through [206|21] in
`Vasubandhu/Sources/kosabhasya.txt`. The next question begins at [206|22]
and belongs to 4.15.

The Bhāṣya witness varies between `śramaṇera` and `śrāmaṇera`; it also
reads `vahutarāṇi`, `maddapramādapadebhyo`, and `dayor`. The continuous
Bhāṣya study normalizes these provisionally as `bahutarāṇi`,
`madapramādapadebhyo`, and `dvayor`. The compressed expression
`pañcadaśa viṃśativat dīnāraśateravacca` is retained without conjectural
reconstruction. The witness's `śikṣamāṇāsaṃvara`, `caturṇā`, and
`purvakasya` are also displayed with regularized endings or vowel length
in the Bhāṣya study. These readings remain open for collation.

### Interpretation

In the Interpretation, the verse distinguishes a change in designation
from a change in practical determination, and a distinct determination
from an opposed one. Its account of successively undertaken restraints
connects fuller discipline to a reorganization of the conditions for
action, not simply to an accumulating list of rules. This supports reading
restraint as a practical determination of Cetanā, while the Bhāṣya's
explicit grounds here are distinct causal bases and compatibility.

This verse analyzes *prātimokṣa* restraint only. It does not identify
instances of the third *avijñapti* class, “neither restraint nor
non-restraint,” named in 4.13.

## 10. OWL++ Seed
