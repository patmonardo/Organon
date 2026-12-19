# VAK_5.20 — Roots of the Unwholesome and Indeterminate

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामेऽकुशलमूलानि रागप्रतिघमूढयः ।
त्रीण्यव्याकृतमूलानि तृष्णाविद्या मतिश्च सा ॥ ५.२० ॥
```

The local kārikā-only witness repeats `अकुशलमूलानि` in the third pāda.
In the Bhāṣya's running sequence, that formula occurs at [291|07] in the
unwholesome-root explanation, whereas [291|11] asks about indeterminate
roots and gives `trīṇy avyākṛta mūlāni` immediately before the final pāda.
The study prints `अव्याकृतमूलानि` as 5.20c on that contextual and textual
basis, while preserving the kārikā-only witness's different reading.

## 2. Sanskrit (IAST)

```text
kāme 'kuśala-mūlāni rāga-pratigha-mūḍhayaḥ |
trīṇy avyākṛta-mūlāni tṛṣṇāvidyā matiś ca sā || 5.20 ||
```

The verse moves from the ethical classification of VAK 5.19 to generative
ground: which determinations function as roots of the unwholesome and of the
ethically indeterminate.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kāme` | locative singular | in the Desire Realm |
| `akuśala-mūlāni` | nominative plural neuter | roots of the unwholesome |
| `rāga-pratigha-mūḍhayaḥ` | nominative plural expression | attachment, hostility, and deluded ignorance |
| `trīṇi` | nominative plural neuter numeral | three |
| `avyākṛta-mūlāni` | nominative plural neuter | roots of the ethically indeterminate |
| `tṛṣṇā` | nominative singular feminine | craving, thirst |
| `avidyā` | nominative singular feminine | ignorance |
| `matiḥ` | nominative singular feminine | discriminative comprehension; glossed as `prajñā` in the Bhāṣya |
| `ca` | conjunction | and |
| `sā` | nominative singular feminine pronoun | that; marking the indeterminate mode of the triad in the Bhāṣya |

The Bhāṣya restates `rāga`, `pratigha`, and delusion as `lobha`, `dveṣa`, and
`moha`, and glosses `mati` as `prajñā`.

```text
# tokens: kāme akuśala-mūlāni rāga-pratigha-mūḍhayaḥ trīṇi avyākṛta-mūlāni tṛṣṇā avidyā matiḥ ca sā
```

## 4. Grammar

