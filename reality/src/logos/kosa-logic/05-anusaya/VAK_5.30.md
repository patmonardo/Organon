# VAK_5.30 — Form and Formless Supports in the Matrix

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्वकाधरत्रयोर्ध्वैकामलानां रूपधातुजाः ।
आरूप्यजास्त्रिधात्वाप्तत्रयानास्रवगोचराः ॥ ५.३० ॥
```

## 2. Sanskrit (IAST)

```text
svakādharatrayordhvaikāmalānāṃ rūpadhātujāḥ |
ārūpyajāstridhātvāptatrayānāsravagocarāḥ || 5.30 ||
```

The verse continues the condensed Support matrix begun in VAK 5.29.
The same three abandonment-classes are retained while their realm is varied
from the Form Realm to the Formless Realm.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `svaka` | compound member | belonging to their own realm |
| `adhara-traya` | compound member | the corresponding three Consciousness classes of the lower realm |
| `ūrdhva-eka` | compound member | one Consciousness class of the higher realm |
| `-amalānām` | genitive plural of the entire compound | adds the undefiled class and closes the list of those whose range is in question |
| `rūpa-dhātu-jāḥ` | nominative plural compound | Dharmas belonging to the Form Realm |
| `ārūpya-jāḥ` | nominative plural compound | Dharmas belonging to the Formless Realm |
| `tri-dhātu-āpta-traya` | compound member | the corresponding three Consciousness classes belonging to each of the three realms |
| `anāsrava-gocarāḥ` | nominative plural compound | within the range of Consciousness without influx |

The Bhāṣya carries forward from VAK 5.29 the three classes abandoned through Seeing
suffering, Seeing origination, and Cultivation. They are not restated in the
kārikā's second half.

[Gokhale, p. 91](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=11)
and [Pradhan, p. 302](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=161)
support the study readings *svakādhara-*, *ārūpya-* and *tridhātvāptatraya-*.
Compare the [two electronic texts](../workbooks/05-anusaya/README.md#what-the-sanskrit-decides).
In the last compound read *āpta*, “belonging to.”

```text
# tokens: svaka adhara traya ūrdhva-eka amalānām rūpa-dhātu-jāḥ ārūpya-jāḥ tri-dhātu-āpta-traya anāsrava gocarāḥ
```

## 4. Grammar

Who owns the “own three” now? Look ahead to *rūpadhātujāḥ*. With the dharmas
of Form as subject, *svaka* names Form, *adhara* Desire and *ūrdhva*
Formless.

Open *svakādhara* into *svaka* and *adhara*. The long *ā* joins the
final and initial *a*. The first compound ends in the genitive plural
*-ānām*. This ending governs the entire list, including the single
undefiled class. Ask “within whose range?” Supply *gocarāḥ* from
[5.29](VAK_5.29.md#4-grammar). Distribute
*traya* over both one's own realm and the lower realm. Reserve *eka* for the
higher.

The second line supplies its own *gocarāḥ*. With *ārūpyajāḥ* as subject,
distribute *traya* over each of the three realms in *tridhātvāpta*. The
Bhāṣya repeats *te eva*, “those very same,” to keep the three classes fixed
while the realm changes.

```nltk-fcfg
% start S
# tokens: svaka adhara traya ūrdhva-eka amalānām rūpa-dhātu-jāḥ ārūpya-jāḥ tri-dhātu-āpta-traya anāsrava gocarāḥ
S[SEM=<(?f & ?a)>] -> MIDDLE[SEM=?f] TOP[SEM=?a]
MIDDLE[SEM=<(Group(?r,?o,?t) & Group(?r,?l,?t) & Includes(?r,?h) & Includes(?r,?p))>] -> OWN[SEM=?o] LOWER[SEM=?l] THREE[SEM=?t] HIGHER[SEM=?h] PURE[CASE=gen,NUM=pl,SEM=?p] FORM[CASE=nom,NUM=pl,SEM=?r]
TOP[SEM=<(Includes(?r,?t) & Includes(?r,?p))>] -> FORMLESS[CASE=nom,NUM=?n,SEM=?r] EACH[SEM=?t] FREE[SEM=?p] FIELD[CASE=nom,NUM=?n]
OWN[SEM=<form>] -> 'svaka'
LOWER[SEM=<desire>] -> 'adhara'
THREE[SEM=<three>] -> 'traya'
HIGHER[SEM=<one_higher>] -> 'ūrdhva-eka'
PURE[CASE=gen,NUM=pl,SEM=<pure>] -> 'amalānām'
FORM[CASE=nom,NUM=pl,SEM=<form>] -> 'rūpa-dhātu-jāḥ'
FORMLESS[CASE=nom,NUM=pl,SEM=<formless>] -> 'ārūpya-jāḥ'
EACH[SEM=<each_three>] -> 'tri-dhātu-āpta-traya'
FREE[SEM=<pure>] -> 'anāsrava'
FIELD[CASE=nom,NUM=pl] -> 'gocarāḥ'
```

```nltk-dep
'traya' -> 'svaka' | 'adhara'
'amalānām' -> 'traya' | 'ūrdhva-eka'
'rūpa-dhātu-jāḥ' -> 'amalānām' | 'gocarāḥ'
'gocarāḥ' -> 'ārūpya-jāḥ' | 'tri-dhātu-āpta-traya' | 'anāsrava'
```

## 5. Translation

### Literal Translation

> Those born in Form [are within the range] of three of their own realm,
> three of the lower, one of the higher and the undefiled. Those born in the
> Formless are within the range of three in each of the three realms and of
> [Consciousness] without influx.

### Bhāṣya-informed study translation

> In Form each of the same three classes of dharmas serves as Support for
> eight kinds of Consciousness. Three belong to Form and three to Desire. The
> seventh belongs to the Formless Realm and is to be abandoned through
> Cultivation. The eighth is without influx. In the Formless Realm each of
> the three classes serves as Support for ten kinds of Consciousness, three
> in each realm and one without influx.

## 6. Philosophical Translation

> A Dharma's domain and the domain of a Consciousness taking it as Support
> are distinct coordinates. The three specified Form Realm Dharma classes
> are Supports for three own-domain, three lower-domain, one higher-domain,
> and one Consciousness class without influx. Their Formless Realm
> counterparts are Supports for three corresponding classes in each of the
> three domains and one without influx. Access is determined by an ordered
> relation, not by simple identity of domains.

The Bhāṣya's counts do not make the admissible Consciousness classes
identical or equally afflicted. Realm, abandonment class, and freedom from
influx remain separate determinations.

## 7. Technical Vocabulary

**`Rūpadhātujā` — belonging to the Form Realm**

Here it qualifies the three Dharma classes treated in 5.29 for the Desire
Realm: those to be abandoned through Seeing suffering, Seeing origination, and
Cultivation.

**`Ārūpyaja` — belonging to the Formless Realm**

The corresponding three Dharma classes in the Formless Realm.

**`Adhara` and `ūrdhva` — lower and higher**

These index the Consciousness domain relative to the Dharma domain. They do
not rank the truth of a particular Consciousness.

**`Gocara` and `ālambana` — cognitive range and Support**

`Gocara` names cognitive range in the verse. The Bhāṣya says that the
specified Dharmas are Supports (`ālambana`) of the enumerated
Consciousness classes. Their local coordination does not make the terms
lexical synonyms.

**`Amala` and `anāsrava` — undefiled and without influx**

The verse uses `amala` in its first half and `anāsrava` in its second.
The Bhāṣya calls the final Consciousness class of both counts `anāsrava`.
This is a local correspondence, with the lexical difference preserved.

**Eight and ten Consciousness classes**

The Bhāṣya makes the compressed arithmetic explicit:

```text
Form Realm Dharmas:
    3 own + 3 lower + 1 higher + 1 without influx = 8

