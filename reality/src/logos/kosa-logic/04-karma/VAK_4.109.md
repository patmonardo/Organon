# VAK 4.109 — Projecting the Karma of the Marks

## 1. Sanskrit (Devanāgarī)

```sanskrit
जम्बूद्वीपे पुमानेव सम्मुखं बुद्धचेतनः ।
चिन्तामयं कल्पशते शेषमाक्षिपते हि तत् ॥ ४.१०९ ॥
```

## 2. Sanskrit (IAST)

```iast
jambūdvīpe pumān eva saṃmukhaṃ buddhacetanaḥ /
cintāmayaṃ kalpaśate śeṣam ākṣipate hi tat // 4.109 //
```

The Bhāṣya connects this verse to the action whose maturation produces the
marks introduced in 4.108. It specifies the verse's compressed `buddhacetana`
as volition taking a Buddha as its Support (`ālambana`) while the Teacher
is present.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `jambū-dvīpe` | locative masculine singular | in Jambūdvīpa |
| `pumān` | nominative masculine singular | as a man, within the source's stated restriction |
| `eva` | emphatic particle | only |
| `saṃmukham` | adverbial accusative | face-to-face, in the Teacher's presence |
| `buddha-cetanaḥ` | nominative masculine singular compound | having volition directed to a Buddha; the Bhāṣya specifies the Buddha as its Support |
| `cintā-mayam` | accusative neuter singular | formed through reflection; qualifies the karma |
| `kalpa-śate` | locative singular | over one hundred kalpas |
| `śeṣam` | accusative neuter singular | the remainder; the witness prints `śeṣa` |
| `ākṣipate` | third-person singular present middle of `ā-√kṣip` | projects or carries forward |
| `hi` | explanatory particle | indeed, for |
| `tat` | accusative neuter singular demonstrative | that karma, specified by the Bhāṣya as mark-maturing karma |

The prose clarifies `buddhacetanaḥ` through `buddhālambanayaiva cetanayā`:
the volition takes a Buddha as its Support. The Bhāṣya further specifies
that the Teacher is actually present face-to-face. The working witness has
`śeṣa ākṣipate` in the verse; the translation reads `śeṣam` as the object
of `ākṣipate`. The prose likewise prints `śeṣa ākṣipati`.

```text
# tokens: jambū-dvīpe pumān eva saṃmukham buddha-cetanaḥ cintā-mayam kalpa-śate śeṣam ākṣipate hi tat
```

## 4. Grammar

Read *saṃmukham* as the Teacher’s presence. *Buddha-cetanaḥ* gives the Support of
volition. The accusative *cintā-mayam* qualifies the action resumed by *tat*. The
span applies to the remainder.

