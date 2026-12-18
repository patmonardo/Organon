# VAK_4.100 — Who Divides the Saṅgha and When

## 1. Sanskrit (Devanāgarī)

```sanskrit
भिक्षुर्दृक्चरितो वृत्ती भिनत्त्यन्यत्र बालिशान् ।
शास्तृमार्गान्तरक्षान्तौ भिन्नो न विवसत्यसौ ॥ ४.१०० ॥
```

## 2. Sanskrit (IAST)

```iast
bhikṣur dṛkcarito vṛttī bhinatty anyatra bāliśān /
śāstṛmārgāntarakṣāntau bhinno na vivasaty asau // 4.100 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `bhikṣuḥ` | nominative masculine singular | the monk who effects the division |
| `dṛk-caritaḥ` | nominative masculine singular compound | governed in conduct by view |
| `vṛttī` | nominative masculine singular, `-in` stem | established in conduct; the Bhāṣya contrasts this with broken conduct |
| `bhinatti` | third-person singular present of `√bhid` | divides |
| `anyatra` | indeclinable adverb | elsewhere than where the Blessed One is present |
| `bāliśān` | accusative masculine plural | the immature persons who are divided |
| `śāstṛ-antara-mārga-antara-kṣāntau` | locative singular compound | upon acceptance of another teacher and another path |
| `bhinnaḥ` | nominative masculine singular past passive participle | divided; said of the Saṅgha |
| `na` | negative particle | negates the duration expressed by `vivasati` |
| `vivasati` | third-person singular present of `vi-√vas` | spends the night in the divided state |
| `asau` | nominative masculine singular demonstrative | that divided Saṅgha |

The witness's preceding `du kvacarito` is damaged; the Bhāṣya's explicit
`dṛṣṭicarita` supports the normalized `dṛkcarito`. The witness reads
`vṛttī` clearly, while its precise force is informed by the prose contrast
with broken conduct.

```text
# tokens: bhikṣuḥ dṛk-caritaḥ vṛttī bhinatti anyatra bāliśān śāstṛ-mārga-antara-kṣāntau bhinnaḥ na vivasati asau
```

## 4. Grammar

*Bhinatti* takes the monk as subject and ordinary persons as object. With
*bhinnaḥ* the subject changes to the community. The locative names the moment of
acceptance. The last pronoun refers to the community whose division must end
before morning.

```nltk-fcfg
% start S
# tokens: bhikṣuḥ dṛk-caritaḥ vṛttī bhinatti anyatra bāliśān śāstṛ-mārga-antara-kṣāntau bhinnaḥ na vivasati asau
S[SEM=<(?divider & ?threshold & ?limit)>] -> DIVIDER[SEM=?divider] THRESHOLD[SEM=?threshold, COMMUNITY=?ref_community] LIMIT[SEM=?limit, COMMUNITY=?ref_community]
DIVIDER[SEM=<(Requires(?monk,?view_led) & Requires(?monk,?upright) & Divides(?monk,?ordinary,?away))>] -> MONK[CASE=nom, NUM=sg, SEM=?monk] DISPOSITION[CASE=nom, NUM=sg, SEM=?view_led] CONDUCT[CASE=nom, NUM=sg, SEM=?upright] DIVIDES[FORM=finite] ELSEWHERE[FORM=adverb, SEM=?away] PERSONS[CASE=acc, NUM=pl, SEM=?ordinary]
MONK[CASE=nom, NUM=sg, SEM=<monk>] -> 'bhikṣuḥ'
DISPOSITION[CASE=nom, NUM=sg, SEM=<view_led>] -> 'dṛk-caritaḥ'
CONDUCT[CASE=nom, NUM=sg, SEM=<upright>] -> 'vṛttī'
DIVIDES[FORM=finite] -> 'bhinatti'
ELSEWHERE[FORM=adverb, SEM=<away>] -> 'anyatra'
PERSONS[CASE=acc, NUM=pl, SEM=<ordinary>] -> 'bāliśān'
THRESHOLD[SEM=<(RequiresAcceptance(?community,?new_teacher) & RequiresAcceptance(?community,?new_path))>, COMMUNITY=?community] -> ACCEPTANCE[CASE=loc, NUM=sg, SEM=?new_teacher, SECOND=?new_path] DIVIDED[CASE=nom, NUM=sg, SEM=?community]
ACCEPTANCE[CASE=loc, NUM=sg, SEM=<new_teacher>, SECOND=<new_path>] -> 'śāstṛ-mārga-antara-kṣāntau'
DIVIDED[CASE=nom, NUM=sg, SEM=<community>] -> 'bhinnaḥ'
LIMIT[SEM=<(-StaysDividedOvernight(?community))>, COMMUNITY=?community] -> NEG[FORM=particle] OVERNIGHT[FORM=finite] RESUME[CASE=nom, NUM=sg, SEM=?community]
NEG[FORM=particle] -> 'na'
OVERNIGHT[FORM=finite] -> 'vivasati'
RESUME[CASE=nom, NUM=sg, SEM=<community>] -> 'asau'
```

```nltk-dep
'bhinatti' -> 'bhikṣuḥ' | 'dṛk-caritaḥ' | 'vṛttī' | 'anyatra' | 'bāliśān' | 'bhinnaḥ' | 'vivasati'
'bhinnaḥ' -> 'śāstṛ-mārga-antara-kṣāntau'
'vivasati' -> 'na' | 'asau'
```

## 5. Translation

### Literal Translation
> A monk governed by view and established in conduct divides the immature
> elsewhere. Upon acceptance of another teacher and another path, the Saṅgha
> is divided; that Saṅgha does not spend the night divided.

### Bhāṣya-informed study translation

> A monk governed by view and established in conduct divides ordinary persons
> away from the Blessed One's presence. The Saṅgha is divided when they accept
> another teacher and another path; it is reunited before that night passes.

## 6. Philosophical Translation

> A monk governed by view and established in conduct divides the immature elsewhere. Upon acceptance of another teacher and another path, the Saṅgha is divided; that Saṅgha does not spend the night divided.

## 7. Technical Vocabulary

- **`Dṛk-carita` / `dṛṣṭi-carita`** — governed in conduct by view; the
  Bhāṣya contrasts this with conduct governed by craving
  (`tṛṣṇā-carita`).
- **`Vṛttī` / `bhinnavṛtta`** — `vṛttī` is legible in the witness. The
  Bhāṣya contrasts proper standing with broken conduct and explains that
  the latter's words would not be accepted (`anādeyavākya`).
- **`Bāliśa` / `pṛthagjana`** — the immature, glossed as ordinary persons.
  Noble persons are excluded; a reported view also excludes those who
  have attained `kṣānti`.
- **`Kṣānti`** — in `śāstṛmārgāntarakṣāntau`, acceptance of another
  teacher and another path. Do not conflate this compound with the
  Bhāṣya's separate reference to recipients who have attained `kṣānti`.
- **`Na vivasati`** — the divided Saṅgha does not spend the night divided;
  the Bhāṣya says it is necessarily reunited before the night passes.

## 8. Logical Determination

A proposal and its acceptance are different events. Compare hearers who have only
heard the proposal with those who have accepted both parts. The last clause limits
the duration of the division.

```nltk-sem
divider : Requires(monk,view_led) & Requires(monk,upright) & Divides(monk,ordinary,away)
threshold : RequiresAcceptance(community,new_teacher) & RequiresAcceptance(community,new_path)
limit : -StaysDividedOvernight(community)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Requires(monk,view_led) & Requires(monk,upright) & Divides(monk,ordinary,away)) & (RequiresAcceptance(community,new_teacher) & RequiresAcceptance(community,new_path)) & (-StaysDividedOvernight(community))

