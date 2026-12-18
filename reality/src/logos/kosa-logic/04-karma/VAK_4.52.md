# VAK_4.52 — Detachment and the Karma One Can Still Produce

## 1. Sanskrit (Devanāgarī)

```sanskrit
यद्विरक्तः स्थिरो बालस्तत्र नोत्पद्यवेद्यकृत् ।
नान्यवेद्यकृदप्यार्यः कामेऽग्रे वास्थिरोऽपि न ॥ ४.५२ ॥
```

## 2. Sanskrit (IAST)

```iast
yadviraktaḥ sthiro bālas tatra notpadyavedyakṛt /
nānyavedyakṛd apy āryaḥ kāme 'gre vāsthiro 'pi na // 4.52 //
```

Padapāṭha-style separation:

```iast
yat-viraktaḥ sthiraḥ bālaḥ tatra na utpadya-vedya-kṛt /
na anya-vedya-kṛt api āryaḥ kāme agre vā asthiraḥ api na //
```

The source's `vāsthiraḥ` resolves as `vā asthiraḥ`, “or even unstable.” The
proposed separation as `vā sthiraḥ` conflicts with both the source sandhi and
the Bhāṣya's explicit explanation of an Ārya liable to fall back.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `yadviraktaḥ` | nominative masculine singular compound | detached from whichever level |
| `sthiraḥ` | nominative masculine singular | stable; not liable to fall back |
| `bālaḥ` | nominative masculine singular | ordinary, non-noble person |
| `tatra` | locative adverb | there; with respect to that level |
| `utpadyavedyakṛt` | nominative masculine singular compound | producer of karma to be experienced in the next rebirth |
| `anyavedyakṛt` | nominative masculine singular compound | producer of the other future-result karma |
| `āryaḥ` | nominative masculine singular | noble person |
| `kāme` | locative masculine singular | in or with respect to the Desire Realm |
| `agre` | locative neuter singular | at the summit of existence |
| `asthiraḥ` | nominative masculine singular | unstable; liable to fall back |
| `api na` | particles | not even; nevertheless does not |

**`sthira`**

The Bhāṣya glosses stability as `aparihāṇadharmatā`, not being of a nature
liable to fall back from the attained detachment.

**`anya-vedya`**

The “other” future-result karma is fixed by the Bhāṣya as
`aparaparyāyavedanīya`, karma to be experienced in a later life, in addition
to next-birth-result karma.

**`bhavāgra`**

The “summit” is the highest conditioned level, the upper boundary of
saṃsāric existence.

```text
# tokens: yat-viraktaḥ sthiraḥ bālaḥ tatra na utpadya-vedya-kṛt na anya-vedya-kṛt api āryaḥ kāme agre vā asthiraḥ api na
```

## 4. Grammar

**Stable ordinary person**

```text
yat [bhūmeḥ] viraktaḥ
sthiraḥ bālaḥ
tatra
na utpadya-vedya-kṛt [bhavati]
```

> A stable ordinary person detached from a given level does not produce karma
> to be experienced there in the next rebirth.

The relative `yat` is completed contextually by the correlative `tatra`.

**Stable noble person**

```text
sthiraḥ [iti vartate]
āryaḥ api
na anya-vedya-kṛt [bhavati]
```

> A stable noble person does not produce the other later-life karma either.

The Bhāṣya explicitly states that `sthiraḥ` continues into this clause. It then
includes both next-birth and later-life karma in the prohibition.

**Unstable noble person at the boundaries**

```text
kāme agre vā
asthiraḥ api [āryaḥ]
na [tad-karma-kṛt]
```

> Even an unstable noble person does not produce those future karmas with
> respect to the Desire Realm or the summit of existence.

The sandhi `vāsthiraḥ` must be resolved as `vā asthiraḥ` for this syntax.

Carry detachment and stability through the second prohibition. *Asthiraḥ api*
relaxes stability only in the last clause. Its two locatives delimit that
exception.