Formless Realm Dharmas:
    (3 corresponding × 3 domains) + 1 without influx = 10
```

## 8. Logical Determination

Keep the class of the Support fixed, say what is abandoned through Seeing
suffering. Move it from Desire to Form. Which possibilities have we gained?

Form already supplied Cultivation in 5.29. Now it also supplies Seeing
suffering and Seeing origination. Formless supplies Cultivation for the
first time. That takes us from five to eight.

Move the Support once more, from Form to Formless. Formless already supplied
Cultivation. Its other two classes now enter and there is no higher realm to
add. That takes us from eight to ten. The two moves add different numbers
for a reason.

**Can we turn the relation around?** A Desire Realm Consciousness in the
suffering class can take a Form Realm dharma of that class as Support.
Reverse the realms. [5.29](VAK_5.29.md#8-logical-determination) allows
only Cultivation from Form. The reverse pairing fails even though both
classes have the same name.

```nltk-sem
middle : (Group(form,form,three) & Group(form,desire,three) & Includes(form,one_higher) & Includes(form,pure))
top : (Includes(formless,each_three) & Includes(formless,pure))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Group(form,form,three) & Group(form,desire,three) & Includes(form,one_higher) & Includes(form,pure) & Includes(formless,each_three) & Includes(formless,pure))

