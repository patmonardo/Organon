# VAK_5.23 — Bondage to a Particular Object

## 1. Sanskrit (Devanāgarī)

```sanskrit
रागप्रतिघमानैः स्यादतीतप्रत्युपस्थितैः ।
यत्रोत्पन्नाप्रहीणास्ते तस्मिन् वस्तुनि संयुतः ॥ ५.२३ ॥
```

## 2. Sanskrit (IAST)

```text
rāga-pratigha-mānaiḥ syād atīta-pratyupasthitaiḥ |
yatrotpannāprahīṇās te tasmin vastuni saṃyutaḥ || 5.23 ||
```

The verse begins a new relational analysis of bondage. The Bhāṣya introduces
attachment, hostility, and conceit as particular-character afflictions and
contrasts them with the general-character afflictions treated in VAK 5.24.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `rāga-pratigha-mānaiḥ` | instrumental plural compound | through attachment, hostility, and conceit |
| `syāt` | third-person singular optative of `√as` | one would be; one is considered |
| `atīta-pratyupasthitaiḥ` | instrumental plural compound | by past or presently arisen afflictions |
| `yatra` | relative adverb | where; with respect to whichever Thing |
| `utpannāḥ` | nominative plural masculine | arisen, become actual |
| `aprahīṇāḥ` | nominative plural masculine | unabandoned, not eliminated |
| `te` | nominative plural pronoun | those [afflictions] |
| `tasmin vastuni` | locative singular | in or with respect to that Thing |
| `saṃyutaḥ` | nominative singular masculine | connected, bound |

The Bhāṣya glosses the kārikā's `pratyupasthita` with `pratyutpanna`, fixing
the relevant temporal contrast as past and present.

```text
# tokens: rāga-pratigha-mānaiḥ syāt atīta-pratyupasthitaiḥ yatra utpanna-aprahīṇāḥ te tasmin vastuni saṃyutaḥ
```

## 4. Grammar

Who is bound? Supply *pudgalaḥ* from the opening question of the Bhāṣya. The
singular *syāt … saṃyutaḥ* belongs to that person. The instrumental plurals
tell us through which afflictions and of what time. *Atīta-pratyupasthitaiḥ*
qualifies the afflictions. It says nothing yet about the time of the Thing.

With *te* the subject is plural. The prose unfolds *utpannāprahīṇāḥ* into
two predicates, “have arisen” and “have not been abandoned.” Follow *yatra*
forward to *tasmin vastuni*. The Thing in relation to which the affliction
arose is the very Thing to which it binds that person.

```nltk-fcfg
% start S
# tokens: rāga-pratigha-mānaiḥ syāt atīta-pratyupasthitaiḥ yatra utpanna-aprahīṇāḥ te tasmin vastuni saṃyutaḥ
S[SEM=<(?s & all p a t.((Eligible(a) & ?c(p,a,t)) -> ?b(p,a,t)))>] -> MEANS[SUBJ=?n,REF=?r,SEM=?s] RELATIVE[REF=?r,SEM=?c] MAIN[SUBJ=?n,SEM=?b]
MEANS[SUBJ=?n,REF=?r,SEM=<(?a & ?t)>] -> TRIAD[CASE=ins,NUM=?r,SEM=?a] COP[NUM=?n,MOOD=opt] TIMES[CASE=ins,NUM=?r,SEM=?t]
RELATIVE[REF=?r,SEM=?c] -> WHERE BOTH[NUM=?r,SEM=?c] THEY[CASE=nom,NUM=?r]
MAIN[SUBJ=?n,SEM=?b] -> THAT[CASE=loc,NUM=?m] THING[CASE=loc,NUM=?m] BOUND[NUM=?n,CASE=nom,SEM=?b]
TRIAD[CASE=ins,NUM=pl,SEM=<(Specific(attachment) & Specific(hostility) & Specific(conceit))>] -> 'rāga-pratigha-mānaiḥ'
COP[NUM=sg,MOOD=opt] -> 'syāt'
TIMES[CASE=ins,NUM=pl,SEM=<(Time(past) & Time(present))>] -> 'atīta-pratyupasthitaiḥ'
WHERE -> 'yatra'
BOTH[NUM=pl,SEM=<\p a t.(Arose(p,a,t) & Remains(p,a))>] -> 'utpanna-aprahīṇāḥ'
THEY[CASE=nom,NUM=pl] -> 'te'
THAT[CASE=loc,NUM=sg] -> 'tasmin'
THING[CASE=loc,NUM=sg] -> 'vastuni'
BOUND[CASE=nom,NUM=sg,SEM=<Bound>] -> 'saṃyutaḥ'
```

