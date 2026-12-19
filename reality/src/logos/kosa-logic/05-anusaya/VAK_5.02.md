# VAK_5.02 — Seven Anuśayas and Attachment to Existence

## 1. Sanskrit (Devanāgarī)

```sanskrit
षड्रागभेदात् सप्तोक्ताः भवरागो द्विधातुजः ।
अन्तर्मुखत्वात् तन्मोक्षसंज्ञाव्यावृत्तये कृतः ॥ ५.२ ॥
```

## 2. Sanskrit (IAST)

```text
ṣaḍrāgabhedāt saptoktāḥ bhavarāgo dvidhātujaḥ |
antarmukhatvāt tanmokṣasaṃjñāvyāvṛttaye kṛtaḥ || 5.2 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| ṣaṭ | numeral | the six anuśayas carried forward from 5.01 |
| rāga-bhedāt | compound noun; masculine; ablative singular (lemma: rāga-bheda) | because attachment is divided |
| sapta | numeral | seven after the division |
| uktāḥ | past passive participle; masculine; nominative plural (lemma: ukta) | are spoken of or counted |
| bhava-rāgaḥ | compound noun; masculine; nominative singular (lemma: bhava-rāga) | attachment to existence, the second form of rāga |
| dvi-dhātu-jaḥ | compound adjective; masculine; nominative singular (lemma: dvi-dhātu-ja) | arising in two realms; qualifies *bhavarāgaḥ* |
| antar-mukhatvāt | abstract noun; neuter; ablative singular (lemma: antar-mukhatva) | because of its inward direction |
| tat-mokṣa-saṃjñā-vyāvṛttaye | compound noun; feminine; dative singular (lemma: tat-mokṣa-saṃjñā-vyāvṛtti) | in order to exclude a conception of those realms as liberation |
| kṛtaḥ | past passive participle; masculine; nominative singular (lemma: kṛta) | designated as a distinct attachment |

Word division and sandhi: *ṣaḍrāgabhedāt* = *ṣaṭ rāga-bhedāt*;
*saptoktāḥ* = *sapta uktāḥ*; *antarmukhatvāt* = *antar-mukhatvāt*;
*tanmokṣasaṃjñāvyāvṛttaye* begins with *tat* before *mokṣa*.

The Bhāṣya identifies the division presupposed by `rāga-bheda`:

```text
rāga
    → kāmarāga
    → bhavarāga
```

It also identifies the two realms of `dvidhātuja` as `rūpadhātu` and
`ārūpyadhātu`. These specifications come from the commentary rather than from
the compounds considered in isolation. The opening completes the suspended
`te punaḥ` of 5.01.

```text
# tokens: ṣaṭ rāga-bhedāt sapta uktāḥ bhava-rāgaḥ dvi-dhātu-jaḥ antar-mukhatvāt tat-mokṣa-saṃjñā-vyāvṛttaye kṛtaḥ
```

## 4. Grammar

Supply *te* from 5.01. The same six (*ṣaṭ*) are spoken of (*uktāḥ*) as seven
(*sapta*). The ablative *rāga-bhedāt* explains the change in count.

Now the subject is singular. Both *dvi-dhātu-jaḥ* and *kṛtaḥ* agree with
*bhava-rāgaḥ*. The first says where the attachment arises. With *kṛtaḥ*
distinguish the reason for naming it (*antar-mukhatvāt*, because it turns
inward) from the purpose (*vyāvṛttaye*, to dispel a misconception). In the
explanation attributed to some, *tat* refers to the two realms.

```nltk-fcfg
% start S
# tokens: ṣaṭ rāga-bhedāt sapta uktāḥ bhava-rāgaḥ dvi-dhātu-jaḥ antar-mukhatvāt tat-mokṣa-saṃjñā-vyāvṛttaye kṛtaḥ
S[SEM=<(?c & ?d & ?p)>] -> COUNT[SEM=?c] DEFINITION[NUM=?n,GEN=?g,TOP=?t,SEM=?d] PURPOSE[NUM=?n,GEN=?g,TOP=?t,SEM=?p]
COUNT[SEM=<Divides(?x,?y,?z)>] -> SIX[SEM=?x] SPLIT[CASE=abl,SEM=?y] SEVEN[SEM=?z] SAID[CASE=nom,NUM=pl]
DEFINITION[NUM=?n,GEN=?g,TOP=?t,SEM=<BornIn(?t,?r)>] -> TOPIC[NUM=?n,GEN=?g,SEM=?t] BORN[NUM=?n,GEN=?g,SEM=?r]
PURPOSE[NUM=?n,GEN=?g,TOP=?t,SEM=<(Reason(?t,?a) & GuardsAgainst(?t,?b))>] -> REASON[CASE=abl,SEM=?a] AIM[CASE=dat,SEM=?b] NAMED[NUM=?n,GEN=?g]
SIX[SEM=<six>] -> 'ṣaṭ'
SPLIT[CASE=abl,SEM=<attachment>] -> 'rāga-bhedāt'
SEVEN[SEM=<seven>] -> 'sapta'
SAID[NUM=pl,CASE=nom] -> 'uktāḥ'
TOPIC[NUM=sg,GEN=m,SEM=<existence_attachment>] -> 'bhava-rāgaḥ'
BORN[NUM=sg,GEN=m,SEM=<two_realms>] -> 'dvi-dhātu-jaḥ'
REASON[CASE=abl,SEM=<inward>] -> 'antar-mukhatvāt'
AIM[CASE=dat,SEM=<mistaken_release>] -> 'tat-mokṣa-saṃjñā-vyāvṛttaye'
NAMED[NUM=sg,GEN=m] -> 'kṛtaḥ'
```

```nltk-dep
'uktāḥ' -> 'ṣaṭ' | 'rāga-bhedāt' | 'sapta' | 'dvi-dhātu-jaḥ'
'dvi-dhātu-jaḥ' -> 'bhava-rāgaḥ' | 'kṛtaḥ'
'kṛtaḥ' -> 'antar-mukhatvāt' | 'tat-mokṣa-saṃjñā-vyāvṛttaye'
```

## 5. Translation

### Literal Translation

> Because attachment is divided, the six are stated as seven. Attachment to
> existence arises in two realms. Because of its inward-directedness, it is
> designated in order to exclude the conception of that as liberation.

### Bhāṣya-informed study translation

> The six anuśayas are spoken of as seven because attachment is divided.
> Attachment to existence arises in the Form and Formless Realms. It receives
> its own name because it turns inward and to prevent anyone from mistaking
> those realms for liberation.

## 6. Philosophical Translation

> Attachment does not disappear merely because its object is no longer
> sensuous. It can withdraw from outward desire and preserve itself as
> attachment to refined conditioned existence. In the form and formless
> realms this predominantly takes the form of attachment to samāpatti: the
> attainment is savored together with its Basis and thus with one's mode of existence.
> Because such attachment proceeds inwardly, it can resemble release. The
> sevenfold classification exposes the retained binding relation within that
> appearance of transcendence.

The Bhāṣya therefore does not condemn samāpatti:

```text
samāpatti
    ≠ bhavarāga

