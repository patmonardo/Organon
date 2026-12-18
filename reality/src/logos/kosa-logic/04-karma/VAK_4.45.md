# VAK_4.45 — Karma as Security, Merit, and Felt Result

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्षेमाक्षेमेतरत्कर्म कुशलाकुशलेतरत् ।
पुण्यापुण्यमनिञ्जं च सुखवेद्यादि च त्रयम् ॥ ४.४५ ॥
```

## 2. Sanskrit (IAST)

```iast
kṣemākṣemetarat karma kuśalākuśaletarat /
puṇyāpuṇyam aniñjaṃ ca sukhavedyādi ca trayam // 4.45 //
```

Padapāṭha-style separation:

```iast
kṣema-akṣema-itarat karma kuśala-akuśala-itarat /
puṇya-apuṇyam aniñjam ca sukha-vedya-ādi ca trayam //
```

The Bhāṣya explicitly marks a new major section: Vasubandhu now begins the
exposition of the karmas enumerated in the sūtras.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kṣema` | neuter nominative/accusative singular compound member | secure; conducive to well-being and release |
| `akṣema` | neuter nominative/accusative singular compound member | insecure; contrary to security |
| `itarat` | neuter nominative/accusative singular | the other; neither of the preceding two |
| `karma` | neuter nominative singular | karma; action |
| `kuśala` | neuter nominative/accusative singular compound member | wholesome |
| `akuśala` | neuter nominative/accusative singular compound member | unwholesome |
| `puṇya` | neuter nominative/accusative singular compound member | meritorious |
| `apuṇyam` | neuter nominative/accusative singular | demeritorious |
| `aniñjam` | neuter nominative/accusative singular | unmoving; immovable |
| `ca` | conjunction | and; also |
| `sukha-vedya` | compound | to be experienced as pleasure |
| `ādi` | compound member | beginning with; and so forth |
| `trayam` | neuter nominative/accusative singular | a triad; threefold |

**`kṣema`**

`Kṣema` carries the sense of security, safety, well-being, and freedom from
danger. The Bhāṣya defines its force here through desirable maturation and
conduciveness to nirvāṇa because it protects from suffering.

**`itarat`**

The first `itarat` means neither secure nor insecure. The second means neither
wholesome nor unwholesome, which the prose identifies as `avyākṛta`, ethically
indeterminate.

**`aniñja`**

`Aniñja` means unmoving or immovable. The term is only enumerated here; VAK
4.46 explains its karmic and cosmological determination.

**`vedya`**

The gerundive `vedya` means “to be experienced.” It classifies karma by the
kind of result to be experienced; it does not itself name the feeling present
during the originating action.