# THEORY own_and_lower
# EXPECT own_and_lower T
all x.(FormRow(desire,x) <-> FormRow(form,x))

# THEORY lower
# EXPECT lower T
FormRow(desire,suffering) & -DesireRow(form,suffering)

# THEORY symmetric
# EXPECT symmetric F
all x.(FormRow(desire,x) -> DesireRow(form,x))

# THEORY higher
# EXPECT higher T
all x.(FormRow(formless,x) <-> (x = cultivation))

# THEORY retained
# EXPECT retained T
all r.all x.(FormRow(r,x) -> FormlessRow(r,x))

# THEORY same
# EXPECT same F
all r.all x.(FormlessRow(r,x) -> FormRow(r,x))

# THEORY gain
# EXPECT gain T
all r.all x.((FormlessRow(r,x) & -FormRow(r,x)) <-> ((r = formless) & ((x = suffering) | (x = origin))))

# THEORY cessation
# EXPECT cessation F
exists r.FormlessRow(r,cessation)
```

```nltk-valuation
cessation => cessation
cultivation => cultivation
desire => desire
each_three => each_three
form => form
formless => formless
one_higher => one_higher
origin => origin
pure => pure
suffering => suffering
three => three
Group => {(form,form,three), (form,desire,three)}
Includes => {(form,one_higher), (form,pure), (formless,each_three), (formless,pure)}
DesireRow => {(desire,suffering), (desire,origin), (desire,cultivation), (form,cultivation), (free,pure)}
FormRow => {(desire,suffering), (desire,origin), (desire,cultivation), (form,suffering), (form,origin), (form,cultivation), (formless,cultivation), (free,pure)}
FormlessRow => {(desire,suffering), (desire,origin), (desire,cultivation), (form,suffering), (form,origin), (form,cultivation), (formless,suffering), (formless,origin), (formless,cultivation), (free,pure)}
```

## 9. Interpretive Note

**Source determination.** The three abandonment classes are held constant
while the Dharma domain changes. Form Realm Dharmas admit eight
Consciousness classes as their possible takers; Formless Realm Dharmas admit
ten. Together with 5.29, this completes the three specified classes across
all three domains.

**A relational hierarchy.** The sequence `5 → 8 → 10` records a widening
set of admissible Support relations. It does not rank the Dharmas by worth
or equate the Consciousness classes that take them.

**Yoga–Organon reconstruction.** The matrix offers a comparison for staged
practice: the status of a level and the range of standpoints that can take
its determinations must be tracked separately. A Yoga *bhūmi* is not
textually the same classification as a Kośa *dhātu*; the comparison concerns
the relation between a level and its possible cognitive access.

**The emerging science.** The Bhāṣya compresses many questions into an
order of inquiry:

```text
hold abandonment class constant
vary Dharma domain
establish admissible Consciousness–Support relations
use those relations in the later anuśaya inference
```

This is an Organon description of the method. The eight and ten counts and
the concluding closure of the three-domain block are the Bhāṣya's stated
claims.

## 10. OWL++ Seed

```text
Class: DharmaClass
Class: ConsciousnessClass
Class: Domain
Class: AbandonmentType
Class: UndefiledConsciousness

ObjectProperty: belongsToRealm
    Domain: DharmaClass or ConsciousnessClass
    Range: Domain

ObjectProperty: hasAbandonmentType
    Domain: DharmaClass or ConsciousnessClass
    Range: AbandonmentType

ObjectProperty: takesAsSupport
    Domain: ConsciousnessClass
    Range: DharmaClass

Rule: FormThreefoldDharma(?d)
    AND CorrespondingOwnConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: FormThreefoldDharma(?d)
    AND CorrespondingLowerConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: FormThreefoldDharma(?d)
    AND HigherCultivationConsciousness(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: FormlessThreefoldDharma(?d)
    AND CorrespondingConsciousnessInAnyRealm(?c, ?d)
    -> takesAsSupport(?c, ?d)

Rule: UndefiledConsciousness(?c)
    AND ThreefoldRealmDharma(?d)
    -> takesAsSupport(?c, ?d)

Constraint: takesAsSupport(?c, ?d)
    doesNotEntail hasSameRealm(?c, ?d)

Constraint: takesAsSupport(?c, ?d)
    doesNotEntail determinateAnusayaCount(?d)
```

The seed records a typed accessibility matrix. Domain location, Support access,
and afflictive adherence remain separate determinations.