```nltk-fcfg
% start S
# tokens: yat-viraktaḥ sthiraḥ bālaḥ tatra na utpadya-vedya-kṛt na anya-vedya-kṛt api āryaḥ kāme agre vā asthiraḥ api na
S[SEM=<(?ordinary & ?noble & ?limits)>] -> ORDINARY[SEM=?ordinary, GIVEN=?ref_given, NEXT=?ref_next] NOBLE[SEM=?noble, GIVEN=?ref_given, NEXT=?ref_next, LATER=?ref_later] LIMITS[SEM=?limits, NEXT=?ref_next, LATER=?ref_later]
ORDINARY[SEM=<(Excluded(?ordinary,?given,?next))>, GIVEN=?given, NEXT=?next] -> DETACHED[CASE=nom, NUM=sg] STABLE[CASE=nom, NUM=sg] PERSON[CASE=nom, NUM=sg, SEM=?ordinary] LEVEL[FORM=adverb, SEM=?given] NEG[FORM=particle] NEXT[CASE=nom, NUM=sg, SEM=?next]
DETACHED[CASE=nom, NUM=sg] -> 'yat-viraktaḥ'
STABLE[CASE=nom, NUM=sg] -> 'sthiraḥ'
PERSON[CASE=nom, NUM=sg, SEM=<ordinary>] -> 'bālaḥ'
LEVEL[FORM=adverb, SEM=<given>] -> 'tatra'
NEG[FORM=particle] -> 'na'
NEXT[CASE=nom, NUM=sg, SEM=<next>] -> 'utpadya-vedya-kṛt'
NOBLE[SEM=<(Excluded(?noble,?given,?next) & Excluded(?noble,?given,?later))>, GIVEN=?given, NEXT=?next, LATER=?later] -> AGAIN[FORM=particle] LATER[CASE=nom, NUM=sg, SEM=?later] ALSO[FORM=particle] PERSON[CASE=nom, NUM=sg, SEM=?noble]
AGAIN[FORM=particle] -> 'na'
LATER[CASE=nom, NUM=sg, SEM=<later>] -> 'anya-vedya-kṛt'
ALSO[FORM=particle] -> 'api'
PERSON[CASE=nom, NUM=sg, SEM=<noble>] -> 'āryaḥ'
LIMITS[SEM=<(Excluded(?liable,?desire,?next) & Excluded(?liable,?desire,?later) & Excluded(?liable,?summit,?next) & Excluded(?liable,?summit,?later))>, NEXT=?next, LATER=?later] -> DESIRE[CASE=loc, NUM=sg, SEM=?desire] SUMMIT[CASE=loc, NUM=sg, SEM=?summit] OR[FORM=particle] LIABLE[CASE=nom, NUM=sg, SEM=?liable] EVEN[FORM=particle] STILL[FORM=particle]
DESIRE[CASE=loc, NUM=sg, SEM=<desire>] -> 'kāme'
SUMMIT[CASE=loc, NUM=sg, SEM=<summit>] -> 'agre'
OR[FORM=particle] -> 'vā'
LIABLE[CASE=nom, NUM=sg, SEM=<liable>] -> 'asthiraḥ'
EVEN[FORM=particle] -> 'api'
STILL[FORM=particle] -> 'na'
```

```nltk-dep
'utpadya-vedya-kṛt' -> 'yat-viraktaḥ' | 'sthiraḥ' | 'bālaḥ' | 'tatra' | 'na' | 'anya-vedya-kṛt' | 'asthiraḥ'
'anya-vedya-kṛt' -> 'na' | 'api' | 'āryaḥ'
'asthiraḥ' -> 'kāme' | 'agre' | 'vā' | 'api' | 'na'
```

## 5. Translation

### Literal Translation
> A stable ordinary person detached from a given level does not produce karma
> to be experienced there in the next rebirth. A stable noble person does not
> produce the other future-result karma either; with respect to the Desire
> Realm or the summit, even an unstable noble person does not.

### Bhāṣya-informed study translation

> A stable ordinary person detached from a level produces no karma to be
> experienced there in the next birth. A stable noble person produces neither
> next-birth nor later-life karma for that level; even an unstable noble person
> produces no such karma with respect to the Desire Realm or the summit.
## 6. Philosophical Translation

