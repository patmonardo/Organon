# VAK_4.99 — The Divider's Culpable Speech and Its Maturation

## 1. Sanskrit (Devanāgarī)

```sanskrit
तदवद्यं मृषावादस्तेन भेत्ता समन्वितः ।
अवीचौ पच्यते कल्पमधिकैरधिका रुजः ॥ ४.९९ ॥
```

## 2. Sanskrit (IAST)

```iast
tad-avadyaṃ mṛṣāvādas tena bhettā samanvitaḥ /
avīcau pacyate kalpam adhikair adhikā rujaḥ // 4.99 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tat-avadyaṃ` | nominative neuter singular | the culpable action associated with that division |
| `mṛṣā-vādaḥ` | nominative masculine singular | false speech |
| `tena` | instrumental masculine singular | with that false speech |
| `bhettā` | nominative masculine singular agent noun | the divider |
| `samanvitaḥ` | nominative masculine singular participle | endowed with it |
| `avīcau` | locative singular | in Avīci |
| `pacyate` | third-person singular passive | undergoes maturation |
| `kalpam` | accusative singular of duration | for a kalpa; specified by the Bhāṣya as an intermediate kalpa |
| `adhikaiḥ` | instrumental plural | with additional actions of *ānantarya* understood |
| `adhikāḥ` | nominative feminine plural | greater or increased |
| `rujaḥ` | nominative feminine plural | pains |

The verse answers the 4.98 question of what the divider is endowed with:
the culpable false speech. It then states the maturation locus and duration,
before noting that additional actions of *ānantarya* increase the pains.

```text
# tokens: tat-avadyam mṛṣā-vādaḥ tena bhettā samanvitaḥ avīcau pacyate kalpam adhikaiḥ adhikāḥ rujaḥ
```

## 4. Grammar

Here *tena* resumes *mṛṣāvādaḥ*. The nominative is now *bhettā*, the divider. The
accusative *kalpam* gives duration. The final instrumental plural introduces
additional actions.

```nltk-fcfg
% start S
# tokens: tat-avadyam mṛṣā-vādaḥ tena bhettā samanvitaḥ avīcau pacyate kalpam adhikaiḥ adhikāḥ rujaḥ
S[SEM=<(?offense & ?bearer & ?duration & ?increase)>] -> OFFENSE[SEM=?offense, FALSE_SPEECH=?ref_false_speech] BEARER[SEM=?bearer, FALSE_SPEECH=?ref_false_speech, DIVIDER=?ref_divider] DURATION[SEM=?duration, DIVIDER=?ref_divider] INCREASE[SEM=?increase]
OFFENSE[SEM=<(FaultIn(?division,?false_speech))>, FALSE_SPEECH=?false_speech] -> FAULT[CASE=nom, NUM=sg, SEM=?division] SPEECH[CASE=nom, NUM=sg, SEM=?false_speech]
FAULT[CASE=nom, NUM=sg, SEM=<division>] -> 'tat-avadyam'
SPEECH[CASE=nom, NUM=sg, SEM=<false_speech>] -> 'mṛṣā-vādaḥ'
BEARER[SEM=<(Endowed(?divider,?false_speech))>, FALSE_SPEECH=?false_speech, DIVIDER=?divider] -> RESUME[CASE=ins, NUM=sg, SEM=?false_speech] AGENT[CASE=nom, NUM=sg, SEM=?divider] ENDOWED[CASE=nom, NUM=sg]
RESUME[CASE=ins, NUM=sg, SEM=<false_speech>] -> 'tena'
AGENT[CASE=nom, NUM=sg, SEM=<divider>] -> 'bhettā'
ENDOWED[CASE=nom, NUM=sg] -> 'samanvitaḥ'
DURATION[SEM=<(Matures(?divider,?avici,?kalpa))>, DIVIDER=?divider] -> PLACE[CASE=loc, NUM=sg, SEM=?avici] RIPENS[FORM=passive] SPAN[CASE=acc, NUM=sg, SEM=?kalpa]
PLACE[CASE=loc, NUM=sg, SEM=<avici>] -> 'avīcau'
RIPENS[FORM=passive] -> 'pacyate'
SPAN[CASE=acc, NUM=sg, SEM=<kalpa>] -> 'kalpam'
INCREASE[SEM=<(Increases(?more_actions,?pain))>] -> ADDITIONAL[CASE=ins, NUM=pl, SEM=?more_actions] GREATER[CASE=nom, NUM=pl] PAINS[CASE=nom, NUM=pl, SEM=?pain]
ADDITIONAL[CASE=ins, NUM=pl, SEM=<more_actions>] -> 'adhikaiḥ'
GREATER[CASE=nom, NUM=pl] -> 'adhikāḥ'
PAINS[CASE=nom, NUM=pl, SEM=<pain>] -> 'rujaḥ'
```

```nltk-dep
'mṛṣā-vādaḥ' -> 'tat-avadyam' | 'samanvitaḥ' | 'pacyate' | 'adhikāḥ'
'samanvitaḥ' -> 'tena' | 'bhettā'
'pacyate' -> 'avīcau' | 'kalpam'
'adhikāḥ' -> 'adhikaiḥ' | 'rujaḥ'
```

## 5. Translation

### Literal Translation
> The culpable action associated with that is false speech, and the divider
> is endowed with it. He undergoes maturation in Avīci for a kalpa; with
> additional actions of *ānantarya*, the pains are greater.

