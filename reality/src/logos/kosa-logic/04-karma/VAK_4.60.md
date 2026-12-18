# VAK_4.60 — Allocating the Four Colors of Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
अशुभं रूपकामाप्तं शुभं चैव यथाक्रमम् ।
कृष्णशुक्लोभयं कर्म तत्क्षयाय निरास्रवम् ॥ ४.६० ॥
```

## 2. Sanskrit (IAST)

```iast
aśubhaṃ rūpakāmāptaṃ śubhaṃ caiva yathākramam /
kṛṣṇaśuklobhayaṃ karma tatkṣayāya nirāsravam // 4.60 //
```

Padapāṭha-style separation:

```iast
aśubham rūpa-āptam kāma-āptam śubham ca eva yathā-kramam /
kṛṣṇa-śukla-ubhayam karma tat-kṣayāya nir-āsravam //
```

The Bhāṣya distributes three karmic fields across black, white, and both, then
identifies karma without influxes as directed toward their exhaustion.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `aśubham` | nominative neuter singular | unwholesome karma |
| `rūpāptam` | nominative neuter singular compound | belonging to the Form Realm |
| `kāmāptam` | nominative neuter singular compound | belonging to the Desire Realm |
| `śubham` | nominative neuter singular | wholesome karma |
| `ca eva` | particles | and indeed |
| `yathākramam` | adverb | respectively; in the stated order |
| `kṛṣṇa` | compound member | black; karmically dark |
| `śukla` | compound member | white; karmically bright |
| `ubhayam` | nominative neuter singular | both black and white |
| `karma` | nominative neuter singular | karma |
| `tatkṣayāya` | dative masculine singular compound | for the exhaustion of those |
| `nirāsravam` | nominative neuter singular | without influxes |

**Three corresponding classes**

```text
aśubha karma
    → kṛṣṇa

rūpāpta śubha karma
    → śukla

kāmāpta śubha karma
    → kṛṣṇa-śukla
```

**`nirāsrava / anāsrava`**

The kārikā uses `nirāsrava`; the running Bhāṣya witness has `anasrava`,
construed as `anāsrava`. Both terms mean karma without influxes here.

**`tatkṣaya`**

`Tat` refers to the preceding three productive karmic classes. The fourth
karma is oriented toward their exhaustion.

```text
# tokens: aśubham rūpa-āptam kāma-āptam śubham ca eva yathā-kramam kṛṣṇa-śukla-ubhayam karma tat-kṣayāya nir-āsravam
```

## 4. Grammar

**Respectively black, white, and both**

```text
aśubham [karma]
rūpa-āptam śubham [karma]
kāma-āptam śubham [karma]

