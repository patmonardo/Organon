# VAK 4.125 — Dharma-Giving and Three Orientations of Wholesome Activity

## 1. Sanskrit (Devanāgarī)

```sanskrit
धर्मदानं यथाभूतसूत्राद्यक्लिष्टदेशना ।
पुण्यनिर्वाणनिर्वेधभागीयं कुशलं त्रिधा ॥ ४.१२५ ॥
```

## 2. Sanskrit (IAST)

```iast
dharmadānaṃ yathābhūtasūtrādyakliṣṭadeśanā /
puṇyanirvāṇanirvedhabhāgīyaṃ kuśalaṃ tridhā // 4.125 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dharmadānam` | nominative singular neuter | the gift of Dharma; Dharma-giving |
| `yathābhūta` | indeclinable compound member | as things are; according to actuality |
| `sūtrādi` | compound member | sūtra and related teachings |
| `akliṣṭa` | compound member adjective | unafflicted |
| `deśanā` | nominative singular feminine | exposition or teaching |
| `puṇya` | compound member | merit |
| `nirvāṇa` | compound member | nirvāṇa |
| `nirvedha` | compound member | penetration |
| `bhāgīya` | compound member adjective | oriented toward or belonging to |
| `kuśalam` | nominative singular neuter | wholesome activity |
| `tridhā` | indeclinable | threefold |

The compound in the first half defines Dharma-giving through exposition:
the teachings are presented as they are, and the exposition is
unafflicted. The second half classifies wholesome activity by three
different orientations.

```text
# tokens: dharma-dānam yathābhūta-sūtra-ādi-akliṣṭa-deśanā puṇya-nirvāṇa-nirvedha-bhāgīyam kuśalam tridhā
```

## 4. Grammar

Keep both qualifications of *deśanā*. Ask how faithfully the teaching is presented
and with what state of Consciousness. In the second compound distribute *bhāgīya*
over three ends of wholesome activity.

```nltk-fcfg
% start S
# tokens: dharma-dānam yathābhūta-sūtra-ādi-akliṣṭa-deśanā puṇya-nirvāṇa-nirvedha-bhāgīyam kuśalam tridhā
S[SEM=<(?gift & ?ends)>] -> GIFT[SEM=?gift] ENDS[SEM=?ends]
GIFT[SEM=<(Form(?dharma_gift,?exposition) & Requires(?dharma_gift,?faithful) & Requires(?dharma_gift,?unafflicted))>] -> GIVING[CASE=nom, NUM=sg, SEM=?dharma_gift] TEACHING[CASE=nom, NUM=sg, SEM=?faithful, SECOND=?unafflicted, THIRD=?exposition]
GIVING[CASE=nom, NUM=sg, SEM=<dharma_gift>] -> 'dharma-dānam'
TEACHING[CASE=nom, NUM=sg, SEM=<faithful>, SECOND=<unafflicted>, THIRD=<exposition>] -> 'yathābhūta-sūtra-ādi-akliṣṭa-deśanā'
ENDS[SEM=<(OrientedTo(?good,?merit) & OrientedTo(?good,?nirvana) & OrientedTo(?good,?penetration) & Count(?good,?three))>] -> DIRECTIONS[CASE=nom, NUM=sg, SEM=?merit, SECOND=?nirvana, THIRD=?penetration] WHOLESOME[CASE=nom, NUM=sg, SEM=?good] THREE[FORM=adverb, SEM=?three]
DIRECTIONS[CASE=nom, NUM=sg, SEM=<merit>, SECOND=<nirvana>, THIRD=<penetration>] -> 'puṇya-nirvāṇa-nirvedha-bhāgīyam'
WHOLESOME[CASE=nom, NUM=sg, SEM=<good>] -> 'kuśalam'
THREE[FORM=adverb, SEM=<three>] -> 'tridhā'
```

```nltk-dep
'yathābhūta-sūtra-ādi-akliṣṭa-deśanā' -> 'dharma-dānam' | 'tridhā'
'tridhā' -> 'puṇya-nirvāṇa-nirvedha-bhāgīyam' | 'kuśalam'
```

## 5. Translation

### Literal Translation
> Dharma-giving is the unafflicted exposition of sūtra and related
> teachings as they are. Wholesome activity is threefold: merit-oriented,
> nirvāṇa-oriented, and penetration-oriented.

### Bhāṣya-informed study translation

> Dharma-giving is the unafflicted exposition of sūtra and related teachings as they
> are. Wholesome activity is threefold: merit-oriented, nirvāṇa-oriented, and
> penetration-oriented.

## 6. Philosophical Translation

> Dharma-giving is the unafflicted exposition of sūtra and related teachings as they are. Wholesome activity is threefold: merit-oriented, nirvāṇa-oriented, and penetration-oriented.

## 7. Technical Vocabulary

- **`Dharmadāna`** — Dharma-giving through exposition of sūtra and related
  teachings.
- **`Yathābhūta`** — as things are; the exposition must not invert the
  teaching's determination.
- **`Akliṣṭa`** — unafflicted. The Bhāṣya contrasts this with an afflicted
  Consciousness seeking gain, honor, or fame.
- **`Puṇyabhāgīya`** — merit-oriented wholesomeness, characterized here by
  desirable maturation.
- **`Nirvāṇabhāgīya`** — the verse's term for the second orientation. The
  Bhāṣya glosses it with `mokṣabhāgīya`, liberation-oriented.
- **`Nirvedhabhāgīya`** — penetration-oriented wholesomeness; the Bhāṣya
  identifies its fourfold sequence as beginning with `uṣman`.
- **`Kuśala`** — wholesome, a technical classification rather than a
  general judgment that something is simply good.
