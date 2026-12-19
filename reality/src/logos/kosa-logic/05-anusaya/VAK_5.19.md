# VAK_5.19 — Affliction and Ethical Classification

## 1. Sanskrit (Devanāgarī)

```sanskrit
ऊर्ध्वमव्याकृताः सर्वे कामे सत्कायदर्शनम् ।
अन्तग्राहः सहाभ्यां च मोहः शेषास्त्विहाशुभाः ॥ ५.१९ ॥
```

## 2. Sanskrit (IAST)

```text
ūrdhvam avyākṛtāḥ sarve kāme satkāya-darśanam |
antagrāhaḥ sahābhyāṃ ca mohaḥ śeṣās tv ihāśubhāḥ || 5.19 ||
```

The verse changes the classificatory axis. It asks which of the ninety-eight
anuśayas are unwholesome and which are ethically indeterminate.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ūrdhvam` | adverbial accusative | above; in the form and formless realms |
| `avyākṛtāḥ` | nominative plural masculine | ethically indeterminate |
| `sarve` | nominative plural masculine | all |
| `kāme` | locative singular | in the Desire Realm |
| `satkāya-darśanam` | nominative singular neuter | satkāya-view; viewing the Base-complex as self or mine |
| `anta-grāhaḥ` | nominative singular masculine | grasping an extreme; extreme-grasping view |
| `saha ābhyām` | indeclinable plus instrumental dual | together or conjoined with those two |
| `mohaḥ` | nominative singular masculine | delusion, ignorance |
| `śeṣāḥ` | nominative plural masculine | the remaining anuśayas |
| `tu` | adversative particle | but |
| `iha` | adverb | here, in the Desire Realm |
| `aśubhāḥ` | nominative plural masculine | unwholesome; explained as `akuśala` |

The instrumental dual in `sahābhyām` restricts `moha`: the indeterminate
ignorance is the ignorance conjoined with the two named views, not every form
of ignorance in the Desire Realm.

```text
# tokens: ūrdhvam avyākṛtāḥ sarve kāme satkāya-darśanam anta-grāhaḥ saha ābhyām ca mohaḥ śeṣāḥ tu iha aśubhāḥ
```

## 4. Grammar

How far does *sarve*, “all,” reach? Only as far as *ūrdhvam*, “above,”
allows. At *kāme* the place changes. Carry *avyākṛtāḥ* into this second
clause for the two views and the delusion conjoined with them.

The instrumental dual *ābhyām* gathers up *satkāya-darśanam* and
*antagrāhaḥ*. Read *saha … mohaḥ* together across *ca*. The phrase limits
which delusion qualifies. Finally *iha*, “here,” keeps *śeṣāḥ*, “the rest,”
within the Desire Realm.

```nltk-fcfg
% start S
# tokens: ūrdhvam avyākṛtāḥ sarve kāme satkāya-darśanam anta-grāhaḥ saha ābhyām ca mohaḥ śeṣāḥ tu iha aśubhāḥ
S[SEM=<(?a & ?b(?q) & ?c(?r))>] -> ABOVE_RULE[VALUE=?q,SEM=?a] LOCAL[REALM=?r,SEM=?b] REMAINDER[SEM=?c]
ABOVE_RULE[VALUE=?q,SEM=<all x.(InRealm(x,?r) -> Status(x,?q))>] -> ABOVE[SEM=?r] STATUS[NUM=?n,SEM=?q] ALL[NUM=?n]
LOCAL[REALM=?r,SEM=<\q.(Status(?a,q) & Status(?b,q) & Status(?c,q))>] -> PLACE[CASE=loc,SEM=?r] FIRST[SEM=?a] SECOND[SEM=?b] WITH BOTH[CASE=ins,NUM=du] AND IGN[SEM=?c]
REMAINDER[SEM=<\r.all x.((InRealm(x,r) & -Exception(x)) -> Status(x,?v))>] -> REST[NUM=?n] BUT HERE OTHER[NUM=?n,SEM=?v]
ABOVE[SEM=<higher>] -> 'ūrdhvam'
STATUS[NUM=pl,SEM=<indeterminate>] -> 'avyākṛtāḥ'
ALL[NUM=pl] -> 'sarve'
PLACE[CASE=loc,SEM=<desire>] -> 'kāme'
FIRST[NUM=sg,SEM=<satkaya>] -> 'satkāya-darśanam'
SECOND[NUM=sg,SEM=<extreme>] -> 'anta-grāhaḥ'
WITH -> 'saha'
BOTH[CASE=ins,NUM=du] -> 'ābhyām'
AND -> 'ca'
IGN[NUM=sg,SEM=<joined_ignorance>] -> 'mohaḥ'
REST[NUM=pl] -> 'śeṣāḥ'
BUT -> 'tu'
HERE -> 'iha'
OTHER[NUM=pl,SEM=<unwholesome>] -> 'aśubhāḥ'
```

```nltk-dep
'avyākṛtāḥ' -> 'ūrdhvam' | 'sarve' | 'satkāya-darśanam' | 'aśubhāḥ'
'satkāya-darśanam' -> 'kāme' | 'anta-grāhaḥ' | 'mohaḥ'
'mohaḥ' -> 'saha' | 'ca'
'saha' -> 'ābhyām'
'aśubhāḥ' -> 'śeṣāḥ' | 'tu' | 'iha'
```

## 5. Translation

### Literal Translation

> Above, all are ethically indeterminate. In the Desire Realm, satkāya-view,
> grasping an extreme and the delusion accompanying the two [are
> indeterminate]. The rest here are unwholesome.

### Bhāṣya-informed study translation

> All anuśayas of the Form and Formless Realms are ethically indeterminate. In
> the Desire Realm this holds for satkāya-view, extreme-grasping view and the
> ignorance conjoined with either. The remaining anuśayas here are
> unwholesome.

## 6. Philosophical Translation

> Affliction and ethical evil are not identical determinations. A cognition
> may remain contaminated and binding without possessing the causal structure
> of an unwholesome act. Its ethical status depends upon the realm in which it
> occurs, the factors with which it is conjoined, the way it was generated,
> the conduct with which it is compatible, and the maturation it can produce.
> In the earlier teachers' reported account, satkāya-view receives different
> ethical determinations when its mode of genesis differs.

The verse and Bhāṣya separate:

```text
false or contaminated determination
    from
