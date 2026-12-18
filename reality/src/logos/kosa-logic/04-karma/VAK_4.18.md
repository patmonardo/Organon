# VAK_4.18 — Abandonment, Mind, and Faculty Restraint

## 1. Sanskrit (Devanāgarī)

```sanskrit
अनागम्ये प्रहाणाख्यौ तावानन्तर्यमार्गजौ ।
सम्प्रज्ञानस्मृती द्वे तु मनइन्द्रियसंवरौ ॥ ४.१८ ॥
```

## 2. Sanskrit (IAST)

```iast
anāgamye prahāṇākhyau tāv ānantaryamārgajau /
saṃprajñānasmṛtī dve tu manaindriyasaṃvarau // 4.18 //
```

Padapāṭha-style separation:

```iast
anāgamye prahāṇa-ākhyau tau ānantarya-mārga-jau /
saṃprajñāna-smṛtī dve tu manaḥ-indriya-saṃvarau //
```

The transmitted `tāv ānantarya-` displays regular sandhi from `tau` before a
vowel. The final half is syntactically compressed and must be read with the
Bhāṣya: both restraints have both `smṛti` and `saṃprajñāna` as their nature.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anāgamye` | locative singular neuter of `anāgamya` | in the preliminary or threshold concentration |
| `prahāṇākhyau` | nominative masculine dual, `prahāṇa-ākhya` | the two called “abandonment restraint” |
| `tau` | nominative masculine dual pronoun | those two restraints |
| `ānantaryamārgajau` | nominative masculine dual, `ānantarya-mārga-ja` | born in the uninterrupted paths |
| `saṃprajñāna-smṛtī` | coordinated dual expression | clear comprehension and recollection |
| `dve` | nominative dual | two; twofold in nature |
| `tu` | adversative particle | but; however |
| `manaindriyasaṃvarau` | nominative masculine dual compound | mind-restraint and faculty-restraint |

**`anāgamya`**

`Anāgamya` names the preliminary or threshold concentration. The Bhāṣya
restricts the rule to its nine uninterrupted paths; it does not apply the name
`prahāṇasaṃvara` to every occurrence of meditation-born or Pure
restraint.

**`prahāṇākhya`**

```text
prahāṇa
    abandonment
    relinquishment

ākhya
    named
    designated
```

The compound states a designation acquired under definite conditions. It does
not posit a fourth substance beside the previously distinguished restraints.

**`ānantaryamārga`**

```text
ānantarya
    without an interval
    immediate
    uninterrupted

mārga
    path
```

“Uninterrupted path” is retained as the technical rendering. Here it refers to
the nine path-moments specified by the Bhāṣya.

**`saṃprajñāna` and `smṛti`**

`Saṃprajñāna` is situated discriminative awareness: the operation through
which what is being done and its relevant conditions are clearly comprehended.
It must not be flattened into `prajñā` itself. In the Organon vocabulary,
`prajñā` is the Discriminator-Principle that grounds this operation; clear
comprehension is the resulting lucidity. `Smṛti` is recollection or
mindfulness: the non-loss of the practical or contemplative orientation.

They operate jointly in each of the two cognitive restraints.

```text
# tokens: anāgamye prahāṇa-ākhyau tau ānantarya-mārga-jau saṃprajñāna-smṛtī dve tu manaḥ-indriya-saṃvarau
```

## 4. Grammar

**First predication**

```text
anāgamye prahāṇa-ākhyau
```

The locative `anāgamye` supplies the domain in which the two restraints receive
the predicate `prahāṇākhyau`:

> In the preliminary concentration, the two are called abandonment
> restraints.

The identity of “the two” is carried forward from VAK 4.17: meditation-born
restraint and Pure restraint.

**Qualification of the two**

```text
tau ānantarya-mārga-jau
```

The pronoun and compound are nominative dual:

> those two being born in the uninterrupted paths.

The Bhāṣya specifies the nine uninterrupted paths of the `anāgamya`. The
participial force may be conveyed more naturally in English by “when born in.”

**The apparent distributive reading**

The surface sequence may tempt the reader to distribute the terms in order:

```text
saṃprajñāna → manaḥsaṃvara
smṛti       → indriyasaṃvara
```

The Bhāṣya expressly blocks this `yathāsaṃkhya` construction. The repeated
indication of duality is meant to show that each restraint is twofold in
nature.

**Bhāṣya-governed construction**

```text
manaḥsaṃvara
    = smṛti + saṃprajñāna

