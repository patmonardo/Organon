# VAK_4.07 — Ethical Force and the Realms of Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
नाव्याकृतास्त्यविज्ञप्तिस्त्रिधान्यत्ताशुभं पुनः ।
कामे रूपेऽप्यविज्ञप्तिर्विज्ञप्तिः सविचारयोः ॥ ४.७ ॥
```

## 2. Sanskrit (IAST)

```text
nāvyākṛtāsty avijñaptiḥ tridhānyat aśubhaṃ punaḥ /
kāme rūpe 'py avijñaptir vijñaptiḥ savicārayoḥ // 4.7 //
```

VAK 4.06 classified `avijñapti` by its causal production and material support.

VAK 4.07 now crosses three different orders of determination:

```text
mode of karma
    → avijñapti / vijñapti / cetanā

ethical quality
    → wholesome / unwholesome / indeterminate

realm or contemplative level
    → desire / form / formless
```

These classifications do not distribute symmetrically.

The Bhāṣya explains why. An ethically indeterminate mind is too weak to project
a karmic determination capable of continuing after that mind has ceased.

The verse therefore moves from taxonomy into a theory of effective practical
determination.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| na avyākṛtā | negative particle and nominative feminine singular adjective | excludes ethically indeterminate `avijñapti` |
| avijñaptiḥ | nominative feminine singular | non-disclosing continuity |
| tridhā | indeclinable adverb | threefold, by ethical quality |
| anyat karma | nominative neuter singular | the other karma; the Bhāṣya identifies `vijñapti` and `cetanā` |
| aśubham | nominative neuter singular adjective used substantivally | the unwholesome [karma] |
| kāme, rūpe | locative singulars | in the desire realm; in the Form realm |
| vijñaptiḥ | nominative feminine singular | manifestation; bodily or verbal disclosure |
| savicārayoḥ | locative dual | in the two levels possessing `vicāra` |

```text
# tokens: na avyākṛtā asti avijñaptiḥ tridhā anyat aśubham punaḥ kāme rūpe api avijñaptiḥ vijñaptiḥ sa-vicārayoḥ
```

## 4. Grammar

The opening clause negates the existence of `avyākṛtā avijñaptiḥ`; `tridhā anyat` gives the next nominal predication. The remaining clauses use `kāme` and `rūpe` as locatives and `savicārayoḥ` as a dual locative phrase. `Punaḥ` and `api` qualify those clauses. The plural “remaining actions” in the close translation supplies the Bhāṣya's `vijñapti` and `cetanā`. The running kārikā e-text has the damaged `tridhānvyat`; `tridhānyat` follows the Bhāṣya's explicit `tridhā 'nyat`.

Resolve *anyat* to the two remaining kinds. The first negation excludes one ethical value. The locatives then change the question to where each kind occurs.

```nltk-fcfg
% start S
# tokens: na avyākṛtā asti avijñaptiḥ tridhā anyat aśubham punaḥ kāme rūpe api avijñaptiḥ vijñaptiḥ sa-vicārayoḥ
S[SEM=<(?ethics & ?rest & ?bad & ?levels)>] -> ETHICS[SEM=?ethics] REST[SEM=?rest] BAD[SEM=?bad] LEVELS[SEM=?levels]
ETHICS[SEM=<(-Allows(?continuity,?neutral))>] -> NEG[FORM=particle] NEUTRAL[CASE=nom, NUM=sg, SEM=?neutral] EXISTS[FORM=finite] CONTINUITY[CASE=nom, NUM=sg, SEM=?continuity]
NEG[FORM=particle] -> 'na'
NEUTRAL[CASE=nom, NUM=sg, SEM=<neutral>] -> 'avyākṛtā'
EXISTS[FORM=finite] -> 'asti'
CONTINUITY[CASE=nom, NUM=sg, SEM=<continuity>] -> 'avijñaptiḥ'
REST[SEM=<(Threefold(?disclosure) & Threefold(?volition))>] -> THREE[FORM=adverb] REMAINDER[CASE=nom, NUM=sg, SEM=?disclosure, SECOND=?volition]
THREE[FORM=adverb] -> 'tridhā'
REMAINDER[CASE=nom, NUM=sg, SEM=<disclosure>, SECOND=<volition>] -> 'anyat'
BAD[SEM=<(OccursAt(?unwholesome,?desire))>] -> BADACT[CASE=nom, NUM=sg, SEM=?unwholesome] TURN[FORM=adverb] DESIRE[CASE=loc, NUM=sg, SEM=?desire]
BADACT[CASE=nom, NUM=sg, SEM=<unwholesome>] -> 'aśubham'
TURN[FORM=adverb] -> 'punaḥ'
DESIRE[CASE=loc, NUM=sg, SEM=<desire>] -> 'kāme'
LEVELS[SEM=<(OccursAt(?continuity,?form) & OccursAt(?disclosure,?desire) & OccursAt(?disclosure,?first_dhyana))>] -> FORMREALM[CASE=loc, NUM=sg, SEM=?form] ALSO[FORM=particle] PERSISTENCE[CASE=nom, NUM=sg, SEM=?continuity] MANIFEST[CASE=nom, NUM=sg, SEM=?disclosure] LEVELPAIR[CASE=loc, NUM=dual, SEM=?desire, SECOND=?first_dhyana]
FORMREALM[CASE=loc, NUM=sg, SEM=<form>] -> 'rūpe'
ALSO[FORM=particle] -> 'api'
PERSISTENCE[CASE=nom, NUM=sg, SEM=<continuity>] -> 'avijñaptiḥ'
MANIFEST[CASE=nom, NUM=sg, SEM=<disclosure>] -> 'vijñaptiḥ'
LEVELPAIR[CASE=loc, NUM=dual, SEM=<desire>, SECOND=<first_dhyana>] -> 'sa-vicārayoḥ'
```