```nltk-dep
'saṃyutaḥ' -> 'rāga-pratigha-mānaiḥ' | 'syāt' | 'utpanna-aprahīṇāḥ' | 'vastuni'
'rāga-pratigha-mānaiḥ' -> 'atīta-pratyupasthitaiḥ'
'utpanna-aprahīṇāḥ' -> 'yatra' | 'te'
'vastuni' -> 'tasmin'
```

## 5. Translation

### Literal Translation

> Through past or present attachment, hostility and conceit, one would be
> bound to that Thing in relation to which they arose and remain unabandoned.

### Bhāṣya-informed study translation

> Past or present attachment, hostility or conceit binds a person to the very
> Thing in relation to which that affliction arose, so long as it remains
> unabandoned.

## 6. Philosophical Translation

> Bondage is not an abstract property of a subject. It is a determinate
> relation in which this person is connected with this object through an
> affliction that actually arose and has not been overcome. The occurrence may
> have passed temporally while its determining efficacy remains. Chronological
> absence therefore does not constitute liberation; only abandonment removes
> the bond sustained by the past determination.

The relation requires five coordinates:

```text
person
affliction-type
particular object
temporal status
abandonment status
```

Remove the object-index and a particular affliction is falsely promoted into a
universal trait. Remove abandonment-status and a past event is falsely treated
as either fully active or wholly ineffective.

## 7. Technical Vocabulary

**`Svalakṣaṇa-kleśa` — particular-character affliction**

The Bhāṣya assigns attachment, hostility, and conceit to this class. Each arises
selectively with respect to a determinate object; none necessarily occurs for
every person with respect to every object.

**`Sāmānya-kleśa` — general-character affliction**

View, doubt, and ignorance form the contrasting class. The Bhāṣya names them
here but reserves their rule of connectedness for VAK 5.24.

**`Rāga` — attachment**

An appropriative attraction toward a particular `vastu`. Its existence in a
continuum does not entail attachment toward all objects.

**`Pratigha` — hostility or resistance**

An oppositional relation indexed to the object regarding which it arose.

**`Māna` — conceit**

Comparative self-positioning through a determinate object or basis of
comparison. Its bond is likewise object-specific.

**`Atīta` and `pratyutpanna` — past and present**

The Bhāṣya clarifies that the verse includes both temporal classes. Future
afflictions are not included in this particular rule of actual arisen
connection.

**`Utpanna` — arisen**

The affliction must have become actual with respect to the object. Mere
possibility or class-membership does not establish the bond.

**`Aprahīṇa` — unabandoned**

The decisive persistence condition. An affliction may be past as an occurrence
yet remain effective because the Path has not eliminated it.

**`Vastu` and `saṃyuta`**

