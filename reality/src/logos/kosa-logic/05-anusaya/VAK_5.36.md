# VAK_5.36 — One Existence Āsrava, Separate Ignorance

## 1. Sanskrit (Devanāgarī)

```sanskrit
अव्याकृतान्तर्मुखा हि ते समाहितभूमिकाः ।
अत एकीकृताः मूलमविद्येत्यास्रवः पृथक् ॥ ५.३६ ॥
```

## 2. Sanskrit (IAST)

```text
avyākṛtāntarmukhā hi te samāhitabhūmikāḥ |
ata ekīkṛtāḥ mūlam avidyety āsravaḥ pṛthak || 5.36 ||
```

VAK 5.36 gives the reasons for the classifications introduced in VAK 5.35:
the two higher domains are unified by threefold similarity, while ignorance
is separated because it is the root.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `avyākṛtāḥ` | nominative plural masculine | ethically indeterminate |
| `antarmukhāḥ` | nominative plural masculine | inward-facing or inward-directed |
| `hi` | explanatory particle | for, because |
| `te` | nominative plural masculine pronoun | those higher-domain anuśayas |
| `samāhita-bhūmikāḥ` | nominative plural compound | belonging to concentrated planes |
| `ataḥ` | ablatival adverb | therefore, for this reason |
| `ekīkṛtāḥ` | nominative plural past passive participle | made one, unified |
| `mūlam` | nominative or accusative neuter singular | root |
| `avidyā` | nominative singular feminine | ignorance |
| `iti` | quotative or reason-marking particle | on the determination that |
| `āsravaḥ pṛthak` | nominative singular with adverb | a separate influx |


The first half predicates three common determinations of `te`; the second draws
two distinct classificatory consequences: unification by similarity and
separation by roothood.

```text
# tokens: avyākṛtāḥ antarmukhāḥ hi te samāhita-bhūmikāḥ ataḥ ekīkṛtāḥ mūlam avidyā iti āsravaḥ pṛthak
```

## 4. Grammar

The pronoun *te* looks back to the two groups of anuśayas counted together
in 5.35. Three nominative plurals describe them. *Hi* introduces the reason.
*Ataḥ* picks up all three descriptions and draws the conclusion *ekīkṛtāḥ*,
“they have been made one.”

Now the number changes. *Avidyā* is feminine singular and *mūlam* is its
predicate noun, “root.” The Bhāṣya supplies the missing genitive, *sarveṣāṃ
teṣām*, “of them all.” *Iti* closes the reason. With *āsravaḥ pṛthak* we
have the result, a separate influx.

```nltk-fcfg
% start S
# tokens: avyākṛtāḥ antarmukhāḥ hi te samāhita-bhūmikāḥ ataḥ ekīkṛtāḥ mūlam avidyā iti āsravaḥ pṛthak
S[SEM=<(?a & ?b)>] -> TOGETHER[SEM=?a] SEPARATE[SEM=?b]
TOGETHER[SEM=<(Shared(?h,?a) & Shared(?h,?b) & Shared(?h,?c) & Unified(?h))>] -> ETHICAL[CASE=nom,NUM=?n,SEM=?a] INWARD[CASE=nom,NUM=?n,SEM=?b] FOR THEY[CASE=nom,NUM=?n,SEM=?h] LEVEL[CASE=nom,NUM=?n,SEM=?c] HENCE ONE[CASE=nom,NUM=?n]
SEPARATE[SEM=<(Root(?i) & Separate(influx,?i))>] -> ROOT[CASE=nom,NUM=?n] IGNORANCE[CASE=nom,NUM=?n,SEM=?i] REASON INFLUX[CASE=nom,NUM=sg] APART
ETHICAL[CASE=nom,NUM=pl,SEM=<indeterminate>] -> 'avyākṛtāḥ'
INWARD[CASE=nom,NUM=pl,SEM=<inward>] -> 'antarmukhāḥ'
FOR -> 'hi'
THEY[CASE=nom,NUM=pl,SEM=<higher>] -> 'te'
LEVEL[CASE=nom,NUM=pl,SEM=<concentrated>] -> 'samāhita-bhūmikāḥ'
HENCE -> 'ataḥ'
ONE[CASE=nom,NUM=pl] -> 'ekīkṛtāḥ'
ROOT[CASE=nom,NUM=sg,GEN=n] -> 'mūlam'
IGNORANCE[CASE=nom,NUM=sg,GEN=f,SEM=<ignorance>] -> 'avidyā'
REASON -> 'iti'
INFLUX[CASE=nom,NUM=sg] -> 'āsravaḥ'
APART -> 'pṛthak'
```

