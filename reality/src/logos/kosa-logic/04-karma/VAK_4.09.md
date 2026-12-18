# VAK_4.09 — Four Grounds of Ethical Classification

## 1. Sanskrit (Devanāgarī)

```sanskrit
संप्रयोगेण तद्युक्ताः समुत्थानात् क्रियादयः ।
विपर्ययेणाकुशलं परमाव्याकृते ध्रुवे ॥ ४.९ ॥
```

## 2. Sanskrit (IAST)

```text
saṃprayogeṇa tadyuktāḥ samutthānāt kriyādayaḥ /
viparyayeṇākuśalaṃ paramāvyākṛte dhruve // 4.9 //
```

VAK 4.08 introduced four grounds of ethical classification. VAK 4.09
completes the account: it explains wholesomeness and unwholesomeness through
association and originating condition, then distinguishes ultimate
classification from classification relative to karmic maturation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| saṃprayogeṇa | instrumental singular | through association |
| tad-yuktāḥ | nominative masculine plural compound | those associated with the factors named in VAK 4.08 |
| samutthānāt | ablative singular | through an originating condition |
| kriyā-ādayaḥ | nominative masculine plural | actions and related products |
| viparyayeṇa | instrumental singular | by the converse arrangement |
| akuśalam | nominative neuter singular used substantivally | the unwholesome [is classified] |
| parama-avyākṛte | nominative neuter dual compound | the two ultimately indeterminate [Dharmas] |
| dhruve | nominative neuter dual adjective | the two permanent [Dharmas] |

`Tad` refers back to the three wholesome roots, `hrī`, and `apatrāpya`.
The Bhāṣya identifies the two permanent Dharmas as space and
non-analytical cessation.

```text
# tokens: saṃprayogeṇa tad-yuktāḥ samutthānāt kriyā-ādayaḥ viparyayeṇa akuśalam parama-avyākṛte dhruve
```

## 4. Grammar

The first pāda uses `saṃprayogeṇa` and `samutthānāt` as the grounds for two nominal predications. In the second, `viparyayeṇa` marks the converse; `paramāvyākṛte dhruve` completes the final nominal clause.

The instrumental names association and the ablative names origination. Both continue the question about the wholesome in 4.08. The final dual receives its two referents from the prose.

```nltk-fcfg
% start S
# tokens: saṃprayogeṇa tad-yuktāḥ samutthānāt kriyā-ādayaḥ viparyayeṇa akuśalam parama-avyākṛte dhruve
S[SEM=<(?association & ?origin & ?reverse & ?neutral)>] -> ASSOCIATION[SEM=?association] ORIGIN[SEM=?origin] REVERSE[SEM=?reverse] NEUTRAL[SEM=?neutral]
ASSOCIATION[SEM=<(WholesomeBy(?associated_factors,?association))>] -> CONNECTION[CASE=ins, NUM=sg, SEM=?association] CONNECTED[CASE=nom, NUM=pl, SEM=?associated_factors]
CONNECTION[CASE=ins, NUM=sg, SEM=<association>] -> 'saṃprayogeṇa'
CONNECTED[CASE=nom, NUM=pl, SEM=<associated_factors>] -> 'tad-yuktāḥ'
ORIGIN[SEM=<(WholesomeBy(?actions,?origination))>] -> SOURCE[CASE=abl, NUM=sg, SEM=?origination] ACTS[CASE=nom, NUM=pl, SEM=?actions]
SOURCE[CASE=abl, NUM=sg, SEM=<origination>] -> 'samutthānāt'
ACTS[CASE=nom, NUM=pl, SEM=<actions>] -> 'kriyā-ādayaḥ'
REVERSE[SEM=<(ByConverse(?unwholesome))>] -> CONVERSE[CASE=ins, NUM=sg] BAD[CASE=nom, NUM=sg, SEM=?unwholesome]
CONVERSE[CASE=ins, NUM=sg] -> 'viparyayeṇa'
BAD[CASE=nom, NUM=sg, SEM=<unwholesome>] -> 'akuśalam'
NEUTRAL[SEM=<(UltimatelyNeutral(?space) & UltimatelyNeutral(?nonanalytic_cessation))>] -> ULTIMATE[CASE=nom, NUM=dual] PERMANENT[CASE=nom, NUM=dual, SEM=?space, SECOND=?nonanalytic_cessation]
ULTIMATE[CASE=nom, NUM=dual] -> 'parama-avyākṛte'
PERMANENT[CASE=nom, NUM=dual, SEM=<space>, SECOND=<nonanalytic_cessation>] -> 'dhruve'
```

```nltk-dep
'saṃprayogeṇa' -> 'tad-yuktāḥ' | 'samutthānāt' | 'viparyayeṇa' | 'parama-avyākṛte'
'samutthānāt' -> 'kriyā-ādayaḥ'
'viparyayeṇa' -> 'akuśalam'
'parama-avyākṛte' -> 'dhruve'
```

## 5. Translation

### Literal Translation
> Those associated with them are wholesome through association; actions and
> the rest are wholesome through their originating condition. The unwholesome
> is classified conversely. The two permanent [Dharmas] are ultimately
> indeterminate.

### Bhāṣya-informed study translation

