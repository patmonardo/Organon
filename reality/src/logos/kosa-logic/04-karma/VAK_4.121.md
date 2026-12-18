# VAK 4.121 — Relinquishment, Reception, and the Gift-Seed

## 1. Sanskrit (Devanāgarī)

```sanskrit
चैत्ये त्यागान्वयं पुण्यं मैत्र्यादिवदगृह्णति ।
कुक्षेत्रेऽपीष्टफलता फलबीजाविपर्ययात् ॥ ४.१२१ ॥
```

## 2. Sanskrit (IAST)

```iast
caitye tyāgānvayaṃ puṇyaṃ maitryādivad agṛhṇati /
kukṣetre 'pīṣṭaphalatā phalabījāviparyayāt // 4.121 //
```

The form `agṛhṇati` is difficult in the verse. The Bhāṣya reads the
comparison as merit arising as with loving-kindness even without a
recipient who accepts or uses the gift.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `caitye` | locative singular neuter | at or with respect to a shrine |
| `tyāgānvayam` | nominative singular neuter compound adjective | connected with relinquishment |
| `puṇyam` | nominative singular neuter | merit |
| `maitryādivat` | comparative indeclinable | as with loving-kindness and the related practices |
| `agṛhṇati` | transmitted form; syntax is difficult | the Bhāṣya's context supplies absence of a recipient |
| `kukṣetre` | locative singular neuter compound | in a deficient field |
| `api` | concessive particle | even |
| `iṣṭaphalatā` | nominative singular feminine abstract compound | having a desirable result |
| `phalabījāviparyayāt` | ablatival compound | because fruit does not invert the seed |

The Bhāṣya distinguishes merit connected with relinquishment from merit
connected with the recipient's use of what is given.

```text
# tokens: caitye tyāga-anvayam puṇyam maitrī-ādi-vat agṛhṇati ku-kṣetre api iṣṭa-phalatā phala-bīja-aviparyayāt
```

## 4. Grammar

*Caitye* sets the first scene. *Tyāgānvayam* qualifies the merit at issue. Read
the difficult *agṛhṇati* through the Bhāṣya’s question about an absent recipient.
The second locative introduces another case and the final ablative gives its
reason.

```nltk-fcfg
% start S
# tokens: caitye tyāga-anvayam puṇyam maitrī-ādi-vat agṛhṇati ku-kṣetre api iṣṭa-phalatā phala-bīja-aviparyayāt
S[SEM=<(?shrine & ?field)>] -> SHRINE[SEM=?shrine] FIELD[SEM=?field]
SHRINE[SEM=<(MeritFrom(?shrine,?relinquishment) & ComparedWith(?shrine,?kindness) & -Recipient(?shrine))>] -> PLACE[CASE=loc, NUM=sg, SEM=?shrine] GROUND[CASE=nom, NUM=sg, SEM=?relinquishment] MERIT[CASE=nom, NUM=sg] ANALOGY[FORM=comparison, SEM=?kindness] RECEIPT[FORM=transmitted]
PLACE[CASE=loc, NUM=sg, SEM=<shrine>] -> 'caitye'
GROUND[CASE=nom, NUM=sg, SEM=<relinquishment>] -> 'tyāga-anvayam'
MERIT[CASE=nom, NUM=sg] -> 'puṇyam'
ANALOGY[FORM=comparison, SEM=<kindness>] -> 'maitrī-ādi-vat'
RECEIPT[FORM=transmitted] -> 'agṛhṇati'
FIELD[SEM=<(PossibleFruit(?poor_field,?desirable) & PreservesKind(?poor_field,?seed))>] -> DEFICIENT[CASE=loc, NUM=sg, SEM=?poor_field] EVEN[FORM=particle] RESULT[CASE=nom, NUM=sg, SEM=?desirable] REASON[CASE=abl, NUM=sg, SEM=?seed]
DEFICIENT[CASE=loc, NUM=sg, SEM=<poor_field>] -> 'ku-kṣetre'
EVEN[FORM=particle] -> 'api'
RESULT[CASE=nom, NUM=sg, SEM=<desirable>] -> 'iṣṭa-phalatā'
REASON[CASE=abl, NUM=sg, SEM=<seed>] -> 'phala-bīja-aviparyayāt'
```

```nltk-dep
'puṇyam' -> 'caitye' | 'tyāga-anvayam' | 'maitrī-ādi-vat' | 'agṛhṇati' | 'iṣṭa-phalatā'
'iṣṭa-phalatā' -> 'ku-kṣetre' | 'api' | 'phala-bīja-aviparyayāt'
```

## 5. Translation

### Literal Translation
> At a shrine, merit connected with relinquishment arises as with
> loving-kindness, even without a recipient. Even in a deficient field,
> there is desirable fruit because fruit does not invert the seed.

### Bhāṣya-informed study translation

> At a shrine, merit connected with relinquishment arises as with loving-kindness,
> even without a recipient. Even in a deficient field, there is desirable fruit
> because fruit does not invert the seed.

## 6. Philosophical Translation

> At a shrine, merit connected with relinquishment arises as with loving-kindness, even without a recipient. Even in a deficient field, there is desirable fruit because fruit does not invert the seed.

## 7. Technical Vocabulary

- **`Caitya`** — shrine or sacred monument; here the object of an offering
  without a living recipient who uses it.
