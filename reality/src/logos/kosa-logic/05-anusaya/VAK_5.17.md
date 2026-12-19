# VAK_5.17 — Adherence Through Support

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वत्रगा अनुशयाः सकलामनुशेरते ।
स्वभूमिमालम्बनतः स्वनिकायमसर्वगाः ॥ ५.१७ ॥
```

## 2. Sanskrit (IAST)

```text
sarvatragā anuśayāḥ sakalām anuśerate |
svabhūmim ālambanataḥ svanikāyam asarvagāḥ || 5.17 ||
```

The verse states the general rule for the scope of adherence through
Support. VAK 5.18 will introduce its exceptions and the distinct relation of
adherence by conjunction.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarvatragāḥ` | nominative plural masculine | universally ranging anuśayas |
| `anuśayāḥ` | nominative plural masculine | underlying afflictive dispositions |
| `sakalām` | accusative singular feminine | the whole, entire |
| `anuśerate` | third-person plural present middle of `anu-√śī` | adhere to, lie along, persist in relation to |
| `sva-bhūmim` | accusative singular feminine | their own level or sphere |
| `ālambanataḥ` | ablative used adverbially | by way of Support |
| `sva-nikāyam` | accusative singular masculine | their own abandonment-class |
| `asarvagāḥ` | nominative plural masculine | non-universal anuśayas |

Padaccheda: `sarvatragāḥ | anuśayāḥ | sakalām | anuśerate |
sva-bhūmim | ālambanataḥ | sva-nikāyam | asarvagāḥ`.
The second clause carries forward both `anuśerate` and `ālambanataḥ`;
the contrast is between two ranges of adherence through Support.

The Bhāṣya fixes `nikāya` here as one of the five classes determined by mode of
abandonment, not an unspecified collection or social group.

```text
# tokens: sarvatragāḥ anuśayāḥ sakalām anuśerate sva-bhūmim ālambanataḥ sva-nikāyam asarvagāḥ
```

## 4. Grammar

Join *sakalām* across the break to *svabhūmim*. Both are feminine accusative
singular. What do the universally ranging anuśayas adhere to? Their own
level in its entirety. How? *Ālambanataḥ*, through Support.

In the shorter clause the order reverses. *Svanikāyam* is the accusative
object and *asarvagāḥ* the nominative subject. Supply both *anuśerate* and
*ālambanataḥ*. The change from level to class changes the extent of
adherence while the means stays the same.

```nltk-fcfg
% start S
# tokens: sarvatragāḥ anuśayāḥ sakalām anuśerate sva-bhūmim ālambanataḥ sva-nikāyam asarvagāḥ
S[SEM=<(?a & ?b(?m))>] -> FIRST[MEANS=?m,NUM=?n,SEM=?a] SECOND[NUM=?n,SEM=?b]
FIRST[MEANS=?m,NUM=?n,SEM=<Scope(?x,?m,?l)>] -> ALL[NUM=?n,CASE=nom,SEM=?x] SUBJECT[NUM=?n,CASE=nom] WHOLE[GEN=?g,CASE=acc,NUM=?s] VERB[NUM=?n] LEVEL[GEN=?g,CASE=acc,NUM=?s,SEM=?l] THROUGH[SEM=?m]
SECOND[NUM=?n,SEM=<\m.Scope(?x,m,?k)>] -> CLASS[CASE=acc,SEM=?k] LIMITED[CASE=nom,NUM=?n,SEM=?x]
ALL[NUM=pl,CASE=nom,SEM=<universal>] -> 'sarvatragāḥ'
SUBJECT[NUM=pl,CASE=nom] -> 'anuśayāḥ'
WHOLE[CASE=acc,GEN=f,NUM=sg] -> 'sakalām'
VERB[NUM=pl] -> 'anuśerate'
LEVEL[CASE=acc,GEN=f,NUM=sg,SEM=<own_level>] -> 'sva-bhūmim'
THROUGH[SEM=<support>] -> 'ālambanataḥ'
CLASS[CASE=acc,NUM=sg,SEM=<own_class>] -> 'sva-nikāyam'
LIMITED[CASE=nom,NUM=pl,SEM=<limited>] -> 'asarvagāḥ'
```

