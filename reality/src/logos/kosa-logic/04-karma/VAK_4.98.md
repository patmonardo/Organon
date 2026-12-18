# VAK_4.98 — Saṅgha Division and Its Bearer

## 1. Sanskrit (Devanāgarī)

```sanskrit
सङ्घभेदस्त्वसामग्रीस्वभावो विप्रयुक्तकः ।
अक्लिष्टाव्याकृतो धर्मः सङ्घस्तेन समन्वितः ॥ ४.९८ ॥
```

## 2. Sanskrit (IAST)

```iast
saṃghabhedas tv asāmagrīsvabhāvo viprayuktakaḥ /
akliṣṭāvyākṛto dharmaḥ saṃghas tena samanvitaḥ // 4.98 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `saṃgha-bhedaḥ` | nominative masculine singular compound | Saṅgha division; the resulting condition of non-concord |
| `tu` | contrastive particle | but; marks a distinction from the causal action |
| `asāmagrī-svabhāvaḥ` | nominative masculine singular compound | having non-concord as its nature |
| `viprayuktakaḥ` | nominative masculine singular | dissociated; classified as a factor dissociated from consciousness |
| `akliṣṭa-avyākṛtaḥ` | nominative masculine singular compound | non-afflicted and indeterminate |
| `dharmaḥ` | nominative masculine singular | a conditioned Dharma |
| `saṃghaḥ` | nominative masculine singular | the Saṅgha that bears the division |
| `tena` | instrumental masculine singular pronoun | with it, referring to the division |
| `samanvitaḥ` | nominative masculine singular past passive participle | endowed with it |

The verse changes focus from the action that produces division to the
division as a resulting condition. The Bhāṣya explains why the same term
can be used for both cause and result, then identifies the Saṅgha as bearer
of the resulting non-concord.

```text
# tokens: saṃgha-bhedaḥ tu asāmagrī-svabhāvaḥ viprayuktakaḥ akliṣṭa-avyākṛtaḥ dharmaḥ saṃghaḥ tena samanvitaḥ
```

## 4. Grammar

Follow the nominatives. First *saṃgha-bhedaḥ* receives a definition, then
*saṃghaḥ* becomes the bearer. The instrumental *tena* takes up the division. Keep
its antecedent in mind for IV.99.

```nltk-fcfg
% start S
# tokens: saṃgha-bhedaḥ tu asāmagrī-svabhāvaḥ viprayuktakaḥ akliṣṭa-avyākṛtaḥ dharmaḥ saṃghaḥ tena samanvitaḥ
S[SEM=<(?nature & ?status & ?bearer)>] -> NATURE[SEM=?nature, DIVISION=?ref_division] STATUS[SEM=?status, DIVISION=?ref_division] BEARER[SEM=?bearer, DIVISION=?ref_division]
NATURE[SEM=<(Nature(?division,?discord))>, DIVISION=?division] -> SUBJECT[CASE=nom, NUM=sg, SEM=?division] TURN[FORM=particle] DEFINITION[CASE=nom, NUM=sg, SEM=?discord]
SUBJECT[CASE=nom, NUM=sg, SEM=<division>] -> 'saṃgha-bhedaḥ'
TURN[FORM=particle] -> 'tu'
DEFINITION[CASE=nom, NUM=sg, SEM=<discord>] -> 'asāmagrī-svabhāvaḥ'
STATUS[SEM=<(Dissociated(?division) & -Afflicted(?division) & Indeterminate(?division))>, DIVISION=?division] -> DISSOCIATED[CASE=nom, NUM=sg] QUALITIES[CASE=nom, NUM=sg] DHARMA[CASE=nom, NUM=sg]
DISSOCIATED[CASE=nom, NUM=sg] -> 'viprayuktakaḥ'
QUALITIES[CASE=nom, NUM=sg] -> 'akliṣṭa-avyākṛtaḥ'
DHARMA[CASE=nom, NUM=sg] -> 'dharmaḥ'
BEARER[SEM=<(Endowed(?community,?division))>, DIVISION=?division] -> COMMUNITY[CASE=nom, NUM=sg, SEM=?community] RESUME[CASE=ins, NUM=sg, SEM=?division] ENDOWED[CASE=nom, NUM=sg]
COMMUNITY[CASE=nom, NUM=sg, SEM=<community>] -> 'saṃghaḥ'
RESUME[CASE=ins, NUM=sg, SEM=<division>] -> 'tena'
ENDOWED[CASE=nom, NUM=sg] -> 'samanvitaḥ'
```

```nltk-dep
'asāmagrī-svabhāvaḥ' -> 'saṃgha-bhedaḥ' | 'tu' | 'dharmaḥ' | 'samanvitaḥ'
'dharmaḥ' -> 'viprayuktakaḥ' | 'akliṣṭa-avyākṛtaḥ'
'samanvitaḥ' -> 'saṃghaḥ' | 'tena'
```

## 5. Translation

### Literal Translation
> But Saṅgha division has non-concord as its nature; it is a dissociated,
> non-afflicted, indeterminate Dharma. The Saṅgha is endowed with it.

### Bhāṣya-informed study translation

> Saṅgha division has non-concord as its nature; it is a dissociated,
> non-afflicted, indeterminate Dharma. The Saṅgha is endowed with it.

## 6. Philosophical Translation

> But Saṅgha division has non-concord as its nature; it is a dissociated, non-afflicted, indeterminate Dharma. The Saṅgha is endowed with it.

## 7. Technical Vocabulary

- **Saṅgha division** (*saṃghabheda*) — in the strict definition here, the
  resulting condition of non-concord; in the prior action-list, the same
  expression can name its cause.
- **Non-concord** (*asāmagrī*) — the intrinsic nature assigned to the
  divided condition.
- **Dissociated** (*viprayukta*) — the Bhāṣya identifies the condition as
  a conditioned formation dissociated from consciousness.
- **Non-afflicted** (*akliṣṭa*) and **indeterminate** (*avyākṛta*) — the
  technical classifications of the resulting condition; they do not
  transfer the ethical classification of the causal action to its result.
  The Bhāṣya prose uses *anivṛta-avyākṛta*, “unobscured and
  indeterminate,” for that same condition; the two Sanskrit descriptions
  should remain visible.
- **Result-name applied to cause** (*hetau phalopacāra*) — the Bhāṣya's
  explanation for calling the causal action “Saṅgha division.”
- **Endowed with** (*samanvita*) — the predicate assigning the resulting
  condition to the Saṅgha as its bearer.

## 8. Logical Determination

The act takes its name from its result. Test the inference that the agent who
produces the result must also be its bearer. Here the divided community bears the
discord.

```nltk-sem
nature : Nature(division,discord)
status : Dissociated(division) & -Afflicted(division) & Indeterminate(division)
bearer : Endowed(community,division)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Nature(division,discord)) & (Dissociated(division) & -Afflicted(division) & Indeterminate(division)) & (Endowed(community,division))

