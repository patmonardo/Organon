# VAK 4.107 — Analogues and Karma at Three Path Thresholds

## 1. Sanskrit (Devanāgarī)

```sanskrit
आनन्तर्यसभागानि पञ्चमं स्तूपभेदनम् ।
क्षान्त्यानागामितार्हत्त्वप्राप्तौ कर्मातिविघ्नकृत् ॥ ४.१०७ ॥
```

## 2. Sanskrit (IAST)

```iast
ānantaryasabhāgāni pañcamaṃ stūpabhedanam /
kṣāntyanāgāmitārhattvaprāptau karmātivighnakṛt // 4.107 //
```

The first half completes the five actions analogous to the immediate-result
actions. The second half opens a separate claim: karma can be strongly
obstructive at three Path attainments. The Bhāṣya explicitly says that this
second claim concerns other karma as well, not only the five analogues.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ānantarya-sabhāgāni` | nominative neuter plural compound | analogous in character to the immediate-result actions |
| `pañcamam` | nominative neuter singular ordinal | the fifth |
| `stūpa-bhedanam` | nominative neuter singular action noun | destruction of a stūpa |
| `kṣānti-anāgāmitā-arhattva-prāptau` | locative singular compound | at the attainments of acceptance, non-returnership, and arhatship |
| `karma` | nominative neuter singular | action; the Bhāṣya extends the claim beyond the preceding five analogues |
| `ati-vighna-kṛt` | nominative neuter singular compound predicate | making a powerful obstruction; strongly obstructive |

```text
# tokens: ānantarya-sabhāgāni pañcamam stūpa-bhedanam kṣānti-anāgāmitā-arhattva-prāptau karma ati-vighna-kṛt
```

## 4. Grammar

The plural *sabhāgāni* gathers the preceding examples. The ordinal closes their
list. A new locative then groups three attainments under one predicate of
obstruction.

```nltk-fcfg
% start S
# tokens: ānantarya-sabhāgāni pañcamam stūpa-bhedanam kṣānti-anāgāmitā-arhattva-prāptau karma ati-vighna-kṛt
S[SEM=<(?analogues & ?thresholds)>] -> ANALOGUES[SEM=?analogues] THRESHOLDS[SEM=?thresholds]
ANALOGUES[SEM=<(Position(?analogues,?stupa_damage,?fifth))>] -> CLASS[CASE=nom, NUM=pl, SEM=?analogues] ORDINAL[CASE=nom, NUM=sg, SEM=?fifth] ACT[CASE=nom, NUM=sg, SEM=?stupa_damage]
CLASS[CASE=nom, NUM=pl, SEM=<analogues>] -> 'ānantarya-sabhāgāni'
ORDINAL[CASE=nom, NUM=sg, SEM=<fifth>] -> 'pañcamam'
ACT[CASE=nom, NUM=sg, SEM=<stupa_damage>] -> 'stūpa-bhedanam'
THRESHOLDS[SEM=<(Obstructs(?karma,?acceptance) & Obstructs(?karma,?nonreturn) & Obstructs(?karma,?arhatship))>] -> ATTAINMENTS[CASE=loc, NUM=sg, SEM=?acceptance, SECOND=?nonreturn, THIRD=?arhatship] ACTION[CASE=nom, NUM=sg, SEM=?karma] OBSTACLE[CASE=nom, NUM=sg]
ATTAINMENTS[CASE=loc, NUM=sg, SEM=<acceptance>, SECOND=<nonreturn>, THIRD=<arhatship>] -> 'kṣānti-anāgāmitā-arhattva-prāptau'
ACTION[CASE=nom, NUM=sg, SEM=<karma>] -> 'karma'
OBSTACLE[CASE=nom, NUM=sg] -> 'ati-vighna-kṛt'
```

```nltk-dep
'ānantarya-sabhāgāni' -> 'pañcamam' | 'stūpa-bhedanam' | 'ati-vighna-kṛt'
'ati-vighna-kṛt' -> 'kṣānti-anāgāmitā-arhattva-prāptau' | 'karma'
```

## 5. Translation

### Literal Translation
> These are analogous to *ānantarya* actions; destruction of a stūpa is
> the fifth. At the attainments of acceptance, non-returnership, and
> arhatship, action produces a strong obstruction.

### Bhāṣya-informed study translation

> These actions are analogous to *ānantarya*; destruction of a stūpa is the
> fifth. At the attainments of acceptance, the fruit of non-returnership,
> and arhatship, maturation-bearing action becomes especially obstructive.

## 6. Philosophical Translation

> These are analogous to *ānantarya* actions; destruction of a stūpa is the fifth. At the attainments of acceptance, non-returnership, and arhatship, action produces a strong obstruction.

## 7. Technical Vocabulary

- **`Ānantarya-sabhāga`** — analogous in character to the immediate-result
  actions; the first half completes the five-member set from 4.106.
- **`Kṣānti`** — acceptance, the first attainment named in the verse.
- **`Anāgāmitā`** — non-returnership; the Bhāṣya specifies its fruit as the
  second threshold.
- **`Arhattva`** — arhatship, the third threshold.
- **`Savipāka karma`** — action possessing maturation. The Bhāṣya says that
  this broader class, not merely the five analogues, can obstruct.
- **`Vipākabhūmi`** — maturation level. The first case is explained by
  passage beyond the level in which the karma would mature.
- **`Dṛṣṭadharmavedanīya karma`** — action whose maturation is to be
  experienced in the present life; excepted from the stated obstruction at
  the non-returnership threshold.
- **`Mūrdhan`** — the summit stage from which the Bhāṣya describes movement
  toward `kṣānti`; the witness phrase is difficult, and this contextual
  rendering does not resolve every grammatical detail.

## 8. Logical Determination

The Bhāṣya compares creditors who appear as a debtor is leaving the country. Which
level of maturation is about to be left behind? At non-return, test the exception
for a result due in this life.

```nltk-sem
analogues : Position(analogues,stupa_damage,fifth)
thresholds : Obstructs(karma,acceptance) & Obstructs(karma,nonreturn) & Obstructs(karma,arhatship)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Position(analogues,stupa_damage,fifth)) & (Obstructs(karma,acceptance) & Obstructs(karma,nonreturn) & Obstructs(karma,arhatship))