indriyasaṃvara
    = smṛti + saṃprajñāna
```

Thus `saṃprajñānasmṛtī dve` predicates a twofold constitution of both members
of `manaindriyasaṃvarau`.

**Force of `tu`**

`Tu`, “however,” marks a categorical turn. Mind-restraint and faculty-restraint
are called restraints, but the Bhāṣya says that they are not by nature
avijñapti-discipline. Their nature is cognitive: recollection together with
clear comprehension.

The first dual resumes the last pair of 4.17 under a condition. In the second half the Bhāṣya explicitly distributes both factors to each restraint. Compare the two duals at 4.02.

```nltk-fcfg
% start S
# tokens: anāgamye prahāṇa-ākhyau tau ānantarya-mārga-jau saṃprajñāna-smṛtī dve tu manaḥ-indriya-saṃvarau
S[SEM=<(?abandonment & ?factors)>] -> ABANDONMENT[SEM=?abandonment] FACTORS[SEM=?factors]
ABANDONMENT[SEM=<(AbandonmentAt(?meditative,?access,?uninterrupted) & AbandonmentAt(?pure,?access,?uninterrupted))>] -> ACCESS[CASE=loc, NUM=sg, SEM=?access] NAME[CASE=nom, NUM=dual] PAIR[CASE=nom, NUM=dual, SEM=?meditative, SECOND=?pure] PATHBORN[CASE=nom, NUM=dual, SEM=?uninterrupted]
ACCESS[CASE=loc, NUM=sg, SEM=<access>] -> 'anāgamye'
NAME[CASE=nom, NUM=dual] -> 'prahāṇa-ākhyau'
PAIR[CASE=nom, NUM=dual, SEM=<meditative>, SECOND=<pure>] -> 'tau'
PATHBORN[CASE=nom, NUM=dual, SEM=<uninterrupted>] -> 'ānantarya-mārga-jau'
FACTORS[SEM=<(Factor(?mind,?comprehension) & Factor(?mind,?recollection) & Factor(?faculty,?comprehension) & Factor(?faculty,?recollection))>] -> QUALITIES[CASE=nom, NUM=dual, SEM=?comprehension, SECOND=?recollection] TWO[CASE=nom, NUM=dual] TURN[FORM=particle] RESTRAINTS[CASE=nom, NUM=dual, SEM=?mind, SECOND=?faculty]
QUALITIES[CASE=nom, NUM=dual, SEM=<comprehension>, SECOND=<recollection>] -> 'saṃprajñāna-smṛtī'
TWO[CASE=nom, NUM=dual] -> 'dve'
TURN[FORM=particle] -> 'tu'
RESTRAINTS[CASE=nom, NUM=dual, SEM=<mind>, SECOND=<faculty>] -> 'manaḥ-indriya-saṃvarau'
```

```nltk-dep
'prahāṇa-ākhyau' -> 'anāgamye' | 'tau' | 'ānantarya-mārga-jau' | 'manaḥ-indriya-saṃvarau'
'manaḥ-indriya-saṃvarau' -> 'saṃprajñāna-smṛtī' | 'dve' | 'tu'
```

## 5. Translation

### Literal Translation
> In the preliminary concentration the two are called abandonment
> restraints—those two born in the uninterrupted paths. Mind-restraint and
> faculty-restraint, however, are [each] the two: clear comprehension and
> recollection.

### Bhāṣya-informed study translation

> In preliminary concentration, those two born in uninterrupted paths are called
> abandonment [restraints]. Mind-restraint and Faculty-restraint, however, each
> comprise clear comprehension and recollection.

## 6. Philosophical Translation

> In the preliminary concentration the two are called abandonment restraints—those two born in the uninterrupted paths. Mind-restraint and faculty-restraint, however, are [each] the two: clear comprehension and recollection.

## 7. Technical Vocabulary

**`prahāṇasaṃvara`**

Abandonment restraint names meditation-born and Pure restraint only
under a specific functional determination:

```text
within the nine uninterrupted paths of the anāgamya
    restraint abandons bad conduct
    and abandons the defilements producing bad conduct