other-directed harmful operation
    from
painful karmic maturation
```

These can be related without being collapsed.

## 7. Technical Vocabulary

**`Avyākṛta` — ethically indeterminate**

Neither wholesome nor unwholesome in the strict karmic classification. It does
not mean cognitively correct, unafflicted, or soteriologically complete.

**`Aśubha / akuśala` — unwholesome**

The kārikā uses `aśubha`; the Bhāṣya explicitly explains the remaining
Desire Realm anuśayas as `akuśala`. Their classification concerns ethical and
karmic efficacy, not simply the presence of cognitive error.

**`Kliṣṭa` — contaminated or afflicted**

All anuśayas are afflicted, but not all are unwholesome. Higher-realm
anuśayas furnish the clearest case of `kliṣṭa` together with `avyākṛta`.

**`Duḥkhavipāka` — painful maturation**

The Bhāṣya argues that if higher-realm afflicted dharmas were unwholesome,
they would yield painful maturation. That result does not occur there because
the relevant cause of other-directed injury is absent.

**`Paravyābādha` — injury directed toward others**

A causal condition used to discriminate strict unwholesomeness. The absence
of this condition in the higher realms explains their indeterminate
afflictions.

**Compatibility with `dāna` and `śīla`**

Body-view and extreme-grasping view may coexist with giving and ethical discipline. A
person may perform both while expecting personal happiness after death. The
false view therefore does not automatically determine the entire practical
complex as unwholesome.

**`Mokṣānukūla` — favorable to liberation**

The Bhāṣya says that even annihilationist view may be favorable to liberation
in a limited respect. This does not make the view true; it distinguishes the
truth-status of a cognition from the practical direction one of its moments
may support.

**`Sahajā` and `vikalpitā satkāyadṛṣṭi`**

The Bhāṣya reports the earlier teachers' distinction: innate satkāya-view,
found even in animals, is indeterminate, while its constructed or conceptually
elaborated form is unwholesome. This qualifies the verse's general class
statement; the difference by genesis belongs to this attributed account.

## 8. Logical Determination

“After death I shall be happy.” A person can think this while giving a gift.
What follows about the view of self? The Bhāṣya uses the example to show
that the view can coexist with giving. The objection asks why craving for
heaven and the conceit “I am” would not then receive the same
classification.

Keep two judgments apart. An affliction can be ethically indeterminate. And
the earlier teachers draw a distinction within satkāya-view itself. They
classify the innate form as indeterminate and the conceptually constructed
form as unwholesome. The model records their account separately.

```nltk-sem
above_rule : all x.(InRealm(x,higher) -> Status(x,indeterminate))
local : \q.(Status(satkaya,q) & Status(extreme,q) & Status(joined_ignorance,q))
remainder : \r.all x.((InRealm(x,r) & -Exception(x)) -> Status(x,unwholesome))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(all x.(InRealm(x,higher) -> Status(x,indeterminate)) & Status(satkaya,indeterminate) & Status(extreme,indeterminate) & Status(joined_ignorance,indeterminate) & all x.((InRealm(x,desire) & -Exception(x)) -> Status(x,unwholesome)))

# THEORY affliction
# EXPECT affliction T
Afflicted(satkaya) & Status(satkaya,indeterminate)

# THEORY all_bad
# EXPECT all_bad F
all x.(Afflicted(x) -> Status(x,unwholesome))

# THEORY conjunction
# EXPECT conjunction T
Status(joined_ignorance,indeterminate) & Status(other_ignorance,unwholesome)