> A stable ordinary person detached from a given level does not produce karma to be experienced there in the next rebirth. A stable noble person does not produce the other future-result karma either; with respect to the Desire Realm or the summit, even an unstable noble person does not.

## 7. Technical Vocabulary

**Stable ordinary person**

```text
ordinary person
    + stable detachment from level X
    → cannot produce next-birth karma for X
```

The restriction does not yet exclude every more remote karmic relation to X.

**Stable noble person**

```text
noble person
    + stable detachment from level X
    → cannot produce next-birth karma for X
    → cannot produce later-life karma for X
```

The ground is structural: return to the lower level is no longer possible.

**Remaining karmic possibilities**

The Bhāṣya allows:

```text
aniyata karma
    under 4.50's opening fourfold gloss, its fruition is not necessary

dṛṣṭadharmavedanīya karma
    if the person is presently born in that level
```

The alternative fivefold count in 4.50 also allows an untimed
karma with determinate maturation; it should not be silently
excluded by the opening gloss.

**Unstable noble person**

`Parihāṇadharmā` means liable to fall back. Even such a noble person is subject
to the special restriction at the Desire Realm and `bhavāgra`.

**Reason for the boundary restriction**

The Bhāṣya says the person falls from the fruit and anticipates a later
doctrine: one who has fallen from the fruit does not die while remaining in
that fallen condition. The temporal opening required for the prohibited
future maturation therefore does not arise.

## 8. Logical Determination

**Possible karma depends on possible future**

```text
RETURN(agent, level X) = impossible
    → PRODUCE(next-birth-karma-for-X) = impossible
    → PRODUCE(later-life-karma-for-X) = impossible
```

This is a modal restriction on production, not merely an empirical absence of
the relevant action.

**Agent-relative karmic capacity**

```text
PRODUCIBLE_KARMA
    = function(
        path status,
        level of detachment,
        stability of attainment
      )
```

The same karmic class may remain possible for one continuum and become
impossible for another.

**Ordinary and noble restrictions differ**

```text
stable ordinary
    excludes next-birth-result karma

stable noble
    excludes next-birth-result
    and later-life karma
```

The stronger restriction follows the stronger impossibility of future return.

**Past accumulation and present capacity**

```text
cannot newly produce karma K
    does not entail
every previously accumulated K is absent
```

Genesis and continued possession remain different questions.

The cases all assume detachment. The stable noble person born on the level may
still produce karma experienced there in this life.

```nltk-sem
ordinary : Excluded(ordinary,given,next)
noble : Excluded(noble,given,next) & Excluded(noble,given,later)
limits : Excluded(liable,desire,next) & Excluded(liable,desire,later) & Excluded(liable,summit,next) & Excluded(liable,summit,later)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Excluded(ordinary,given,next)) & (Excluded(noble,given,next) & Excluded(noble,given,later)) & (Excluded(liable,desire,next) & Excluded(liable,desire,later) & Excluded(liable,summit,next) & Excluded(liable,summit,later))

# THEORY open_cases
# EXPECT open_cases T
Possible(noble,given,present) & Possible(noble,given,indefinite)

# THEORY all_times
# EXPECT all_times F
all x.(Possible(noble,given,x) -> Excluded(noble,given,x))
```

```nltk-valuation
ordinary => ordinary_d
given => given_d
next => next_d
noble => noble_d
later => later_d
liable => liable_d
desire => desire_d
summit => summit_d
present => present_d
indefinite => indefinite_d
Excluded => {(ordinary_d,given_d,next_d), (noble_d,given_d,next_d), (noble_d,given_d,later_d), (liable_d,desire_d,next_d), (liable_d,desire_d,later_d), (liable_d,summit_d,next_d), (liable_d,summit_d,later_d)}
Possible => {(noble_d,given_d,present_d), (noble_d,given_d,indefinite_d)}
```

## 9. Interpretive Note

**Translation note.** The continuation of `sthira`, the scope of the two future
karmas, the impossibility of return, and the special rule for an unstable noble
person are supplied by the Bhāṣya. The Bhāṣya carries “stable” into the noble-person
clause and reads the prohibition as covering both next-birth and later-life karma;
an ordinary stable person is restricted only as stated. The noble person may still
make indeterminate karma, or present-life karma when born at that level. For an
unstable noble person the exclusion concerns the Desire Realm and summit, where
falling back from the fruit prevents those future results.

