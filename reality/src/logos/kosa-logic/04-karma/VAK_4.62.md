# VAK_4.62 — The Ninth Path and the Abandonment of White Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
नवमे चेतना या सा कृष्णशुक्लक्षयाय च ।
शुक्लस्य ध्यानवैराग्येष्वन्त्यानन्तर्यमार्गजा ॥ ४.६२ ॥
```

## 2. Sanskrit (IAST)

```iast
navame cetanā yā sā kṛṣṇaśuklakṣayāya ca /
śuklasya dhyānavairāgyeṣv antyānantaryamārgajā // 4.62 //
```

Padapāṭha-style separation:

```iast
navame cetanā yā sā kṛṣṇa-śukla-kṣayāya ca /
śuklasya dhyāna-vairāgyeṣu antya-ānantarya-mārga-jā //
```

The Bhāṣya distinguishes intrinsic destruction from abandonment through the
elimination of afflictions that take wholesome karma as their Support.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `navame` | locative masculine singular | in the ninth [uninterrupted path] |
| `cetanā` | nominative feminine singular | volition |
| `yā sā` | relative-correlative pronouns | whichever volition, that one |
| `kṛṣṇaśuklakṣayāya` | dative masculine singular compound | for the exhaustion of black-and-white karma |
| `ca` | conjunction | and; also |
| `śuklasya` | genitive neuter singular | of white karma |
| `dhyānavairāgyeṣu` | locative neuter plural compound | in detachments from the dhyānas |
| `antya` | compound member | final; last |
| `ānantaryamārga` | compound member | uninterrupted path |
| `-jā` | nominative feminine singular | born from; arising in |

**`navama`**

This is the ninth and final uninterrupted path of detachment from the Desire Realm. It
completes what the first eight paths began in VAK 4.61.

**`antyānantaryamārgajā`**

The feminine compound qualifies the understood `cetanā`: volition arising in
the final uninterrupted path for each detachment from a dhyāna.

**`kṣaya / prahāṇa`**

The Bhāṣya again interprets exhaustion through abandonment, then asks exactly
what kind of abandonment applies to wholesome karma.

```text
# tokens: navame cetanā yā sā kṛṣṇa-śukla-kṣayāya ca śuklasya dhyāna-vairāgyeṣu antya-ānantarya-mārga-jā
```

## 4. Grammar

**The ninth Desire Realm path**

```text
navame [kāma-vairāgya-ānantarya-mārge]
yā cetanā
sā
kṛṣṇa-śukla-kṣayāya ca [bhavati]
```

> The volition in the ninth uninterrupted path is for the exhaustion of
> black-and-white karma as well.

The Bhāṣya adds that this path also abandons the ninth and final type of black
unwholesome karma.

**The final paths of dhyāna-detachment**

```text
dhyāna-vairāgyeṣu
antya-ānantarya-mārga-jā [cetanā]
śuklasya [kṣayāya bhavati]
```

> The volition arising in the final uninterrupted path of each detachment from
> a dhyāna is for the exhaustion of white karma.

There are four such volitions, one for the final path of detachment from each
of the four dhyānas.

Read *ca* back into the previous account of black karma. In the second half
restore volition and the purpose of exhaustion. *Śuklasya* names what is exhausted
there.

```nltk-fcfg
% start S
# tokens: navame cetanā yā sā kṛṣṇa-śukla-kṣayāya ca śuklasya dhyāna-vairāgyeṣu antya-ānantarya-mārga-jā
S[SEM=<(?ninth & ?finals)>] -> NINTH[SEM=?ninth] FINALS[SEM=?finals]
NINTH[SEM=<(Exhausts(?desire_ninth,?mixed) & Exhausts(?desire_ninth,last_black))>] -> STAGE[CASE=loc, NUM=sg, SEM=?desire_ninth] VOLITION[CASE=nom, NUM=sg] REL[CASE=nom, NUM=sg] RESUME[CASE=nom, NUM=sg] GOAL[CASE=dat, NUM=sg, SEM=?mixed] ALSO[FORM=particle]
STAGE[CASE=loc, NUM=sg, SEM=<desire_ninth>] -> 'navame'
VOLITION[CASE=nom, NUM=sg] -> 'cetanā'
REL[CASE=nom, NUM=sg] -> 'yā'
RESUME[CASE=nom, NUM=sg] -> 'sā'
GOAL[CASE=dat, NUM=sg, SEM=<mixed>] -> 'kṛṣṇa-śukla-kṣayāya'
ALSO[FORM=particle] -> 'ca'
FINALS[SEM=<(Exhausts(?absorption_finals,?white))>] -> WHITE[CASE=gen, NUM=sg, SEM=?white] LEVELS[CASE=loc, NUM=pl] FINAL[CASE=nom, NUM=sg, SEM=?absorption_finals]
WHITE[CASE=gen, NUM=sg, SEM=<white>] -> 'śuklasya'
LEVELS[CASE=loc, NUM=pl] -> 'dhyāna-vairāgyeṣu'
FINAL[CASE=nom, NUM=sg, SEM=<absorption_finals>] -> 'antya-ānantarya-mārga-jā'
```

```nltk-dep
'kṛṣṇa-śukla-kṣayāya' -> 'navame' | 'cetanā' | 'yā' | 'sā' | 'ca' | 'antya-ānantarya-mārga-jā'
'antya-ānantarya-mārga-jā' -> 'śuklasya' | 'dhyāna-vairāgyeṣu'
```

## 5. Translation

### Literal Translation
> The volition in the ninth [uninterrupted path] is for the exhaustion of
> black-and-white karma; that arising in the final uninterrupted paths of
> detachment from the dhyānas is for the exhaustion of white karma.

### Bhāṣya-informed study translation

> Volition in the ninth uninterrupted path serves to exhaust black-and-white
> karma; volition in the final uninterrupted paths of detachment from the
> dhyānas serves to exhaust white karma.
## 6. Philosophical Translation

> The volition in the ninth [uninterrupted path] is for the exhaustion of black-and-white karma; that arising in the final uninterrupted paths of detachment from the dhyānas is for the exhaustion of white karma.

## 7. Technical Vocabulary

**Completion of Desire Realm abandonment**

```text
first eight uninterrupted paths
    → target black karma (VAK 4.61)