```nltk-dep
'te' -> 'avyākṛtāḥ' | 'antarmukhāḥ' | 'hi' | 'samāhita-bhūmikāḥ'
'ekīkṛtāḥ' -> 'te' | 'ataḥ' | 'āsravaḥ'
'avidyā' -> 'mūlam' | 'iti'
'āsravaḥ' -> 'avidyā' | 'pṛthak'
```

## 5. Translation

### Literal Translation

> For they are ethically indeterminate, inward-facing and of concentrated
> planes. Hence they are made one. Since ignorance is the root, [it is] a
> separate influx.

### Bhāṣya-informed study translation

> The anuśayas of Form and Formless constitute a single influx because both
> groups are ethically indeterminate, operate inwardly and belong to
> concentrated planes. Ignorance forms a separate influx because it is the
> root of them all.

## 6. Philosophical Translation

> Classification follows its explanatory ground. Under the determination of
> operative mode, afflictions distributed across two distinct domains form one
> current because their ethical status, direction, and belonging to
> concentrated planes agree.
> Under the determination of causal rank, ignorance must be separated from the
> very afflictions among which it occurs, because it is their generative root.
> Rational classification therefore both unifies and differentiates: identity
> follows shared function, while difference follows asymmetric grounding.

The root is not thereby removed from the conditioned field. Its distinctness
is the distinctness of its office within that field.

## 7. Technical Vocabulary

**`Avyākṛta` — ethically indeterminate**

One shared determination of Form and Formless Realm affliction. It does not
mean causally inert or liberating.

**`Antarmukha-pravṛtta` — inward-directed in operation**

The Bhāṣya's expanded form of the kārikā's `antarmukha`; it specifies
inward-directed operation in both higher-domain groups.

**`Samāhita-bhūmika` — belonging to concentrated planes**

Both groups belong to concentrated planes, without implying that their
particular planes are identical.

**`Trividhena sādhamyerṇa` — through threefold similarity**

The running form `sādhamyerṇa` is anomalous; the three listed properties
ground the grouping of the higher-domain anuśayas.

**`Ekīkṛta` — unified**

Gathered under a single functional classification. This does not erase the
distinction between the Form and Formless Realms.

**`Mūla` — root**

The root relation assigned to ignorance relative to the other afflictions.
It is the stated reason for a separate ignorance āsrava.

**`Avidyāsrava` — ignorance-influx**

The five modes of ignorance across each of the three domains, totaling fifteen
items, classified separately because of their root-function.

## 8. Logical Determination

The two groups of 26 would have the same size even if we put them in
different influxes. Why combine them? Both are ethically indeterminate, both
operate inwardly and both belong to concentrated planes. The Bhāṣya appeals
to the same reason for the name “existence” as in
[5.02](VAK_5.02_bhasya.md).

Now recover the five cases of ignorance set aside in each realm. They give a
third influx of 15. Why separate them from their companions? Here the
question is what serves as root for them all. The ground of the first
classification was resemblance. The ground of the second is a relation of
dependence.

Count once more. The 41, 52 and 15 account for the original 98 anuśayas and
the ten enveloping afflictions. Keep these 108 in view when the names
change.