# THEORY different_bearers
# EXPECT different_bearers T
Produces(divider,division) & Endowed(community,division)

# THEORY agent_bears_result
# EXPECT agent_bears_result F
all x.(Produces(x,division) -> Endowed(x,division))
```

```nltk-valuation
division => division_d
discord => discord_d
community => community_d
divider => divider_d
false_speech => false_speech_d
Nature => {(division_d,discord_d)}
Dissociated => {division_d}
Afflicted => {}
Indeterminate => {division_d}
Endowed => {(community_d,division_d), (divider_d,false_speech_d)}
Produces => {(divider_d,division_d)}
```

## 9. Interpretive Note

**Translation note.** The causal use of “Saṅgha division,” the classification of non-concord, and
the explicit distinction between divider and bearer are supplied by the
Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: The division itself must be distinguished from the action that produces it. Strictly considered, Saṅgha division is the condition of non-concord, a conditioned formation dissociated from consciousness and classified as non-afflicted and indeterminate. This resulting condition belongs to the Saṅgha that has been divided, not to the agent who divided it.

The verse gives a precise attribution rule: the divider performs the
causal action, while the Saṅgha is endowed with the resulting non-concord.
The result's classification as non-afflicted and indeterminate is not a
reclassification of the action that produced it. The Bhāṣya thereby
separates causal agency, conditioned result, and bearer.

**Former Philosophical Translation.**
> The cause of a division and the divided condition are distinct
> determinations. The action belongs to the divider; the resulting
> non-concord is borne by the Saṅgha. Naming the cause by its result does
> not make them one and the same Dharma.

## 10. OWL++ Seed

```text
Class: Action
Class: Saṅgha
Class: SaṅghaDivision
Class: NonConcord
Class: ConditionedFormationDissociatedFromConsciousness
Class: NonAfflictedDharma
Class: IndeterminateDharma

ObjectProperty: performedBy
  Domain: Action
ObjectProperty: causes
  Domain: Action
ObjectProperty: borneBy
  Domain: SaṅghaDivision

Individual: SchismaticAction
  Type: Action
Individual: ResultingNonConcord
  Type: SaṅghaDivision
  Type: NonConcord
  Type: ConditionedFormationDissociatedFromConsciousness
  Type: NonAfflictedDharma
  Type: IndeterminateDharma

Rule: SaṅghaDivisionNameTransfer
  if causes(SchismaticAction, ResultingNonConcord)
  then resultNameMayApplyToCause(SaṅghaDivisionName,
                                 SchismaticAction)

Constraint: CausalActionIsNotResultingNonConcord
Constraint: SaṅghaBearsTheDivisionNotTheDivider
```
