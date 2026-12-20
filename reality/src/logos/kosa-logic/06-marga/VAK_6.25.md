# VAK_6.25 — Uncontaminated Dharma-Knowing-Acceptance

## 1. Sanskrit (Devanāgarī)

```sanskrit
श्रुतचिन्तामयं त्रीणि कर्माण्याक्षिप्यते नृषु ।
लौकिकेभ्योऽग्रधर्मेभ्यो धर्मक्षान्तिरनास्रवा ॥ ६.२५ ॥
```

## 2. Sanskrit (IAST)

```text
śrutacintāmayaṃ trīṇi karmāṇy ākṣipyate nṛṣu |
laukikebhyo 'gradharmebhyo dharmakṣāntir anāsravā || 6.25 ||
```

The two lines answer questions from different points in the
commentary. The first completes the inquiry into *mokṣabhāgīyam*
in 6.24. The second resumes the order of direct realization.

Compare `vakobhau.txt`, lines 1054–1055, and [Pradhan, p. 349,
VI.25](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=184).
[Gokhale, p. 94, VI.26](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
reads *triṣu* where our text has *nṛṣu*. The prose contains
both determinations, “among humans” and “on three continents.”

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *śruta-cintā-mayam* | neuter nominative singular | formed through hearing or reflection |
| *trīṇi* | neuter nominative plural | three |
| *karmāṇi* | neuter nominative plural | kinds of action |
| *ākṣipyate* | present passive third singular of ā-√kṣip | is projected |
| *nṛṣu* | masculine locative plural of nṛ | among humans |
| *laukikebhyaḥ* | masculine ablative plural | mundane |
| *agra-dharmebhyaḥ* | masculine ablative plural | after the Highest Dharmas |
| *dharma-kṣāntiḥ* | feminine nominative singular | Dharma-Acceptance |
| *anāsravā* | feminine nominative singular | free of influx |

```text
# tokens: śruta-cintā-mayam trīṇi karmāṇi ākṣipyate nṛṣu laukikebhyaḥ agra-dharmebhyaḥ dharma-kṣāntiḥ anāsravā
```

## 4. Grammar

**Resuming the singular.** The commentary supplies *mokṣabhāgīyam*
for *śrutacintāmayam*. Its explicit exclusion of *bhāvanāmayam*
distinguishes the sources of formation. The question *kati karmāṇi?*
accounts for the intervening plural. The neuter forms admit either
nominative or accusative in isolation. Here we take them as a
self-contained nominal answer. *Tat tv etat* returns us to the
singular subject of *ākṣipyate*. In *karmāṇy ākṣipyate* the final
*i* becomes *y* before *ā*.

**Changing subjects.** In *laukikebhyo ’gradharmebhyo* the first
*o* precedes elided *a*, the second precedes voiced *dh*. The two
ablatives go together. The gloss *anantaram* fixes immediate
succession and *utpadyate* supplies the new verb. Before *a*,
*kṣāntiḥ* becomes *kṣāntir*. The long final *ā* of *anāsravā*
agrees with this new subject.

The chart carries the singular root across the question about
action. The dependency tree attaches the second clause to the
only overt finite verb for continuity of the verse. Its nominal
head takes the ablative phrase locally.

```nltk-fcfg
% start S
# tokens: śruta-cintā-mayam trīṇi karmāṇi ākṣipyate nṛṣu laukikebhyaḥ agra-dharmebhyaḥ dharma-kṣāntiḥ anāsravā
S[SEM=<(?prior & ?entry)>] -> PRIOR[SEM=?prior] ENTRY[SEM=?entry]
PRIOR[SEM=<(?formed(liberationroot) & ?count(liberationroot) & ?project(liberationroot,?where))>] -> FORMED[CASE=nom,GEN=n,NUM=?s,SEM=?formed] ANSWER[SEM=?count] PROJECT[NUM=?s,VOICE=pass,SEM=?project] WHERE[CASE=loc,NUM=pl,SEM=?where]
ANSWER[SEM=<\x.?kinds(x,?n)>] -> THREE[CASE=nom,NUM=?p,GEN=?g,SEM=?n] ACTION[CASE=nom,NUM=?p,GEN=?g,SEM=?kinds]
ENTRY[SEM=<(?mundane(?source) & ImmediateAfter(?new,?source) & ?pure(?new))>] -> MUNDANE[CASE=abl,NUM=?p,SEM=?mundane] SOURCE[CASE=abl,NUM=?p,SEM=?source] ACCEPT[CASE=nom,GEN=?g,NUM=?s,SEM=?new] PURE[CASE=nom,GEN=?g,NUM=?s,SEM=?pure]
FORMED[CASE=nom,GEN=n,NUM=sg,SEM=<\x.(FormedThrough(x,hearing) & FormedThrough(x,reflection))>] -> 'śruta-cintā-mayam'
THREE[CASE=nom,GEN=n,NUM=pl,SEM=<three>] -> 'trīṇi'
ACTION[CASE=nom,GEN=n,NUM=pl,SEM=<\x y.ActionCount(x,y)>] -> 'karmāṇi'
PROJECT[NUM=sg,VOICE=pass,SEM=<\x y.ProjectedAmong(x,y)>] -> 'ākṣipyate'
WHERE[CASE=loc,NUM=pl,SEM=<humans>] -> 'nṛṣu'
MUNDANE[CASE=abl,NUM=pl,SEM=<\x.Mundane(x)>] -> 'laukikebhyaḥ'
SOURCE[CASE=abl,NUM=pl,SEM=<highest>] -> 'agra-dharmebhyaḥ'
ACCEPT[CASE=nom,GEN=f,NUM=sg,SEM=<acceptance>] -> 'dharma-kṣāntiḥ'
PURE[CASE=nom,GEN=f,NUM=sg,SEM=<\x.InfluxFree(x)>] -> 'anāsravā'
```

```nltk-dep
'ākṣipyate' -> 'śruta-cintā-mayam' | 'karmāṇi' | 'nṛṣu' | 'dharma-kṣāntiḥ'
'karmāṇi' -> 'trīṇi'
'dharma-kṣāntiḥ' -> 'agra-dharmebhyaḥ' | 'anāsravā'
'agra-dharmebhyaḥ' -> 'laukikebhyaḥ'
```

## 5. Translation

### Literal Translation

> [It is] formed through hearing or reflection. Three actions.
> [It] is projected among humans. After the mundane Highest
> Dharmas [arises] uncontaminated Dharma-Acceptance.

### Bhāṣya-informed study translation

> The root conducive to liberation is formed through hearing or reflection.
> It admits three kinds of action and is projected among humans.
> Immediately after the Highest Mundane Dharmas arises uncontaminated
> Acceptance of Dharma-Knowing.

## 6. Philosophical Translation

A person gives one portion of food. What makes this act bear on
liberation? The answer turns on the resolve that embraces the act.
The force of aspiration can reach into bodily and verbal action.
This is why mental action has priority even where all three count.

The second line moves from the direction given to action to the
entry into certainty. Here the first Acceptance bears the name
of the Knowing to which it leads. What it takes as Support is
already quite definite, the suffering of the Desire Realm.

## 7. Technical Vocabulary

- **Ākṣepa** — projection of the root conducive to liberation.
- **Praṇidhāna** — the resolve that can embrace bodily and verbal action.
- **Dharmajñānakṣānti** — Acceptance named through the Dharma-Knowing that follows.
- **Niyāmāvakrānti** — entry into certainty concerning rightness.

## 8. Logical Determination

*FormedThrough* lists admissible sources for the class of roots.
An individual root may arise through either. The model distinguishes
the preparatory Acceptance of 6.23 from the new Acceptance. It also
indexes each proposed account of the removal of ordinary status,
so the three proposals can be examined separately.

```nltk-sem
formation : (FormedThrough(liberationroot,hearing) & FormedThrough(liberationroot,reflection))
projection : (ActionCount(liberationroot,three) & ProjectedAmong(liberationroot,humans))
entry : (Mundane(highest) & ImmediateAfter(acceptance,highest) & InfluxFree(acceptance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FormedThrough(liberationroot,hearing) & FormedThrough(liberationroot,reflection) & ActionCount(liberationroot,three) & ProjectedAmong(liberationroot,humans) & Mundane(highest) & ImmediateAfter(acceptance,highest) & InfluxFree(acceptance))
# THEORY action
# EXPECT action T
(-FormedThrough(liberationroot,cultivation) & Primary(mental) & EmbracedBy(bodily,resolve) & EmbracedBy(verbal,resolve))
# THEORY threshold
# EXPECT threshold T
(Mundane(preparatory) & -InfluxFree(preparatory) & -Mundane(acceptance) & Support(acceptance,desiresuffering) & NamedFor(acceptance,knowing))
# THEORY timing
# EXPECT timing T
(NobleAt(arisen) & all x.(FutureFunction(acceptance,x) <-> (x = removal)))
# THEORY accounts
# EXPECT accounts T
(all x.(Assigns(first,x) <-> (x = acceptance)) & all x.(Assigns(second,x) <-> (x = highest)) & all x.(Assigns(third,x) <-> ((x = highest) | (x = acceptance))))
```

```nltk-valuation
liberationroot => liberationroot
hearing => hearing
reflection => reflection
three => three
humans => humans
highest => highest
acceptance => acceptance
cultivation => cultivation
mental => mental
bodily => bodily
verbal => verbal
resolve => resolve
preparatory => preparatory
desiresuffering => desiresuffering
knowing => knowing
arisen => arisen
removal => removal
first => first
second => second
third => third
FormedThrough => {(liberationroot,hearing),(liberationroot,reflection)}
ActionCount => {(liberationroot,three)}
ProjectedAmong => {(liberationroot,humans)}
Mundane => {highest,preparatory}
ImmediateAfter => {(acceptance,highest)}
InfluxFree => {acceptance}
Primary => {mental}
EmbracedBy => {(bodily,resolve),(verbal,resolve)}
Support => {(acceptance,desiresuffering)}
NamedFor => {(acceptance,knowing)}
NobleAt => {arisen}
FutureFunction => {(acceptance,removal)}
Assigns => {(first,acceptance),(second,highest),(third,highest),(third,acceptance)}
```

## 9. Interpretive Note

In 6.19 the question was what is cultivated for the future.
Here the question is what an Acceptance still future can do.
The restrictive *etad eva ... nānyat* makes the difference
precise. The first explanation allows it just one function
at the point of arising, the removal of ordinary status.

## 10. OWL++ Seed

```text
Class: LiberationConduciveRoot
Class: HearingBornPrajñā
Class: ReflectionBornPrajñā
Class: BodilyAction
Class: VerbalAction
Class: MentalAction
Class: HumanBirthSetting
Class: HighestMundaneDharma
Class: DharmaKnowingAcceptance
  SanskritLabel: dharmajñānakṣānti
Class: UncontaminatedDharma
Class: EntryIntoNobleOrder
  SanskritLabel: niyāmāvakrānti
Class: OrdinaryPerson
Class: NoblePerson

ObjectProperty: formedThrough
ObjectProperty: expressedThrough
ObjectProperty: primarilyExpressedThrough
ObjectProperty: firstProjectedIn
ObjectProperty: immediatelyPrecedes
ObjectProperty: hasPurityStatus
ObjectProperty: constitutesEntryInto
ObjectProperty: transformsStatusTo

LiberationConduciveRoot Facts:
  formedThrough HearingBornPrajñā
  formedThrough ReflectionBornPrajñā
  expressedThrough BodilyAction
  expressedThrough VerbalAction
  expressedThrough MentalAction
  primarilyExpressedThrough MentalAction
  firstProjectedIn HumanBirthSetting

HighestMundaneDharma immediatelyPrecedes DharmaKnowingAcceptance

DharmaKnowingAcceptance Facts:
  hasPurityStatus UncontaminatedDharma
  constitutesEntryInto EntryIntoNobleOrder
  transformsStatusTo NoblePerson

Constraint: No preparatory stage intervenes between HighestMundaneDharma and DharmaKnowingAcceptance.
Constraint: DharmaKnowingAcceptance is uncontaminated and is not merely a stronger mundane preparation.
Constraint: Acceptance and its succeeding Knowing are genetically related but not identical functions.
BhāṣyaAlternatives: OrdinaryPerson status is displaced by Acceptance, HighestMundaneDharma, or both.
```