yathā-kramam
kṛṣṇam śuklam ubhayam [bhavati]
```

> Unwholesome karma, wholesome karma of the Form Realm, and wholesome karma
> of the Desire Realm are respectively black, white, and both.

`Yathākramam` controls the ordered distribution. “Both” is clarified by the
Bhāṣya at the level of the continuum, not as one karma with two intrinsic
natures.

**Karma without influxes**

```text
nir-āsravam karma
tat-kṣayāya [bhavati]
```

> Karma without influxes is for the exhaustion of those.

The dative expresses purpose or direction. The fourth karma acts upon the
preceding productive karmic system.

Apply *śubham* to both realm qualifications. *Yathākramam* pairs three classes in
order. The dative *tat-kṣayāya* gives the purpose of the fourth.

```nltk-fcfg
% start S
# tokens: aśubham rūpa-āptam kāma-āptam śubham ca eva yathā-kramam kṛṣṇa-śukla-ubhayam karma tat-kṣayāya nir-āsravam
S[SEM=<(?order & ?purpose)>] -> ORDER[SEM=?order] PURPOSE[SEM=?purpose]
ORDER[SEM=<(Color(?unwholesome,?black) & Color(?form_good,?white) & Color(?desire_good,?mixed))>] -> BAD[CASE=nom, NUM=sg, SEM=?unwholesome] FORMREALM[CASE=nom, NUM=sg, SEM=?form_good] DESIRE[CASE=nom, NUM=sg, SEM=?desire_good] GOOD[CASE=nom, NUM=sg] AND[FORM=particle] EMPH[FORM=particle] PAIRING[FORM=adverb] COLORS[CASE=nom, NUM=sg, SEM=?black, SECOND=?white, THIRD=?mixed] ACT[CASE=nom, NUM=sg]
BAD[CASE=nom, NUM=sg, SEM=<unwholesome>] -> 'aśubham'
FORMREALM[CASE=nom, NUM=sg, SEM=<form_good>] -> 'rūpa-āptam'
DESIRE[CASE=nom, NUM=sg, SEM=<desire_good>] -> 'kāma-āptam'
GOOD[CASE=nom, NUM=sg] -> 'śubham'
AND[FORM=particle] -> 'ca'
EMPH[FORM=particle] -> 'eva'
PAIRING[FORM=adverb] -> 'yathā-kramam'
COLORS[CASE=nom, NUM=sg, SEM=<black>, SECOND=<white>, THIRD=<mixed>] -> 'kṛṣṇa-śukla-ubhayam'
ACT[CASE=nom, NUM=sg] -> 'karma'
PURPOSE[SEM=<(ForExhaustion(?influx_free,?three))>] -> AIM[CASE=dat, NUM=sg, SEM=?three] PURE[CASE=nom, NUM=sg, SEM=?influx_free]
AIM[CASE=dat, NUM=sg, SEM=<three>] -> 'tat-kṣayāya'
PURE[CASE=nom, NUM=sg, SEM=<influx_free>] -> 'nir-āsravam'
```

```nltk-dep
'kṛṣṇa-śukla-ubhayam' -> 'aśubham' | 'rūpa-āptam' | 'kāma-āptam' | 'śubham' | 'ca' | 'eva' | 'yathā-kramam' | 'karma' | 'nir-āsravam'
'nir-āsravam' -> 'tat-kṣayāya'
```

## 5. Translation

### Literal Translation
> Unwholesome karma, wholesome karma belonging to the Form Realm, and
> wholesome karma belonging to the Desire Realm are respectively black,
> white, and both. Karma without influxes is for the exhaustion of those.

### Bhāṣya-informed study translation

> Unwholesome karma, wholesome karma of the Form Realm, and wholesome karma of
> the Desire Realm are respectively black, white, and black-and-white. Karma
> without influxes serves to exhaust those [three].
## 6. Philosophical Translation

> Unwholesome karma, wholesome karma belonging to the Form Realm, and wholesome karma belonging to the Desire Realm are respectively black, white, and both. Karma without influxes is for the exhaustion of those.

## 7. Technical Vocabulary

**Black karma**

```text
unwholesome karma
    → defiled in its causal character
    → black

undesirable maturation
    → black maturation
```

The karma and its maturation receive corresponding but separately grounded
predicates.

**White karma**

```text
Form Realm wholesome karma
    → not interspersed with unwholesome karma there
    → white

desirable maturation
    → white maturation
```

**Why Formless Realm karma is omitted**

The omission follows the scope of the particular sūtra formulation, which
presupposes intermediate and rebirth existence together with bodily, verbal,
and mental karma. Vasubandhu notes that wholesome Formless Realm karma is
included in another sūtra. Its omission here is not an ontological denial.

**Black-and-white karma**

The decisive statement is:

```text
saṃtānataḥ
    with respect to the continuum

na svabhāvataḥ
    not with respect to intrinsic nature
