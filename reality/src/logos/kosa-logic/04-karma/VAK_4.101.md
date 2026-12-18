# VAK_4.101 — Division of the Dharma Chakra and Communal Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
चक्रभेदः स च मतो जम्बूद्वीपे नवादिभिः ।
कर्मभेदस्त्रिषु द्वीपेष्वष्टभिरधिकैश्च सः ॥ ४.१०१ ॥
```

## 2. Sanskrit (IAST)

```iast
cakrabhedaḥ sa ca mato jambūdvīpe navādibhiḥ /
karmabhedas triṣu dvīpeṣv aṣṭabhir adhikaiś ca saḥ // 4.101 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `cakra-bhedaḥ` | nominative masculine singular compound | division of the Dharma Chakra |
| `saḥ` | nominative masculine singular demonstrative | the Saṅgha division described in the preceding passage |
| `ca` | indeclinable particle | also; links the identification |
| `mataḥ` | nominative masculine singular past passive participle of `√man` | is held to be, is regarded as |
| `jambū-dvīpe` | locative masculine singular | in Jambūdvīpa |
| `nava-ādibhiḥ` | instrumental plural with numeral | with nine or more monks |
| `karma-bhedaḥ` | nominative masculine singular compound | division of communal action |
| `triṣu-dvīpeṣu` | locative masculine plural | in the three continents |
| `aṣṭabhiḥ` | instrumental plural with numeral | with eight |
| `adhikaiḥ` | instrumental masculine plural | additional; more than the stated number |
| `ca` | indeclinable particle | and |
| `saḥ` | nominative masculine singular demonstrative | that second division, `karmabheda` |

Here `karman` in `karmabheda` means the Saṅgha's communal action, not the
divider's culpable action or its later maturation.

```text
# tokens: cakra-bhedaḥ saḥ ca mataḥ jambū-dvīpe nava-ādibhiḥ karma-bhedaḥ triṣu dvīpeṣu aṣṭabhiḥ adhikaiḥ ca saḥ
```

## 4. Grammar

Resolve the first *saḥ* from IV.100. The same noun *bhedaḥ* enters two compounds.
Each receives a place and a minimum number. The force of *ādi* in the first count
reappears in *adhikaiḥ* in the second.

```nltk-fcfg
% start S
# tokens: cakra-bhedaḥ saḥ ca mataḥ jambū-dvīpe nava-ādibhiḥ karma-bhedaḥ triṣu dvīpeṣu aṣṭabhiḥ adhikaiḥ ca saḥ
S[SEM=<(?wheel & ?act)>] -> WHEEL[SEM=?wheel] ACT[SEM=?act]
WHEEL[SEM=<(Where(?wheel,?jambudvipa) & Minimum(?wheel,?nine))>] -> KIND[CASE=nom, NUM=sg, SEM=?wheel] RESUME[CASE=nom, NUM=sg] AND[FORM=particle] HELD[CASE=nom, NUM=sg] PLACE[CASE=loc, NUM=sg, SEM=?jambudvipa] MINIMUM[CASE=ins, NUM=pl, SEM=?nine]
KIND[CASE=nom, NUM=sg, SEM=<wheel>] -> 'cakra-bhedaḥ'
RESUME[CASE=nom, NUM=sg] -> 'saḥ'
AND[FORM=particle] -> 'ca'
HELD[CASE=nom, NUM=sg] -> 'mataḥ'
PLACE[CASE=loc, NUM=sg, SEM=<jambudvipa>] -> 'jambū-dvīpe'
MINIMUM[CASE=ins, NUM=pl, SEM=<nine>] -> 'nava-ādibhiḥ'
ACT[SEM=<(Where(?communal,?three_continents) & Minimum(?communal,?eight))>] -> COMMUNAL[CASE=nom, NUM=sg, SEM=?communal] THREE[CASE=loc, NUM=pl, SEM=?three_continents] CONTINENTS[CASE=loc, NUM=pl] EIGHT[CASE=ins, NUM=pl, SEM=?eight] MORE[CASE=ins, NUM=pl] PLUS[FORM=particle] THAT[CASE=nom, NUM=sg]
COMMUNAL[CASE=nom, NUM=sg, SEM=<communal>] -> 'karma-bhedaḥ'
THREE[CASE=loc, NUM=pl, SEM=<three_continents>] -> 'triṣu'
CONTINENTS[CASE=loc, NUM=pl] -> 'dvīpeṣu'
EIGHT[CASE=ins, NUM=pl, SEM=<eight>] -> 'aṣṭabhiḥ'
MORE[CASE=ins, NUM=pl] -> 'adhikaiḥ'
PLUS[FORM=particle] -> 'ca'
THAT[CASE=nom, NUM=sg] -> 'saḥ'
```

```nltk-dep
'mataḥ' -> 'cakra-bhedaḥ' | 'saḥ' | 'ca' | 'jambū-dvīpe' | 'nava-ādibhiḥ' | 'karma-bhedaḥ'
'karma-bhedaḥ' -> 'triṣu' | 'dvīpeṣu' | 'aṣṭabhiḥ' | 'adhikaiḥ' | 'ca' | 'saḥ'
```

