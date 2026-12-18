# VAK_4.104 — Intention, Preparation, and the Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
बुद्धे न ताडनेच्छस्य प्रहारान्नोर्ध्वमर्हति ।
नानन्तर्यप्रयुक्तस्य वैराग्यफलसम्भवः ॥ ४.१०४ ॥
```

## 2. Sanskrit (IAST)

```iast
buddhe na tāḍanecchasya prahārān nordhvam arhati /
nānantaryaprayuktasya vairāgyaphalasaṃbhavaḥ // 4.104 //
```

The first half is exceptionally compressed. The Bhāṣya resolves it
through two cases: intention only to strike in the Buddha case, and a
person who becomes an arhat only after an earlier action. Its reading of
`prahārān nordhvam arhati` is therefore followed cautiously below.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `buddhe` | locative masculine singular | in the Buddha case |
| `na` | negative particle | excludes the stated classification |
| `tāḍana-icchasya` | genitive masculine singular compound | for one whose intention is only to strike |
| `prahārān` | sandhied form in a compressed phrase | the Bhāṣya resolves it as “after the blow” |
| `na` | negative particle | negates the second case |
| `ūrdhvam` | indeclinable adverb | afterward |
| `arhati` | compressed/ambiguous form | understood by the Bhāṣya as the victim becoming an arhat afterward |
| `ānantarya-prayuktasya` | genitive masculine singular compound | for one engaged in preparation for an immediate-result action |
| `vairāgya-phala-saṃbhavaḥ` | nominative masculine singular compound | possibility of dispassion or a Path fruit |

The first-half syntax is not expanded beyond the Bhāṣya's two cases. The
question preceding the final line adds the condition that the preparation
has not been reversed (`avyāvartite`).

```text
# tokens: buddhe na tāḍana-icchasya prahārān na ūrdhvam arhati na ānantarya-prayuktasya vairāgya-phala-saṃbhavaḥ
```

## 4. Grammar

Distribute the three negatives over three questions. The Bhāṣya reads the
compressed *prahārān ... ūrdhvam* as “after the blow”. Its final question
specifies preparation still in force.

```nltk-fcfg
% start S
# tokens: buddhe na tāḍana-icchasya prahārān na ūrdhvam arhati na ānantarya-prayuktasya vairāgya-phala-saṃbhavaḥ
S[SEM=<(?intention & ?timing & ?preparation)>] -> INTENTION[SEM=?intention] TIMING[SEM=?timing] PREPARATION[SEM=?preparation]
INTENTION[SEM=<(-Immediate(?buddha,?strike_only))>] -> CASEFIELD[CASE=loc, NUM=sg, SEM=?buddha] NEG[FORM=particle] AIM[CASE=gen, NUM=sg, SEM=?strike_only]
CASEFIELD[CASE=loc, NUM=sg, SEM=<buddha>] -> 'buddhe'
NEG[FORM=particle] -> 'na'
AIM[CASE=gen, NUM=sg, SEM=<strike_only>] -> 'tāḍana-icchasya'
TIMING[SEM=<(-Immediate(?later_arhat,?blow))>] -> BLOW[FORM=sandhi, SEM=?blow] AGAIN[FORM=particle] AFTER[FORM=adverb] STATUS[FORM=compressed, SEM=?later_arhat]
BLOW[FORM=sandhi, SEM=<blow>] -> 'prahārān'
AGAIN[FORM=particle] -> 'na'
AFTER[FORM=adverb] -> 'ūrdhvam'
STATUS[FORM=compressed, SEM=<later_arhat>] -> 'arhati'
PREPARATION[SEM=<(-Possible(?unreversed,?dispassion) & -Possible(?unreversed,?fruit))>] -> THIRD[FORM=particle] ENGAGED[CASE=gen, NUM=sg, SEM=?unreversed] POSSIBILITY[CASE=nom, NUM=sg, SEM=?dispassion, SECOND=?fruit]
THIRD[FORM=particle] -> 'na'
ENGAGED[CASE=gen, NUM=sg, SEM=<unreversed>] -> 'ānantarya-prayuktasya'
POSSIBILITY[CASE=nom, NUM=sg, SEM=<dispassion>, SECOND=<fruit>] -> 'vairāgya-phala-saṃbhavaḥ'
```

```nltk-dep
'tāḍana-icchasya' -> 'buddhe' | 'na' | 'ūrdhvam' | 'vairāgya-phala-saṃbhavaḥ'
'ūrdhvam' -> 'prahārān' | 'na' | 'arhati'
'vairāgya-phala-saṃbhavaḥ' -> 'na' | 'ānantarya-prayuktasya'
```

## 5. Translation

### Literal Translation
> In the Buddha case, [there is no immediate-result classification] for
> one whose intention is only to strike; nor [does it apply] when the person
> becomes an arhat after the blow. For one engaged in an immediate-result
> action, the possibility of dispassion or fruit does not arise.

### Bhāṣya-informed study translation

> In the Buddha case, intending only to strike does not incur *ānantarya*;
> nor does a blow against a non-arhat become arhat-killing if that person
> becomes an arhat afterward. For one engaged in *ānantarya* preparation,
> dispassion or Path fruit cannot arise.

## 6. Philosophical Translation

> In the Buddha case, [there is no immediate-result classification] for one whose intention is only to strike; nor [does it apply] when the person becomes an arhat after the blow. For one engaged in an immediate-result action, the possibility of dispassion or fruit does not arise.

## 7. Technical Vocabulary

- **`Tāḍanecchā / tāḍanābhiprāya`** — desire or intention only to strike.
  The Bhāṣya contrasts it with intention to kill
  (`vadhābhiprāya`).
- **`Prayoga`** — preparation or operative undertaking directed toward a
  particular field and end.
- **`Avyāvartita`** — unreversed or not abandoned. This condition occurs
  in the Bhāṣya's question; do not silently insert it into the verse.
- **`Ānantarya`** — the immediate-result classification discussed here.
- **`Vairāgya`** — dispassion; `phala` is the Path fruit at issue in the
  Bhāṣya's question.
- **`Āśraya`** — Basis. The Bhāṣya says the Basis is wholly opposed to the
  other action-course when the noble Path arises.
- **`Abhiprāya` / `icchā`** — intention or desire in the stated cases.
  The passage does not name *cetanā*; these terms are not silently
  equated with the project's technical rendering **volition**.

## 8. Logical Determination

Compare IV.103. Someone can already be an arhat without the agent knowing it.
Becoming an arhat later changes the time of the fact itself. The two cases receive
different judgments.

```nltk-sem
intention : -Immediate(buddha,strike_only)
timing : -Immediate(later_arhat,blow)
preparation : -Possible(unreversed,dispassion) & -Possible(unreversed,fruit)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-Immediate(buddha,strike_only)) & (-Immediate(later_arhat,blow)) & (-Possible(unreversed,dispassion) & -Possible(unreversed,fruit))