**The Path transforms practical possibility**

Attainment is not an ornamental status added to an unchanged agent. It changes
what the continuum can still do:

```text
detachment
    → impossibility of return
    → impossibility of corresponding karmic production
    → contraction of future rebirth-space
```

This gives the Path a direct function within Karma theory.

**Discipline becomes irreversible determination**

At the stable level, discipline is no longer only repeated resistance to an
available possibility. The relevant karmic future has ceased to be
projectible. Stability therefore marks a transformation in the field of
possibility itself.

**The boundary levels**

The Desire Realm (`kāmadhātu`) and `bhavāgra` are the lower and upper limits
singled out in the special rule for the unstable noble person. The restriction depends on the
technical doctrine of falling from a fruit and must not be generalized without
that context.

**Textual correction matters conceptually**

Reading `vā sthiraḥ` would merely repeat the stable case. Reading the source
correctly as `vā asthiraḥ` introduces the required third case and makes the
Bhāṣya's entire final explanation intelligible.

This is the Organon contact. The practitioner distinctions, impossibility of
return, and fall-from-fruit explanation belong to the Bhāṣya.

**Former Philosophical Translation.**
> The Path changes the modal range of karmic production. Stable detachment does
> not merely make a future rebirth unlikely; it removes the capacity to produce
> the karma whose fruition would require return to the abandoned level. The
> transformation of the continuum therefore contracts its field of possible
> actions and, through them, its field of possible future worlds.

This restriction concerns newly producible karma. It does not by itself state
that every previously accumulated karmic determination has been destroyed.

## 10. OWL++ Seed

```text
Class: Person
Class: OrdinaryPerson
Class: NoblePerson
Class: StablePerson
Class: UnstablePerson
Class: Detachment
Class: Level
Class: DesireRealm
Class: SummitOfExistence
Class: Karma
Class: PresentLifeResultKarma
Class: FutureResultKarma
Class: NextBirthResultKarma
Class: LaterLifeResultKarma
Class: IndeterminateKarma
Class: PossibleFuture

ObjectProperty: detachedFrom
ObjectProperty: stableIn
ObjectProperty: liableToFallFrom
ObjectProperty: canReturnTo
ObjectProperty: cannotReturnTo
ObjectProperty: canProduce
ObjectProperty: cannotProduce
ObjectProperty: maturesIn

OrdinaryPerson SubClassOf Person
NoblePerson SubClassOf Person
StablePerson SubClassOf Person
UnstablePerson SubClassOf Person
PresentLifeResultKarma SubClassOf Karma
FutureResultKarma SubClassOf Karma
NextBirthResultKarma SubClassOf FutureResultKarma
LaterLifeResultKarma SubClassOf FutureResultKarma
IndeterminateKarma SubClassOf Karma

Rule: StableOrdinaryCannotProduceNextBirthKarmaForDetachedLevel
    OrdinaryPerson(?p)
    and StablePerson(?p)
    and detachedFrom(?p, ?x)
    and NextBirthResultKarma(?k)
    and maturesIn(?k, ?x)
    -> cannotProduce(?p, ?k)

Rule: StableNobleCannotProduceFutureKarmaForDetachedLevel
    NoblePerson(?p)
    and StablePerson(?p)
    and detachedFrom(?p, ?x)
    and FutureResultKarma(?k)
    and maturesIn(?k, ?x)
    -> cannotProduce(?p, ?k)

Constraint: ImpossibleReturnContractsKarmicCapacity
    cannotReturnTo(?p, ?x)
    entails inability to produce determinate future karma for ?x

Constraint: ProductionAndPriorAccumulationRemainDistinct
    cannotProduce(?p, ?k)
    does not entail absence of every previously accumulated ?k

Constraint: AsthiraReadingRequired
    vasthirah in the sandhied verse
    resolves as va asthirah
    in agreement with the Bhāṣya
```

The seed represents path-status and stability as conditions changing the range
of karmas a continuum can still produce.