```

The name therefore expresses what the restraint accomplishes in that Path
relation.

**`sāsrava / anāsrava`**

“Influx-bearing” and “Pure” distinguish the two restraint classes in the
four-case analysis. “Pure” means without influx here; neither term by itself
states whether the restraint receives the further name “abandonment.”

**`dauḥśīlya`**

`Dauḥśīlya` is bad conduct or breach of discipline. The Bhāṣya does not stop at
the inhibition of its outward expression. Abandonment restraint reaches both:

```text
the misconduct
the kleśas that generate it
```

This is the passage’s decisive deepening of discipline.

**`tatsamutthāpaka kleśa`**

The compound expression means the defilements that give rise to that bad
conduct. `Samutthāpaka` identifies a productive condition, not merely a state
that happens to accompany the deed.

**`catuṣkoṭika`**

The Bhāṣya applies a four-cornered analysis to prevent the identity of
meditation restraint and abandonment restraint:

1. meditation restraint but not abandonment restraint;
2. abandonment restraint but not meditation restraint;
3. both;
4. neither.

An analogous analysis applies when Pure restraint is taken as the
starting predicate. The exact membership varies with influx status,
path, and moment.

**`manaḥsaṃvara`**

Mind-restraint regulates the mental field. Its nature is not avijñapti but the
joint presence of mindfulness and clear comprehension.

**`indriyasaṃvara`**

Faculty-restraint governs engagement through the sensory faculties. It too is
constituted by both mindfulness and clear comprehension; it is not assigned to
mindfulness alone.

**`avijñaptiśīla`**

The Bhāṣya’s denial is exact:

```text
mind-restraint and faculty-restraint
    are not by nature avijñapti-discipline
```

The shared word `saṃvara` therefore crosses a categorical boundary. It does
not establish one identical ontological nature in everything called
“restraint.”

## 8. Logical Determination

**A functional predicate is not a new substance**

```text
meditation-born restraint or Pure restraint
    +
occurrence in the relevant uninterrupted path
    +
function of abandoning misconduct and its generating defilements
    =
valid designation as prahāṇasaṃvara
```

The restraint receives a new predicate because of its function in a
determinate relation. The new predicate neither erases its prior determination
nor produces a numerically separate restraint.

**The classes cross-cut**

```text
dhyānasaṃvara ≠ prahāṇasaṃvara
anāsravasaṃvara ≠ prahāṇasaṃvara
```

But instances can overlap. The `catuṣkoṭika` represents the extension of the
predicates rather than reducing one definition to the other.

**One term, different natures**

```text
saṃvara as avijñapti restraint
    prātimokṣa restraint
    meditation-born restraint
    Pure restraint

saṃvara as cognitive restraint
    mind-restraint
    faculty-restraint
    = smṛti + saṃprajñāna
```

Identity of designation does not entail identity of dharma-nature. Conversely,
one restraint can acquire multiple valid designations under different
relations.

**Both factors belong to both restraints**

```text
not:
    clear comprehension → mind-restraint only
    mindfulness         → faculty-restraint only

but:
    mind-restraint       → mindfulness + clear comprehension
    faculty-restraint    → mindfulness + clear comprehension
