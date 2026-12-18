# VAK 4.115 — The Giver and the Manner of Giving

## 1. Sanskrit (Devanāgarī)

```sanskrit
दाता विशिष्टः श्रद्धाद्यैः सत्कृत्यादि ददात्यतः ।
सत्कारोदाररुचिता कालानाच्छेद्यलाभिता ॥ ४.११५ ॥
```

## 2. Sanskrit (IAST)

```iast
dātā viśiṣṭaḥ śraddhādyaiḥ satkṛtyādi dadāty ataḥ /
satkārodārarucitā kālānācchedyalābhitā // 4.115 //
```

The verse develops the giver-determinant named in 4.114. The Bhāṣya
expands `satkṛtyādi` into four manners of giving and explicitly pairs
them, in order, with four features of the result.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dātā` | nominative masculine singular agent noun | giver |
| `viśiṣṭaḥ` | nominative masculine singular | distinguished, excellent |
| `śraddhā-ādyaiḥ` | instrumental plural compound | through faith and related qualities |
| `sat-kṛtya` | absolutive | having shown respect; respectfully |
| `ādi` | indeclinable compound member | and the other manners supplied by the Bhāṣya |
| `dadāti` | third-person singular present active of `√dā` | gives |
| `ataḥ` | causal adverb | from this, consequently |
| `satkāra` | compound member | honor received as a result |
| `udāra-ruci` | compound result expression | taste for excellent enjoyments |
| `kāla` | compound member | proper time |
| `an-ācchedya-lābhitā` | abstract result expression | acquisition not liable to seizure or destruction |

The Bhāṣya clarifies the condensed result compound as four ordered outcomes:
receiving honor, developing a taste for excellent enjoyments, acquiring
resources at the proper time, and acquiring resources not liable to seizure
or destruction.

```text
# tokens: dātā viśiṣṭaḥ śraddhā-ādyaiḥ sat-kṛtya-ādi dadāti ataḥ satkāra-udāra-rucitā kāla-anācchedya-lābhitā
```

## 4. Grammar

The first *ādi* expands the giver’s qualities. The next expands the manner of
giving. Follow *ataḥ* from those four manners to four results, pairing them in the
order given by the commentary.

```nltk-fcfg
% start S
# tokens: dātā viśiṣṭaḥ śraddhā-ādyaiḥ sat-kṛtya-ādi dadāti ataḥ satkāra-udāra-rucitā kāla-anācchedya-lābhitā
S[SEM=<(?donor & ?ways & ?results)>] -> DONOR[SEM=?donor, GIVER=?ref_giver] WAYS[SEM=?ways, GIVER=?ref_giver, RESPECT=?ref_respect, OWN_HAND=?ref_own_hand, TIMELY=?ref_timely, HARMLESS=?ref_harmless] RESULTS[SEM=?results, RESPECT=?ref_respect, OWN_HAND=?ref_own_hand, TIMELY=?ref_timely, HARMLESS=?ref_harmless]
DONOR[SEM=<(Quality(?giver,?faith) & Quality(?giver,?discipline) & Quality(?giver,?learning))>, GIVER=?giver] -> PERSON[CASE=nom, NUM=sg, SEM=?giver] DISTINGUISHED[CASE=nom, NUM=sg] QUALITIES[CASE=ins, NUM=pl, SEM=?faith, SECOND=?discipline, THIRD=?learning]
PERSON[CASE=nom, NUM=sg, SEM=<giver>] -> 'dātā'
DISTINGUISHED[CASE=nom, NUM=sg] -> 'viśiṣṭaḥ'
QUALITIES[CASE=ins, NUM=pl, SEM=<faith>, SECOND=<discipline>, THIRD=<learning>] -> 'śraddhā-ādyaiḥ'
WAYS[SEM=<(Manner(?giver,?respect) & Manner(?giver,?own_hand) & Manner(?giver,?timely) & Manner(?giver,?harmless))>, GIVER=?giver, RESPECT=?respect, OWN_HAND=?own_hand, TIMELY=?timely, HARMLESS=?harmless] -> MANNERS[FORM=compound, SEM=?respect, SECOND=?own_hand, THIRD=?timely, FOURTH=?harmless] GIVES[FORM=finite]
MANNERS[FORM=compound, SEM=<respect>, SECOND=<own_hand>, THIRD=<timely>, FOURTH=<harmless>] -> 'sat-kṛtya-ādi'
GIVES[FORM=finite] -> 'dadāti'
RESULTS[SEM=<(Yields(?respect,?honor) & Yields(?own_hand,?fine_taste) & Yields(?timely,?on_time) & Yields(?harmless,?secure))>, RESPECT=?respect, OWN_HAND=?own_hand, TIMELY=?timely, HARMLESS=?harmless] -> THENCE[FORM=adverb] PAIR[FORM=compound, SEM=?honor, SECOND=?fine_taste] LASTPAIR[CASE=nom, NUM=sg, SEM=?on_time, SECOND=?secure]
THENCE[FORM=adverb] -> 'ataḥ'
PAIR[FORM=compound, SEM=<honor>, SECOND=<fine_taste>] -> 'satkāra-udāra-rucitā'
LASTPAIR[CASE=nom, NUM=sg, SEM=<on_time>, SECOND=<secure>] -> 'kāla-anācchedya-lābhitā'
```

```nltk-dep
'viśiṣṭaḥ' -> 'dātā' | 'śraddhā-ādyaiḥ' | 'dadāti' | 'satkāra-udāra-rucitā'
'dadāti' -> 'sat-kṛtya-ādi'
'satkāra-udāra-rucitā' -> 'ataḥ' | 'kāla-anācchedya-lābhitā'
```

## 5. Translation

### Literal Translation
> A giver distinguished by faith and related qualities gives respectfully
> and in other specified ways. Consequently, there is receipt of honor,
> taste for excellent enjoyments, timely acquisition, and acquisition not
> liable to seizure or destruction.

### Bhāṣya-informed study translation

> A giver distinguished by faith and related qualities gives respectfully,
> with one's own hand, at the proper time, and without harming others. In
> that order the results are receipt of honor, a taste for excellent
> enjoyments, timely acquisition, and possessions not liable to seizure or
> destruction.

## 6. Philosophical Translation

> A giver distinguished by faith and related qualities gives respectfully, with one's own hand, at the proper time, and without harming others. In that order the results are receipt of honor, a taste for excellent enjoyments, timely acquisition, and possessions not liable to seizure or destruction.

## 7. Technical Vocabulary

- **`Dātṛ-viśeṣa`** — distinction of the giver, the first determinant
  named in 4.114.
- **`Śraddhā-śīla-śruta`** — faith, discipline, and learning, with related
  qualities; these distinguish the giver in the Bhāṣya's explanation.
- **`Satkṛtya`** — respectfully, treating the recipient with honor.
- **`Svahastam`** — with one's own hand, giving personally.
- **`Kāle`** — at the proper time.
- **`Parānupahatya`** — without harming others.
- **`Satkāra-lābha`** — receiving honor, the result paired with respectful
  giving.
- **`Udāreṣu bhogeṣu ruci`** — taste for excellent enjoyments, the single
  result paired with giving personally.
- **`Kāla-lābha`** — acquisition at the proper time.
- **`Anācchedya-lābha`** — acquisition not liable to seizure or destruction;
  the witness wording in the explanation is uncertain.

## 8. Logical Determination

Timeliness occurs on both sides. In one place it qualifies the act. In the other
it qualifies the acquisition of resources. Compare that with protection from
subsequent loss.

```nltk-sem
donor : Quality(giver,faith) & Quality(giver,discipline) & Quality(giver,learning)
ways : Manner(giver,respect) & Manner(giver,own_hand) & Manner(giver,timely) & Manner(giver,harmless)
results : Yields(respect,honor) & Yields(own_hand,fine_taste) & Yields(timely,on_time) & Yields(harmless,secure)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Quality(giver,faith) & Quality(giver,discipline) & Quality(giver,learning)) & (Manner(giver,respect) & Manner(giver,own_hand) & Manner(giver,timely) & Manner(giver,harmless)) & (Yields(respect,honor) & Yields(own_hand,fine_taste) & Yields(timely,on_time) & Yields(harmless,secure))