```

Black and white are mutually opposed. One karma cannot intrinsically possess
both characters, but one Desire Realm continuum can contain interspersed
wholesome and unwholesome karmas.

**Asymmetry of mixture**

The Bhāṣya does not call unwholesome karma mixed merely because wholesome
karma can occur in the same continuum. Unwholesome karma is strong in the
Desire Realm, whereas weaker wholesome karma is characteristically
interspersed with it.

**Neither black nor white**

```text
anāsrava karma
    not black because not defiled
    not white because it lacks white karmic maturation
    without ordinary vipāka
    opposed to continued pravṛtti
    conducive to karmakṣaya
```

The Bhāṣya says `aśukla` is context-governed here. Elsewhere wholesome dharmas
may be called white; here “not white” denies membership in the white-vipāka
class.

## 8. Logical Determination

**Member-property and continuum-property**

```text
SVABHAVA LEVEL
    BLACK(K) xor WHITE(K)

SAMTANA LEVEL
    contains black karmas
    and contains white karmas
    → MIXED(continuum)
```

Therefore:

```text
MIXED(continuum)
    does not entail
MIXED(each member intrinsically)
```

**Productive and exhaustive activity**

```text
black / white / mixed karma
    → generates conditioned vipāka

anāsrava karma
    → no ordinary vipāka
    → opposes ongoing conditioned becoming (pravṛtti)
    → conduces to exhaustion of karma
```

**Negative determination has positive function**

```text
not black
not white
    does not mean
indeterminate inactivity

it means
determinate activity whose function is karmic exhaustion
```

**System-level self-operation**

```text
karmic activity
    can reproduce the karmic circuit

karmic activity without influxes
    can terminate that circuit
```

The category “karma” therefore contains both production and exhaustion.

The mixed designation applies across a continuum. It would be a mistake to
distribute both qualities to the very same act.

```nltk-sem
order : Color(unwholesome,black) & Color(form_good,white) & Color(desire_good,mixed)
purpose : ForExhaustion(influx_free,three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Color(unwholesome,black) & Color(form_good,white) & Color(desire_good,mixed)) & (ForExhaustion(influx_free,three))

# THEORY mixed_series
# EXPECT mixed_series T
exists x y.(InSeries(x,series) & InSeries(y,series) & Good(x) & Bad(y))

# THEORY mixed_act
# EXPECT mixed_act F
exists x.(Good(x) & Bad(x))
```

```nltk-valuation
unwholesome => unwholesome_d
black => black_d
form_good => form_good_d
white => white_d
desire_good => desire_good_d
mixed => mixed_d
influx_free => influx_free_d
three => three_d
gift => gift_d
series => series_d
theft => theft_d
Color => {(unwholesome_d,black_d), (form_good_d,white_d), (desire_good_d,mixed_d)}
ForExhaustion => {(influx_free_d,three_d)}
InSeries => {(gift_d,series_d), (theft_d,series_d)}
Good => {gift_d}
Bad => {theft_d}
```

## 9. Interpretive Note

**Translation note.** The continuum-relative account of mixture, qualification of
“not white,” and the absence of ordinary maturation are supplied by the Bhāṣya. The
Bhāṣya explains black and white through affliction and pleasant or unpleasant
maturation; black-and-white describes a continuum in which wholesome and unwholesome
karma are interspersed, not a single intrinsically mixed karma. It explains why the
Formless Realm is omitted in this formulation, calls outflow-free karma neither
black nor white and without maturation, and says it exhausts the other three
classes.

**Productive karma and karma without influxes**

The first three classes are productive karmas differentiated by their
respective maturations. The Bhāṣya calls black karma afflicted; it does not
call all three classes afflicted. The fourth lacks influxes:

```text
black / white / mixed karma
    → productive karma with maturation

anāsrava karma
    → without maturation
    → exhaustion rather than further production
```

The absence of influxes changes the function of activity in this account.

**`Tadabhāva` as practical transformation**

In the Yoga–Kośa synthesis, the non-being of the deforming Ground explains why
the same general category of action no longer produces the former circuit.
The negative determination is expressed by its positive practical consequence:
the exhaustion of karma.

**The wheel operates upon itself**

Practical Dharma theory reaches reflexivity here:

```text
karma produces world and experience