ninth uninterrupted path
    → abandons the ninth type of black unwholesome karma
    → abandons Desire Realm black-and-white wholesome karma
```

The Bhāṣya explicitly calls the black target the ninth type; it does not
enumerate the first eight types here. The ninth path also closes the
Desire Realm target-set by abandoning its black-and-white wholesome karma.

**Four volitions for white karma**

```text
final path of first-dhyāna detachment
final path of second-dhyāna detachment
final path of third-dhyāna detachment
final path of fourth-dhyāna detachment
    → four volitions abandoning white karma
```

**`svabhāvaprahāṇa` rejected**

```text
abandonment of wholesome karma
    ≠ destruction of its intrinsic nature
```

The proof is that the wholesome dharma can become presently manifest even
after being called abandoned.

**`tadālambanakleśaprahāṇa` affirmed**

```text
abandonment of wholesome karma
    = abandonment of every kleśa
      that takes that karma as Support (ālambana)
```

So long as even one such affliction remains, abandonment is incomplete.

**Why only the final uninterrupted path**

The final path is required because only then has the last affliction taking
it as Support been eliminated. Earlier paths weaken the relation-system without
yet exhausting it.

## 8. Logical Determination

**Target-sensitive path operation**

```text
PATH_STAGE
    → TARGET_KARMA
    → MODE_OF_ABANDONMENT
```

The ninth Desire Realm path has two targets; each final dhyāna path targets
white karma belonging to that level.

**Intrinsic and relational negation**

```text
INTRINSIC_NEGATION(X)
    → destroy X itself

RELATIONAL_NEGATION(X)
    → eliminate every affliction taking X as Support
```

Vasubandhu chooses the second for wholesome karma.

**Abandonment does not entail nonmanifestability**

```text
ABANDONED(X)
    does not entail
X cannot become manifest
```

Instead:

```text
ABANDONED(X)
    iff
no remaining kleśa takes X as Support (ālambana)
```

**Completion is exhaustion of the relation-system**

```text
one kleśa taking it as Support remains
    → abandonment incomplete

last kleśa taking it as Support removed
    → abandonment complete
```

Finality belongs to the exhaustion of the system of relations.

The commentary asks what abandonment of wholesome karma means if it can still
arise. The afflictions taking it as Support are removed. Its own nature survives.

```nltk-sem
ninth : Exhausts(desire_ninth,mixed) & Exhausts(desire_ninth,last_black)
finals : Exhausts(absorption_finals,white)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Exhausts(desire_ninth,mixed) & Exhausts(desire_ninth,last_black)) & (Exhausts(absorption_finals,white))

# THEORY support
# EXPECT support T
SupportOf(white,affliction) & Removed(affliction) & CanArise(white)