## 5. Translation

### Literal Translation
> That is held to be division of the wheel in Jambūdvīpa with nine or more;
> division of communal action occurs in the three continents with eight or
> more.

### Bhāṣya-informed study translation

> That Saṅgha division is held to be division of the Dharma Chakra in
> Jambūdvīpa with nine or more monks; division of communal action occurs in
> the three continents where the Teaching exists, with eight or more monks.

## 6. Philosophical Translation

> That is held to be division of the wheel in Jambūdvīpa with nine or more; division of communal action occurs in the three continents with eight or more.

## 7. Technical Vocabulary

- **`Cakrabheda`** — division of the Dharma Chakra. The Bhāṣya explains
  that the Buddha's Dharma Chakra is divided through displacement of the
  operation of the Path.
- **`Mārgapravṛtti-viṣṭhāpana`** — displacement or disruption of the
  Path's operation; the Bhāṣya's stated ground for identifying this
  Saṅgha division as `cakrabheda`.
- **`Karmabheda`** — division of communal action. In this compound,
  *karman* refers to the Saṅgha's communal act, not to a culpable action
  and its maturation.
- **`Sīmā`** — the shared boundary within which separate performance of
  communal actions constitutes the second type of division.
- **`Navādibhiḥ` / `aṣṭābhir adhikaiḥ`** — nine or more for
  `cakrabheda`; eight or more for `karmabheda`. The Bhāṣya explains the
  former as eight monks constituting a Saṅgha plus a ninth divider; it
  does not specify equal factions or derive the latter as four plus four.

## 8. Logical Determination

Eight monks can form the two parties. In division of the Wheel the Bhāṣya counts a
ninth, the divider. Test only the numerical condition here. IV.102 supplies
further restrictions.

```nltk-sem
wheel : Where(wheel,jambudvipa) & Minimum(wheel,nine)
act : Where(communal,three_continents) & Minimum(communal,eight)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Where(wheel,jambudvipa) & Minimum(wheel,nine)) & (Where(communal,three_continents) & Minimum(communal,eight))

# THEORY lower_bound
# EXPECT lower_bound T
Enough(wheel,nine) & Enough(wheel,ten)

# THEORY same_threshold
# EXPECT same_threshold F
Enough(communal,eight) & Enough(wheel,eight)
```

```nltk-valuation
wheel => wheel_d
jambudvipa => jambudvipa_d
nine => nine_d
communal => communal_d
three_continents => three_continents_d
eight => eight_d
ten => ten_d
Where => {(wheel_d,jambudvipa_d), (communal_d,three_continents_d)}
Minimum => {(wheel_d,nine_d), (communal_d,eight_d)}
Enough => {(communal_d,eight_d), (communal_d,nine_d), (wheel_d,nine_d), (wheel_d,ten_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya specifies that the first count comprises eight monks who
constitute a Saṅgha and a ninth who divides it. Two parties must be
represented, but their relative size is not specified. For the second
division, the source gives eight or more monks without further deriving
their distribution. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: The division of the Dharma Chakra described in the preceding verses is held to be wheel-division in Jambūdvīpa with nine or more monks; division of communal action occurs in the three continents where the Teaching is established, with eight or more monks.

This passage gives a concrete test for the emerging BEP-protocol reading:
it distinguishes what is divided—the Dharma Chakra's Path-operation or
communal action—and, for `karmabheda`, specifies the shared boundary in
which that action is divided. This is a useful local structural relation,
not yet a complete Base–Essence–Principle mapping of dependent arising.

The source unit begins with the explanation at `[261|23]` after the
reunion statement of 4.100 and ends with the kārikā at `[262|09]`. It
stops before the next question, on the six times when `cakrabheda` does
not occur, at `[262|10]`. The witness phrase `cakrādaścocyate` is
retained and interpreted by context as naming both wheel-division and
Saṅgha-division.

**Former Philosophical Translation.**
> Collective division has distinct forms. In one, the operation of the Path
> within the Dharma Chakra is displaced; in the other, communal action is
> performed in a divided manner within one shared boundary. The two forms
> differ in what is divided, where they occur, and the stated minimum
> number of monks.

## 10. OWL++ Seed

```text
Class: SaṅghaDivision
Class: DharmaChakraDivision
Class: CommunalActionDivision
Class: Monk
Class: Saṅgha
Class: Sīmā
Class: PathOperation

ObjectProperty: occursIn
  Domain: SaṅghaDivision
ObjectProperty: divides
  Domain: Monk
  Range: Saṅgha
ObjectProperty: performedWithin
  Domain: CommunalActionDivision
  Range: Sīmā
ObjectProperty: displaces
  Domain: DharmaChakraDivision
  Range: PathOperation

Rule: DharmaChakraDivision
  type = DharmaChakraDivision
  occursIn = Jambūdvīpa
  participants >= 9
  structure = eightMonksConstituteSaṅgha + ninthDivider
  requires = twoParties

Rule: CommunalActionDivision
  type = CommunalActionDivision
  communalAction = separatelyPerformedWithinOneSīmā
  occursIn = ThreeContinentsWhereTeachingExists
  participants >= 8
  groupDistribution = unspecified
```