```

Mindfulness preserves the governing determination; clear comprehension
discriminates the present activity and situation. Either without the other
would leave the restraint incomplete.

Meditation restraint outside the specified paths supplies one corner of the commentary’s analysis. Mind and Faculty restraint each have two factors.

```nltk-sem
abandonment : AbandonmentAt(meditative,access,uninterrupted) & AbandonmentAt(pure,access,uninterrupted)
factors : Factor(mind,comprehension) & Factor(mind,recollection) & Factor(faculty,comprehension) & Factor(faculty,recollection)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AbandonmentAt(meditative,access,uninterrupted) & AbandonmentAt(pure,access,uninterrupted)) & (Factor(mind,comprehension) & Factor(mind,recollection) & Factor(faculty,comprehension) & Factor(faculty,recollection))

# THEORY outside_path
# EXPECT outside_path T
MeditationRestraint(outside) & -Abandonment(outside)

# THEORY remaining_corners
# EXPECT remaining_corners T
PureRestraint(pure_inside) & -MeditationRestraint(pure_inside) & Abandonment(pure_inside) & MeditationRestraint(inside) & Abandonment(inside) & PureRestraint(pure_outside) & -MeditationRestraint(pure_outside) & -Abandonment(pure_outside)

# THEORY one_each
# EXPECT one_each F
Factor(mind,comprehension) & -Factor(mind,recollection)
```

```nltk-valuation
meditative => meditative_d
access => access_d
uninterrupted => uninterrupted_d
pure => pure_d
mind => mind_d
comprehension => comprehension_d
recollection => recollection_d
faculty => faculty_d
outside => outside_d
inside => inside_d
AbandonmentAt => {(meditative_d,access_d,uninterrupted_d), (pure_d,access_d,uninterrupted_d)}
Factor => {(mind_d,comprehension_d), (mind_d,recollection_d), (faculty_d,comprehension_d), (faculty_d,recollection_d)}
MeditationRestraint => {outside_d, inside_d}
pure_inside => pure_inside_d
pure_outside => pure_outside_d
PureRestraint => {pure_inside_d, pure_outside_d}
Abandonment => {inside_d, pure_inside_d}
```

## 9. Interpretive Note

**Translation note.** “Meditation-born and Pure,” the count of nine uninterrupted paths, and the distributive “each” are Bhāṣya-supplied resolutions of the compressed verse.

**Yama reaches the producer of misconduct**

The profound advance in VAK 4.18 is that restraint is no longer considered
only as the inhibition of an outward extreme. Abandonment restraint removes
both `dauḥśīlya` and the kleśas that produce it. Discipline becomes genuinely
genetic: it addresses the principle of the deed’s arising.

At the controlled point of contact with Yoga, this is the deeper truth of
`yama`. A prohibition that merely suppresses an already completed impulse is
external regulation. Discipline becomes inwardly effective when it transforms
the generative pipeline through which the impulse becomes action.

```text
kleśa
    → produces misconduct

abandonment restraint
    → abandons misconduct
    → abandons its productive kleśa
```

This comparison does not identify Yoga’s categories with the nine
uninterrupted paths. It identifies the shared practical demand that restraint
reach the source of action rather than merely police its result.

**The Middle discriminates its own functions**

The previous verses showed the Middle projecting manifest and non-manifest
Aspects and sustaining their practical unity. Here that Middle performs a
further discrimination. The same restraint can be determined by what it is,
where it occurs, and what it does. None of these predicates may simply replace
the others.

The `catuṣkoṭika` is therefore not scholastic excess. It protects the movement
of the Concept from a premature identity:

```text
same instance
    may bear intersecting predicates

same predicate
    may apply across distinct natures
```

This is how the Ideal Copula remains productive rather than becoming a static
equation. It joins a determination to its valid predicate through the relation
that licenses the predication. “This restraint is abandonment restraint” means
that it functions as abandonment here—not that the two expressions are
universally interchangeable.

**Mindfulness and clear comprehension**

The second half makes the practical Middle explicitly cognitive. Mindfulness
retains the rule; clear comprehension discriminates the present field. Their
unity makes restraint operative:

```text
smṛti
    persistence of the practical determination

saṃprajñāna
    situated discriminative operation
    grounded in prajñā

clear comprehension
    resulting lucidity concerning the present situation

their unity
    regulated mind and regulated faculty-engagement