# THEORY departing_levels
# EXPECT departing_levels T
Blocks(bad_destiny,acceptance) & Blocks(later_desire,nonreturn) & Blocks(form,arhatship) & Blocks(formless,arhatship)

# THEORY all_desire
# EXPECT all_desire F
all x.(Desire(x) -> Blocks(x,nonreturn))
```

```nltk-valuation
analogues => analogues_d
stupa_damage => stupa_damage_d
fifth => fifth_d
karma => karma_d
acceptance => acceptance_d
nonreturn => nonreturn_d
arhatship => arhatship_d
bad_destiny => bad_destiny_d
later_desire => later_desire_d
form => form_d
formless => formless_d
present_desire => present_desire_d
Position => {(analogues_d,stupa_damage_d,fifth_d)}
Obstructs => {(karma_d,acceptance_d), (karma_d,nonreturn_d), (karma_d,arhatship_d)}
Blocks => {(bad_destiny_d,acceptance_d), (later_desire_d,nonreturn_d), (form_d,arhatship_d), (formless_d,arhatship_d)}
Desire => {later_desire_d, present_desire_d}
```

## 9. Interpretive Note

**Translation note.** The creditor simile explains the first case: claims appear when someone is
about to leave the country. It illustrates why karma presses as its
maturation level is being left; it does not say that every obstructing
action necessarily prevents attainment. The informed translation also included: The Bhāṣya makes clear that
this second claim is not confined to the five analogues: other karma
possessing maturation can obstruct at these thresholds. As one advances
from the summit stage toward acceptance, karma leading to bad destinies
obstructs because its maturation level is being passed beyond. Desire Realm
karma similarly obstructs one approaching the fruit of non-returnership,
except for action whose maturation is to be experienced in the present
life. Form Realm and Formless Realm karma similarly obstruct one approaching
arhatship.

This verse sharpens the preceding discussion of future trajectory. The
obstruction arises at a transition beyond the level in which a result could
mature; the creditor simile makes that temporal pressure vivid. This offers
a textual basis for examining how Path attainment and future maturation
interact, but it is not a guarantee that only “proper” births follow from
*bhavāgra*. Here the text specifies which kinds of karma obstruct particular
thresholds, and it preserves an exception for present-life maturation.

Read alongside the previous verse, the distinction remains: *bhavāgra-cetanā*
has the greatest worldly maturation-result, while this passage analyzes
other maturation-bearing karma at three Path attainments. A broader
Yoga or Tantra account of the Path's determination of future birth can be
developed as Organon interpretation, but it should not be substituted for
these local claims.

The source unit is `[265|01]–[265|10]`. Its opening through `[265|04]`
overlaps 4.106 because the Bhāṣya completes the five analogues before
turning to the three thresholds. The study stops before the next question
at `[265|10–11]`.

**Former Philosophical Translation.**
> A Path threshold can become the point at which an action's maturation
> presses most strongly. As the practitioner passes beyond the level in
> which a result could ripen, that outstanding maturation acts like a
> creditor appearing at the moment of departure. The obstruction is
> transition-sensitive: its force is related to the maturation level being
> crossed, not to a general claim that all karma blocks every attainment.

## 10. OWL++ Seed

```text
Class: KarmaWithMaturation
Class: BadDestinyLeadingKarma
Class: DesireRealmKarma
Class: PresentLifeMaturationAction
Class: FormRealmKarma
Class: FormlessRealmKarma
Class: PathAttainmentThreshold
Class: MaturationLevel

Rule: KshantiObstruction
  threshold = Kshanti
  obstructingAction = BadDestinyLeadingKarma
  levelRelation = MaturationLevelBeingPassed

Rule: NonReturnershipObstruction
  threshold = NonReturnershipFruit
  obstructingAction = DesireRealmKarma
  exception = PresentLifeMaturationAction

Rule: ArhatshipObstruction
  threshold = Arhatship
  obstructingAction = FormRealmKarma + FormlessRealmKarma

Constraint: SpecifiedObstruction != UniversalAttainmentFailure
```
