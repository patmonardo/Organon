# VAK_5.47 — Eight Enveloping Afflictions

## 1. Sanskrit (Devanāgarī)

```sanskrit
आह्रीक्यमनपत्राप्यमीर्ष्यामात्सर्यमुद्धवः ।
कौकृत्यं स्त्यानमिद्धं च पर्यवस्थानमष्टधा ॥ ५.४७ ॥
```

## 2. Sanskrit (IAST)

```text
āhrīkyam anapatrāpyam īrṣyā mātsaryam uddhavaḥ |
kaukṛtyaṃ styānamiddhaṃ ca paryavasthānam aṣṭadhā || 5.47 ||
```

VAK 5.47 gives the Prakaraṇaśāstra's eightfold enumeration of
`paryavasthāna`. The Bhāṣya also cites broader sūtra usage of the term.

**Textual caution.** The kārikā witness reads `uddhavaḥ`; following prose
identifies the factor as `auddhatya`. The running verse also transmits
`āhlīkyam` where the official kārikā has `āhrīkyam`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `āhrīkyam` | nominative singular neuter | shamelessness, absence of moral self-restraint |
| `anapatrāpyam` | nominative singular neuter | lack of moral concern or embarrassment |
| `īrṣyā` | nominative singular feminine | envy |
| `mātsaryam` | nominative singular neuter | avarice or stinginess |
| `uddhavaḥ` | transmitted nominative singular masculine | excitation; explained as `auddhatya` in the prose |
| `kaukṛtyam` | nominative singular neuter | remorse or regret |
| `styānam` | nominative singular neuter | torpor or mental incapacity |
| `middham` | nominative singular neuter | sleepiness or languor |
| `ca` | conjunction | and |
| `paryavasthānam` | nominative singular neuter collective | envelopment or dominating affliction |
| `aṣṭadhā` | indeclinable adverb | eightfold |

The list contains nouns of different grammatical genders, coordinated under
the collective classification `paryavasthānam aṣṭadhā`.

```text
# tokens: āhrīkyam anapatrāpyam īrṣyā mātsaryam uddhavaḥ kaukṛtyam styānam middham ca paryavasthānam aṣṭadhā
```

## 4. Grammar

**Count before translating.** The first line contains five names.
*Kaukṛtyam* gives the sixth. Look inside *styānamiddham* for the seventh and
eighth. Resolve the expression into *styānam* and *middham* for the count.
The following *ca* closes the list.

The singular *paryavasthānam* names the class. *Aṣṭadhā* tells us how many
ways it divides. The name of the text that makes this division comes from
the introduction in the Bhāṣya.

```nltk-fcfg
% start S
# tokens: āhrīkyam anapatrāpyam īrṣyā mātsaryam uddhavaḥ kaukṛtyam styānam middham ca paryavasthānam aṣṭadhā
S[SEM=<(?s0 & ?s1 & ?s2)>] -> FIRST[SEM=?s0] LAST[SEM=?s1] COUNT[SEM=?s2]
FIRST[SEM=<(Eight(?shamelessness) & Eight(?unconcern) & Eight(?envy) & Eight(?avarice) & Eight(?excitation))>] -> SHAMELESSNESS[CASE=nom,NUM=sg,GEN=n,SEM=?shamelessness] UNCONCERN[CASE=nom,NUM=sg,GEN=n,SEM=?unconcern] ENVY[CASE=nom,NUM=sg,GEN=f,SEM=?envy] AVARICE[CASE=nom,NUM=sg,GEN=n,SEM=?avarice] EXCITATION[CASE=nom,NUM=sg,GEN=m,SEM=?excitation]
LAST[SEM=<(Eight(?remorse) & Eight(?torpor) & Eight(?sleepiness))>] -> REMORSE[CASE=nom,NUM=sg,GEN=n,SEM=?remorse] TORPOR[CASE=nom,NUM=sg,GEN=n,SEM=?torpor] SLEEPINESS[CASE=nom,NUM=sg,GEN=n,SEM=?sleepiness] AND
COUNT[SEM=<Count(?envelopment,?eight)>] -> ENVELOPMENT[CASE=nom,NUM=sg,GEN=n,SEM=?envelopment] EIGHTFOLD[SEM=?eight]
SHAMELESSNESS[CASE=nom,NUM=sg,GEN=n,SEM=<shamelessness>] -> 'āhrīkyam'
UNCONCERN[CASE=nom,NUM=sg,GEN=n,SEM=<unconcern>] -> 'anapatrāpyam'
ENVY[CASE=nom,NUM=sg,GEN=f,SEM=<envy>] -> 'īrṣyā'
AVARICE[CASE=nom,NUM=sg,GEN=n,SEM=<avarice>] -> 'mātsaryam'
EXCITATION[CASE=nom,NUM=sg,GEN=m,SEM=<excitation>] -> 'uddhavaḥ'
REMORSE[CASE=nom,NUM=sg,GEN=n,SEM=<remorse>] -> 'kaukṛtyam'
TORPOR[CASE=nom,NUM=sg,GEN=n,SEM=<torpor>] -> 'styānam'
SLEEPINESS[CASE=nom,NUM=sg,GEN=n,SEM=<sleepiness>] -> 'middham'
AND -> 'ca'
ENVELOPMENT[CASE=nom,NUM=sg,GEN=n,SEM=<envelopment>] -> 'paryavasthānam'
EIGHTFOLD[SEM=<eight>] -> 'aṣṭadhā'
```

```nltk-dep
'paryavasthānam' -> 'āhrīkyam' | 'aṣṭadhā'
'āhrīkyam' -> 'kaukṛtyam' | 'anapatrāpyam' | 'īrṣyā' | 'mātsaryam' | 'uddhavaḥ'
'kaukṛtyam' -> 'styānam' | 'middham' | 'ca'
```