```nltk-dep
'avijñaptiḥ' -> 'na' | 'avyākṛtā' | 'asti' | 'tridhā' | 'aśubham' | 'rūpe' | 'api' | 'vijñaptiḥ' | 'sa-vicārayoḥ'
'tridhā' -> 'anyat'
'aśubham' -> 'punaḥ' | 'kāme'
```

## 5. Translation

### Literal Translation
> There is no ethically indeterminate non-disclosing continuity; the
> remaining [actions] are threefold. The unwholesome, however, exists in the
> desire realm. Non-disclosing continuity exists also in the Form realm;
> manifestation exists in the two
> levels possessing `vicāra`.

### Bhāṣya-informed study translation

> Non-disclosing continuity is never ethically indeterminate, but is wholesome
> or unwholesome. Manifestation and volition, by contrast, are threefold.
> Unwholesome karma occurs in the desire realm, and non-disclosing continuity
> also occurs in the Form realm. Manifestation occurs in the two levels with
> *vicāra*.

## 6. Philosophical Translation

> There is no ethically indeterminate non-disclosing continuity; the remaining [actions] are threefold. The unwholesome, however, exists in the desire realm. Non-disclosing continuity exists also in the Form realm; manifestation exists in the two levels possessing sustained examination.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| kuśala | wholesome / skillful | ethical determination capable of belonging to `avijñapti`, `vijñapti`, or `cetanā` |
| akuśala / aśubha | unwholesome | karma restricted to the desire realm |
| avyākṛta | ethically indeterminate | neither wholesome nor unwholesome; excluded from `avijñapti` |
| avijñapti | non-disclosing continuity | karma that may be wholesome or unwholesome, never indeterminate |
| vijñapti | manifestation / disclosure | bodily or verbal action in its disclosive mode |
| cetanā | volition | mental karma; with `vijñapti`, included in the threefold ethical classification |
| durbala-citta | weak Consciousness | Bhāṣya explanation of ethically indeterminate Consciousness's insufficient projective force |
| balavat-karma | forceful action | action capable of continuing after the originating Consciousness has ceased |
| ākṣip | project / establish | generate an action determination with continuing causal efficacy |
| anubandh | continue after / follow upon | persist in the continuum after the originating Consciousness has ceased |
| kāmadhātu | desire realm | only realm in which unwholesome karma occurs |
| rūpadhātu | Form realm | realm in which `avijñapti` can occur |
| ārūpyadhātu | formless realm | excludes `avijñapti` because Elements are absent |
| bhūta | Element | material basis relevant to the absence of `avijñapti` in formless realms |
| āśraya / ākāra / ālambana | Basis / Aspect / Support | three of four distances separating formless attainments from Desire Realm action |
| savicāra | possessing sustained examination | character of the desire realm and first dhyāna relevant to `vijñapti` |
| prathama-dhyāna | first dhyāna | highest contemplative level in which `vijñapti` occurs |
| āhrīkya | shamelessness | unwholesome factor abandoned above the desire realm |
| anapatrāpya | lack of moral concern | unwholesome factor paired with shamelessness |
| sarvarūpavaimukhya | complete turning away from Form | character of formless attainment that blocks production of Form |
| dauḥśīlya | misconduct | Desire Realm fault opposed by ethical discipline |
| pratipakṣa | antidote / counteragent | relation in which `śīla` stands to misconduct |
| śīla | ethical discipline | restraint functioning as the antidote to misconduct |

The following differences must remain explicit:

```text
avyākṛta
    ≠ meaningless
    ≠ causally nonexistent

durbala
    ≠ merely a weak subjective feeling

balavat
    = capable of establishing continuation
      beyond the originating citta

non-disclosing continuity
    ≠ present in every realm
```

## 8. Logical Determination


The verse excludes ethically indeterminate non-disclosing continuity; classifies other karma in three ways; then distinguishes the realm-range of unwholesome karma, non-disclosing continuity, and manifestation.

The model separates the alternative in 4.08 from the received account. In this model the two levels delimit the received rule for manifestation.