```nltk-fcfg
% start S
# tokens: jambū-dvīpe pumān eva saṃmukham buddha-cetanaḥ cintā-mayam kalpa-śate śeṣam ākṣipate hi tat
S[SEM=<(?setting & ?projection)>] -> SETTING[SEM=?setting, MARK_ACTION=?ref_mark_action] PROJECTION[SEM=?projection, MARK_ACTION=?ref_mark_action]
SETTING[SEM=<(Place(?mark_action,?jambudvipa) & Agent(?mark_action,?male) & Presence(?mark_action,?face_to_face) & Support(volition,?buddha))>, MARK_ACTION=?mark_action] -> PLACE[CASE=loc, NUM=sg, SEM=?jambudvipa] PERSON[CASE=nom, NUM=sg, SEM=?male] ONLY[FORM=particle] PRESENCE[CASE=acc, NUM=sg, SEM=?face_to_face] SUPPORT[CASE=nom, NUM=sg, SEM=?buddha]
PLACE[CASE=loc, NUM=sg, SEM=<jambudvipa>] -> 'jambū-dvīpe'
PERSON[CASE=nom, NUM=sg, SEM=<male>] -> 'pumān'
ONLY[FORM=particle] -> 'eva'
PRESENCE[CASE=acc, NUM=sg, SEM=<face_to_face>] -> 'saṃmukham'
SUPPORT[CASE=nom, NUM=sg, SEM=<buddha>] -> 'buddha-cetanaḥ'
PROJECTION[SEM=<(FormedBy(?mark_action,?reflection) & Kalpas(?remainder,?hundred))>, MARK_ACTION=?mark_action] -> FORMATION[CASE=acc, NUM=sg, SEM=?reflection] SPAN[CASE=loc, NUM=sg, SEM=?hundred] REMAINDER[CASE=acc, NUM=sg, SEM=?remainder] PROJECTS[FORM=finite] FOR[FORM=particle] RESUME[CASE=acc, NUM=sg, SEM=?mark_action]
FORMATION[CASE=acc, NUM=sg, SEM=<reflection>] -> 'cintā-mayam'
SPAN[CASE=loc, NUM=sg, SEM=<hundred>] -> 'kalpa-śate'
REMAINDER[CASE=acc, NUM=sg, SEM=<remainder>] -> 'śeṣam'
PROJECTS[FORM=finite] -> 'ākṣipate'
FOR[FORM=particle] -> 'hi'
RESUME[CASE=acc, NUM=sg, SEM=<mark_action>] -> 'tat'
```

```nltk-dep
'buddha-cetanaḥ' -> 'jambū-dvīpe' | 'pumān' | 'eva' | 'saṃmukham' | 'ākṣipate'
'ākṣipate' -> 'cintā-mayam' | 'kalpa-śate' | 'śeṣam' | 'hi' | 'tat'
```

## 5. Translation

### Literal Translation
> Only in Jambūdvīpa, as a man, face-to-face with the Teacher and with
> volition taking a Buddha as its Support, does the bodhisattva project the
> reflection-formed remainder of that karma over one hundred kalpas.

### Bhāṣya-informed study translation

> Only in Jambūdvīpa, as a man, with the Teacher present face-to-face and
> volition taking a Buddha as its Support, does the bodhisattva project that
> reflection-formed karma; he projects its remainder over one hundred kalpas.

## 6. Philosophical Translation

> Only in Jambūdvīpa, as a man, with the Teacher present face-to-face and volition taking a Buddha as its Support, does the bodhisattva project that reflection-formed karma; he projects its remainder over one hundred kalpas.

## 7. Technical Vocabulary

- **`Lakṣaṇa-vipāka karma`** — action whose maturation produces the marks;
  the kind of karma carried forward in this verse.
- **`Buddhālambana-cetanā`** — volition taking a Buddha as its Support. The
  Bhāṣya specifies an actually present Teacher, not only a general aspiration
  toward future Buddhahood.
- **`Saṃmukha`** — face-to-face; here the Teacher is present.
- **`Cintāmaya`** — formed through reflection. The Bhāṣya explicitly
  contrasts this with `śrutamaya` and `bhāvanāmaya`.
- **`Śrutamaya`** — formed through hearing; excluded as the mode of this
  particular karma.
- **`Bhāvanāmaya`** — formed through meditative cultivation; also excluded
  as the mode of this particular karma.
- **`Śeṣa`** — the remainder of the accumulation still to be projected.
- **`Kalpaśata`** — one hundred kalpas, the standard period for projecting
  that remainder.
- **`Uttaptavīryatā`** — the exceptionally ardent vigor to which the Bhāṣya
  attributes Śākyamuni's completion in ninety-one kalpas.

## 8. Logical Determination

The commentary assigns the action to reflection among the three sources of wisdom.
It also qualifies the general duration with Śākyamuni’s exceptional vigor. Keep
that exception visible.