## 5. Translation

### Literal Translation

> Shamelessness, lack of moral concern, envy, avarice, excitation, remorse,
> torpor, and sleepiness: envelopment is eightfold.

### Bhāṣya-informed study translation

> The Prakaraṇaśāstra counts eight enveloping afflictions. They are
> shamelessness, lack of moral concern, envy, avarice, excitation, remorse,
> torpor and sleepiness.

## 6. Philosophical Translation

> “Envelopment” does not have one context-free extension. A sūtra may use the
> word even for a kleśa; the Prakaraṇaśāstra selects eight named factors here.
> Their enumeration fixes a determinate scope for this classification without
> implying four formal pairs or a causal order among them.

## 7. Technical Vocabulary

**`Paryavasthāna` — envelopment or dominating affliction**

A contextual functional designation. The Bhāṣya does not define it here as a
separate ontological stage reached when an upakleśa becomes manifest; it even
permits kleśas themselves to receive the designation in sūtra usage.

**`Āhrīkya` — shamelessness**

One of the eight named by the Prakaraṇaśāstra. Its definition belongs outside
the present Bhāṣya unit.

**`Anapatrāpya` — lack of moral concern**

Another member of the eight, distinct from shamelessness in the enumeration.

**`Īrṣyā` — envy**

Named here as an envelopment; its definition follows in the next unit.

**`Mātsarya` — avarice or stinginess**

Named here as an envelopment alongside envy.

**`Auddhatya` — excitation or restlessness**

The standard technical identification of the transmitted `uddhavaḥ`, confirmed
in the following prose. The kārikā reading remains visible.

**`Kaukṛtya` — remorse or regret**

One of the eight named factors. Its further qualification is taken up after
this verse.

**`Styāna` — torpor**

Listed separately from sleepiness.

**`Middha` — sleepiness**

The eighth member of the Prakaraṇaśāstra list. Its definition and afflicted
status qualification belong to the following prose.

## 8. Logical Determination

**Which list answers the question?** A sūtra can speak of sensual attachment
itself as an envelopment. Try inserting it into the eight just counted. All
eight places are already occupied. The broad use of a word in a sūtra does
not decide membership in the narrower list.

Keep the eight together. In 5.48 two further names will change the answer to
the question posed at 5.42.

```nltk-sem
first : (Eight(shamelessness) & Eight(unconcern) & Eight(envy) & Eight(avarice) & Eight(excitation))
last : (Eight(remorse) & Eight(torpor) & Eight(sleepiness))
count : Count(envelopment,eight)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Eight(shamelessness) & Eight(unconcern) & Eight(envy) & Eight(avarice) & Eight(excitation)) & (Eight(remorse) & Eight(torpor) & Eight(sleepiness)) & Count(envelopment,eight))

# THEORY wider
# EXPECT wider T
Sutra(sensual_attachment) & -Eight(sensual_attachment)

# THEORY overlap
# EXPECT overlap F
all x.(Sutra(x) -> Eight(x))
```

```nltk-valuation
avarice => avarice
eight => eight
envelopment => envelopment
envy => envy
excitation => excitation
remorse => remorse
sensual_attachment => sensual_attachment
shamelessness => shamelessness
sleepiness => sleepiness
torpor => torpor
unconcern => unconcern
Eight => {shamelessness, unconcern, envy, avarice, excitation, remorse, torpor, sleepiness}
Count => {(envelopment,eight)}
Sutra => {sensual_attachment}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya moves from the chapter's restricted
upakleśa scope to the question “What are the paryavasthānas?” Before giving the
eightfold list, it notes that kleśas themselves can bear this designation in a
sūtra. It then attributes the eight to the Prakaraṇaśāstra.

**Two attested scopes.** The local passage distinguishes:

```text
sūtra usage
    → may include kleśas

Prakaraṇaśāstra
    → eight named factors
```

The next unit takes up the Vaibhāṣika count that matters for 5.42's objection.

**No four-pair doctrine.** The order may invite useful comparisons, but the
Bhāṣya does not arrange the eight into four formal pairs. Nor does it define
`paryavasthāna` as the final manifest stage of a root-to-derivative causal
sequence. Such structures must not be presented as source doctrine.

**Organon interpretation.** A proposed Dataset would separate concept,
classification scheme, and membership assertion:

```text
ParyavasthānaMembership
    hasFactor
    hasScheme
    hasTextualSource
```

This allows differing authoritative extensions without flattening them or
manufacturing inconsistency. It is a project-level representation of the
Bhāṣya's provenance distinctions.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Paryavasthana
Class: ClassificationScheme
Class: SutraUsage
    SubClassOf: ClassificationScheme
Class: PrakaranaScheme
    SubClassOf: ClassificationScheme
Class: MembershipAssertion

Class: Shamelessness
Class: LackOfMoralConcern
Class: Envy
Class: Avarice
Class: Excitation
Class: Remorse
Class: Torpor
Class: Sleepiness

ObjectProperty: assertsMember
    Domain: MembershipAssertion
    Range: AfflictiveFactor

ObjectProperty: underScheme
    Domain: MembershipAssertion
    Range: ClassificationScheme

Constraint: MembershipAssertion(?a)
    requires underScheme(?a, ?scheme)
    AND assertsMember(?a, ?factor)

View: PrakaranaParyavasthana
    Members: 8
    Preserves: FactorIdentity, SourceAttribution
```

The seed records the present eightfold enumeration with its source attribution
and avoids turning the kārikā's list into an unsupported genetic hierarchy.