# THEORY destruction
# EXPECT destruction F
all x.(Abandoned(x) -> -CanArise(x))
```

```nltk-valuation
desire_ninth => desire_ninth_d
mixed => mixed_d
last_black => last_black_d
absorption_finals => absorption_finals_d
white => white_d
affliction => affliction_d
Exhausts => {(desire_ninth_d,mixed_d), (desire_ninth_d,last_black_d), (absorption_finals_d,white_d)}
Abandoned => {white_d}
CanArise => {white_d}
Removed => {affliction_d}
SupportOf => {(white_d,affliction_d)}
```

## 9. Interpretive Note

**Translation note.** The double target of the ninth path, fourfold dhyāna
distribution, and relational account of wholesome abandonment are supplied by the
Bhāṣya. The ninth uninterrupted path of detachment from the Desire Realm abandons
both black-and-white wholesome karma and the ninth grade of black unwholesome karma.
The final uninterrupted path for each of the four dhyānas abandons white karma.
Wholesome karma is not destroyed in its own nature: abandonment removes the
remaining afflictions that take it as Support.

**This is the exact logic of `tadabhāva`**

The non-being at issue is not necessarily the non-being of the positive
dharma:

```text
not
    wholesome karma becomes absolute nothing

but
    afflicted appropriation of wholesome karma becomes absent
```

The negative expression is intelligible only after its target-level is
discriminated.

**Kleśa as Ground of the afflicted relation**

Because kleśa grounds the distorted appropriation, removal of every relevant
kleśa removes the afflicted practical structure while leaving wholesome
manifestation possible.

```text
kleśa-ground absent
    → afflicted relation absent
    → positive dharma need not be absent
```

**Practical liberation preserves positive content**

The Path does not purify by annihilating everything it encounters. Here it
removes the afflictions having wholesome karma as Support while that karma
can still manifest.

**The final path is systemic completion**

The last operation is final because no affliction taking it as Support remains, not
because its intensity simply exceeds the earlier paths. Completion is
structural exhaustion.

This is the Organon contact. The double target, four dhyāna-paths, rejection of
intrinsic destruction, and account of afflictions taking wholesome karma as
Support belong to the
Bhāṣya.

**Former Philosophical Translation.**
> The Path negates unwholesome and wholesome karmic determinations in different
> ways. The final Desire Realm operation completes the abandonment of the last
> black type and the mixed wholesome field. White karma, however, is not
> annihilated as positive content: the Path removes every afflictive relation
> that can take it as Support. Abandonment is complete when the final
> kleśa that takes it as Support has disappeared, even though the wholesome dharma
> remains capable of manifestation.

Negation is therefore relational transformation rather than destruction of
intrinsic being.

## 10. OWL++ Seed

```text
Class: Karma
Class: BlackKarma
Class: BlackWhiteKarma
Class: WhiteKarma
Class: WholesomeKarma
Class: Volition
Class: PathVolition
Class: NinthDesireRealmDetachmentPath
Class: FinalDhyanaDetachmentPath
Class: Affliction
Class: IntrinsicDestruction
Class: RelationalAbandonment

ObjectProperty: occursInPathStage
ObjectProperty: targetsForAbandonment
ObjectProperty: takesAsSupport
ObjectProperty: eliminatesRelation
ObjectProperty: mayBecomeManifest

BlackKarma SubClassOf Karma
BlackWhiteKarma SubClassOf WholesomeKarma
WhiteKarma SubClassOf WholesomeKarma
WholesomeKarma SubClassOf Karma
PathVolition SubClassOf Volition

Rule: NinthPathCompletesDesireRealmAbandonment
    PathVolition(?c)
    and occursInPathStage(?c, NinthDesireRealmDetachmentPath)
    -> targetsForAbandonment(?c, BlackKarma)
    and targetsForAbandonment(?c, BlackWhiteKarma)

Rule: FinalDhyanaPathsAbandonWhiteKarma
    PathVolition(?c)
    and occursInPathStage(?c, FinalDhyanaDetachmentPath)
    -> targetsForAbandonment(?c, WhiteKarma)

Rule: FinalDhyanaAbandonmentEliminatesSupportTakingAfflictions
    WhiteKarma(?k)
    and occursInPathStage(?c, FinalDhyanaDetachmentPath)
    and Affliction(?a)
    and takesAsSupport(?a, ?k)
    and PathVolition(?c)
    -> eliminatesRelation(?c, ?a)

Constraint: WholesomeKarmaIsNotIntrinsicallyDestroyed
    RelationalAbandonment of WholesomeKarma
    does not entail IntrinsicDestruction of WholesomeKarma

Constraint: AbandonedWholesomeKarmaMayManifest
    WholesomeKarma
    mayBecomeManifest after RelationalAbandonment

Constraint: CompletionRequiresLastAfflictionRemoved
    abandonment is complete only when
    no Affliction taking that WholesomeKarma as Support remains
```

The seed models wholesome abandonment as elimination of afflictive relations
rather than annihilation of wholesome intrinsic nature.