```nltk-sem
together : (Shared(higher,indeterminate) & Shared(higher,inward) & Shared(higher,concentrated) & Unified(higher))
separate : (Root(ignorance) & Separate(influx,ignorance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Shared(higher,indeterminate) & Shared(higher,inward) & Shared(higher,concentrated) & Unified(higher) & Root(ignorance) & Separate(influx,ignorance))

# THEORY common
# EXPECT common T
all x.(Shared(higher,x) <-> (Has(form,x) & Has(formless,x)))

# THEORY root
# EXPECT root T
Root(ignorance) & Separate(influx,ignorance)

# THEORY realms
# EXPECT realms T
In(desire,ignorance) & In(form,ignorance) & In(formless,ignorance)

# THEORY same
# EXPECT same F
all x.(In(form,x) -> Separate(influx,x))

# THEORY third
# EXPECT third T
Size(ignorance_influx,count_15) & Separate(influx,ignorance)
```

```nltk-valuation
concentrated => concentrated
desire => desire
count_15 => count_15
form => form
formless => formless
higher => higher
ignorance => ignorance
ignorance_influx => ignorance_influx
indeterminate => indeterminate
influx => influx
inward => inward
Shared => {(higher,indeterminate), (higher,inward), (higher,concentrated)}
Has => {(form,indeterminate), (form,inward), (form,concentrated), (formless,indeterminate), (formless,inward), (formless,concentrated)}
Unified => {higher}
Root => {ignorance}
Separate => {(influx,ignorance)}
In => {(desire,ignorance), (form,ignorance), (formless,ignorance), (form,attachment)}
Size => {(ignorance_influx,count_15)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya explains the single existence āsrava
through the three shared traits of Form and Formless Realm anuśayas. It invokes
the earlier naming of `bhavarāga` as a parallel. It then counts fifteen
ignorance factors across the three domains and gives their root relation as
the reason for a separate ignorance āsrava. The opening `bhavāgra` remains a
witness uncertainty, not the translated class-name.

**Organon determination.** A classification records its reason: similarity
of ethical status, direction, and kind of plane groups the higher-domain
anuśayas; root relation separates ignorance. These reasons define distinct
predicates rather than a single undifferentiated membership relation.

**Individual-path inquiry.** The inward-directed operation named here gives a
source-based characteristic of the higher-domain anuśayas. It does not itself
establish a three-power structure of cognition or identify this account with
other philosophical triads. Those comparisons require separate textual
arguments as the path analysis proceeds.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: HigherDomainAnusaya
Class: Asrava
Class: ExistenceInflux
    SubClassOf: Asrava
Class: IgnoranceInflux
    SubClassOf: Asrava
Class: GenerativeRoot
Class: ClassificationRationale

ObjectProperty: groupedInto
    Domain: AfflictiveFactor
    Range: Asrava

ObjectProperty: hasClassificationRationale
    Domain: Asrava
    Range: ClassificationRationale

ObjectProperty: isRootOf
    Domain: AfflictiveFactor
    Range: AfflictiveFactor

DataProperty: hasEthicalStatus
DataProperty: hasDirection
DataProperty: hasCognitivePlane

Rule: HigherDomainAnusaya(?x)
    AND hasEthicalStatus(?x, Avyākṛta)
    AND hasDirection(?x, Inward)
    AND hasCognitivePlane(?x, Concentrated)
    -> groupedInto(?x, ExistenceInflux)

Rule: Avidyā(?x)
    AND isRootOf(?x, OtherAfflictions)
    -> groupedInto(?x, IgnoranceInflux)

Constraint: groupedInto(?x, ?class)
    requires hasClassificationRationale(?class, ?reason)

View: ExistenceInflux
    Reason: ThreefoldOperationalSimilarity

View: IgnoranceInflux
    Reason: GenerativeRoothood
```

The seed makes explanatory grounds first-class. Classification is valid only
through the reason that produces its synthesis or separation.
