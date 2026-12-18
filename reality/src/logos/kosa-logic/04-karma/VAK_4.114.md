# VAK 4.114 — Benefit and the Distinction of Giving

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्वपरार्थोभयार्थाय नोभयार्थाय दीयते ।
तद्विशेषः पुनर्दातृवस्तुक्षेत्रविशेषतः ॥ ४.११४ ॥
```

## 2. Sanskrit (IAST)

```iast
svaparārthobhayārthāya nobhayārthāya dīyate /
tadviśeṣaḥ punar dātṛvastukṣetraviśeṣataḥ // 4.114 //
```

The first half classifies giving by whose benefit it serves. The second
names three further determinants of its distinction: the giver, the thing
given, and the recipient field.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sva-arthāya` | dative singular compound | for one's own benefit |
| `para-arthāya` | dative singular compound | for another's benefit |
| `ubhaya-arthāya` | dative singular compound | for the benefit of both |
| `na-ubhaya-arthāya` | dative singular compound with negation | for the benefit of neither |
| `dīyate` | third-person singular present passive of `√dā` | is given |
| `tat-viśeṣaḥ` | nominative masculine singular compound | the further distinction of that giving |
| `punaḥ` | indeclinable adverb | further, in turn |
| `dātṛ-viśeṣataḥ` | ablatival adverb | owing to the distinction of the giver |
| `vastu-viśeṣataḥ` | ablatival adverb | owing to the distinction of the thing given |
| `kṣetra-viśeṣataḥ` | ablatival adverb | owing to the distinction of the recipient field |

The Bhāṣya explains the four benefit-relations through actual help to
recipients and the giver's capacity for future maturation, not simply
through the giver's declared intention.

```text
# tokens: sva-para-artha-ubhaya-arthāya na ubhaya-arthāya dīyate tat-viśeṣaḥ punaḥ dātṛ-vastu-kṣetra-viśeṣataḥ
```

## 4. Grammar

Expand the datives of benefit into four alternatives. Then change the question.
The ending *-taḥ* gives the grounds on which gifts differ. The next three verses
take those grounds in order.

```nltk-fcfg
% start S
# tokens: sva-para-artha-ubhaya-arthāya na ubhaya-arthāya dīyate tat-viśeṣaḥ punaḥ dātṛ-vastu-kṣetra-viśeṣataḥ
S[SEM=<(?benefit & ?grounds)>] -> BENEFIT[SEM=?benefit, GIVING=?ref_giving] GROUNDS[SEM=?grounds, GIVING=?ref_giving]
BENEFIT[SEM=<(CaseOf(?giving,?donor) & CaseOf(?giving,?other) & CaseOf(?giving,?both) & CaseOf(?giving,?neither))>, GIVING=?giving] -> FOR[CASE=dat, NUM=sg, SEM=?donor, SECOND=?other, THIRD=?both] NEG[FORM=particle] LAST[CASE=dat, NUM=sg, SEM=?neither] PASSIVE[FORM=passive, SEM=?giving]
FOR[CASE=dat, NUM=sg, SEM=<donor>, SECOND=<other>, THIRD=<both>] -> 'sva-para-artha-ubhaya-arthāya'
NEG[FORM=particle] -> 'na'
LAST[CASE=dat, NUM=sg, SEM=<neither>] -> 'ubhaya-arthāya'
PASSIVE[FORM=passive, SEM=<giving>] -> 'dīyate'
GROUNDS[SEM=<(VariesWith(?giving,?giver) & VariesWith(?giving,?object) & VariesWith(?giving,?field))>, GIVING=?giving] -> DISTINCTION[CASE=nom, NUM=sg, SEM=?giving] AGAIN[FORM=adverb] CRITERIA[FORM=adverb, SEM=?giver, SECOND=?object, THIRD=?field]
DISTINCTION[CASE=nom, NUM=sg, SEM=<giving>] -> 'tat-viśeṣaḥ'
AGAIN[FORM=adverb] -> 'punaḥ'
CRITERIA[FORM=adverb, SEM=<giver>, SECOND=<object>, THIRD=<field>] -> 'dātṛ-vastu-kṣetra-viśeṣataḥ'
```

```nltk-dep
'dīyate' -> 'sva-para-artha-ubhaya-arthāya' | 'na' | 'ubhaya-arthāya' | 'tat-viśeṣaḥ'
'tat-viśeṣaḥ' -> 'punaḥ' | 'dātṛ-vastu-kṣetra-viśeṣataḥ'
```

## 5. Translation

### Literal Translation
> Giving is for one's own benefit, another's benefit, both, or neither.
> Its further distinction depends on the distinction of the giver, the
> thing given, and the recipient field.

### Bhāṣya-informed study translation

> Giving is for one's own benefit, another's benefit, both, or neither. Its further
> distinction depends on the distinction of the giver, the thing given, and the
> recipient field.

## 6. Philosophical Translation

> Giving is for one's own benefit, another's benefit, both, or neither. Its further distinction depends on the distinction of the giver, the thing given, and the recipient field.

## 7. Technical Vocabulary

- **`Svārtha`** — benefit to the giver. In the Bhāṣya's first case, the
  donor can still receive future maturation from a gift to a caitya.
- **`Parārtha`** — benefit to another. The dispassionate noble assists
  living beings but has passed beyond the relevant future maturation ground.