- **`Cetanā`** — volition is not named in this verse. The interpretive
  emphasis on the speaker's purpose follows the Bhāṣya's description of an
  afflicted mind and its desires, without substituting `cetanā` for the
  source's terms.

## 8. Logical Determination

A speaker may get the words right while seeking fame. Test the motive separately
from fidelity to the teaching. For the second comparison, hold the motive fixed
and vary fidelity.

```nltk-sem
gift : Form(dharma_gift,exposition) & Requires(dharma_gift,faithful) & Requires(dharma_gift,unafflicted)
ends : OrientedTo(good,merit) & OrientedTo(good,nirvana) & OrientedTo(good,penetration) & Count(good,three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Form(dharma_gift,exposition) & Requires(dharma_gift,faithful) & Requires(dharma_gift,unafflicted)) & (OrientedTo(good,merit) & OrientedTo(good,nirvana) & OrientedTo(good,penetration) & Count(good,three))

# THEORY two_conditions
# EXPECT two_conditions T
all x.(Gift(x) <-> (Faithful(x) & Unafflicted(x)))

# THEORY motive_suffices
# EXPECT motive_suffices F
all x.(Unafflicted(x) -> Gift(x))

# THEORY accuracy_suffices
# EXPECT accuracy_suffices F
all x.(Faithful(x) -> Gift(x))

# THEORY mixed_case
# EXPECT mixed_case T
SeeksFame(publicity) & Faithful(publicity) & -Gift(publicity)
```

```nltk-valuation
dharma_gift => dharma_gift_d
exposition => exposition_d
faithful => faithful_d
unafflicted => unafflicted_d
good => good_d
merit => merit_d
nirvana => nirvana_d
penetration => penetration_d
three => three_d
instruction => instruction_d
publicity => publicity_d
mistake => mistake_d
Form => {(dharma_gift_d,exposition_d)}
Requires => {(dharma_gift_d,faithful_d), (dharma_gift_d,unafflicted_d)}
OrientedTo => {(good_d,merit_d), (good_d,nirvana_d), (good_d,penetration_d)}
Count => {(good_d,three_d)}
Faithful => {instruction_d, publicity_d}
Unafflicted => {instruction_d, mistake_d}
Gift => {instruction_d}
SeeksFame => {publicity_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains the three orientations beyond
the verse's list. Merit-oriented wholesomeness has desirable maturation.
When liberation-oriented wholesomeness arises, one is certain to be
destined for final nirvāṇa. Penetration-oriented wholesomeness comprises
four stages beginning with `uṣman`, deferred for later explanation.
The Bhāṣya also warns that expounding inverted Dharma or teaching with
afflicted Consciousness seeking gain, honor, or fame causes great loss of
merit. It compares horripilation and tears on hearing about saṃsāra's
drawbacks, non-self, and nirvāṇa's qualities to a sprout indicating a
seed: a sign of an existing liberation-oriented wholesome root.

VAK 4.125 turns from material giving to Dharma-giving, then distinguishes
three orientations of wholesome activity. The first definition makes
transmission answerable both to the teaching's content and to the
condition of its exposition. The Bhāṣya's critique is specific: inverted
teaching and teaching driven by an afflicted pursuit of gain, honor, or
fame cause loss of merit. It does not license inferring a speaker's
motives from disagreement alone.

The Bhāṣya's two classifications should remain distinct. Giving,
discipline, and cultivation describe bases of meritorious activity;
merit, nirvāṇa, and penetration describe the orientation of wholesome
activity. Its example of horripilation and tears is an evidentiary sign
of a liberation-oriented root, compared to a sprout revealing a seed.
It is not presented as the definition of that root or as a criterion that
every hearer must display.

The speaker's purpose is relevant to Dharma-giving here, though neither
the verse nor this explanation names `cetanā`. The source's terms remain
the accurate exposition and the presence or absence of affliction.

The Bhāṣya unit covers `[274|14]–[274|23–24]`. It begins by closing the
discussion of material giving and ends by deferring the four stages of
penetration for later explanation. The next topic, at `[275|01]`, asks
about writing, seals, calculation, poetry, and number.

**Former Philosophical Translation.**
> Dharma-giving is not mere transmission of words. It requires teaching
> as things are and an unafflicted act of exposition. The two conditions
> meet in a volitional practice: the teaching's content is not inverted,
> and its communication is not governed by the speaker's pursuit of gain,
> honor, or fame. Wholesome activity likewise has distinct directions:
> it may organize desirable maturation, establish a course toward final
> nirvāṇa, or enter the sequence of penetration. The Bhāṣya's image of a
> sprout disclosing a seed makes a response to teaching evidence of an
> already-present root, not a substitute for that root.

## 10. OWL++ Seed

```text
Class: DharmaGiving
Class: FaithfulExposition
Class: UnafflictedPurpose
Class: WholesomeActivity
Class: MeritOrientedWholesomeness
Class: NirvāṇaOrientedWholesomeness
Class: PenetrationOrientedWholesomeness
Class: LiberationOrientedWholesomeRoot

Rule: DharmaGiving
  FaithfulExposition + UnafflictedPurpose -> DharmaGiving

Rule: ThreeOrientations
  WholesomeActivity -> MeritOrientedWholesomeness
  WholesomeActivity -> NirvāṇaOrientedWholesomeness
  WholesomeActivity -> PenetrationOrientedWholesomeness

Attribution: Bhāṣya
  MeritOrientedWholesomeness -> DesirableMaturation
  NirvāṇaOrientedWholesomeness -> CertaintyOfFinalNirvāṇa
  PenetrationOrientedWholesomeness -> FourfoldSequenceBeginningWithUṣman
```