```

This is not the avijñapti mode of discipline. The Bhāṣya explicitly says so.
It is the lucid, presently operative discipline by which the field is
continually known and governed. Thus the wheel turns through both instituted
continuity and conscious discrimination, without collapsing either into the
other.

This is an Organon reconstruction of the relations. Vasubandhu’s explicit
teaching is the conditional designation of abandonment restraint, the
cross-cutting classifications, and the dual cognitive nature of both
mind-restraint and faculty-restraint.

**Former Philosophical Translation.**
> Meditation-born and Pure restraint acquire the further name
> “abandonment restraint” only when, in the preliminary concentration, they
> function within the nine uninterrupted paths to abandon misconduct and the
> defilements that generate it. Mind-restraint and restraint of the faculties
> belong to a different order: neither is avijñapti-discipline; each consists
> in the joint operation of mindfulness and clear comprehension.

This rendering incorporates the Bhāṣya’s account of the abandoning function
and its explicit categorical distinction. It does not insert those
determinations into the bare words of the kārikā.

## 10. OWL++ Seed

```text
Class: Restraint
Class: MeditationBornRestraint
Class: PureRestraint
Class: AbandonmentRestraint
Class: MindRestraint
Class: FacultyRestraint
Class: AvijnaptiDiscipline
Class: CognitiveRestraint
Class: PreliminaryConcentration
Class: UninterruptedPath
Class: NineUninterruptedPaths
Class: BadConduct
Class: Defilement
Class: ConductGeneratingDefilement
Class: Mindfulness
Class: ClearComprehension
Class: FunctionalDesignation

ObjectProperty: occursIn
ObjectProperty: hasFunction
ObjectProperty: abandons
ObjectProperty: generates
ObjectProperty: hasNature
ObjectProperty: receivesDesignation
ObjectProperty: jointlyConstitutedBy

NineUninterruptedPaths SubClassOf UninterruptedPath
NineUninterruptedPaths SubClassOf
    occursIn some PreliminaryConcentration

ConductGeneratingDefilement SubClassOf Defilement
ConductGeneratingDefilement SubClassOf
    generates some BadConduct

MindRestraint SubClassOf CognitiveRestraint
MindRestraint SubClassOf
    jointlyConstitutedBy some Mindfulness
MindRestraint SubClassOf
    jointlyConstitutedBy some ClearComprehension

FacultyRestraint SubClassOf CognitiveRestraint
FacultyRestraint SubClassOf
    jointlyConstitutedBy some Mindfulness
FacultyRestraint SubClassOf
    jointlyConstitutedBy some ClearComprehension

DisjointClasses:
    MindRestraint,
    AvijnaptiDiscipline

DisjointClasses:
    FacultyRestraint,
    AvijnaptiDiscipline

Rule: AbandonmentDesignationForMeditationRestraint
    MeditationBornRestraint(?r)
    and occursIn(?r, NineUninterruptedPaths)
    and abandons(?r, BadConduct)
    and abandons(?r, ConductGeneratingDefilement)
    -> AbandonmentRestraint(?r)

Rule: AbandonmentDesignationForPureRestraint
    PureRestraint(?r)
    and occursIn(?r, NineUninterruptedPaths)
    and abandons(?r, BadConduct)
    and abandons(?r, ConductGeneratingDefilement)
    -> AbandonmentRestraint(?r)

Constraint: NoYathasamkhyaDistribution
    MindRestraint
    and FacultyRestraint
    each require
    Mindfulness and ClearComprehension

Constraint: PredicateIdentityDoesNotImplyNatureIdentity
    receivesDesignation(x, AbandonmentRestraint)
    does not imply
    every instance of the prior class has that designation

Constraint: CognitiveRestraintIsNotAvijnaptiDiscipline
    MindRestraint and FacultyRestraint
    are not instances of AvijnaptiDiscipline
```

The formal seed records two independent lessons: a restraint may acquire a
functional designation only under specified path conditions, and the common
name `saṃvara` does not erase the categorical difference between avijñapti
discipline and cognitive restraint.