```nltk-dep
'anuśayāḥ' -> 'sarvatragāḥ'
'anuśerate' -> 'anuśayāḥ' | 'sva-bhūmim' | 'ālambanataḥ' | 'asarvagāḥ'
'sva-bhūmim' -> 'sakalām'
'asarvagāḥ' -> 'sva-nikāyam'
```

## 5. Translation

### Literal Translation

> Universally ranging anuśayas adhere through Support to their whole level,
> non-universal ones to their own class.

### Bhāṣya-informed study translation

> Through Support, universally ranging anuśayas adhere throughout all five
> classes of their own level. Non-universal anuśayas adhere through Support
> only within their own class at that level.

## 6. Philosophical Translation

> An anuśaya's universality is the scope of its objective relation, not an
> unbounded property lodged inside it. The universal disposition can adhere
> across every abandonment-class articulated within its own level; the
> non-universal disposition remains related only to its own determinate class.
> Universality therefore traverses a differentiated whole, while particularity
> occupies one difference internal to that same whole.

The verse gives the structure:

```text
universal
    all five classes within one determinate level

non-universal
    one class within that same kind of level
```

Neither term is intelligible without both `bhūmi` and `nikāya`.

## 7. Technical Vocabulary

**`Anuśerate` — they adhere or lie along**

The Bhāṣya frames this verb through two possible relations: adherence through
Support (`ālambanataḥ`) and adherence through conjunction
(`saṃprayogataḥ`). VAK 5.17 gives the general rule for the first. Anuśaya is
therefore not being treated merely as a concealed item resident in a
continuum.

**`Ālambanataḥ anuśayana` — adherence through Support**

An affliction adheres to a field by taking it as its `ālambana`. The breadth
of this Support relation determines whether its scope is universal or
non-universal.

**`Svabhūmi` — one's own level**

The enclosing range within which the present rule operates. “Universal” does
not here abolish the level-boundary, even though VAK 5.13 established distinct
cross-realm possibilities for nine universal anuśayas.

**`Pañcaprakāra` — the five modes**

The Bhāṣya analyzes a complete own level through five abandonment-classes:

```text
seeing suffering
seeing origination
seeing cessation
seeing path
cultivation
```

**`Svanikāya` — one's own abandonment-class**

A non-universal anuśaya abandoned through seeing suffering takes the
suffering-seeing class as Support; one abandoned through cultivation takes
the cultivation-abandonable class. The rule excludes other classes within the
same level.

**`Utsarga` and `apavāda` — general rule and exception**

The Bhāṣya explicitly calls VAK 5.17 the general rule and announces exceptions
in the following verse. The present scope statements must therefore not be
treated as exceptionless final definitions.

## 8. Logical Determination

Keep the level fixed. Consider a universally ranging view and a
non-universal attachment, both abandoned through Seeing suffering. Could
either adhere through Support to something in the class abandoned through
Cultivation?

