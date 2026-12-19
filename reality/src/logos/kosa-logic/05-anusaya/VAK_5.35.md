# VAK_5.35 — Desire and Existence Āsravas

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामे सपर्यवस्थानाः क्लेशाः कामास्रवो विना ।
मोहेनानुशया एव रूपारूप्ये भवास्रवः ॥ ५.३५ ॥
```

## 2. Sanskrit (IAST)

```text
kāme saparyavasthānāḥ kleśāḥ kāmāsravo vinā |
mohenānuśayā eva rūpārūpye bhavāsravaḥ || 5.35 ||
```

After VAK 5.34 explains the arising of a particular kleśa, VAK 5.35
reclassifies the afflictive field under the first two `āsravas`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kāme` | locative singular | in the Desire Realm |
| `sa-paryavasthānāḥ` | nominative plural compound | together with the enveloping afflictions |
| `kleśāḥ` | nominative plural masculine | afflictions |
| `kāma-āsravaḥ` | nominative singular masculine | the influx of desire |
| `vinā mohena` | indeclinable governing instrumental | apart from delusion or ignorance |
| `anuśayāḥ eva` | nominative plural with restrictive particle | the anuśayas alone |
| `rūpa-arūpye` | locative dual | in the Form and Formless Realms |
| `bhava-āsravaḥ` | nominative singular masculine | the influx of existence |

The singular collective predicates `kāmāsravaḥ` and `bhavāsravaḥ` gather
plural afflictive factors under new functional classifications.

```text
# tokens: kāme sa-paryavasthānāḥ kleśāḥ kāma-āsravaḥ vinā mohena anuśayāḥ eva rūpa-arūpye bhava-āsravaḥ
```

## 4. Grammar

Do not pause at the end of the first line. *Vinā* needs its complement. Read
on to the instrumental *mohena*, “apart from delusion.” The Bhāṣya repeats
both words after the second clause. The exclusion applies twice.

Compare the locatives. *Kāme* is singular. In Desire, *sa-paryavasthānāḥ*
brings the enveloping afflictions into the count. *Rūpārūpye* takes
Form and Formless together. Here *eva* restricts the count to the anuśayas
alone.

In each clause the things counted are plural. What they constitute,
*kāmāsravaḥ* or *bhavāsravaḥ*, is singular.

```nltk-fcfg
% start S
# tokens: kāme sa-paryavasthānāḥ kleśāḥ kāma-āsravaḥ vinā mohena anuśayāḥ eva rūpa-arūpye bhava-āsravaḥ
S[SEM=<(?a & ?b & ?c)>] -> LOWER[SEM=?a] OMIT[SEM=?b] UPPER[SEM=?c]
LOWER[SEM=<(Counts(?i,?r,?f) & Adds(?i,?w))>] -> DESIRE[CASE=loc,NUM=sg,SEM=?r] WITH[CASE=nom,NUM=?n,SEM=?w] FACTORS[CASE=nom,NUM=?n,SEM=?f] FIRST[CASE=nom,NUM=sg,SEM=?i]
OMIT[SEM=<(Excludes(desire_influx,?x) & Excludes(existence_influx,?x))>] -> EXCEPT IGNORANCE[CASE=ins,SEM=?x]
UPPER[SEM=<Counts(?i,?r,?f)>] -> LATENT[CASE=nom,NUM=pl,SEM=?f] ONLY HIGHER[CASE=loc,NUM=du,SEM=?r] SECOND[CASE=nom,NUM=sg,SEM=?i]
DESIRE[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
WITH[CASE=nom,NUM=pl,SEM=<envelopments>] -> 'sa-paryavasthānāḥ'
FACTORS[CASE=nom,NUM=pl,SEM=<afflictions>] -> 'kleśāḥ'
FIRST[CASE=nom,NUM=sg,SEM=<desire_influx>] -> 'kāma-āsravaḥ'
EXCEPT -> 'vinā'
IGNORANCE[CASE=ins,NUM=sg,SEM=<ignorance>] -> 'mohena'
LATENT[CASE=nom,NUM=pl,SEM=<anusayas>] -> 'anuśayāḥ'
ONLY -> 'eva'
HIGHER[CASE=loc,NUM=du,SEM=<higher>] -> 'rūpa-arūpye'
SECOND[CASE=nom,NUM=sg,SEM=<existence_influx>] -> 'bhava-āsravaḥ'
```

