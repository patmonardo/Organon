# VAK_4.13 — Three Kinds of Avijñapti and Restraint

## 1. Sanskrit (Devanāgarī)

```sanskrit
अविज्ञप्तिस्त्रिधा ज्ञेया संवरासंवरेतरा ।
संवरः प्रातिमोक्षाख्यो ध्यानजोऽनास्रवस्तथा ॥ ४.१३ ॥
```

## 2. Sanskrit (IAST)

```text
avijñaptis tridhā jñeyā saṃvarāsaṃvaretarā /
saṃvaraḥ prātimokṣākhyo dhyānajo 'nāsravas tathā // 4.13 //
```

VAK 4.01–4.12 traced karma through volition, manifestation, causal
continuity, and ethical determination. VAK 4.13 turns to the practical
discipline of action. It first distinguishes three modes of
`avijñapti`; it then differentiates restraint into three forms.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| avijñaptiḥ | nominative feminine singular | non-disclosing continuity |
| tridhā | indeclinable adverb | in three ways |
| jñeyā | nominative feminine singular gerundive | to be understood or classified |
| saṃvara | compound member | restraint |
| asaṃvara | compound member | non-restraint |
| itarā | nominative feminine singular | the class other than either of the first two |
| prātimokṣa-ākhyaḥ | nominative masculine singular compound adjective | called prātimokṣa |
| dhyāna-jaḥ | nominative masculine singular compound adjective | born from meditation |
| anāsravaḥ | nominative masculine singular adjective | Pure; without influx |
| tathā | adverb | likewise; also |

The Bhāṣya resolves `saṃvarāsaṃvaretarā` as three classes: restraint,
non-restraint, and that which is neither. It identifies the third class
explicitly as neither `saṃvara` nor `asaṃvara`.

```text
# tokens: avijñaptiḥ tridhā jñeyā saṃvara-asaṃvara-itarā saṃvaraḥ prātimokṣa-ākhyaḥ dhyāna-jaḥ anāsravaḥ tathā
```

## 4. Grammar

The first pāda predicates `tridhā jñeyā` of `avijñaptiḥ`; the compound `saṃvarāsaṃvaretarā` completes that predicate. The second predicates three coordinated descriptions—`prātimokṣākhyaḥ`, `dhyānajaḥ`, and `anāsravaḥ`—of `saṃvaraḥ`.

The subject of the second classification is one member of the first. Each compound opens one level of the division. Only *saṃvara* is carried down to the second level.

```nltk-fcfg
% start S
# tokens: avijñaptiḥ tridhā jñeyā saṃvara-asaṃvara-itarā saṃvaraḥ prātimokṣa-ākhyaḥ dhyāna-jaḥ anāsravaḥ tathā
S[SEM=<(?division & ?subdivision)>] -> DIVISION[SEM=?division] SUBDIVISION[SEM=?subdivision]
DIVISION[SEM=<(Branch(?continuity,?restraint) & Branch(?continuity,?nonrestraint) & Branch(?continuity,?neither))>] -> WHOLE[CASE=nom, NUM=sg, SEM=?continuity] THREE[FORM=adverb] KNOWN[CASE=nom, NUM=sg] GROUP[CASE=nom, NUM=sg, SEM=?restraint, SECOND=?nonrestraint, THIRD=?neither]
WHOLE[CASE=nom, NUM=sg, SEM=<continuity>] -> 'avijñaptiḥ'
THREE[FORM=adverb] -> 'tridhā'
KNOWN[CASE=nom, NUM=sg] -> 'jñeyā'
GROUP[CASE=nom, NUM=sg, SEM=<restraint>, SECOND=<nonrestraint>, THIRD=<neither>] -> 'saṃvara-asaṃvara-itarā'
SUBDIVISION[SEM=<(Branch(?restraint,?discipline) & Branch(?restraint,?meditative) & Branch(?restraint,?pure))>] -> PARENT[CASE=nom, NUM=sg, SEM=?restraint] DISCIPLINE[CASE=nom, NUM=sg, SEM=?discipline] MEDITATIVE[CASE=nom, NUM=sg, SEM=?meditative] PURE[CASE=nom, NUM=sg, SEM=?pure] ALSO[FORM=particle]
PARENT[CASE=nom, NUM=sg, SEM=<restraint>] -> 'saṃvaraḥ'
DISCIPLINE[CASE=nom, NUM=sg, SEM=<discipline>] -> 'prātimokṣa-ākhyaḥ'
MEDITATIVE[CASE=nom, NUM=sg, SEM=<meditative>] -> 'dhyāna-jaḥ'
PURE[CASE=nom, NUM=sg, SEM=<pure>] -> 'anāsravaḥ'
ALSO[FORM=particle] -> 'tathā'
```