# THEORY both_accepted
# EXPECT both_accepted T
Accepts(adherents,new_teacher) & Accepts(adherents,new_path)

# THEORY hearing_suffices
# EXPECT hearing_suffices F
all x.(Hears(x) -> Accepts(x,new_path))
```

```nltk-valuation
monk => monk_d
view_led => view_led_d
upright => upright_d
ordinary => ordinary_d
away => away_d
community => community_d
new_teacher => new_teacher_d
new_path => new_path_d
listeners => listeners_d
adherents => adherents_d
Requires => {(monk_d,view_led_d), (monk_d,upright_d)}
Divides => {(monk_d,ordinary_d,away_d)}
RequiresAcceptance => {(community_d,new_teacher_d), (community_d,new_path_d)}
StaysDividedOvernight => {}
Hears => {listeners_d, adherents_d}
Accepts => {(adherents_d,new_teacher_d), (adherents_d,new_path_d)}
```

## 9. Interpretive Note

**Translation note.** The witness's `bhikṣurdu kvacarito vṛttī` at `[261|09]` is damaged around
`dṛkcarito`; `vṛttī` itself is legible. The Bhāṣya's `dṛṣṭicarita` supports
the normalized anchor above. The opening prose question's `bhanatti` is
normalized to `bhinatti`. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: A monk governed by view and established in conduct divides the immature elsewhere. Upon acceptance of another teacher and another path, the Saṅgha is divided; that Saṅgha does not spend the night divided. The Bhāṣya specifies that the monk is not governed by craving or of broken conduct, that the division occurs away from the Blessed One's presence, and that reunion is necessary before the night has passed.

The source unit runs from the question at `[261|07–08]` through the
reunion statement at `[261|23]`; it stops before the next statement,
`cakrabhedaḥ`, at `[261|24]`. Its focus is the agent, recipients, and
recognition conditions of this form of Saṅgha division. The damaged
`dṛkcarito` reading and the normalization of `bhanatti` to `bhinatti` are
marked in the paired study. The discussion distinguishes this collective
result from 4.99's culpable verbal action without inserting *cetanā* where
the passage does not name it.

**Former Philosophical Translation.**
> A collective division is completed not by the divider's standing or
> utterance alone, but when susceptible members accept both a different
> teacher and a different path. This recognized alternative establishes a
> temporary non-concord in the Saṅgha, which is necessarily repaired before
> the night has passed.

## 10. OWL++ Seed

```text
Class: Monk
Class: ViewGovernedConduct
Class: BrokenConduct
Class: Saṅgha
Class: SaṅghaDivision
Class: SusceptibleRecipient
Class: Teacher
Class: Path

ObjectProperty: divides
  Domain: Monk
  Range: Saṅgha
ObjectProperty: acceptsTeacher
  Domain: SusceptibleRecipient
  Range: Teacher
ObjectProperty: acceptsPath
  Domain: SusceptibleRecipient
  Range: Path
ObjectProperty: occursAwayFrom
  Domain: SaṅghaDivision
  Range: BlessedOnePresence
ObjectProperty: reunitedBefore
  Domain: SaṅghaDivision
  Range: NightElapsed

Rule: CompletedSaṅghaDivision
  agent = Monk
  conduct = ViewGovernedConduct
  conduct != BrokenConduct
  location = AwayFromBlessedOnePresence
  recipients = SusceptibleRecipient
  acceptsTeacher = TeacherOtherThanTathāgata
  acceptsPath = PathOtherThanTathāgataTeaching
  result = SaṅghaDivision
  reunion = BeforeNightElapsed
```