# THEORY last_two
# EXPECT last_two T
Yields(timely,on_time) & Yields(harmless,secure)

# THEORY transposed
# EXPECT transposed F
Yields(timely,secure) & Yields(harmless,on_time)
```

```nltk-valuation
giver => giver_d
faith => faith_d
discipline => discipline_d
learning => learning_d
respect => respect_d
own_hand => own_hand_d
timely => timely_d
harmless => harmless_d
honor => honor_d
fine_taste => fine_taste_d
on_time => on_time_d
secure => secure_d
Quality => {(giver_d,faith_d), (giver_d,discipline_d), (giver_d,learning_d)}
Manner => {(giver_d,respect_d), (giver_d,own_hand_d), (giver_d,timely_d), (giver_d,harmless_d)}
Yields => {(respect_d,honor_d), (own_hand_d,fine_taste_d), (timely_d,on_time_d), (harmless_d,secure_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya supplies the four manners and their
ordered correspondence with four results. It further explains the last
result as possessions that others do not take away and that fire or
similar causes do not destroy. The working witness's `ācchādyante` is
uncertain; the translation of seizure follows `anācchedya` and the
proposed reading `ācchidyante`.

VAK 4.114 named the giver, the thing given, and the recipient field as
distinct determinants of giving's further distinction. VAK 4.115 isolates
the giver and traces a sequence from qualities, to manner, to result. These
are roles and relations within the action's frame; they are not Mind itself.
The Skandha/Base account of gathered content and frames remains distinct,
as established in the preceding studies.

The source unit is `[269|07]–[269|18–19]`. The witness reads `kālelna`
at `[269|16–17]`, corrected to `kālena`. It reads `ācchādyante` at
`[269|17–18]`; the proposed `ācchidyante` is conjectural and matches the
preceding `anācchedya`. The translation follows the explanatory prose,
which says the enjoyments are not taken by others or destroyed by fire and
similar causes. The study stops before the question about the thing given
at `[269|20]`.

**Former Philosophical Translation.**
> The giver's qualities become manifest in the manner of the deed, and
> the Bhāṣya maps those manners to corresponding features of maturation.
> Respect, personal involvement, timing, and non-injury are not interchangeable
> descriptions: each has its own stated result. This is the giver-axis of
> giving's distinction, not a general empirical law about wealth or security.

## 10. OWL++ Seed

```text
Class: DistinguishedGiver
Class: Faith
Class: Discipline
Class: Learning
Class: RespectfulGiving
Class: PersonalGiving
Class: TimelyGiving
Class: NonInjuriousGiving
Class: ReceiptOfHonor
Class: TasteForExcellentEnjoyments
Class: TimelyAcquisition
Class: AcquisitionNotTakenOrDestroyed

Rule: GiverMannerResults
  respectfulGiving = ReceiptOfHonor
  personalGiving = TasteForExcellentEnjoyments
  timelyGiving = TimelyAcquisition
  nonInjuriousGiving = AcquisitionNotTakenOrDestroyed

Attribution: AcquisitionNotTakenOrDestroyed
  source = BhāṣyaExplanatoryClaim
```