```nltk-dep
'jñeyā' -> 'avijñaptiḥ' | 'tridhā' | 'saṃvara-asaṃvara-itarā' | 'saṃvaraḥ'
'saṃvaraḥ' -> 'prātimokṣa-ākhyaḥ' | 'dhyāna-jaḥ' | 'anāsravaḥ' | 'tathā'
```

## 5. Translation

### Literal Translation
> Non-disclosing continuity is to be understood as threefold: restraint,
> non-restraint, and that which is neither. Restraint is called
> *prātimokṣa*, meditation-born, or Pure.

### Bhāṣya-informed study translation

> Non-disclosing continuity is threefold: restraint, non-restraint, and neither.
> Restraint is of three kinds: called *prātimokṣa*, meditation-born, and Pure.

## 6. Philosophical Translation

> Non-disclosing continuity is to be understood as threefold: restraint, non-restraint, and that which is neither. Restraint is called prātimokṣa, meditation-born, or Pure.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `avijñapti` | non-disclosing continuity | classified as restraint, non-restraint, or neither |
| `saṃvara` | restraint | checking and stopping the spread of misconduct |
| `asaṃvara` | non-restraint | one class contrasted with restraint |
| `itarā` | neither | neither restraint nor non-restraint |
| `dauḥśīlya` | misconduct | the spread of which restraint checks |
| `prātimokṣa-saṃvara` | prātimokṣa restraint | identified by the Bhāṣya with Desire Realm discipline |
| `dhyāna-saṃvara` | meditation-born restraint | identified with Form Realm discipline |
| `anāsrava-saṃvara` | Pure restraint | identified with Pure discipline |
| `śīla` | discipline | the Bhāṣya's term for the three corresponding forms |

## 8. Logical Determination

Non-disclosing continuity is divided into restraint, non-restraint, and
neither. Only the first of these is then divided again: prātimokṣa,
meditation-born, and Pure restraint. The Bhāṣya defines restraint by its
operative check on the spread of misconduct and assigns the three forms
to Desire Realm, Form Realm, and Pure discipline, respectively.

Branch records immediate membership. The two classifications can be joined through restraint. The middle class in the first division has no place among the three restraints.

```nltk-sem
division : Branch(continuity,restraint) & Branch(continuity,nonrestraint) & Branch(continuity,neither)
subdivision : Branch(restraint,discipline) & Branch(restraint,meditative) & Branch(restraint,pure)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Branch(continuity,restraint) & Branch(continuity,nonrestraint) & Branch(continuity,neither)) & (Branch(restraint,discipline) & Branch(restraint,meditative) & Branch(restraint,pure))

# THEORY through_restraint
# EXPECT through_restraint T
exists x.(Branch(continuity,x) & Branch(x,pure))

# THEORY flatten
# EXPECT flatten F
Branch(continuity,restraint) & Branch(continuity,pure)
```

```nltk-valuation
continuity => continuity_d
restraint => restraint_d
nonrestraint => nonrestraint_d
neither => neither_d
discipline => discipline_d
meditative => meditative_d
pure => pure_d
Branch => {(continuity_d,restraint_d), (continuity_d,nonrestraint_d), (continuity_d,neither_d), (restraint_d,discipline_d), (restraint_d,meditative_d), (restraint_d,pure_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya identifies the three forms as *prātimokṣa*, meditation-born, and Pure restraint, associating them respectively with Desire Realm discipline, Form Realm discipline, and Pure discipline. It also glosses restraint as checking and stopping the spread of misconduct; these explanations are not stated in the kārikā.

### Textual Notes

The Bhāṣya unit runs from [205|12] through [205|18] in
`Vasubandhu/Sources/kosabhasya.txt`. The next verse, beginning at [205|19],
opens the eightfold division of *prātimokṣa* restraint; it is not included
here.

The witness reads `tābhyāṃ cetaro`; the division `tābhyāṃ ca itaraḥ` is
editorial. The following `naiva saṃvaro nāsaṃvaraḥ` secures the sense
“neither.” The exact force of `ihatyānām` in the commentary's
realm-identification remains provisional.

### Interpretation

The verse gives non-disclosing continuity an expressly practical
classification: restraint, non-restraint, or neither. It then differentiates
restraint by its mode. This marks a shift from the analysis of how action is
initiated and carried through to how conduct is governed over time.

In the Interpretation, *prātimokṣa* can be approached as a **systems vow**:
a practical commitment that gives Cetanā a stable discipline. The Bhāṣya
supports the functional core of this reading by defining restraint as
checking the spread of misconduct. The fuller claim that Avidyā:Asmitā
dies only through this practical realization belongs to Yogavidyā's
systematic interpretation, not to the lexical content of this verse.

This is the Karma plane's objective turn toward disciplined action. It
begins to show how the Faculty's governing force becomes a determinate
practical orientation, while the particular vow and its further
classifications remain for the coming verses.

## 10. OWL++ Seed