Two readings in this line come from different witnesses. The chart
uses *aniñjam* with the separate kārikā file and *sukha-vedya-ādi*
with the running text at [227|11]. The latter has `aviñjaṃ` and
`sukhavedyādi` where the former has `aniñjaṃ` and `sukhevedyādi`.
See the [Bhāṣya study](VAK_4.45_bhasya.md#L44-L52) on the first variant.

```text
# tokens: kṣema-akṣema-itarat karma kuśala-akuśala-itarat puṇya-apuṇyam aniñjam ca sukha-vedya-ādi ca trayam
```

## 4. Grammar

**The first definition**

```text
kṣema-akṣema-itarat karma
kuśala-akuśala-itarat [bhavati]
```

> Karma that is secure, insecure, or other is respectively wholesome,
> unwholesome, or other.

The paired compounds are distributive and correlated in order:

```text
kṣema      → kuśala
akṣema     → akuśala
itarat     → itarat, namely avyākṛta
```

The Bhāṣya confirms that the first triad gives the `lakṣaṇa`, the defining
characteristic, of the second. They are not two independent classifications.

**Meritorious, demeritorious, and immovable**

```text
[karma]
puṇyam apuṇyam aniñjam ca [trayam]
```

> Karma is also threefold as meritorious, demeritorious, and immovable.

The repeated `karma` and `trayam` are understood across the compressed
enumeration.

**Three forms beginning with pleasantly experienced**

```text
[karma]
sukha-vedya-ādi ca trayam
```

> Karma is also a triad beginning with that which is to be experienced as
> pleasure.

The Bhāṣya supplies the remaining members: painfully experienced and
experienced as neither pain nor pleasure.

The opening triads correspond in order. In the second half supply the shared subject and distribute the count across two further classifications. The prose completes the series beginning with pleasure.

```nltk-fcfg
% start S
# tokens: kṣema-akṣema-itarat karma kuśala-akuśala-itarat puṇya-apuṇyam aniñjam ca sukha-vedya-ādi ca trayam
S[SEM=<(?security & ?triads)>] -> SECURITY[SEM=?security] TRIADS[SEM=?triads]
SECURITY[SEM=<(Matches(?secure,?wholesome) & Matches(?insecure,?unwholesome) & Matches(?other,?neutral))>] -> CRITERIA[CASE=nom, NUM=sg, SEM=?secure, SECOND=?insecure, THIRD=?other] ACT[CASE=nom, NUM=sg] VALUES[CASE=nom, NUM=sg, SEM=?wholesome, SECOND=?unwholesome, THIRD=?neutral]
CRITERIA[CASE=nom, NUM=sg, SEM=<secure>, SECOND=<insecure>, THIRD=<other>] -> 'kṣema-akṣema-itarat'
ACT[CASE=nom, NUM=sg] -> 'karma'
VALUES[CASE=nom, NUM=sg, SEM=<wholesome>, SECOND=<unwholesome>, THIRD=<neutral>] -> 'kuśala-akuśala-itarat'
TRIADS[SEM=<(MeritClass(?merit) & MeritClass(?demerit) & MeritClass(?immovable) & FeltAs(?pleasure) & FeltAs(pain) & FeltAs(neither))>] -> MERITS[CASE=nom, NUM=sg, SEM=?merit, SECOND=?demerit] STILL[CASE=nom, NUM=sg, SEM=?immovable] AND[FORM=particle] FEELINGS[CASE=nom, NUM=sg, SEM=?pleasure] ALSO[FORM=particle] COUNT[CASE=nom, NUM=sg]
MERITS[CASE=nom, NUM=sg, SEM=<merit>, SECOND=<demerit>] -> 'puṇya-apuṇyam'
STILL[CASE=nom, NUM=sg, SEM=<immovable>] -> 'aniñjam'
AND[FORM=particle] -> 'ca'
FEELINGS[CASE=nom, NUM=sg, SEM=<pleasure>] -> 'sukha-vedya-ādi'
ALSO[FORM=particle] -> 'ca'
COUNT[CASE=nom, NUM=sg] -> 'trayam'
```

```nltk-dep
'karma' -> 'kṣema-akṣema-itarat' | 'kuśala-akuśala-itarat' | 'trayam'
'trayam' -> 'puṇya-apuṇyam' | 'aniñjam' | 'ca' | 'sukha-vedya-ādi'
```

## 5. Translation

### Literal Translation
> Karma that is secure, insecure, or other is wholesome, unwholesome, or
> other, respectively. It is also meritorious, demeritorious, or immovable,
> and threefold beginning with that which is to be experienced as pleasure.

### Bhāṣya-informed study translation

> Karma is secure, insecure, or otherwise—that is, wholesome, unwholesome, or
> indeterminate, respectively. It is also meritorious, demeritorious, or
> immovable, and threefold according to whether it is to be experienced as
> pleasure, pain, or neither.
## 6. Philosophical Translation

> Karma that is secure, insecure, or other is wholesome, unwholesome, or other, respectively. It is also meritorious, demeritorious, or immovable, and threefold beginning with that which is to be experienced as pleasure.

## 7. Technical Vocabulary

**`lakṣaṇa`**

The Bhāṣya says:

```text
idaṃ kuśalādīnāṃ lakṣaṇam
    this is the defining characteristic of the wholesome and the others
```

Accordingly, `kṣema / akṣema / itarat` grounds the determination of `kuśala /
akuśala / avyākṛta` in this passage.

**Wholesome as secure**

```text
kuśala karma
    → desirable maturation
    → conducive to nirvāṇa
    → protection from suffering
    → kṣema
```

`Kuśala` is not reduced to social approval or a merely formal label. Its
character is disclosed by what it generates and where it leads.

**Unwholesome as the practical contrary**

```text
akuśala karma
    → undesirable maturation
    → contrary of kṣema
    → akṣema
```

The opposition is determined relationally: insecurity is intelligible as the
contrary of the security produced by wholesome karma.

**`avyākṛta`**

```text
neither kṣema nor akṣema
    → neither kuśala nor akuśala
    → avyākṛta
```

“Indeterminate” does not mean nonexistent or causally inert. It means not
determined under this wholesome/unwholesome opposition.

**`puṇya / apuṇya / aniñja`**

This second triad concerns karmic production across cosmological realms. It
must not simply be treated as a repetition of wholesome, unwholesome, and
indeterminate. Its exact range follows in VAK 4.46.

**The three `vedanīya` karmas**

```text
sukha-vedanīya
    karma whose result is to be experienced as pleasure

duḥkha-vedanīya
    karma whose result is to be experienced as pain

aduḥkhāsukha-vedanīya
    karma whose result is to be experienced as neither pain nor pleasure
```

`Vedanīya` means “to be experienced.” This is not the name of a
feeling-Faculty, nor does it identify the experienced result with the volition
(`cetanā`) of the originating act.

## 8. Logical Determination

**One definition, not two parallel triads**

```text
KṢEMA(K)       ↔ KUŚALA(K)
AKṢEMA(K)      ↔ AKUŚALA(K)
NEITHER(K)     ↔ AVYĀKṚTA(K)
```

Within this local definition, the first series gives the character of the
second. This correction from the Bhāṣya is necessary for the syntax to become
doctrinally determinate.

**Wholesomeness through consequence and direction**

```text
KUŚALA(K)
    → DESIRABLE_MATURATION(K)
    → PROTECTS_FROM_SUFFERING(K)
    → CONDUCES_TO_NIRVĀṆA(K)
```

The arrows distinguish related determinations; they should not be read as a
claim that every wholesome act immediately produces nirvāṇa.

**Multiple grounds of division**

| Ground | Threefold determination |
|---|---|
| Ethical-soteriological character | secure / insecure / neither = wholesome / unwholesome / indeterminate |
| Karmic-cosmological mode | meritorious / demeritorious / immovable |
| Kind of result to be experienced | pleasure / pain / neither |

The same karma may receive determinations along each axis. The verse does not
enumerate nine unrelated substances.

**Realm distribution remains to be specified**

The verse itself does not name Dhātu or specify the realm ranges of these
classes. The following exposition supplies those determinations.

The prose defines security through desirable maturation and orientation to nirvāṇa. The last two triads are enumerated here. Their explanation continues beyond this verse.

```nltk-sem
security : Matches(secure,wholesome) & Matches(insecure,unwholesome) & Matches(other,neutral)
triads : MeritClass(merit) & MeritClass(demerit) & MeritClass(immovable) & FeltAs(pleasure) & FeltAs(pain) & FeltAs(neither)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Matches(secure,wholesome) & Matches(insecure,unwholesome) & Matches(other,neutral)) & (MeritClass(merit) & MeritClass(demerit) & MeritClass(immovable) & FeltAs(pleasure) & FeltAs(pain) & FeltAs(neither))

# THEORY security
# EXPECT security T
DesirableMaturation(wholesome) & ConduciveTo(wholesome,nirvana)

# THEORY merge_triads
# EXPECT merge_triads F
exists x.(MeritClass(x) & FeltAs(x))
```

```nltk-valuation
secure => secure_d
wholesome => wholesome_d
insecure => insecure_d
unwholesome => unwholesome_d
other => other_d
neutral => neutral_d
merit => merit_d
demerit => demerit_d
immovable => immovable_d
pleasure => pleasure_d
pain => pain_d
neither => neither_d
nirvana => nirvana_d
Matches => {(secure_d,wholesome_d), (insecure_d,unwholesome_d), (other_d,neutral_d)}
MeritClass => {merit_d, demerit_d, immovable_d}
FeltAs => {pleasure_d, pain_d, neither_d}
DesirableMaturation => {wholesome_d}
ConduciveTo => {(wholesome_d,nirvana_d)}
```

## 9. Interpretive Note

**Translation note.** The desirable and undesirable maturations, nirvāṇa-direction,
protection from suffering, identification of the residual class as `avyākṛta`, and
expansion of the final triad are supplied by the Bhāṣya. The commentary identifies
the “other” class as indeterminate (`avyākṛta`) and explains security through
desirable maturation and movement toward nirvāṇa; these explanations are not part of
the verse's list.

**The beginning of “Karma in the Sūtras”**

Vasubandhu explicitly announces the transition:

```text
Abhidharma analysis
    form, acquisition, persistence, and bearer of karma

Sūtra classifications
    quality, realm, maturation, time, and experienced result
```

The second movement does not abandon the first. It applies the established
apparatus to action as classified in the sūtras.

**Volition and experienced maturation are distinct moments**

Read alongside the earlier account of mental karma as `cetanā`, this
classification does not relocate volition into the result. `Cetanā` belongs
to the action-side; `vipāka` is maturation, and `vedanīya` classifies the
kind of result to be experienced. This verse does not itself explain their
causal interval or claim that an action's immediate feeling is its maturation.

**Security is practical, not merely subjective**

`Kṣema` does not name a feeling of reassurance. It names the objective
direction of karma toward desirable maturation and protection from suffering.
The Bhāṣya therefore gives a genuinely practical criterion for `kuśala`.

This is the Organon contact. The Bhāṣya's definitions and classifications
remain distinct from the project connection between volition, maturation,
and experienced result.

**Former Philosophical Translation.**
> Karma receives its ethical determination through the actuality it produces
> and the direction in which it moves the continuum. Wholesome action is
> secure because its maturation is desirable and its ultimate tendency is
> release from suffering; unwholesome action is its practical contrary;
> indeterminate action falls under neither determination. The same karma-field
> can then be classified on other grounds—merit, demerit, and immovability,
> or the pleasure, pain, and neutrality through which a result is experienced.

The verse therefore does not attach one abstract moral predicate to an
isolated act. It begins a multidimensional determination of karma by ethical
quality, karmic class, and kind of result to be experienced.

## 10. OWL++ Seed

```text
Class: Karma
Class: SecureKarma
Class: InsecureKarma
Class: IndeterminateKarma
Class: WholesomeKarma
Class: UnwholesomeKarma
Class: MeritoriousKarma
Class: DemeritoriousKarma
Class: ImmovableKarma
Class: PleasantlyExperiencedKarma
Class: PainfullyExperiencedKarma
Class: NeutrallyExperiencedKarma
Class: DesirableMaturation
Class: UndesirableMaturation
Class: Nirvana
Class: Suffering
Class: Realm

ObjectProperty: hasDefiningCharacter
ObjectProperty: producesMaturation
ObjectProperty: conducesTo
ObjectProperty: protectsFrom
ObjectProperty: contraryTo
ObjectProperty: belongsToRealm
ObjectProperty: experiencedThrough

SecureKarma EquivalentTo WholesomeKarma
InsecureKarma EquivalentTo UnwholesomeKarma
IndeterminateKarma SubClassOf Karma
MeritoriousKarma SubClassOf Karma
DemeritoriousKarma SubClassOf Karma
ImmovableKarma SubClassOf Karma

Rule: WholesomeKarmaIsSecure
    WholesomeKarma(?k)
    and producesMaturation(?k, DesirableMaturation)
    and conducesTo(?k, Nirvana)
    and protectsFrom(?k, Suffering)
    -> SecureKarma(?k)

Rule: UnwholesomeKarmaIsInsecure
    UnwholesomeKarma(?k)
    and producesMaturation(?k, UndesirableMaturation)
    -> InsecureKarma(?k)

Constraint: IndeterminateIsResidualClass
    IndeterminateKarma
    is neither SecureKarma nor InsecureKarma

Constraint: VedaniyaConcernsMaturation
    PleasantlyExperiencedKarma
    PainfullyExperiencedKarma
    and NeutrallyExperiencedKarma
    classify the kind of karmic result to be experienced
    not the volition of the originating action

Constraint: ClassificationAxesRemainDistinct
    ethical character
    karmic-cosmological mode
    and kind of result to be experienced
    are distinct grounds of determination

Constraint: BhasyaDefinitionRemainsAttributed
    desirable maturation
    conduciveness to Nirvana
    and protection from Suffering
    are supplied by the Bhāṣya
```

The seed represents the first paired series as a definition and keeps the
later karmic classifications on distinct axes.