- **`Ubhayārtha`** — benefit to both donor and recipients.
- **`Nobhayārtha`** — benefit to neither in the two relations being
  classified. The Bhāṣya's example remains grounded in reverence and
  gratitude.
- **`Dṛṣṭadharmavedanīya`** — a result to be experienced in this life;
  the Bhāṣya sets it aside in two cases concerning a dispassionate noble.
- **`Vipākabhūmi`** — maturation ground. Its being passed beyond explains
  why a donor does not receive future maturation in the stated cases.
- **`Caitya`** — a shrine or stūpa, contrasted here with living recipients
  who can be materially assisted.
- **`Gaurava` and `kṛtajñatā`** — reverence and gratitude, the positive
  grounds named for the final case. The witness wording is difficult.
- **`Dātṛ-viśeṣa`** — distinction of the giver.
- **`Vastu-viśeṣa`** — distinction of the thing given; `vastu` is rendered
  here as the thing, not as the project's technical **Object**.
- **`Kṣetra-viśeṣa`** — distinction of the recipient field.

## 8. Logical Determination

Ask separately whether the donor has a future maturation and whether anyone
receives assistance. Set aside results in this life as the Bhāṣya does for the
noble giver free of passion. The fourth case is still an act of gratitude.

```nltk-sem
benefit : CaseOf(giving,donor) & CaseOf(giving,other) & CaseOf(giving,both) & CaseOf(giving,neither)
grounds : VariesWith(giving,giver) & VariesWith(giving,object) & VariesWith(giving,field)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CaseOf(giving,donor) & CaseOf(giving,other) & CaseOf(giving,both) & CaseOf(giving,neither)) & (VariesWith(giving,giver) & VariesWith(giving,object) & VariesWith(giving,field))

# THEORY one_side
# EXPECT one_side T
DonorFruit(shrine) & -Helps(shrine) & Helps(aid) & -DonorFruit(aid)

# THEORY both_sides
# EXPECT both_sides T
DonorFruit(shared) & Helps(shared)

# THEORY neither_side
# EXPECT neither_side T
Gift(gratitude) & -Helps(gratitude) & -DonorFruit(gratitude)

# THEORY exhausted_by_benefit
# EXPECT exhausted_by_benefit F
all x.(Gift(x) -> (DonorFruit(x) | Helps(x)))
```

```nltk-valuation
giving => giving_d
donor => donor_d
other => other_d
both => both_d
neither => neither_d
giver => giver_d
object => object_d
field => field_d
shrine => shrine_d
aid => aid_d
shared => shared_d
gratitude => gratitude_d
CaseOf => {(giving_d,donor_d), (giving_d,other_d), (giving_d,both_d), (giving_d,neither_d)}
VariesWith => {(giving_d,giver_d), (giving_d,object_d), (giving_d,field_d)}
Gift => {shrine_d, aid_d, shared_d, gratitude_d}
DonorFruit => {shrine_d, shared_d}
Helps => {aid_d, shared_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya supplies four cases and twice sets aside
results experienced in this life. A gift to a caitya benefits a donor who
can still receive future maturation, while the caitya receives no assistance.
A dispassionate noble's gift to living beings assists them, but the donor
has passed beyond that maturation ground. Giving to living beings benefits
both when the donor remains eligible for maturation. A dispassionate noble's
gift to a caitya benefits neither in these two specified senses; the Bhāṣya
says it is given from reverence and gratitude.

The four categories concern relations within the giving-event, not an
undivided Mind. Read with 4.113, the project treats the Skandhas/Bases as
gathered **content and frames** of the event, not Mind itself. Here the
Bhāṣya distinguishes the giver, the thing given, and the recipient field;
these are differentiated roles and frames through which actual benefit
and maturation are assessed, not synonyms for Mind or for one another.

“Neither” is the revealing edge-case. The dispassionate noble's offering
to a caitya does not assist a living recipient or produce future maturation
for the donor, apart from the stated present-life exception. Yet reverence
and gratitude remain a positive ground. The second half then shifts from
benefit to the giver, thing, and field that distinguish the giving. The
source unit is `[268|21]–[269|06]`, with `tat khalv etad dānam` at
`[268|20]` as a lead-in; the next analysis begins at `[269|07]`.

**Former Philosophical Translation.**
> A giving-event can be evaluated by two distinct relations: who actually
> benefits, and what makes the gift distinct in its causal significance.
> Assistance to a recipient and future maturation for the giver can separate:
> one may occur without the other, or neither may occur in the ordinary
> sense while reverence and gratitude still ground the act. The giver, the
> thing given, and the recipient field further determine the gift's
> particularity.

## 10. OWL++ Seed

```text
Class: GivingEvent
Class: DonorBenefit
Class: RecipientBenefit
Class: FutureMaturation
Class: PresentLifeResult
Class: Reverence
Class: Gratitude
Class: Giver
Class: ThingGiven
Class: RecipientField

Rule: BenefitClassification
  donorBenefit = FutureMaturation
  recipientBenefit = ActualAssistance
  cases = DonorOnly + RecipientOnly + Both + Neither

Constraint: NeitherBenefit != Unwholesome

Rule: GivingDistinction
  dependsOn = Giver + ThingGiven + RecipientField

Attribution: PresentLifeResult
  status = ExcludedInSpecifiedCases
```