> Those associated with the wholesome roots are wholesome through association;
> actions and related formations are wholesome through origination. The contrary
> applies to the unwholesome. Space and non-analytical cessation, the two
> permanent Dharmas, are ultimately indeterminate.

## 6. Philosophical Translation

> Those associated with them are wholesome through association; actions and the rest are wholesome through origination. The unwholesome is classified conversely. The two permanent [Dharmas] are ultimately indeterminate.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `saṃprayoga` | association | relation through which joined Dharmas receive an ethical classification |
| `samutthāna` | originating condition | causal relation through which actions and related products receive an ethical classification |
| `kriyā` | action | bodily and verbal action in the Bhāṣya's examples |
| `cittaviprayukta-saṃskāra` | formation dissociated from Consciousness | includes arising and related determinations in the Bhāṣya's list |
| `prāpti` | acquisition | a case that complicates a simple originating-condition rule |
| `viparyaya` | converse | applies the contrary ethical classifications to the unwholesome |
| `vipāka` | karmic maturation | basis for classifying contaminated Dharmas as wholesome or indeterminate |
| `avyākṛta` | ethically indeterminate | in the closing clause, the unconditioned Dharmas' unobscured-indeterminate status |
| `ākāśa` | space | one of the two unconditioned Dharmas named |
| `apratisaṃkhyānirodha` | non-analytical cessation | the other unconditioned Dharma named |

## 8. Logical Determination

The same ethical predicate can be grounded in four different ways:
ultimately, by own nature, by association, or by originating condition.
The first two were given in 4.08; here associated Dharmas and produced
actions receive their classifications by the latter two relations. The
converse applies to the unwholesome. Calling saṃsāra ultimately
unwholesome does not cancel the wholesome or indeterminate status assigned
to Impure Dharmas relative to maturation. Space and non-analytical
cessation alone are named ultimately indeterminate in this unit.

The Bhāṣya allows an Impure dharma with desirable maturation to count as wholesome on that criterion. The last test changes the scope from an ultimate assessment of saṃsāra to every member of it.

```nltk-sem
association : WholesomeBy(associated_factors,association)
origin : WholesomeBy(actions,origination)
reverse : ByConverse(unwholesome)
neutral : UltimatelyNeutral(space) & UltimatelyNeutral(nonanalytic_cessation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(WholesomeBy(associated_factors,association)) & (WholesomeBy(actions,origination)) & (ByConverse(unwholesome)) & (UltimatelyNeutral(space) & UltimatelyNeutral(nonanalytic_cessation))

# THEORY two_criteria
# EXPECT two_criteria T
UltimatelyBad(samsara) & GoodByMaturation(desirable_case)

# THEORY exclude_desirable
# EXPECT exclude_desirable F
all x.(Impure(x) -> -GoodByMaturation(x))
```

```nltk-valuation
associated_factors => associated_factors_d
association => association_d
actions => actions_d
origination => origination_d
unwholesome => unwholesome_d
space => space_d
nonanalytic_cessation => nonanalytic_cessation_d
samsara => samsara_d
desirable_case => desirable_case_d
WholesomeBy => {(associated_factors_d,association_d), (actions_d,origination_d)}
ByConverse => {unwholesome_d}
UltimatelyNeutral => {space_d, nonanalytic_cessation_d}
UltimatelyBad => {samsara_d}
Impure => {desirable_case_d}
GoodByMaturation => {desirable_case_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya resolves “those associated with them” as Dharmas associated with the wholesome roots, *hrī*, and *apatrāpya*. It classifies bodily and verbal actions and related formations by origination, applies the contrary criteria to the unwholesome, and identifies space and non-analytical cessation as the two permanent Dharmas that are ultimately indeterminate. Relative to karmic maturation, contaminated Dharmas may be wholesome or indeterminate. The status of certain acquisitions remains unresolved.

### Textual Notes

The natural unit runs from [202|13] through [203|05] in
`Vasubandhu/Sources/kosabhasya.txt`; `idaṃ vicāryate` at [203|05–06] opens
the next inquiry.

The running witness has rough forms including `samutthā nāt`,
`kāyavāvakkarmaṇi`, and `kukśalam`. The producer phrase
`kuśalamūlādisaṃprayuktai dharmaḥ` is grammatically rough as well. The
study preserves these in its source
record and marks its editorial readings in the translation. The compressed
`prāptinirodhāsaṃjñisamāpattayaḥ` is segmented as `prāpti`,
`nirodhasamāpatti`, and `asaṃjñisamāpatti`, following their separate
treatment in Chapter 2. The difficulty about certain `prāptis` is left open
by the Bhāṣya itself.

### Interpretation

The Bhāṣya completes the four grounds begun in VAK 4.08 while retaining
their distinctness. Association and origination classify different
relations; neither replaces intrinsic or ultimate classification. The
objection about contaminated Dharmas is answered by separating the ultimate
evaluation of saṃsāra from the ethical categories assigned relative to
karmic maturation.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; it remains distinct from
consciousness (*citta*) in the causal discussions. The same `avijñapti` is
classified in Form Base and Dharma Base, with *vijñāna* bearing the stated
*prati* relation to it.

## 10. OWL++ Seed
