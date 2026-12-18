# VAK 4.118 — Five Immeasurable Recipient Fields

## 1. Sanskrit (Devanāgarī)

```sanskrit
मातृपितृग्लानधार्मकथिकेभ्योऽन्त्यजन्मने ।
बोधिसत्त्वाय चामेया अनार्येभ्योऽपि दक्षिणा ॥ ४.११८ ॥
```

## 2. Sanskrit (IAST)

```iast
mātṛpitṛglānadhārmakathikebhyo 'ntyajanmane /
bodhisattvāya cāmeyā anāryebhyo 'pi dakṣiṇā // 4.118 //
```

The Bhāṣya confirms five recipient fields. `Antyajanmane bodhisattvāya`
denotes one recipient: a Bodhisattva in the final birth.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `mātṛ-pitṛ-glāna-dhārma-kathikebhyaḥ` | dative plural compound | to mother, father, a sick person, and a Dharma speaker |
| `antya-janmane` | dative singular compound | to one in the final birth |
| `bodhisattvāya` | dative singular masculine | to a Bodhisattva |
| `ca` | indeclinable conjunction | and |
| `ameyā` | nominative singular feminine adjective | immeasurable |
| `anāryebhyaḥ` | dative plural masculine | to non-noble persons |
| `api` | concessive particle | even |
| `dakṣiṇā` | nominative singular feminine | offering |

The feminine `ameyā` agrees with `dakṣiṇā`. The Bhāṣya explains the
immeasurability as pertaining to the offering's result, not to the
quantity of the thing given.

```text
# tokens: mātṛ-pitṛ-glāna-dhārma-kathikebhyaḥ antya-janmane bodhisattvāya ca ameyā anāryebhyaḥ api dakṣiṇā
```

## 4. Grammar

The plural dative gives four recipients. The two singular datives give one more,
since *antya-janmane* qualifies *bodhisattvāya*. *Api* extends the judgment to
ordinary persons in these roles.

```nltk-fcfg
% start S
# tokens: mātṛ-pitṛ-glāna-dhārma-kathikebhyaḥ antya-janmane bodhisattvāya ca ameyā anāryebhyaḥ api dakṣiṇā
S[SEM=<(?list & ?fifth & ?extension)>] -> LIST[SEM=?list] FIFTH[SEM=?fifth] EXTENSION[SEM=?extension]
LIST[SEM=<(ImmeasurableFor(?mother) & ImmeasurableFor(?father) & ImmeasurableFor(?sick) & ImmeasurableFor(?teacher))>] -> RECIPIENTS[CASE=dat, NUM=pl, SEM=?mother, SECOND=?father, THIRD=?sick, FOURTH=?teacher]
RECIPIENTS[CASE=dat, NUM=pl, SEM=<mother>, SECOND=<father>, THIRD=<sick>, FOURTH=<teacher>] -> 'mātṛ-pitṛ-glāna-dhārma-kathikebhyaḥ'
FIFTH[SEM=<(BirthOf(?bodhisattva,?final_birth) & ImmeasurableFor(?bodhisattva))>] -> QUALIFIER[CASE=dat, NUM=sg, SEM=?final_birth] PERSON[CASE=dat, NUM=sg, SEM=?bodhisattva] AND[FORM=particle]
QUALIFIER[CASE=dat, NUM=sg, SEM=<final_birth>] -> 'antya-janmane'
PERSON[CASE=dat, NUM=sg, SEM=<bodhisattva>] -> 'bodhisattvāya'
AND[FORM=particle] -> 'ca'
EXTENSION[SEM=<(IncludesCase(?offering,?ordinary))>] -> LIMITLESS[CASE=nom, NUM=sg] ORDINARY[CASE=dat, NUM=pl, SEM=?ordinary] EVEN[FORM=particle] OFFERING[CASE=nom, NUM=sg, SEM=?offering]
LIMITLESS[CASE=nom, NUM=sg] -> 'ameyā'
ORDINARY[CASE=dat, NUM=pl, SEM=<ordinary>] -> 'anāryebhyaḥ'
EVEN[FORM=particle] -> 'api'
OFFERING[CASE=nom, NUM=sg, SEM=<offering>] -> 'dakṣiṇā'
```

```nltk-dep
'bodhisattvāya' -> 'antya-janmane' | 'ca'
'mātṛ-pitṛ-glāna-dhārma-kathikebhyaḥ' -> 'bodhisattvāya' | 'ameyā'
'ameyā' -> 'anāryebhyaḥ' | 'api' | 'dakṣiṇā'
```

## 5. Translation

### Literal Translation
> An offering to one's mother, father, a sick person, a Dharma speaker, or
> a Bodhisattva in the final birth is immeasurable, even when these
> recipients are not noble persons.

### Bhāṣya-informed study translation

> An offering to one's mother, father, a sick person, a Dharma speaker, or a
> Bodhisattva in the final birth is immeasurable in result, even when these
> recipients are not noble persons.

## 6. Philosophical Translation

> An offering to one's mother, father, a sick person, a Dharma speaker, or a Bodhisattva in the final birth is immeasurable in result, even when these recipients are not noble persons.

## 7. Technical Vocabulary

- **`Dakṣiṇā`** — offering; here its result is characterized as
  immeasurable.
- **`Ameyā` / `aprameyā`** — immeasurable. The verse uses `ameyā`; the
  Bhāṣya describes the result with `aprameya`.