```nltk-dep
'kleśāḥ' -> 'kāme' | 'sa-paryavasthānāḥ'
'kāma-āsravaḥ' -> 'kleśāḥ' | 'mohena' | 'bhava-āsravaḥ'
'mohena' -> 'vinā'
'bhava-āsravaḥ' -> 'anuśayāḥ'
'anuśayāḥ' -> 'eva' | 'rūpa-arūpye'
```

## 5. Translation

### Literal Translation

> In Desire the afflictions together with the envelopments, apart from
> delusion, are the influx of desire. In Form and Formless the anuśayas alone
> [apart from delusion] are the influx of existence.

### Bhāṣya-informed study translation

> Set ignorance aside in each realm. In Desire the afflictions together with
> the enveloping afflictions constitute the influx of desire. In Form and
> Formless the anuśayas alone constitute the influx of existence.

## 6. Philosophical Translation

> The first two āsravas classify afflictive factors by realm and by what the
> present enumeration counts. The Desire Realm total includes ten envelopments;
> the higher-realm total counts only non-ignorance anuśayas. The objection about
> torpor and restlessness makes presence in a realm distinct from separate
> membership in this count. The Kāśmīra reply names lack of independence as
> the reason for that exclusion, leaving its fuller criterion unstated here.

This classification gives the individual-path inquiry a precise inventory of
what is counted. It does not by itself describe an individual's course of
affliction or the reason the two higher realms form one āsrava; the latter
question opens in 5.36.

## 7. Technical Vocabulary

**`Āsrava` — influx or contaminating current**

A canonical functional grouping of afflictive factors. The Bhāṣya introduces
three: desire-influx, existence-influx, and ignorance-influx.

**`Kāmāsrava` — desire-influx**

The non-ignorance afflictions of the Desire Realm together with its ten
paryavasthānas: forty-one counted items.

**`Bhavāsrava` — existence-influx**

The non-ignorance anuśayas of the Form and Formless Realms combined: fifty-
two counted items.

**`Paryavasthāna` — afflictive envelopment**

Included independently in desire-influx. Torpor and restlessness occur in the
higher realms, but the Kāśmīra reply excludes them as separate members of this
enumeration because of `asvātantrya`.

**`Asvātantrya` — lack of independence**

A reason attributed to the Kāśmīra teachers for excluding the two named
higher-realm envelopments from this count. The present unit does not define
a general criterion of independence.

**`Dravya` — counted factor**

The Bhāṣya counts forty-one factors under desire āsrava and fifty-two under
existence āsrava. The Kāśmīra reply about higher-realm paryavasthānas concerns
whether they are counted independently here.

**Alternative functional classifications**

The Bhāṣya also lists four floods (`ogha`), four yokes (`yoga`), and four
appropriations (`upādāna`). Their detailed membership is treated later.

## 8. Logical Determination