attachment to and savoring of samāpatti
    = a principal form of bhavarāga
```

Nor does it make outwardness evil and inwardness liberating. The discriminant
is whether `rāga` remains operative in the relation to the attainment.

## 7. Technical Vocabulary

**`Rāgabheda` — internal division of attachment**

The Sūtra division cited by the Bhāṣya is `kāmarāga` and `bhavarāga`. The count
of anuśayas changes because the apparently single determination `rāga` has two
doctrinally distinct forms.

**`Kāmarāga` — attachment to sensual desire**

The first species of attachment. It is stated in the Bhāṣya as the contrast
through which `bhavarāga` becomes intelligible.

**`Bhavarāga` — attachment to existence**

Attachment arising in the Form and Formless realms. The commentary sharpens
`bhava` as `ātmabhāva`, one's constituted mode of existence. Bhavarāga is thus
not restricted to a desire for future life; it includes enjoyment of one's
present refined mode of conditioned existence.

**`Dvidhātuja` — arising in two realms**

```text
rūpadhātu
    Form realm

ārūpyadhātu
    Formless realm
```

`Dhātu` here means realm, not the cognitive Principle classification. The two realms are grouped
because attachment within them is classified as bhavarāga rather than
kāmarāga.

**`Samāpattirāga` — attachment to meditative attainment**

A Bhāṣya determination naming the predominant form of attachment among beings
of the two higher realms. It is the appropriative relation to samāpatti, not
samāpatti itself.

**`Antarmukhapravṛtta` — proceeding inwardly**

The Bhāṣya's expansion of `antarmukhatva`. Inward direction explains why this
attachment may fail to look like attachment and so may be misrecognized as
liberation.

**`Mokṣasaṃjñāvyāvṛtti` — exclusion of the conception of liberation**

The classification blocks a false identification. The phrase `ekeṣām iti`
marks the explanation concerning the two realms as a reported position,
“according to some,” rather than an unqualified authorial assertion.

**`Āsvāda` — savoring or enjoyment**

The active relation by which beings enjoy samāpatti together with its Basis
and thereby enjoy their own `ātmabhāva`.

**`Anuśaya`, `kleśa`, and `paryavasthāna` — disputed relation**

The Bhāṣya presents the Vaibhāṣika claim that the affliction itself is
*anuśaya*, then favors the Sautrāntika account: a dormant affliction is
called *anuśaya* and its manifest operation *paryavasthāna*. Dormancy is
the continuum's acquired capacity to produce affliction again, not a
separate hidden substance. These are positions in the commentary's dispute,
not extra words in the kārikā.

**`Saṃprayukta` and `viprayukta` — conjoined and dissociated**

The debate asks whether an anuśaya is conjoined with Consciousness and
the Faculties or exists as a dissociated item. The favored account rejects a
separate item to which either relation would apply.

## 8. Logical Determination

What can someone free of sensual attachment still savor? The Bhāṣya answers
that in savoring an attainment together with its Basis, one savors one's own
constituted existence. Freedom from sensual attachment can coexist with
attachment to existence.

Is sensual attachment itself the anuśaya, or is this the anuśaya *of*
sensual attachment? The Vaibhāṣikas take the first reading. On the
Sautrāntika reading favored here, the capacity for recurrence persists while
the affliction sleeps. Test what happens if every such capacity must already
be manifest.

```nltk-sem
judgment : (Divides(six,attachment,seven) & BornIn(existence_attachment,two_realms) & Reason(existence_attachment,inward) & GuardsAgainst(existence_attachment,mistaken_release))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Divides(six,attachment,seven) & BornIn(existence_attachment,two_realms) & Reason(existence_attachment,inward) & GuardsAgainst(existence_attachment,mistaken_release))