- **`Phala`** — result. The verse's immeasurability is qualified by
  `phalataḥ` in the Bhāṣya; retain this separately from the lead-in's
  `vipāka`.
- **`Vipāka`** — maturation. The Bhāṣya first cites a sūtra about
  immeasurable maturation from giving to one practicing for stream-entry
  and a still greater maturation from giving to a stream-enterer.
- **`Anārya` / `pṛthagjana`** — non-noble / ordinary person. The Bhāṣya
  says these fields can have immeasurable result even when their recipients
  are ordinary persons.
- **`Dhārmakathika`** — Dharma speaker, placed by the Bhāṣya in the
  benefactor category.
- **`Antyajanman` / `caramabhavika`** — final birth / one in the final
  existence; the Bhāṣya identifies this recipient as the Bodhisattva
  approaching Buddhahood.
- **`Prajñācakṣus`** — the “eye” of the discriminative comprehension, which the
  Dharma speaker gives to those blinded by ignorance.
- **`Anāsrava-dharmakāya`** — Dharma-body without influx. The Bhāṣya
  witness's verb governing this phrase is uncertain.
- **`Buddhakṛtya`** — Buddha-work, the Bhāṣya's summary of the Dharma
  speaker's activity.

## 8. Logical Determination

Where does the Dharma speaker belong among the four distinctions of IV.117? The
Bhāṣya answers by asking what the speaker gives the hearer. Its answer is the eye
of discriminative comprehension.

```nltk-sem
list : ImmeasurableFor(mother) & ImmeasurableFor(father) & ImmeasurableFor(sick) & ImmeasurableFor(teacher)
fifth : BirthOf(bodhisattva,final_birth) & ImmeasurableFor(bodhisattva)
extension : IncludesCase(offering,ordinary)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ImmeasurableFor(mother) & ImmeasurableFor(father) & ImmeasurableFor(sick) & ImmeasurableFor(teacher)) & (BirthOf(bodhisattva,final_birth) & ImmeasurableFor(bodhisattva)) & (IncludesCase(offering,ordinary))

# THEORY teacher_as_benefactor
# EXPECT teacher_as_benefactor T
Gives(teacher,discernment) & ClassifiedBy(teacher,beneficence)

# THEORY quality_alone
# EXPECT quality_alone F
ClassifiedBy(teacher,qualities) & -ClassifiedBy(teacher,beneficence)
```

```nltk-valuation
mother => mother_d
father => father_d
sick => sick_d
teacher => teacher_d
bodhisattva => bodhisattva_d
final_birth => final_birth_d
offering => offering_d
ordinary => ordinary_d
beneficence => beneficence_d
discernment => discernment_d
qualities => qualities_d
ImmeasurableFor => {mother_d, father_d, sick_d, teacher_d, bodhisattva_d}
BirthOf => {(bodhisattva_d,final_birth_d)}
IncludesCase => {(offering_d,ordinary_d)}
ClassifiedBy => {(teacher_d,beneficence_d)}
Gives => {(teacher_d,discernment_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya confirms five recipients, qualifies the
immeasurability as pertaining to the offering's result, and places the
Dharma speaker among benefactors. The speaker gives the eye of
discriminative comprehension to people blinded by ignorance, makes clear
what is even and uneven, and performs Buddha-work. The verb in the
intervening Dharma-body clause remains textually uncertain. The Organon's
**Science of Principles** is a further determination of *prajñā*.

VAK 4.117 distinguished recipient fields by destination, suffering,
beneficence, and qualities. VAK 4.118 applies that account to five cases.
The Dharma speaker is explicitly placed under beneficence, not merely
because of personal qualities, but because the speaker enables others to
see and act through instruction. The passage therefore treats a recipient
field as a relation with practical reach.

This is an analysis of roles within the offering-event, not an
identification of the recipient field with Mind. Bases gather content and
frames; they are not Mind itself. The verse does not name `cetanā`, so the
volitional dimension is not inserted into its translation.

The source spans `[270|26]–[271|07]`, including the sūtra comparison
preceding the kārikā. At `[271|04–05]`, the witness reads
`dikṣeptavyaḥ`; `nikṣeptavyaḥ` is a conjectural repair. At `[271|05–07]`,
it reads `ātinivartayitā`; `abhinirvartayitā` is also conjectural. The
translation marks the latter phrase's verb as uncertain rather than
presenting the correction as certain.

**Former Philosophical Translation.**
> The field of an offering is not measured by the recipient's noble status
> alone. The Bhāṣya identifies distinct grounds: prior relation to parents,
> present need in the sick, beneficent instruction from the Dharma speaker,
> and the Bodhisattva's final birth. The Dharma speaker's field extends
> through what the instruction enables in others; this is why the Bhāṣya
> places the speaker among benefactors.

## 10. OWL++ Seed

```text
Class: ImmeasurableOffering
Class: MotherField
Class: FatherField
Class: SickPersonField
Class: DharmaSpeakerField
Class: FinalBirthBodhisattvaField
Class: BenefactorField

Rule: FiveImmeasurableFields
  ImmeasurableOffering -> MotherField
  ImmeasurableOffering -> FatherField
  ImmeasurableOffering -> SickPersonField
  ImmeasurableOffering -> DharmaSpeakerField
  ImmeasurableOffering -> FinalBirthBodhisattvaField

Attribution: ImmeasurableResult
  source = Bhāṣya
```