# THEORY unrecognized_status
# EXPECT unrecognized_status T
ArhatAtBlow(unrecognized_arhat) & Immediate(unrecognized_arhat,blow)

# THEORY retroactive
# EXPECT retroactive F
all x.(ArhatAfter(x) -> Immediate(x,blow))
```

```nltk-valuation
buddha => buddha_d
intent_to_kill => intent_to_kill_d
unrecognized_arhat => unrecognized_arhat_d
blow => blow_d
later_arhat => later_arhat_d
strike_only => strike_only_d
unreversed => unreversed_d
dispassion => dispassion_d
fruit => fruit_d
Immediate => {(buddha_d,intent_to_kill_d), (unrecognized_arhat_d,blow_d)}
Possible => {}
OrdinaryAtBlow => {later_arhat_d}
ArhatAfter => {later_arhat_d, unrecognized_arhat_d}
ArhatAtBlow => {unrecognized_arhat_d}
```

## 9. Interpretive Note

**Translation note.** The final contrast is Bhāṣya prose, not an additional clause of the
kārikā. The witness's `anyakarmaphalapathaprayogaṃ` in that prose is
uncertain; the precise compound is not silently normalized here. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Intention merely to strike in the Buddha case does not produce the immediate-result classification; nor does an earlier action against a non-arhat become an arhat-killing action if the person becomes an arhat only afterward. For one engaged in an immediate-result action, the possibility of dispassion or a Path fruit does not arise. The Bhāṣya's question specifies that the preparation remains unreversed. It then contrasts this with another action-course: when the noble Path arises, that course does not arise again because its Basis is wholly opposed to it.

The passage separates intention, preparation, field-status, completion,
and later attainment rather than treating the physical result as a
self-sufficient classification. It also distinguishes two process
directions: an unreversed immediate-result preparation excludes
dispassion or Path fruit, while the arising of the noble Path excludes
the later arising of another incompatible action-course.

The intention terms here are *icchā* and *abhiprāya*, not *cetanā*. The
passage therefore informs the study of agency without supplying a new
definition of volition.

The complete paired unit overlaps the previous commentary at
`[263|18–23]`, includes the new question at `[263|23–24]` and verse at
`[263|25]`, and ends with the explanation at `[264|01–02]`. It stops
before the next question at `[264|03]`.

**Former Philosophical Translation.**
> The classification depends on the field toward which the action is
> prepared and on that field's status at the time of preparation. A later
> change in the victim's status does not retroactively alter the earlier
> undertaking. The verse's final claim concerns an immediate-result
> preparation; the Bhāṣya qualifies it as unreversed. In the contrasting
> case, the arising of the noble Path leaves the Basis opposed to that
> incompatible action-course, which does not arise again.

## 10. OWL++ Seed

```text
Class: ImmediateResultAction
Class: Buddha
Class: Arhat
Class: Preparation
Class: OtherActionCourse
Class: NoblePath
Class: Dispassion
Class: PathFruit
Class: Basis

ObjectProperty: directedToward
  Domain: Preparation
ObjectProperty: hasFieldStatusAtPreparation
  Domain: Preparation
ObjectProperty: remainsUnreversed
  Domain: Preparation
ObjectProperty: transforms
  Domain: NoblePath
  Range: Basis

Rule: BuddhaCase
  field = Buddha
  intention = IntentionOnlyToStrike
  result != ImmediateResultAction

Rule: LaterArhatStatus
  fieldStatusAtPreparation = NonArhat
  laterStatus = Arhat
  result != ArhatDirectedImmediateResultAction

Rule: UnreversedImmediateResultPreparation
  preparation = ImmediateResultAction
  remainsUnreversed = true
  excludes = {Dispassion, PathFruit}

Rule: NoblePathAndOtherActionCourse
  noblePathArises = true
  basis = WhollyOpposedToOtherActionCourse
  result = NoFurtherArisingOfThatCourse
```