The first can reach all five classes. The second stays within the class of
suffering. The model tests this difference in range. Now let the view take
something at a higher level as Support. Does it adhere there? The last
sentence of the Bhāṣya sends us to
[5.18](VAK_5.18.md#8-logical-determination).

```nltk-sem
first : Scope(universal,support,own_level)
second : \m.Scope(limited,m,own_class)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Scope(universal,support,own_level) & Scope(limited,support,own_class))

# THEORY all_five
# EXPECT all_five T
all x.(Class(x) <-> CanAdhere(view,x))

# THEORY own_only
# EXPECT own_only T
all x.(CanAdhere(attachment,x) <-> (x = suffering))

# THEORY same_class
# EXPECT same_class T
Belongs(view,suffering) & Belongs(attachment,suffering)

# THEORY same_range
# EXPECT same_range F
all x.(CanAdhere(view,x) <-> CanAdhere(attachment,x))
```

```nltk-valuation
attachment => attachment
limited => limited
own_class => own_class
own_level => own_level
suffering => suffering
support => support
universal => universal
view => view
Scope => {(universal,support,own_level), (limited,support,own_class)}
Class => {suffering, origin, cessation, path, cultivation}
Belongs => {(view,suffering), (attachment,suffering)}
CanAdhere => {(view,suffering), (view,origin), (view,cessation), (view,path), (view,cultivation), (attachment,suffering)}
```

## 9. Interpretive Note

VAK 5.17 lets us distinguish level, class, and scope without reducing one to
another. A `bhūmi` is the achieved and articulated level of operation; a
`nikāya` is a determinate class within that level; `ālambana` is the objective
relation through which the anuśaya ranges across the one or remains restricted
to the other.

This matters for Path as higher Objectivity. The Path-bhūmi is not a homogeneous
height attained above the concrete differentiations of Theory. It is the
higher level precisely as an articulated whole containing the five modes of
seeing and cultivation:

```text
Theory
    differentiates the truth- and cultivation-classes

Path-bhūmi
    holds those determinations together as an achieved level

Objective scope
    determines how a disposition ranges through that articulated whole
```

The fourfold structure is now visible as a scope architecture:

```text
hetu
    the determining rule that generates the range

phala
    the concrete extension or restriction produced by that rule

āśraya
    the bhūmi as achieved Basis of the differentiated field

ālambana
    the class or whole level taken in the Support relation
```

This does not identify `bhūmi` lexically with `āśraya`; it states their Organon
relation. The achieved level supplies the concrete Basis within which a
Support range is possible. Likewise, the universal is not an abstraction above
the five classes. It is the rule immanent in their totality, whereas the
non-universal is a determination restricted to one class of that same field.

The verse also refines the subjective-psychological tone of Anuśaya. To say a
disposition “lies within” the Subject is insufficient. Its reality includes
where and how it adheres: through what Support, across which level,
and within which class. Subjective inherence becomes concrete only through
this articulated Support range.

This is Organon reconstruction. Its textual ground is the kārikā's explicit
`ālambanataḥ`, the Bhāṣya's fivefold `svabhūmi`, its technical determination
of `svanikāya`, and its distinction between Support and conjunction.

## 10. OWL++ Seed

```ttl
vak:VAK_5_17 a vak:Karika ;
    rdfs:label "VAK 5.17" ;
    vak:continues vak:VAK_5_16 ;
    vak:hasTopic vak:SupportAdherence,
                 vak:ScopedUniversality .

vak:Bhumi a owl:Class .
vak:AbandonmentClass a owl:Class .

vak:UniversalAnusayaScopeRule a vak:GeneralRule ;
    vak:hasScope vak:EveryAbandonmentClassWithinOwnLevel ;
    vak:hasRelation vak:SupportAdherence ;
    vak:qualifiedBy vak:VAK_5_18_ExceptionRules .

vak:NonUniversalAnusayaScopeRule a vak:GeneralRule ;
    vak:hasScope vak:OwnAbandonmentClassWithinOwnLevel ;
    vak:hasRelation vak:SupportAdherence ;
    vak:qualifiedBy vak:VAK_5_18_ExceptionRules .

vak:PathBhumiObjectivity
    a vak:HigherObjectivity ;
    vak:hasInternalArticulation vak:FiveAbandonmentClasses ;
    vak:supportsFunction vak:AsrayaFunction ;
    vak:permitsRelation vak:AlambanaFunction .

vak:ScopedDetermination
    vak:articulates vak:HetuFunction,
                    vak:PhalaFunction,
                    vak:AsrayaFunction,
                    vak:AlambanaFunction .
```

The seed treats universal and non-universal as quantified Support ranges within
an articulated level. It preserves the Bhāṣya's warning that exceptions are
still to follow.
