# VAK_5.69 — Present Possession of the Parijñās

## 1. Sanskrit (Devanāgarī)

```sanskrit
नैकया पञ्चभिर्यावद्दर्शनस्थः समन्वितः ।
भावनास्थः पुनः षड्भिरे्कया वा द्वयेन वा ॥ ५.६९ ॥
```

## 2. Sanskrit (IAST)

```text
naikayā pañcabhiryāvad darśanasthaḥ samanvitaḥ |
bhāvanāsthaḥ punaḥ ṣaḍbhir ekayā vā dvayena vā || 5.69 ||
```

VAK 5.69 changes the question from the constitution and production of the
nine parijñās to present possession: who, at which Path-state, is endowed with
how many?

**Textual caution.** The Devanāgarī witness transmits `षड्भिरे्कया`, while the
IAST and syntax resolve the phrase as `ṣaḍbhir ekayā`, “with six, or with
one.” The witness is preserved verbatim rather than silently regularized.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `na` | negation | not, none |
| `ekayā` | instrumental singular feminine | with one parijñā |
| `pañcabhiḥ` | instrumental plural | with five parijñās |
| `yāvat` | limit particle | as far as, up through |
| `darśanasthaḥ` | nominative singular masculine compound | one standing in the Path of Seeing |
| `samanvitaḥ` | nominative singular masculine past passive participle of `sam-anu-√i` | endowed with, presently possessed of |
| `bhāvanāsthaḥ` | nominative singular masculine compound | one standing in the Path of Cultivation |
| `punaḥ` | contrastive connective | but, in turn |
| `ṣaḍbhiḥ` | instrumental plural | with six parijñās |
| `ekayā vā` | instrumental singular plus particle | or with one |
| `dvayena vā` | instrumental singular neuter collective expression | or with two |

The understood noun after every numeral is `parijñā`. The governing relation
is current endowment, not the historical occurrence of every prior attainment.

```text
# tokens: na ekayā pañcabhiḥ yāvat darśanasthaḥ samanvitaḥ bhāvanāsthaḥ punaḥ ṣaḍbhiḥ ekayā vā dvayena vā
```

## 4. Grammar

**Separate *naikayā*.** In isolation *na ekayā* can leave us wondering
whether one is excluded. The question is “endowed with how many?” The prose
starts with “not even one.” *Yāvat* gives the upper limit, *pañcabhiḥ*, with
five. Both numerals are instrumental with *samanvitaḥ*.

Carry *samanvitaḥ* into the second line. The repeated *vā* marks
alternatives. *Dvayena* is an instrumental singular because the word means
“a pair.” It counts two completions.

```nltk-fcfg
% start S
# tokens: na ekayā pañcabhiḥ yāvat darśanasthaḥ samanvitaḥ bhāvanāsthaḥ punaḥ ṣaḍbhiḥ ekayā vā dvayena vā
S[SEM=<(?s0 & ?s1)>] -> SEEING[SEM=?s0] PRACTICE[SEM=?s1]
SEEING[SEM=<(Initial(?seeing,zero) & Limit(?seeing,?five))>] -> NEG ONE[CASE=ins,NUM=sg,GEN=f] FIVE[CASE=ins,NUM=pl,SEM=?five] LIMIT ONSEEING[CASE=nom,NUM=sg,GEN=m,SEM=?seeing] ENDOWED[CASE=nom,NUM=sg,GEN=m]
PRACTICE[SEM=<(Possible(?cultivation,?six) & Possible(?cultivation,?one) & Possible(?cultivation,?two))>] -> ONCULTIVATION[CASE=nom,NUM=sg,GEN=m,SEM=?cultivation] THEN SIX[CASE=ins,NUM=pl,SEM=?six] ONE[CASE=ins,NUM=sg,GEN=f,SEM=?one] OR PAIR[CASE=ins,NUM=sg,GEN=n,SEM=?two] OR
NEG -> 'na'
FIVE[CASE=ins,NUM=pl,SEM=<five>] -> 'pañcabhiḥ'
LIMIT -> 'yāvat'
ONSEEING[CASE=nom,NUM=sg,GEN=m,SEM=<seeing>] -> 'darśanasthaḥ'
ENDOWED[CASE=nom,NUM=sg,GEN=m] -> 'samanvitaḥ'
ONCULTIVATION[CASE=nom,NUM=sg,GEN=m,SEM=<cultivation>] -> 'bhāvanāsthaḥ'
THEN -> 'punaḥ'
SIX[CASE=ins,NUM=pl,SEM=<six>] -> 'ṣaḍbhiḥ'
ONE[CASE=ins,NUM=sg,GEN=f,SEM=<one>] -> 'ekayā'
OR -> 'vā'
PAIR[CASE=ins,NUM=sg,GEN=n,SEM=<two>] -> 'dvayena'
```