```nltk-sem
setting : Place(mark_action,jambudvipa) & Agent(mark_action,male) & Presence(mark_action,face_to_face) & Support(volition,buddha)
projection : FormedBy(mark_action,reflection) & Kalpas(remainder,hundred)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Place(mark_action,jambudvipa) & Agent(mark_action,male) & Presence(mark_action,face_to_face) & Support(volition,buddha)) & (FormedBy(mark_action,reflection) & Kalpas(remainder,hundred))

# THEORY source
# EXPECT source T
FormedBy(mark_action,reflection) & -FormedBy(mark_action,hearing) & -FormedBy(mark_action,cultivation)

# THEORY unvarying_span
# EXPECT unvarying_span F
all x y.(Kalpas(x,y) -> (y = hundred))
```

```nltk-valuation
mark_action => mark_action_d
jambudvipa => jambudvipa_d
male => male_d
face_to_face => face_to_face_d
volition => volition_d
buddha => buddha_d
reflection => reflection_d
remainder => remainder_d
hundred => hundred_d
sakyamuni => sakyamuni_d
ninety_one => ninety_one_d
hearing => hearing_d
cultivation => cultivation_d
Place => {(mark_action_d,jambudvipa_d)}
Agent => {(mark_action_d,male_d)}
Presence => {(mark_action_d,face_to_face_d)}
Support => {(volition_d,buddha_d)}
FormedBy => {(mark_action_d,reflection_d)}
Kalpas => {(remainder_d,hundred_d), (sakyamuni_d,ninety_one_d)}
```

## 9. Interpretive Note

**Translation note.** The Jambūdvīpa rationale, male restriction, direct presence of the Teacher,
the Buddha as volitional Support, the contrast among modes of formation, the
ninety-one-kalpa account, and the earlier teachers' additional claim are
supplied by the Bhāṣya. It says the karma is formed through reflection,
neither through hearing nor through meditative cultivation. It adds that
Śākyamuni's exceptionally ardent vigor removed nine kalpas from the standard
period, so the projection was completed in ninety-one. According to earlier
teachers, natural memory of former births accompanies the later career;
four faults are avoided and two qualities obtained, though this passage does
not identify them.

Here *cetanā* is explicit, and its Support is precisely specified: a Buddha.
The Bhāṣya narrows the relation further by requiring the Teacher's actual
face-to-face presence. This supports the user's interest in volition as an
operative relation: the volition is not merely a private wish or a
self-directed image of the future, but is formed in relation to an actual
Teacher. The source then distinguishes the action's formation through
reflection from hearing and meditative cultivation.

The location, gender, and duration claims remain source-specific. In
particular, the male-only restriction is reported as the Bhāṣya's inherited
doctrine, not generalized as a contemporary or Organon norm. The source
unit runs from the question at `[265|26–27]` through the earlier teachers'
claim at `[266|09–11]`. Its quoted saying is textually rough; the study
does not build an independent inference on its uncertain wording. It stops
before the next question about the merit of the marks.

**Former Philosophical Translation.**
> Mark-producing action is not generated by an isolated image of future
> Buddhahood. The Bhāṣya describes a concrete relation: an actually present
> Teacher is taken as the Support of volition, and reflection forms the karma
> whose maturation will be the marks. The future is being practically
> prepared through a present Support and a specific mode of volition.

## 10. OWL++ Seed

```text
Class: MarkMaturingKarma
Class: ActualTeacherPresent
Class: BuddhaAsSupportOfVolition
Class: ReflectionFormedAction
Class: HearingFormedAction
Class: CultivationFormedAction
Class: ProjectionPeriod

Rule: MarkKarmaProjection
  locus = Jambudvipa
  condition = ActualTeacherPresent
  volitionSupport = Buddha
  formationMode = ReflectionFormedAction
  period = OneHundredKalpas

Rule: ShakyamuniProjection
  condition = ExceptionallyArdentVigor
  period = NinetyOneKalpas

Constraint: FormationMode(MarkMaturingKarma)
  excludes = HearingFormedAction + CultivationFormedAction
```