Read *kāme* with the first list. *Akuśala-mūlāni* names the function of the
three members of *rāga-pratigha-mūḍhayaḥ*. Which delusion qualifies? Keep
the restriction on *mohaḥ* from [5.19](VAK_5.19.md#4-grammar) in mind.

At *trīṇi* the Bhāṣya has just asked a new question. The neuter plural
agrees with *avyākṛta-mūlāni* in the reading adopted here. The final *sā* is
feminine singular like *matiḥ*. The prose uses it to mark the ethical
qualification of each member of the second list.

```nltk-fcfg
% start S
# tokens: kāme akuśala-mūlāni rāga-pratigha-mūḍhayaḥ trīṇi avyākṛta-mūlāni tṛṣṇā avidyā matiḥ ca sā
S[SEM=<(?a & ?b)>] -> FIRST[SEM=?a] SECOND[SEM=?b]
FIRST[SEM=<(RealmOf(?q,?r) & ?s(?q))>] -> REALM[CASE=loc,SEM=?r] ROOTS[NUM=?n,SEM=?q] THREE[NUM=?n,SEM=?s]
SECOND[SEM=<(Count(?q,?k) & Root(?a,?q) & Root(?b,?q) & Root(?c,?q))>] -> COUNT[NUM=?n,GEN=?g,SEM=?k] ROOTS[NUM=?n,GEN=?g,SEM=?q] CRAVING[SEM=?a] IGN[SEM=?b] MATI[GEN=?f,NUM=?s,SEM=?c] AND THAT[GEN=?f,NUM=?s]
REALM[CASE=loc,SEM=<desire>] -> 'kāme'
ROOTS[NUM=pl,GEN=n,SEM=<unwholesome>] -> 'akuśala-mūlāni'
THREE[NUM=pl,SEM=<\q.(Root(attachment,q) & Root(hostility,q) & Root(delusion,q))>] -> 'rāga-pratigha-mūḍhayaḥ'
COUNT[GEN=n,NUM=pl,SEM=<three>] -> 'trīṇi'
ROOTS[NUM=pl,GEN=n,SEM=<indeterminate>] -> 'avyākṛta-mūlāni'
CRAVING[GEN=f,NUM=sg,SEM=<craving>] -> 'tṛṣṇā'
IGN[GEN=f,NUM=sg,SEM=<ignorance>] -> 'avidyā'
MATI[GEN=f,NUM=sg,SEM=<prajna>] -> 'matiḥ'
AND -> 'ca'
THAT[GEN=f,NUM=sg] -> 'sā'
```

```nltk-dep
'akuśala-mūlāni' -> 'kāme' | 'rāga-pratigha-mūḍhayaḥ' | 'avyākṛta-mūlāni'
'avyākṛta-mūlāni' -> 'trīṇi' | 'tṛṣṇā'
'tṛṣṇā' -> 'avidyā' | 'matiḥ'
'matiḥ' -> 'ca' | 'sā'
```

## 5. Translation

### Literal Translation

> In the Desire Realm, attachment, hostility and delusion are roots of the
> unwholesome. Three are roots of the indeterminate, craving, ignorance and
> that understanding.

### Bhāṣya-informed study translation

> In the Desire Realm, attachment, hostility and delusion are roots of the
> unwholesome. The three roots of the ethically indeterminate are craving,
> ignorance and discriminative comprehension, each in its ethically
> indeterminate form.

## 6. Philosophical Translation

> To possess an ethical quality is not yet to be a root of that quality. For
> unwholesome roots, the Bhāṣya explicitly requires both unwholesome status
> and root-function. It identifies attachment, hostility, and delusion as the
> three such roots. The Kāśmīra teachers likewise classify indeterminate
> craving, ignorance, and discriminative comprehension as roots of the
> indeterminate. Thus discriminative comprehension is not intrinsically
> liberating; its status and function must be determined in context.

The movement is from predicate to ground:

```text
ethical status
    what the determination is

root-function
    what field the determination generates and sustains
```

Classification and production must be represented separately.

## 7. Technical Vocabulary

**`Mūla` — root or generative ground**

Not merely an early member of a sequence. A `mūla` grounds and reproduces a
field of determinations. The Bhāṣya requires root-status in addition to the
ethical status possessed by the factor itself.

**`Akuśalamūla` — root of the unwholesome**

The Bhāṣya defines it conjunctively:

```text
it is itself unwholesome
and
it is a root of unwholesome dharmas
```

The three are greed or attachment, hatred or hostility, and unwholesome
delusion.

**The restriction on `moha`**

Ignorance conjoined with satkāya-view or extreme-grasping view was classified as
indeterminate in VAK 5.19. It therefore cannot be an unwholesome root. The
third root is the remaining unwholesome delusion.

**`Avyākṛtamūla` — root of the ethically indeterminate**

The adopted reading is supported by the Bhāṣya's explicit question,
answer, and enumeration. The category names a positive generative structure,
not an absence of causal determination.

**`Tṛṣṇā`, `avidyā`, and `mati / prajñā`**

In their indeterminate modes, craving, ignorance, and discriminative comprehension
are the three roots. The Kāśmīra classification extends even to resultant
`prajñā`.

**`Vipākaja` — born of maturation**

A determination arising as a result of previous karma. Its inclusion shows
the breadth of the Kāśmīra theory of indeterminate roots.

**Kāśmīra attribution**

The claim that every indeterminate instance of craving, ignorance, and
`prajñā`, including resultant cognition, is an indeterminate root is explicitly
attributed to the Kāśmīras. It should not be presented as an unattributed
consensus.

## 8. Logical Determination

Is every unwholesome anuśaya a root of the unwholesome? Take conceit in the
Desire Realm. It passes the ethical test of 5.19. The Bhāṣya asks a second
question. Does it function as a root? Only attachment, hostility and the
qualifying delusion pass both tests. Delusion conjoined with either of the
two indeterminate views fails the first.

Read the second list as the Kāśmīra teachers do. Even discriminative
comprehension born of maturation qualifies if ethically indeterminate.
Compare an instance of wholesome Prajñā. Calling both instances *prajñā*
cannot settle their status as roots.

```nltk-sem
first : (RealmOf(unwholesome,desire) & Root(attachment,unwholesome) & Root(hostility,unwholesome) & Root(delusion,unwholesome))
second : (Count(indeterminate,three) & Root(craving,indeterminate) & Root(ignorance,indeterminate) & Root(prajna,indeterminate))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(RealmOf(unwholesome,desire) & Root(attachment,unwholesome) & Root(hostility,unwholesome) & Root(delusion,unwholesome) & Count(indeterminate,three) & Root(craving,indeterminate) & Root(ignorance,indeterminate) & Root(prajna,indeterminate))

# THEORY criterion
# EXPECT criterion T
all x.(Root(x,unwholesome) <-> (Bad(x) & GroundsBad(x)))

# THEORY status_alone
# EXPECT status_alone F
all x.(Bad(x) -> Root(x,unwholesome))

# THEORY exception
# EXPECT exception T
-Bad(joined_ignorance) & -Root(joined_ignorance,unwholesome)

# THEORY qualified
# EXPECT qualified T
all x.(IsPrajna(x) -> (NeutralRoot(x) <-> Neutral(x)))

# THEORY all_prajna
# EXPECT all_prajna F
all x.(IsPrajna(x) -> NeutralRoot(x))
```

```nltk-valuation
attachment => attachment
craving => craving
delusion => delusion
desire => desire
hostility => hostility
ignorance => ignorance
indeterminate => indeterminate
joined_ignorance => joined_ignorance
prajna => prajna
three => three
unwholesome => unwholesome
RealmOf => {(unwholesome,desire)}
Root => {(attachment,unwholesome), (hostility,unwholesome), (delusion,unwholesome), (craving,indeterminate), (ignorance,indeterminate), (prajna,indeterminate)}
Count => {(indeterminate,three)}
Bad => {attachment, hostility, delusion, conceit}
GroundsBad => {attachment, hostility, delusion}
IsPrajna => {maturation_born, wholesome_insight}
NeutralRoot => {maturation_born}
Neutral => {maturation_born, joined_ignorance}
```

## 9. Interpretive Note

VAK 5.20 gives the fourfold architecture an explicit center: `mūla` is
generative ground. Ethical classification from VAK 5.19 becomes a system only
when we know which determinations reproduce the corresponding field.

```text
hetu
    mūla as the generative reason or root

phala
    the unwholesome or indeterminate field reproduced from that root

āśraya
    Basis in which the root operates; its realm must be specified separately

ālambana
    Support taken by a cognition; its relation to the Condition is distinct
```

The appearance of `mati`, explicitly glossed as `prajñā`, among indeterminate
roots is crucial for the Yoga–Organon architecture. It supports the inference
that discriminative comprehension considered in abstraction is not yet Path. A formal
capacity to distinguish can organize bondage, ethical neutrality, or
liberation according to the system in which it is active.

This lets us state the Aṣṭāṅga–Bhūmi distinction exactly:

```text
Aṣṭāṅga
    Path in itself
    the internally complete articulation in which each aṅga
    receives its liberative function from the whole

Bhūmis
    Path in appearance
    the achieved levels through which that complete articulation
    becomes concrete and objectively manifest
```

An `aṅga` abstracted from this whole is merely a formal capacity. `Prajñā`, for
example, does not liberate because its name is exalted; it liberates when its
object, support, causal function, and result are determined within the Path in
itself. The bhūmis then display that inner articulation as achieved existence.

Thus Path Objectivity has both sides:

```text
inner systematic form
    determines what each function means

appearing Path-levels
    actualize and exhibit that meaning
```

Neither side is complete alone. Without Aṣṭāṅga, the bhūmis would be an
external succession of stages. Without the bhūmis, Aṣṭāṅga would remain an
unmanifest schema. Their unity is the Concrete Path.

This is Organon–Yoga reconstruction. Its textual ground in VAK 5.20 is the
distinction between ethical status and generative root-function, together with
the Bhāṣya's inclusion of indeterminate `prajñā` among the Kāśmīra roots.

## 10. OWL++ Seed

```ttl
vak:VAK_5_20 a vak:Karika ;
    rdfs:label "VAK 5.20" ;
    vak:continues vak:VAK_5_19 ;
    vak:hasTopic vak:EthicalRoot,
                 vak:GenerativeGround .

vak:UnwholesomeRootSet
    vak:includes vak:Attachment,
                 vak:Hostility,
                 vak:UnwholesomeDelusion .

vak:IndeterminateRootSet
    vak:includes vak:IndeterminateCraving,
                 vak:IndeterminateIgnorance,
                 vak:IndeterminateDiscriminativeCognition .

vak:RootStatusRule a vak:GenerativeRule ;
    vak:requires vak:MatchingEthicalStatus,
                 vak:ProductiveRootFunction ;
    vak:produces vak:EthicalRootStatus .

vak:KashmiraIndeterminateRootDoctrine
    a vak:AttributedDoctrine ;
    vak:attributedTo vak:KashmiraAbhidharmikas ;
    vak:includes vak:ResultantIndeterminatePrajna .

vak:ConcretePath a vak:HigherObjectivity ;
    vak:hasInnerArticulation vak:AstangaPathInItself ;
    vak:hasAppearance vak:PathBhumis ;
    vak:articulates vak:HetuFunction,
                    vak:PhalaFunction,
                    vak:AsrayaFunction,
                    vak:AlambanaFunction .
```

The seed separates ethical property from productive role and represents
Aṣṭāṅga and the bhūmis as the inner and appearing sides of one Concrete Path,
without attributing that comparative synthesis to the kārikā.