*Vastu* is the Thing in relation to which the affliction arose. *Saṃyuta*
says that the person is bound to that Thing. Compare
[5.18](VAK_5.18.md#4-grammar), where *saṃprayukta* describes an anuśaya
conjoined with a dharma.

## 8. Logical Determination

I was attached to this bowl. What follows about my attachment to another
bowl, or your attachment to mine? Nothing in the rule licenses either
substitution. Keep the person, the particular affliction and the Thing
together through the inference.

Now let the episode pass. Did its passing release me? In the first case the
attachment is past and remains unabandoned. In the second a past attachment
has been abandoned. Only the first still binds through that attachment. The
model limits this rule to occurrences of the three named kinds in the two
times specified.

```nltk-sem
means : (Specific(attachment) & Specific(hostility) & Specific(conceit) & Time(past) & Time(present))
relative : \p a t.(Arose(p,a,t) & Remains(p,a))
main : Bound
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Specific(attachment) & Specific(hostility) & Specific(conceit) & Time(past) & Time(present) & all p a t.((Eligible(a) & Arose(p,a,t) & Remains(p,a)) -> Bound(p,a,t)))

# THEORY eligibility
# EXPECT eligibility T
all a.(Eligible(a) <-> exists k t.(Kind(a,k) & Specific(k) & Dated(a,t) & Time(t)))

# THEORY persistence
# EXPECT persistence T
Dated(first,past) & Remains(me,first) & Bound(me,first,bowl)

# THEORY same_thing
# EXPECT same_thing F
Bound(me,first,bowl) & Bound(me,first,cup)

# THEORY same_person
# EXPECT same_person F
Bound(me,first,bowl) & Bound(you,first,bowl)

# THEORY past_alone
# EXPECT past_alone F
all a.(Dated(a,past) -> Bound(me,a,bowl))

# THEORY abandoned
# EXPECT abandoned T
Arose(me,second,bowl) & -Remains(me,second) & -Bound(me,second,bowl)
```

```nltk-valuation
attachment => attachment
bowl => bowl
conceit => conceit
cup => cup
first => first
hostility => hostility
me => me
past => past
present => present
second => second
you => you
Specific => {attachment, hostility, conceit}
Time => {past, present}
Kind => {(first,attachment), (second,attachment), (third,hostility), (fourth,conceit)}
Dated => {(first,past), (second,past), (third,present), (fourth,future)}
Eligible => {first, second, third}
Arose => {(me,first,bowl), (me,second,bowl), (you,third,cup)}
Remains => {(me,first), (you,third)}
Bound => {(me,first,bowl), (you,third,cup)}
```

## 9. Interpretive Note

VAK 5.23 places the fourfold circuit inside a single concrete bond:

```text
hetu
    the arisen and still-unabandoned particular affliction

phala
    the person's continuing connectedness with its object

āśraya
    the concrete continuum in which the disposition remains operative

ālambana
    the particular vastu regarding which it arose
```

Here the Product is not an external thing standing opposite the Subject. It is
the achieved relation `ConnectedThrough(person, object, affliction)`. The
Subject inheres in this relation through its continuum; the object is
determinate as the affliction's `ālambana`; the unabandoned affliction is the
operative `hetu`; the continuing bond is its `phala`.

This gives Hegelian determinate negation a precise practical content. Merely
passing into the past is abstract negation: the event is no longer now, but its
determining relation persists. `Prahāṇa` is concrete negation because it removes
the efficacy through which the past continues to organize the present.

```text
chronological past
    event no longer occurring
    but relation may remain operative

abandonment
    determining efficacy transformed
    therefore bond no longer reproduced
```

The Path in itself contains the adequate operation of abandonment; the Path-
bhūmi in appearance exhibits that operation as an altered field of possible
relations. A claim of progress is therefore tested not by elapsed time or a
new self-description, but by whether the former object-bond can still be
generated.

This also protects the Subject from being converted into a bundle of global
traits. “Attached,” “averse,” or “conceited” is incomplete until the system
records toward what, through which occurrence, at what time, and with what
abandonment-status. Subjectivity becomes concrete through indexed relations.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is the Bhāṣya's
`svalakṣaṇa-kleśa` classification, the verse's object identity, and the
distinction between temporal pastness and abandonment.

## 10. OWL++ Seed

```ttl
vak:VAK_5_23 a vak:Karika ;
    rdfs:label "VAK 5.23" ;
    vak:continues vak:VAK_5_22 ;
    vak:hasTopic vak:ParticularAfflictiveConnection,
                 vak:PastOperativeDisposition .

vak:ParticularCharacterAffliction
    vak:includes vak:Attachment,
                 vak:Hostility,
                 vak:Conceit .

vak:AfflictiveConnectionRule a vak:RelationRule ;
    vak:requires vak:ActualArisingRegardingObject,
                 vak:PastOrPresentTemporalStatus,
                 vak:UnabandonedStatus ;
    vak:produces vak:PersonObjectConnection .

vak:PersonObjectConnection
    vak:hasHetuFunction vak:UnabandonedParticularAffliction ;
    vak:hasPhalaFunction vak:ContinuingBond ;
    vak:hasAsrayaFunction vak:AfflictedContinuum ;
    vak:hasAlambanaFunction vak:ParticularVastu .

vak:ChronologicalPastness
    owl:distinctFrom vak:Abandonment .

vak:GeneralCharacterAffliction
    vak:includes vak:View,
                 vak:Doubt,
                 vak:Ignorance ;
    vak:determinedFurtherIn vak:VAK_5_24 .
```

The seed represents bondage as an indexed relation rather than a Boolean
property of a person. It keeps temporal status distinct from operative
abandonment.