### Bhāṣya-informed study translation

> The culpable action in Saṅgha division is false speech, and the divider is
> endowed with it. He undergoes maturation in Avīci for a kalpa; with additional
> actions of *ānantarya*, the pains are greater.

## 6. Philosophical Translation

> The culpable action associated with that is false speech, and the divider is endowed with it. He undergoes maturation in Avīci for a kalpa; with additional actions of *ānantarya*, the pains are greater.

## 7. Technical Vocabulary

- **Culpable action** (*avadya*) — the blameworthy action associated with
  Saṅgha division.
- **False speech** (*mṛṣāvāda*) — the divider's verbal action in this case.
- **Divider** (*bhettā*) — the agent who possesses the culpable speech.
- **Verbal disclosure** (*vāg-vijñapti*) and **non-disclosing continuity**
  (*vāg-avijñapti*) — the two verbal factors the Bhāṣya says arise together
  with the Saṅgha division. Keep this pair distinct from the resulting
  non-concord.
- **Avīci** — the maturation locus specified for this action; the Bhāṣya
  says other actions of *ānantarya* do not necessarily mature there.
- **Intermediate kalpa** (*antarakalpa*) — the Bhāṣya's specification of
  the verse's `kalpam`.
- **Pain** (*ruj*) — increased in proportion to additional actions of
  *ānantarya* in the Bhāṣya's account.
- **Basis** (*āśraya*) — the more dense and sensitive embodied basis in which
  the painful feeling is experienced.
- **Action of *ānantarya*** — the additional grave action whose presence
  increases the painful maturation in this passage.

## 8. Logical Determination

Try carrying the antecedent of *tena* over unchanged from IV.98. Next ask what
increases when there are several such actions. The Bhāṣya describes more intense
suffering within the same maturation.

```nltk-sem
offense : FaultIn(division,false_speech)
bearer : Endowed(divider,false_speech)
duration : Matures(divider,avici,kalpa)
increase : Increases(more_actions,pain)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FaultIn(division,false_speech)) & (Endowed(divider,false_speech)) & (Matures(divider,avici,kalpa)) & (Increases(more_actions,pain))

# THEORY two_subjects
# EXPECT two_subjects T
Endowed(community,division) & Endowed(divider,false_speech)

# THEORY old_antecedent
# EXPECT old_antecedent F
Endowed(community,division) & Endowed(divider,division)

# THEORY extra_time
# EXPECT extra_time F
Increases(more_actions,pain) & Increases(more_actions,duration)
```

```nltk-valuation
division => division_d
false_speech => false_speech_d
divider => divider_d
community => community_d
avici => avici_d
kalpa => kalpa_d
more_actions => more_actions_d
pain => pain_d
duration => duration_d
FaultIn => {(division_d,false_speech_d)}
Endowed => {(divider_d,false_speech_d), (community_d,division_d)}
Matures => {(divider_d,avici_d,kalpa_d)}
Increases => {(more_actions_d,pain_d)}
```

## 9. Interpretive Note

**Translation note.** The disclosure/non-disclosing-continuity analysis, intermediate-kalpa
duration, and explanation of increased pain are Bhāṣya determinations. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: The culpable action that produces the Saṅgha's division is false speech, and it is this verbal action—not the community's condition of non-concord— that belongs to the divider. More precisely, it comprises verbal disclosure and non-disclosing continuity co-arising with the division. This action matures in the great Avīci hell for one intermediate kalpa. When additional actions of *ānantarya* are present, the Basis becomes denser and more sensitive, and the causes of pain become more numerous and more intense.

VAK 4.98 assigns the resulting non-concord to the Saṅgha. VAK 4.99
completes the attribution by assigning culpable false speech to the
divider, then describes the maturation of that action. The Bhāṣya's
account of multiple actions intensifying the painful Basis resolves the
question of how several *ānantarya* actions relate without treating each
as a separate intervening birth.

**Former Philosophical Translation.**
> The divider's culpable speech belongs to the agent; the non-concord it
> produces belongs to the Saṅgha; the later maturation belongs to the
> divider's continuum. One causal course links these distinct determinations
> without collapsing action, collective result, and experienced maturation
> into one bearer or one moment.

## 10. OWL++ Seed

```text
Class: Action
Class: FalseSpeechAction
  SubClassOf: Action
Class: VerbalDisclosure
Class: NonDisclosingContinuity
Class: SaṅghaDivision
Class: NonConcord
Class: AviciMaturation
Class: AnantaryaAction

ObjectProperty: performedBy
  Domain: Action
ObjectProperty: causes
  Domain: Action
ObjectProperty: borneBy
  Domain: SaṅghaDivision
ObjectProperty: maturesAs
  Domain: Action

Rule: DividerCulpableAction
  action = FalseSpeechAction
  performedBy = Divider
  factors = {VerbalDisclosure, NonDisclosingContinuity}
Rule: SaṅghaDivisionMaturation
  action = FalseSpeechAction
  maturesAs = AviciMaturation
  duration = IntermediateKalpa
Rule: AdditionalAnantaryaActions
  increase = PainfulMaturationIntensity

Constraint: DividerActionIsNotSaṅghaNonConcord
Constraint: AdditionalActionsDoNotEntailSeparateImmediateBirthSequence
```