# THEORY division
# EXPECT division T
Branch(attachment,sensual) & Branch(attachment,existence_attachment) & Realm(two_realms,form) & Realm(two_realms,formless)

# THEORY savoring
# EXPECT savoring T
all x.(SavorsWithBasis(x,attainment) -> Savors(x,own_existence))

# THEORY liberation
# EXPECT liberation F
all x.(FreeOf(x,sensual) -> FreeOf(x,existence_attachment))

# THEORY readings
# EXPECT readings T
Calls(vaibhasika,affliction,anusaya) & Calls(sautrantika,dormant,anusaya)

# THEORY seed
# EXPECT seed T
all x.(Dormant(x) -> (Capacity(x) & -Manifest(x)))

# THEORY always_active
# EXPECT always_active F
all x.(Capacity(x) -> Manifest(x))
```

```nltk-valuation
affliction => affliction
anusaya => anusaya
attachment => attachment
attainment => attainment
dormant => dormant
existence_attachment => existence_attachment
form => form
formless => formless
inward => inward
mistaken_release => mistaken_release
own_existence => own_existence
sautrantika => sautrantika
sensual => sensual
seven => seven
six => six
two_realms => two_realms
vaibhasika => vaibhasika
Divides => {(six,attachment,seven)}
BornIn => {(existence_attachment,two_realms)}
Reason => {(existence_attachment,inward)}
GuardsAgainst => {(existence_attachment,mistaken_release)}
Branch => {(attachment,sensual), (attachment,existence_attachment)}
Realm => {(two_realms,form), (two_realms,formless)}
SavorsWithBasis => {(practitioner,attainment)}
Savors => {(practitioner,own_existence)}
FreeOf => {(practitioner,sensual)}
Calls => {(vaibhasika,affliction,anusaya), (sautrantika,dormant,anusaya)}
Dormant => {resting}
Capacity => {resting}
Manifest => {awakened}
```

## 9. Interpretive Note

The opening pair now supplies the first complete movement of Anuśayanirdeśa:

```text
VAK 5.01
    anuśaya is the root through which karma becomes productive of bhava

VAK 5.02
    rāga persists even where sensual desire has been surpassed
    by appropriating refined existence and samāpatti
```

This gives the Organon a precise discriminator. A change in content, realm,
or cognitive refinement is not by itself a change in the underlying relation:

```text
sensual content withdrawn
    does not entail
appropriation overcome
```

Samāpatti remains the unity of its determinate cognitive operation; it is not
introduced here as another afflictive member alongside the anuśayas. What is
classified is `samāpattirāga`, the attachment that takes the attainment and
its Basis as what is to be enjoyed, thereby savoring their own mode of existence.

For the Yoga–Kośa project, this is a textual constraint on any higher
reconstruction: inwardness, abstraction, stability, or power cannot certify
liberation. The relevant question is whether the attainment is known and used
without being appropriated as the affirmation of one's conditioned existence.
That formulation is Organon interpretation; the textual basis is the
Bhāṣya's distinction between samāpatti and attachment to samāpatti.

## 10. OWL++ Seed

```ttl
vak:VAK_5_02 a vak:Karika ;
    rdfs:label "VAK 5.02" ;
    vak:continues vak:VAK_5_01 ;
    vak:hasTopic vak:RagaDivision,
                 vak:BhavaRaga,
                 vak:FalseConceptionOfLiberation .

vak:RagaDivision a vak:InternalDivision ;
    vak:divides vak:Raga ;
    vak:hasMember vak:KamaRaga,
                  vak:BhavaRaga ;
    vak:changesEnumerationFrom 6 ;
    vak:changesEnumerationTo 7 .

vak:BhavaRaga a vak:AnusayaType ;
    vak:arisesIn vak:RupaDhatu,
                 vak:ArupyaDhatu ;
    vak:predominantlyTakesForm vak:AttachmentToSamapatti ;
    vak:hasOrientation vak:InwardDirected ;
    vak:mustBeDistinguishedFrom vak:Moksa .

vak:AttachmentToSamapatti
    vak:hasBasis vak:SamapattiBasis ;
    vak:attachesTo vak:Samapatti ;
    vak:involves vak:Savoring ;
    vak:appropriates vak:Atmabhava .

vak:Samapatti
    vak:notIdenticalTo vak:AttachmentToSamapatti .
```

The seed records `samāpattirāga` as a relation to samāpatti, not as the nature
of samāpatti. It also leaves the reported status of the liberation-conception
explanation available for later provenance modeling.