- **`Tyāga`** — relinquishment.
- **`Tyāgānvaya-puṇya`** — merit connected with relinquishment itself.
- **`Paribhogānvaya-puṇya`** — merit arising through the recipient's use
  of the thing given.
- **`Maitryādi`** — loving-kindness and related practices. The Bhāṣya
  invokes the immeasurables and cultivation of right view as practices
  that can yield merit without a recipient's acceptance.
- **`Svacittaprabhava`** — arising from one's own Consciousness; the Bhāṣya's
  explanation of merit in those practices.
- **`Bhakti`** — devotion. When it gives rise to bodily and verbal
  offering or honor, it is more intense than devotion alone.
- **`Parahitādhyāśaya`** — resolve directed toward another's welfare,
  which the Bhāṣya identifies as the orientation of the wholesome
  giving-seed.
- **`Phalabījāviparyaya`** — non-inversion of fruit and seed.
- **`Iṣṭaphala`** — desirable fruit; in this passage, it may be reduced
  or absent because of a defective field, but does not become undesirable.

## 8. Logical Determination

Compare merit from relinquishing a gift with merit from its use. Then separate the
kind of fruit from its quantity. The Bhāṣya allows the seed to yield little or
nothing in a deficient field.

```nltk-sem
shrine : MeritFrom(shrine,relinquishment) & ComparedWith(shrine,kindness) & -Recipient(shrine)
field : PossibleFruit(poor_field,desirable) & PreservesKind(poor_field,seed)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MeritFrom(shrine,relinquishment) & ComparedWith(shrine,kindness) & -Recipient(shrine)) & (PossibleFruit(poor_field,desirable) & PreservesKind(poor_field,seed))

# THEORY no_user
# EXPECT no_user T
MeritFrom(shrine,relinquishment) & -MeritFrom(shrine,use)

# THEORY kind
# EXPECT kind T
all x.((Deficient(x) & BearsFruit(x)) -> Desirable(x))

# THEORY guaranteed_yield
# EXPECT guaranteed_yield F
all x.(Deficient(x) -> BearsFruit(x))
```

```nltk-valuation
shrine => shrine_d
relinquishment => relinquishment_d
kindness => kindness_d
used_gift => used_gift_d
use => use_d
poor_field => poor_field_d
desirable => desirable_d
seed => seed_d
scant => scant_d
barren => barren_d
MeritFrom => {(shrine_d,relinquishment_d), (used_gift_d,use_d)}
ComparedWith => {(shrine_d,kindness_d)}
Recipient => {used_gift_d}
PossibleFruit => {(poor_field_d,desirable_d)}
PreservesKind => {(poor_field_d,seed_d)}
Deficient => {scant_d, barren_d}
BearsFruit => {scant_d}
Desirable => {scant_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya distinguishes merit from relinquishment
itself and merit from the recipient's use of what is given. A shrine
offering has the former. Loving-kindness and cultivation of right view
show how merit may also arise from one's own Consciousness. Bodily and
verbal acts of giving or honor express a more intense devotion than
devotion alone. A giving-seed moved by resolve for another's welfare
retains its desirable direction in a deficient field, although the
field's defect can reduce or prevent its fruit.

Read with 4.119–4.120, this passage does not make merit a matter of
intention alone or of recipient-benefit alone. The Bhāṣya distinguishes
relinquishment, mental cultivation, enacted devotion, recipient use, and
field-condition. Its hostile-intention comparison makes enactment
significant in both directions: an intention expressed through bodily or
verbal action has more force than intention alone.

The account of merit arising from `svacitta` is a claim about the causal
role of one's own Consciousness, not an identification of the whole action
with Consciousness. The passage distinguishes the gift, the giver's
orientation, the recipient's use, and the field; Bases gather content and
frames, not Mind itself.

The source span is `[272|04]–[273|01]`. The witness has `tyāgānvyaṃ`
at `[272|08]`, normalized as `tyāgānvayaṃ`, and `caityai 'pi` at
`[272|11]`, regularized as `caitye 'pi`. Its `dānakriyāvīja` at
`[272|19–20]` is normalized as `dānakriyābījam`. The interpretation of
`agṛhṇati` follows the Bhāṣya's no-recipient explanation. The giving-based
merit discussion closes at `[273|01]`.

**Former Philosophical Translation.**
> Benefit to a recipient is not the only source of merit. Relinquishment
> has its own causal force, and mental cultivation can generate merit even
> without a recipient's acceptance. But the bodily or verbal enactment of
> devotion is not redundant: the Bhāṣya treats it as a stronger expression
> of the underlying devotion. The field then conditions the result without
> turning the gift-seed's desirable direction into an undesirable one; it
> can diminish that result or leave it unrealized.

## 10. OWL++ Seed

```text
Class: RelinquishmentConnectedMerit
Class: UseConnectedMerit
Class: ShrineOffering
Class: GivingSeed
Class: DeficientField
Class: DesirableFruit
Class: ReducedFruit
Class: NoFruit

Rule: ShrineOfferingMerit
  ShrineOffering -> RelinquishmentConnectedMerit
  ShrineOffering -> not UseConnectedMerit

Rule: SeedAndField
  GivingSeed + DeficientField
    -> DesirableFruit | ReducedFruit | NoFruit

Attribution: SeedFieldRelation
  source = Bhāṣya
```