Return to the 36, 31 and 31 of
[5.04–05](VAK_5.05.md#8-logical-determination). Each realm has five
instances of ignorance, one in each abandonment class. Set those five aside
in each realm. Keep them for [5.36](VAK_5.36.md#8-logical-determination).

In Desire we have 31 anuśayas left. The ten enveloping afflictions bring the
count to 41. Form and Formless each have 26 left. Together they give 52.

Why stop at 52? The objection is exact. Torpor and restlessness occur in the
higher realms too. The Kāśmīra teachers answer that neither counts
independently there. We need two questions even for a single factor. Does it
occur here? Does this enumeration give it an entry of its own?

```nltk-sem
lower : (Counts(desire_influx,desire,afflictions) & Adds(desire_influx,envelopments))
omit : (Excludes(desire_influx,ignorance) & Excludes(existence_influx,ignorance))
upper : Counts(existence_influx,higher,anusayas)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Counts(desire_influx,desire,afflictions) & Adds(desire_influx,envelopments) & Excludes(desire_influx,ignorance) & Excludes(existence_influx,ignorance) & Counts(existence_influx,higher,anusayas))

# THEORY scope
# EXPECT scope T
all x.(Excludes(desire_influx,x) <-> Excludes(existence_influx,x))

# THEORY extra
# EXPECT extra F
Adds(existence_influx,envelopments) & Adds(desire_influx,envelopments)

# THEORY objection
# EXPECT objection T
Occurs(higher,torpor) & Occurs(higher,restlessness)

# THEORY presence
# EXPECT presence F
all x.(Occurs(higher,x) -> Independent(higher,x))

# THEORY reply
# EXPECT reply T
all x.(Extra(x) -> (Occurs(higher,x) & -Independent(higher,x)))

# THEORY two
# EXPECT two T
Size(desire_influx,count_41) & Size(existence_influx,count_52)
```

```nltk-valuation
afflictions => afflictions
anusayas => anusayas
desire => desire
desire_influx => desire_influx
envelopments => envelopments
existence_influx => existence_influx
count_52 => count_52
count_41 => count_41
higher => higher
ignorance => ignorance
restlessness => restlessness
torpor => torpor
Counts => {(desire_influx,desire,afflictions), (existence_influx,higher,anusayas)}
Adds => {(desire_influx,envelopments)}
Excludes => {(desire_influx,ignorance), (existence_influx,ignorance)}
Occurs => {(higher,torpor), (higher,restlessness), (higher,attachment)}
Extra => {torpor, restlessness}
Independent => {(higher,attachment)}
Size => {(desire_influx,count_41), (existence_influx,count_52)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya begins with “these very anuśayas” and
lists three āsravas, four floods, four yokes, and four appropriations. It then
gives exact memberships for desire and existence āsrava: thirty-one plus ten
and twenty-six plus twenty-six. The *Prakaraṇa* objection names additional
higher-realm envelopments, and the Kāśmīra answer excludes them from the
present count because they lack independence.

**Organon determination.** Occurrence, domain, and counted membership must be
represented separately. A factor can occur in a realm and still be omitted
from a particular total. This is a project-level reading of the objection and
reply, not a general criterion for independence supplied by the source.

**The individual path.** These counts constrain any later account of how
an individual's afflictions operate: a claim about a given factor must say
which realm and which classification it concerns. This unit establishes the
inventory; 5.36 asks why the two higher realms are combined and why ignorance
is separately classified.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Anusaya
Class: Paryavasthana
Class: Asrava
Class: DesireInflux
    SubClassOf: Asrava
Class: ExistenceInflux
    SubClassOf: Asrava
Class: FunctionalClassification

ObjectProperty: belongsToRealm
    Domain: AfflictiveFactor
    Range: realm

ObjectProperty: memberOfInflux
    Domain: AfflictiveFactor
    Range: Asrava

DataProperty: isIgnorance
    Domain: AfflictiveFactor
    Range: Boolean

DataProperty: hasIndependentStanding
    Domain: AfflictiveFactor
    Range: Boolean

Rule: DesireRealmFactor(?x)
    AND [Anusaya(?x) OR Paryavasthana(?x)]
    AND isIgnorance(?x, false)
    -> memberOfInflux(?x, DesireInflux)

Rule: HigherRealmAnusaya(?x)
    AND isIgnorance(?x, false)
    -> memberOfInflux(?x, ExistenceInflux)

Constraint: occursInRealm(?x, ?d)
    doesNotEntail hasIndependentMembership(?x, ?classification)

View: AsravaClassification
    Projects: UnderlyingAfflictiveField
    Preserves: FactorIdentity, realm, Provenance
```

The seed treats `āsrava` as a functionally grounded view of the same afflictive
field. It preserves the factors and their relations rather than multiplying
the ontology whenever the classification changes.
