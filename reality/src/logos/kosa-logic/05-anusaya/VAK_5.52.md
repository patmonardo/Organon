# VAK_5.52 — Abandonment, Independence, and Ethical Value

## 1. Sanskrit (Devanāgarī)

```sanskrit
तदन्ये भावनाहेयाः स्वतन्त्राश्च तथा मलाः ।
कामेऽशुभाः त्रयो द्विधा परेणाव्याकृतास्ततः ॥ ५.५२ ॥
```

## 2. Sanskrit (IAST)

```text
tad-anye bhāvanā-heyāḥ svatantrāś ca tathā malāḥ |
kāme 'śubhāḥ trayo dvidhā pareṇāvyākṛtās tataḥ || 5.52 ||
```

VAK 5.52 completes the abandonment classification of the ten
paryavasthānas, extends the same status to the six stains, and then determines
the ethical value of the upakleśas according to domain.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tat-anye` | nominative plural masculine | the others apart from those [five of VAK 5.51] |
| `bhāvanā-heyāḥ` | nominative plural masculine compound | to be abandoned through cultivation |
| `sva-tantrāḥ` | nominative plural masculine | independent in the stated classificatory sense |
| `ca tathā malāḥ` | coordinated nominative plural | and the stains likewise |
| `kāme` | locative singular | in the Desire Realm |
| `aśubhāḥ` | nominative plural masculine | unwholesome |
| `trayaḥ` | nominative plural masculine | three |
| `dvidhā` | indeclinable adverb | twofold, here in ethical value |
| `pareṇa` | instrumental singular used adverbially | beyond it, above the Desire Realm |
| `avyākṛtāḥ` | nominative plural masculine | ethically indeterminate |
| `tataḥ` | ablatival adverb | from there, therefore or beyond that point |

`Dvidhā` no longer refers to the two abandonment modes of VAK 5.51. The
Bhāṣya identifies a new axis: torpor, excitation, and sleepiness may each be
unwholesome or indeterminate within the Desire Realm.

```text
# tokens: tat-anye bhāvanā-heyāḥ sva-tantrāḥ ca tathā malāḥ kāme aśubhāḥ trayaḥ dvidhā pareṇa avyākṛtāḥ tataḥ
```

## 4. Grammar

**How far does *tathā* reach?** Resolve *tad-anye* as *tat + anye*, the
others left after 5.51. They have two predicates, *bhāvanā-heyāḥ* and
*svatantrāḥ*. Supply both with *malāḥ*, the stains.

The locative *kāme* opens a new question. *Trayaḥ* selects three exceptions
within this Realm. *Dvidhā* now divides ethical values. Read *pareṇa …
tataḥ* together, “beyond that,” to find where the final predicate applies.

```nltk-fcfg
% start S
# tokens: tat-anye bhāvanā-heyāḥ sva-tantrāḥ ca tathā malāḥ kāme aśubhāḥ trayaḥ dvidhā pareṇa avyākṛtāḥ tataḥ
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> REST[SEM=?s0] LIKEWISE[SEM=?s1] DESIRE[SEM=?s2] HIGHER[SEM=?s3]
REST[SEM=<(CultivationOnly(?remaining) & Independent(?remaining))>] -> OTHER[CASE=nom,NUM=pl,SEM=?remaining] ABANDONABLE[CASE=nom,NUM=pl] INDEPENDENT[CASE=nom,NUM=pl] AND
LIKEWISE[SEM=<(CultivationOnly(?stains) & Independent(?stains))>] -> LEXLIKEWISE STAINS[CASE=nom,NUM=pl,SEM=?stains]
DESIRE[SEM=<(NormallyUnwholesome(?desire) & TwoValues(?three,?desire))>] -> INREALM[CASE=loc,NUM=sg,SEM=?desire] UNWHOLESOME[CASE=nom,NUM=pl] THREE[CASE=nom,NUM=pl,SEM=?three] TWOFOLD
HIGHER[SEM=<IndeterminateWherePresent(higher)>] -> ABOVE INDETERMINATE[CASE=nom,NUM=pl] THAT
OTHER[CASE=nom,NUM=pl,SEM=<remaining>] -> 'tat-anye'
ABANDONABLE[CASE=nom,NUM=pl] -> 'bhāvanā-heyāḥ'
INDEPENDENT[CASE=nom,NUM=pl] -> 'sva-tantrāḥ'
AND -> 'ca'
LEXLIKEWISE -> 'tathā'
STAINS[CASE=nom,NUM=pl,SEM=<stains>] -> 'malāḥ'
INREALM[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
UNWHOLESOME[CASE=nom,NUM=pl] -> 'aśubhāḥ'
THREE[CASE=nom,NUM=pl,SEM=<three>] -> 'trayaḥ'
TWOFOLD -> 'dvidhā'
ABOVE -> 'pareṇa'
INDETERMINATE[CASE=nom,NUM=pl] -> 'avyākṛtāḥ'
THAT -> 'tataḥ'
```

```nltk-dep
'bhāvanā-heyāḥ' -> 'malāḥ' | 'aśubhāḥ' | 'avyākṛtāḥ' | 'tat-anye' | 'sva-tantrāḥ' | 'ca'
'malāḥ' -> 'tathā'
'aśubhāḥ' -> 'kāme' | 'trayaḥ' | 'dvidhā'
'avyākṛtāḥ' -> 'pareṇa' | 'tataḥ'
```

## 5. Translation

### Literal Translation

> The others are to be abandoned through Cultivation and are independent. So
> too the stains. In desire they are unwholesome, three in two ways. Beyond
> it they are indeterminate.

### Bhāṣya-informed study translation

> The other five envelopments are independent and abandoned through
> Cultivation alone. So are the six stains. In the Desire Realm these
> secondary afflictions are unwholesome, though torpor, excitation and
> sleepiness can also be indeterminate. Above it, those that occur are
> indeterminate.

## 6. Philosophical Translation

> The same afflictive factor is intersected by several irreducible judgments.
> One judgment concerns how it is abandoned; another whether it has independent
> standing; another the ethical value it bears in a specified domain. These
> relations do not coincide. A factor can be cultivation-abandoned and
> independently classified while its ethical value still changes with its
> domain and mode of occurrence. Even the repeated word “twofold” changes its
> determination: in VAK 5.51 it named two Path-operations; here it names two
> ethical values. Meaning therefore follows the active classificatory relation,
> not the isolated lexical form.

The Bhāṣya supplies the doctrinal matrices; their representation as intersecting
axes is an analytical reconstruction.

## 7. Technical Vocabulary

**`Tad-anye` — the remaining five**

The Bhāṣya identifies them exactly:

```text
īrṣyā       envy
mātsarya    avarice
kaukṛtya    remorse
krodha      anger
mrakṣa      concealment
```

All five are exclusively cultivation-abandoned and are called independent.

**`Bhāvanā-heya` — to be abandoned through cultivation**

The sole abandonment mode of the remaining five paryavasthānas and all six
kleśa-malas. The Bhāṣya does not define this here through a general modern
theory of habit.

**`Svatantra` — independent**

The Bhāṣya grounds independence in `adhimātra-saṃprayogitva`, an
intense or strong mode of association. How does this very association
give the factor the independence at issue in the classification?

**`Adhimātra-saṃprayogitva` — intense mode of association**

The explicit reason given for the independent status of the five. Its finer
doctrinal nuance remains provisional, but its relational role must be retained.

**The six stains under Path-status**

```text
māyā | śāṭhya | mada | pradāśa | upanāha | vihiṃsā
    → bhāvanā-heya
    → svatantra
```

`Tathā` gives them both predicates, not merely the first.

**`Akuśala` / `aśubha` — unwholesome**

The general ethical value of the stated upakleśas in the Desire Realm, subject
to the three-factor exception.

**`Avyākṛta` — ethically indeterminate**

Neither wholesome nor unwholesome. It applies as one possible value to three
factors in the Desire Realm and generally to applicable upakleśas above it.

**The ethically twofold three**

```text
styāna       torpor
auddhatya    excitation
middha       sleepiness
```

Each may be `akuśala` or `avyākṛta` within the Desire Realm.

**`Yathāsaṃbhavam` — according to applicability**

The Bhāṣya's restriction on the higher-domain rule. It does not assert that
every named upakleśa occurs in every higher domain.

## 8. Logical Determination

**Two ways of what?** In 5.51 torpor has two modes of abandonment. Here it
can have two ethical values. Remorse shows why the classifications cannot be
identified. Afflicted remorse belongs to the independent five and is
abandoned through Cultivation alone. It is outside the three ethical
exceptions.

Apply the higher rule only where the factor occurs. Before assigning an
ethical value to sleepiness above the Desire Realm, check its range in 5.53.

```nltk-sem
rest : (CultivationOnly(remaining) & Independent(remaining))
likewise : (CultivationOnly(stains) & Independent(stains))
desire : (NormallyUnwholesome(desire) & TwoValues(three,desire))
higher : IndeterminateWherePresent(higher)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((CultivationOnly(remaining) & Independent(remaining)) & (CultivationOnly(stains) & Independent(stains)) & (NormallyUnwholesome(desire) & TwoValues(three,desire)) & IndeterminateWherePresent(higher))

# THEORY exceptions
# EXPECT exceptions T
Exception(torpor) & Exception(excitation) & Exception(sleepiness)

# THEORY confused
# EXPECT confused F
Independent(remorse) & Exception(remorse)
```

```nltk-valuation
desire => desire
excitation => excitation
higher => higher
remaining => remaining
remorse => remorse
sleepiness => sleepiness
stains => stains
three => three
torpor => torpor
CultivationOnly => {remaining, stains, remorse}
Independent => {remaining, stains, remorse}
NormallyUnwholesome => {desire}
TwoValues => {(three,desire)}
IndeterminateWherePresent => {higher}
Exception => {torpor, excitation, sleepiness}
```

## 9. Interpretive Note

**Source determination.** VAK 5.52 first supplies the complement of VAK 5.51:
five paryavasthānas are cultivation-abandoned only. It then extends their
independent and cultivation-abandoned status to the six stains before moving
to ethical valuation.

**Independence is relationally grounded.** `Svatantra` should not be glossed as
“a factor that arises entirely on its own.” The Bhāṣya grounds it in strong
association. Whatever the finer technical interpretation, independence here
is compatible with relational determination.

**A new meaning of twofold.** The transition from VAK 5.51 is exact:

```text
there: two paths of abandonment
here: two ethical values within one domain
```

The repetition itself tests whether the analysis follows semantic function or
merely carries a prior gloss forward.

**Higher-domain caution.** Above the Desire Realm, the occurring upakleśas are
indeterminate only `yathāsaṃbhavam`. A range assertion must first establish
that the factor can occur in the domain; ethical value cannot manufacture
occurrence.

**Organon interpretation.** The Dataset requires reified contextual valuation:

```text
EthicalValuation
    ofFactor
    inDomain
    hasValue
    underQualification
    supportedBy SourceSpan
```

Abandonment mode and independence belong in parallel assertions, not as values
derived from the same global type-label. This is project architecture built to
preserve the Bhāṣya's distinctions.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Upaklesa
    SubClassOf: AfflictiveFactor
Class: Paryavasthana
    SubClassOf: Upaklesa
Class: KlesaMala
    SubClassOf: Upaklesa
Class: AbandonmentMode
Class: CultivationAbandonment
    SubClassOf: AbandonmentMode
Class: EthicalValue
Class: Unwholesome
    SubClassOf: EthicalValue
Class: Indeterminate
    SubClassOf: EthicalValue
Class: Domain
Class: DesireDomain
    SubClassOf: Domain
Class: HigherDomain
    SubClassOf: Domain
Class: EthicalValuation

ObjectProperty: abandonedBy
    Domain: AfflictiveFactor
    Range: AbandonmentMode

ObjectProperty: valuationOf
    Domain: EthicalValuation
    Range: AfflictiveFactor

ObjectProperty: valuationInDomain
    Domain: EthicalValuation
    Range: Domain

ObjectProperty: hasEthicalValue
    Domain: EthicalValuation
    Range: EthicalValue

DataProperty: hasIndependentStatus
    Domain: AfflictiveFactor
    Range: Boolean

DataProperty: occursAsApplicable
    Domain: AfflictiveFactor
    Range: Boolean

Rule: RemainingFiveParyavasthanas(?x)
    OR KlesaMala(?x)
    -> abandonedBy(?x, CultivationAbandonment)
    AND hasIndependentStatus(?x, true)

Rule: HigherDomainValuation(?v)
    AND valuationOf(?v, ?x)
    AND occursAsApplicable(?x, true)
    -> hasEthicalValue(?v, Indeterminate)

Constraint: hasEthicalValue(?valuation, ?value)
    requires valuationInDomain(?valuation, ?domain)

Constraint: HigherDomain(?domain)
    doesNotEntail OccursIn(?x, ?domain)

View: UpaklesaPathAndEthicalMatrix
    Preserves: FactorIdentity, AbandonmentMode, IndependentStatus,
               Domain, EthicalValue, Applicability, SourceProvenance
```

The seed separates abandonment, independence, occurrence, and ethical value
while preserving the contextual relation that determines each assertion.