```nltk-sem
ethics : -Allows(continuity,neutral)
rest : Threefold(disclosure) & Threefold(volition)
bad : OccursAt(unwholesome,desire)
levels : OccursAt(continuity,form) & OccursAt(disclosure,desire) & OccursAt(disclosure,first_dhyana)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-Allows(continuity,neutral)) & (Threefold(disclosure) & Threefold(volition)) & (OccursAt(unwholesome,desire)) & (OccursAt(continuity,form) & OccursAt(disclosure,desire) & OccursAt(disclosure,first_dhyana))

# THEORY two_ethical_values
# EXPECT two_ethical_values T
Allows(continuity,wholesome) & Allows(continuity,unwholesome)

# THEORY collapse_accounts
# EXPECT collapse_accounts F
all x.(Alternative(disclosure,x) -> OccursAt(disclosure,x))
```

```nltk-valuation
continuity => continuity_d
wholesome => wholesome_d
unwholesome => unwholesome_d
disclosure => disclosure_d
neutral => neutral_d
volition => volition_d
desire => desire_d
form => form_d
first_dhyana => first_dhyana_d
second_dhyana => second_dhyana_d
Allows => {(continuity_d,wholesome_d), (continuity_d,unwholesome_d), (disclosure_d,neutral_d), (volition_d,neutral_d)}
Threefold => {disclosure_d, volition_d}
OccursAt => {(unwholesome_d,desire_d), (continuity_d,desire_d), (continuity_d,form_d), (disclosure_d,desire_d), (disclosure_d,first_dhyana_d)}
Alternative => {(disclosure_d,second_dhyana_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya says unwholesome karma is confined to the desire realm. It excludes *avijñapti* from the formless realms and identifies the two *savicāra* levels as the desire realm and first dhyāna. It identifies “the other” karma as manifestation and volition, including *cetanā*.

### Review Status

The natural unit through [201|17] is translated and the study stops before
4.08. The damaged `prativedhāt` clause and the compressed Formless Realm
exchange remain provisional. The omitted `tatra` is restored and two
editorial repairs are identified. Research witnesses and the running source
were left intact.

### Interpretation

The Bhāṣya's reason for excluding ethically indeterminate
`avijñapti` is causal: an indeterminate consciousness lacks the strength to
project karma that continues after that consciousness ceases. The text then
distinguishes the ethical quality of karma from its distribution among the
desire, Form, and formless realms. It also limits bodily and verbal
manifestation to the desire realm and first dhyāna.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; it remains distinct from the
consciousness (*citta*) whose causal strength is discussed here. The same
`avijñapti` is classified in Form Base and Dharma Base, with *vijñāna* bearing
the stated *prati* relation to it.

## 10. OWL++ Seed

```text
Class: Karma
Class: Avijnapti
Class: Vijnapti
Class: Cetana
Class: EthicalQuality
Class: Wholesome
Class: Unwholesome
Class: Indeterminate
Class: UnwholesomeKarma
Class: Citta
Class: Realm
Class: DesireRealm
Class: FormRealm
Class: FormlessRealm
Class: FirstDhyana
Class: Element
Class: VicaraPossessingLevel

ObjectProperty: hasEthicalQuality
ObjectProperty: continuesAfter
ObjectProperty: existsInRealm
ObjectProperty: requiresElementSupport

Avijnapti SubClassOf Karma
Vijnapti SubClassOf Karma
Cetana SubClassOf Karma

Wholesome SubClassOf EthicalQuality
Unwholesome SubClassOf EthicalQuality
Indeterminate SubClassOf EthicalQuality
UnwholesomeKarma SubClassOf Karma
UnwholesomeKarma SubClassOf
    hasEthicalQuality value Unwholesome

Avijnapti SubClassOf
    hasEthicalQuality only (Wholesome or Unwholesome)
Avijnapti SubClassOf
    requiresElementSupport some Element

Vijnapti SubClassOf
    hasEthicalQuality only (Wholesome or Unwholesome or Indeterminate)
Cetana SubClassOf
    hasEthicalQuality only (Wholesome or Unwholesome or Indeterminate)

DesireRealm SubClassOf Realm
FormRealm SubClassOf Realm
FormlessRealm SubClassOf Realm
FirstDhyana SubClassOf FormRealm
FirstDhyana SubClassOf VicaraPossessingLevel
DesireRealm SubClassOf VicaraPossessingLevel

UnwholesomeKarma SubClassOf
    existsInRealm only DesireRealm

Avijnapti SubClassOf
    existsInRealm only (DesireRealm or FormRealm)

Vijnapti SubClassOf
    existsInRealm only (DesireRealm or FirstDhyana)

DisjointClasses:
    Wholesome,
    Unwholesome,
    Indeterminate
```

This seed records the ethical and realm classifications stated or explained in
the unit. The causal explanation for the absence of indeterminate
`avijñapti`, and the Vaibhāṣika attribution of the Formless Realm argument,
remain in the prose rather than being generalized into additional rules.