```nltk-dep
'samanvitaḥ' -> 'bhāvanāsthaḥ' | 'na' | 'ekayā' | 'pañcabhiḥ' | 'yāvat' | 'darśanasthaḥ'
'bhāvanāsthaḥ' -> 'punaḥ' | 'ṣaḍbhiḥ' | 'ekayā' | 'vā' | 'dvayena'
```

## 5. Translation

### Literal Translation

> On Seeing one is endowed with none, then up to five. On Cultivation one is
> endowed with six, or with one, or with a pair.

### Bhāṣya-informed study translation

> On the Path of Seeing one possesses no *parijñā* at first, then one
> through five. On the Path of Cultivation one can possess six, one or two,
> depending on the dispassion attained or lost and the fruit attained.

## 6. Philosophical Translation

> The history of liberating events and the practitioner's present possession-
> state are not the same account. During seeing, completed abandonments become
> countable in an exact sequence from zero through five; entry into cultivation
> establishes six. Later states may be technically represented by one or two
> parijñās without the lower number by itself implying loss or regression.
> Cardinality receives its meaning only from the identity and scope of the
> completed abandonments presently possessed.

The verse establishes the state-indexed counts; it does not yet provide the
principle explaining their later consolidation.

## 7. Technical Vocabulary

**`Samanvāgata` — endowed with or presently possessed of**

The governing relation. It distinguishes current technical possession from
the historical production of an abandonment or acquisition of disconnection.

**`Darśanastha` — standing in the Path of Seeing**

The context of the exact zero-to-five sequence. Counts change at determinate
moments of Knowing, not by an unlocated gradual accumulation.

**The seeing-stage sequence**

```text
through samudaya-dharmajñāna-kṣānti   → 0
samudaya-dharmajñāna                   → 1
samudaya-anvayajñāna                   → 2
nirodha-dharmajñāna                    → 3
nirodha-anvayajñāna                    → 4
mārga-dharmajñāna                      → 5
```

This sequence confirms the completion threshold established in VAK 5.68.

**`Bhāvanāstha` — standing in the Path of Cultivation**

At `mārga-anvayajñāna` the noble practitioner is treated as cultivation-
standing and possesses six seeing-abandonment parijñās, provided Desire Realm
dispassion has not been attained or has been lost.

**`Kāmavairāgya` — dispassion from the Desire Realm**

Whether obtained earlier or later, its relevant possession-state is one:
`avarabhāgīya-prahāṇa-parijñā`, abandonment of the lower fetters. The
same one remains in the stated fall through a Form Realm paryavasthāna.

**Arhatship**

The arhat is endowed with one parijñā of a different and terminal scope:
`sarva-saṃyojana-paryādāna-parijñā`, complete exhaustion of all fetters.

**`Rūpavairāgya` — dispassion from the Form Realm**

Its possession-state comprises two:

```text
avarabhāgīya-prahāṇa-parijñā
rūparāga-kṣaya-parijñā
```

These two remain even after the stated fall through a Formless Realm
paryavasthāna. The running Sanskrit prints `prahīṇo 'pi` here;
“fall” follows the preceding `parihīṇo 'pi` case and the
Chinese Kośa parallel, rather than silently normalizing that reading.

**`Paryavasthāna` — active afflictive enveloping**

Here it marks a fall from an attainment. The examples show that such a fall
does not automatically erase every previously established lower-realm
parijñā.

## 8. Logical Determination

**At what moment does five become possible?** Dharma-Knowing concerning
origination gives the first completion. Follow the two Knowings of
origination, the two of cessation and Dharma-Knowing concerning the Path.
That gives five. Anvaya-Knowing concerning the Path falls under Cultivation.

**What can a count of one tell us?** A non-returner can possess the
completion for the lower fetters. An arhat possesses the one for all
fetters. Ask which completion is held before drawing any conclusion about
the person. The reason for consolidation comes in 5.70.

```nltk-sem
seeing : (Initial(seeing,zero) & Limit(seeing,five))
practice : (Possible(cultivation,six) & Possible(cultivation,one) & Possible(cultivation,two))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Initial(seeing,zero) & Limit(seeing,five)) & (Possible(cultivation,six) & Possible(cultivation,one) & Possible(cultivation,two)))

# THEORY equal
# EXPECT equal T
Number(nonreturner,one) & Number(arhat,one)

# THEORY identical
# EXPECT identical F
all x.(Holds(nonreturner,x) <-> Holds(arhat,x))
```