# THEORY giving
# EXPECT giving F
all x.(CompatibleWithGiving(x) -> Status(x,indeterminate))

# THEORY teachers
# EXPECT teachers T
Earlier(innate,indeterminate) & Earlier(constructed,unwholesome)
```

```nltk-valuation
constructed => constructed
desire => desire
extreme => extreme
higher => higher
indeterminate => indeterminate
innate => innate
joined_ignorance => joined_ignorance
other_ignorance => other_ignorance
satkaya => satkaya
unwholesome => unwholesome
InRealm => {(form_case,higher), (formless_case,higher), (satkaya,desire), (extreme,desire), (joined_ignorance,desire), (other_ignorance,desire), (heaven_craving,desire)}
Status => {(form_case,indeterminate), (formless_case,indeterminate), (satkaya,indeterminate), (extreme,indeterminate), (joined_ignorance,indeterminate), (other_ignorance,unwholesome), (heaven_craving,unwholesome)}
Exception => {satkaya, extreme, joined_ignorance}
Afflicted => {satkaya, extreme, joined_ignorance, heaven_craving}
CompatibleWithGiving => {satkaya, heaven_craving}
Earlier => {(innate,indeterminate), (constructed,unwholesome)}
```

## 9. Interpretive Note

VAK 5.19 shows why the higher Objectivity of Path needs both Theory and Path-
bhūmi. Theory can diagnose a determination as false or contaminated. But its
practical and ethical status becomes known only through the achieved complex
of cause, Basis, Support, Condition, conjunction, action, and result.

This is not a weakening of truth. It is a refusal to confuse theoretical
defect with practical evil:

```text
wrong determination of an object
    may coexist with wholesome action

practical alignment toward release
    may occur within a view that remains theoretically false

refined meditative existence
    may exclude coarse unwholesomeness while retaining contamination
```

All four determinations now form an exact diagnostic circuit:

```text
hetu
    mode of genesis and operative cause, including harm or its absence

phala
    ethical efficacy and karmic maturation actually produced

āśraya
    Basis in which the determination operates; the realm and conjunction
    must also be specified

ālambana
    Support taken by the cognition; its relation to the Condition and the
    mode of determination require separate analysis
```

No single term can decide the classification alone. A cognition taking a
Support may be false while its `phala` is not painful maturation; a higher
realm may exclude the specified cause of injury while retaining afflicted
cognition. On the earlier teachers' account, constructed satkāya-view receives
a different ethical classification from innate satkāya-view. Ethical status
requires the concrete relations stated in the passage, while the fourfold
circuit here is an Organon reconstruction.

This explains how the shock can be handled scientifically. The system does
not excuse error, but neither does it demonize every error as the same form of
evil. Path Objectivity can preserve whatever is practically aligned with
liberation, expose what remains cognitively false, and transform each according
to its actual cause and consequence.

The Subject is therefore educated rather than merely condemned. The Path
discriminates what must be corrected in knowledge, what must be abandoned in
will, what can be retained as wholesome practice, and what result each
determination truly generates.

This is Organon reconstruction. Its textual ground is the Bhāṣya's karmic
argument, its compatibility test, its conjunction rule, and the reported
distinction between innate and constructed satkāya-view.

## 10. OWL++ Seed

```ttl
vak:VAK_5_19 a vak:Karika ;
    rdfs:label "VAK 5.19" ;
    vak:continues vak:VAK_5_18 ;
    vak:hasTopic vak:EthicalStatusOfAnusaya,
                 vak:GeneticClassification .

vak:HigherRealmAnusaya
    vak:hasContaminationStatus vak:Afflicted ;
    vak:hasEthicalStatus vak:Indeterminate .

vak:DesireRealmIndeterminateSet
    vak:includes vak:SatkayaView,
                 vak:ExtremeView,
                 vak:IgnoranceConjoinedWithThoseViews .

vak:RemainingDesireRealmAnusaya
    vak:hasEthicalStatus vak:Unwholesome .

vak:ConstructedBodyViewClassification
    a vak:AttributedDoctrine ;
    vak:attributedTo vak:EarlierTeachers ;
    vak:classifies vak:ConstructedBodyView ;
    vak:hasEthicalStatus vak:Unwholesome .

vak:InnateBodyViewClassification
    a vak:AttributedDoctrine ;
    vak:attributedTo vak:EarlierTeachers ;
    vak:classifies vak:InnateBodyView ;
    vak:hasEthicalStatus vak:Indeterminate .

vak:EthicalDeterminationCircuit
    vak:evaluates vak:HetuFunction,
                  vak:PhalaFunction,
                  vak:AsrayaFunction,
                  vak:AlambanaFunction,
                  vak:Conjunction,
                  vak:PracticalCompatibility .

vak:ContaminationStatus
    owl:distinctFrom vak:EthicalStatus .
```

The seed makes ethical status dependent upon genesis, realm, conjunction,
efficacy, and result. It does not infer moral evil directly from cognitive
contamination.