anāsrava karma acts upon karma
    → karmakṣaya
```

Liberation is not represented as mere inactivity but as an operation that
terminates reproductive causality.

**Contradiction belongs at the correct level**

Black and white cannot be intrinsic predicates of one karma, but they can be
determinations within one continuum. The Bhāṣya's explicit level distinction
is exactly what prevents false contradiction.

This is the Organon contact. The four allocations, continuum distinction,
ārūpya scope, asymmetry, and semantic qualification of `aśukla` belong to the
Bhāṣya; the `tadabhāva` formulation is project synthesis.

**Former Philosophical Translation.**
> Productive karma differentiates into dark, bright, and mixed continuums of
> conditioned maturation. The mixture belongs to the articulated whole, not
> to the intrinsic nature of one member: opposed determinations can coexist in
> a continuum without becoming identical in a single act. Karma without
> influxes then changes the function of activity itself. Rather than producing
> another conditioned result, it operates toward the exhaustion of the karmic
> circuit that generates such results.

Negation here is practical and determinate: neither black nor white means an
activity no longer functioning within the reproductive opposition.

## 10. OWL++ Seed

```text
Class: Karma
Class: ProductiveKarma
Class: BlackKarma
Class: WhiteKarma
Class: BlackWhiteContinuumKarma
Class: NeitherBlackNorWhiteKarma
Class: UnwholesomeKarma
Class: FormRealmWholesomeKarma
Class: DesireRealmWholesomeKarma
Class: FormlessRealmWholesomeKarma
Class: KarmaWithoutInfluxes
Class: Maturation
Class: DesirableMaturation
Class: UndesirableMaturation
Class: Continuum
Class: MixedKarmicContinuum
Class: KarmicExhaustion

ObjectProperty: hasMaturation
ObjectProperty: occursInContinuum
ObjectProperty: containsKarma
ObjectProperty: conducesTo
ObjectProperty: exhausts

BlackKarma SubClassOf ProductiveKarma
WhiteKarma SubClassOf ProductiveKarma
BlackWhiteContinuumKarma SubClassOf ProductiveKarma
KarmaWithoutInfluxes SubClassOf NeitherBlackNorWhiteKarma
MixedKarmicContinuum SubClassOf Continuum

Rule: UnwholesomeKarmaIsBlack
    UnwholesomeKarma(?k)
    -> BlackKarma(?k)

Rule: FormRealmWholesomeKarmaIsWhite
    FormRealmWholesomeKarma(?k)
    -> WhiteKarma(?k)

Rule: DesireRealmContinuumCanBeMixed
    Continuum(?c)
    and containsKarma(?c, ?b)
    and BlackKarma(?b)
    and containsKarma(?c, ?w)
    and WhiteKarma(?w)
    -> MixedKarmicContinuum(?c)

Rule: KarmaWithoutInfluxesConducesToExhaustion
    KarmaWithoutInfluxes(?k)
    -> conducesTo(?k, KarmicExhaustion)

Constraint: MixtureIsContinuumRelative
    MixedKarmicContinuum
    does not entail one Karma intrinsically both BlackKarma and WhiteKarma

Constraint: BlackAndWhiteAreIntrinsicallyOpposed
    BlackKarma and WhiteKarma
    are mutually exclusive at svabhava level

Constraint: NeitherBlackNorWhiteIsNotInactivity
    KarmaWithoutInfluxes
    is determinate exhaustive activity

Constraint: FormlessOmissionIsSutraScoped
    omission of FormlessRealmWholesomeKarma
    from this verse does not deny its whiteness in every classification
```

The seed separates member-level character from continuum-level mixture and
models karma without influxes as activity directed toward karmic exhaustion.