```nltk-valuation
arhat => arhat
cultivation => cultivation
five => five
nonreturner => nonreturner
one => one
seeing => seeing
six => six
two => two
zero => zero
Initial => {(seeing,zero)}
Limit => {(seeing,five)}
Possible => {(cultivation,six), (cultivation,one), (cultivation,two)}
Holds => {(nonreturner,lower), (arhat,all_fetters)}
Number => {(nonreturner,one), (arhat,one)}
```

## 9. Interpretive Note

**Exact Path moments.** The Bhāṣya transforms the kārikā's compressed zero-to-
five range into a determinate sequence. Before origin is completed, earlier
abandonments do not yet receive the technical designation.

**Six marks the seeing completion.** At Anvaya-Knowing concerning the Path the six
seeing-abandonment parijñās are possessed and the practitioner is now located
in the cultivation Path.

**No monotonic counter.** Later counts may be one or two. The passage is not
counting everything ever produced but what the practitioner is currently
technically endowed with.

**No premature theory of consolidation.** The Bhāṣya itself asks why only one
parijñā is established for the non-returner and arhat. The explanation through
`saṃkalana` belongs to VAK 5.70 and should not be back-filled into this verse
as though already stated.

**Falls preserve specified completions.** A Form Realm paryavasthāna leaves
the lower-part-fetter parijñā; a Formless Realm paryavasthāna leaves both the
lower-part and form-attachment completions. Possession depends on which
disconnections remain established.

**Organon interpretation.** A later Dataset needs event history and current
normalized state as separate objects:

```text
PractitionerState
    occursAtPathMoment
    hasRealmDispassionState
    hasFallState
    presentlyPossesses ParijñāSet
    supportedBy SourceSpan
```

This is a project-level representation of `samanvāgama`, not formal vocabulary
attributed to the source.

## 10. OWL++ Seed

```text
Class: Practitioner
Class: PractitionerState
Class: PathMoment
Class: SeeingPathMoment
    SubClassOf: PathMoment
Class: CultivationPathMoment
    SubClassOf: PathMoment
Class: Parijna
Class: RealmDispassionState
Class: FallState

ObjectProperty: stateOf
    Domain: PractitionerState
    Range: Practitioner

ObjectProperty: occursAtPathMoment
    Domain: PractitionerState
    Range: PathMoment

ObjectProperty: presentlyPossesses
    Domain: PractitionerState
    Range: Parijna

ObjectProperty: hasRealmDispassionState
    Domain: PractitionerState
    Range: RealmDispassionState

ObjectProperty: hasFallState
    Domain: PractitionerState
    Range: FallState

Assertion: SamudayaDharmajnanaKsantiState hasParijnaCount 0
Assertion: SamudayaDharmajnanaState hasParijnaCount 1
Assertion: SamudayaAnvayajnanaState hasParijnaCount 2
Assertion: NirodhaDharmajnanaState hasParijnaCount 3
Assertion: NirodhaAnvayajnanaState hasParijnaCount 4
Assertion: MargaDharmajnanaState hasParijnaCount 5

Rule: AtMargaAnvayajnana(?state)
      AND NotAttained(?state, DesireRealmDispassion)
    -> hasParijnaCount(?state, 6)

Rule: HasDesireRealmDispassion(?state)
    -> presentlyPossesses(?state, LowerPartFetterAbandonment)

Rule: HasFormRealmDispassion(?state)
    -> presentlyPossesses(?state, LowerPartFetterAbandonment)
       AND presentlyPossesses(?state, FormAttachmentDestruction)

Rule: HasArhatship(?state)
    -> presentlyPossesses(?state, AllFetterExhaustion)

Constraint: LaterPathState(?a, ?b)
    doesNotEntail GreaterParijnaCount(?b, ?a)

Constraint: EqualParijnaCount(?a, ?b)
    doesNotEntail EqualParijnaScope(?a, ?b)

View: PathStageParijnaPossessionMap
    Preserves: Practitioner, PathMoment, PresentPossession,
               ParijnaIdentity, ParijnaCount, RealmDispassion,
               FallState, SourceProvenance
```

The seed preserves the verse's governing distinction: current technical
possession is a state-sensitive relation, not a monotonic count of historical
attainments.
