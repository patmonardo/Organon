# VAK_6.47 — Continued Non-Possession and the Range of Anāgamya

## 1. Sanskrit (Devanāgarī)

```sanskrit
भवाग्रार्धविमुक्तोर्ध्वजातवत्त्वसमन्वयः ।
अनास्रवेण वैराग्यमनागाम्येन सर्वतः ॥ ६.४७ ॥
```

## 2. Sanskrit (IAST)

```text
bhavāgrārdha-vimuktordhva-jātavat tv asamanvayaḥ |
anāsraveṇa vairāgyam anāgāmyena sarvataḥ || 6.47 ||
```

The first half answers [6.46](VAK_6.46.md). The second answers a new
question. Which ground supports the Path, and from which grounds can
that Path bring about dispassion?

Both local witnesses, `vakobhau.txt` lines 1098–1099 and
`kosabhasya.txt` [367|05], transmit *bhavāgrādha-*. This study reads
*bhavāgrārdha-* with [Pradhan, p. 367](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=193)
and [Gokhale, p. 94, VI.48](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The local prose *bhavāgrād ardha …* also supports *ardha*. The
[Bhāṣya study](VAK_6.47_bhasya.md#2-continuous-sanskrit) preserves
the local text and records the variant in the second line.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **bhavāgra-ardha-vimukta-** | compound member ending in a past passive participle | one partly freed from the summit of existence |
| **ūrdhva-jāta-** | compound member, adverb with past passive participle | one born higher |
| **-vat** | indeclinable comparative suffix | as in the two cases just named |
| **tu** | adversative particle | but, answering the consequence proposed in 6.46 |
| **asamanvayaḥ** | masculine nominative singular | non-possession of those afflictions |
| **anāsraveṇa** | instrumental singular | by the uncontaminated [Path] |
| **vairāgyam** | neuter nominative singular with *bhavati* | dispassion |
| **anāgāmyena** | instrumental singular | by [the Path] belonging to *anāgamya* |
| **sarvataḥ** | ablatival adverb | from every ground |

```text
# tokens: bhavāgra-ardha-vimukta ūrdhva-jāta -vat tu asamanvayaḥ anāsraveṇa vairāgyam anāgāmyena sarvataḥ
```

## 4. Grammar

**Where the comparison ends.** *Bhavāgra + ardha* gives *bhavāgrārdha-*.
The prose expresses the relation to the summit with the ablative
*bhavāgrāt*. Its *prakāra* clarifies what is divided into grades. Neither
the ablative ending nor *prakāra* is a separate word in the verse.

*Vimukta + ūrdhva* gives *vimuktordhva-*. The final *-vat* extends over
both members. The prose distributes the comparison over *tadyathā*
(“for example”) and *yathā ca* (“and as”). The grammar separates the
suffix for analysis. *Tu + asamanvayaḥ* gives *tv asamanvayaḥ*.
The *tu* answers the preceding *samanvāgataḥ syāt*, “would possess.”
The practitioner of 6.46 is the subject of the dispute. The two people
in the compound supply comparisons.

**By which ground? From which?** The commentary asks *katamayā …
bhūmyā* and *kutaḥ*. The two instrumentals in the answer belong
together across *vairāgyam*. On the reading with *mārga* understood,
*anāsraveṇa* qualifies the Path and *anāgāmyena* locates its basis.
*Sarvataḥ* answers *kutaḥ*. The commentary's *ābhavāgrāt* includes the
summit in that range.

```nltk-fcfg
% start S
# tokens: bhavāgra-ardha-vimukta ūrdhva-jāta -vat tu asamanvayaḥ anāsraveṇa vairāgyam anāgāmyena sarvataḥ
S[SEM=<(?reply & ?range)>] -> REPLY[SEM=?reply] RANGE[SEM=?range]
REPLY[SEM=<(?examples(disputed) & ?answer(disputed))>] -> COMPARISON[SEM=?examples] BUT[FORCE=reply] ABSENCE[CASE=nom,NUM=sg,SEM=?answer]
COMPARISON[SEM=<?like(?first)(?second)>] -> PARTIAL[FORM=stem,SEM=?first] HIGHER[FORM=stem,SEM=?second] LIKE[FORM=indecl,SEM=?like]
RANGE[SEM=<(?pure(path) & ?base(path) & ?all(?detach)(path))>] -> PURE[CASE=ins,NUM=?n,GEN=?g,SEM=?pure] DISPASSION[CASE=nom,NUM=sg,GEN=n,SEM=?detach] BASIS[CASE=ins,NUM=?n,GEN=?g,SEM=?base] FROM[FORM=ablative,SEM=?all]
PARTIAL[FORM=stem,SEM=<partial>] -> 'bhavāgra-ardha-vimukta'
HIGHER[FORM=stem,SEM=<reborn>] -> 'ūrdhva-jāta'
LIKE[FORM=indecl,SEM=<\x y z.(ComparedWith(z,x) & ComparedWith(z,y))>] -> '-vat'
BUT[FORCE=reply] -> 'tu'
ABSENCE[CASE=nom,NUM=sg,SEM=<\x.-Regains(x)>] -> 'asamanvayaḥ'
PURE[CASE=ins,NUM=sg,GEN=m,SEM=<\x.Uncontaminated(x)>] -> 'anāsraveṇa'
DISPASSION[CASE=nom,NUM=sg,GEN=n,SEM=<\x y.CanDetachFrom(x,y)>] -> 'vairāgyam'
BASIS[CASE=ins,NUM=sg,GEN=m,SEM=<\x.BasedOn(x,access)>] -> 'anāgāmyena'
FROM[FORM=ablative,SEM=<\P x.all y.(Ground(y) -> P(x,y))>] -> 'sarvataḥ'
```

```nltk-dep
'asamanvayaḥ' -> '-vat' | 'tu' | 'vairāgyam'
'-vat' -> 'bhavāgra-ardha-vimukta' | 'ūrdhva-jāta'
'vairāgyam' -> 'anāsraveṇa' | 'anāgāmyena' | 'sarvataḥ'
```

## 5. Translation

### Literal Translation

> But [there is] non-possession, as with one half freed from the summit
> of existence and one born higher. By the uncontaminated [Path] of
> *anāgamya*, dispassion [arises] from every [ground].

### Bhāṣya-informed study translation

> But the practitioner does not again possess those afflictions, just
> as in the cases of one partly freed from the summit of existence and
> one born higher. By the uncontaminated Path based on *anāgamya*,
> dispassion can be gained from every ground up to and including the summit.

## 6. Philosophical Translation

Suppose we know what a person has relinquished. Do we thereby know
what that person possesses again? The answer depends on what was lost
and what had already been abandoned.

Now suppose we know the ground on which a Path arises. How far does
its power extend? Here the first access concentration supports a Path
whose reach includes the very summit of existence.

## 7. Technical Vocabulary

**`Asamanvaya` — non-possession**

The reply concerns the very afflictions named by *taiḥ* (“those”).
Its three cases have different roles.

| Case | What is in question? | Force in the argument |
|---|---|---|
| Ārya of 6.46 | Would those higher afflictions be possessed again if no mundane attainment had arisen? | Consequence under dispute |
| One partly freed from the summit | No mundane attainment exists there. The supramundane one is relinquished in a change of faculties. | The corresponding afflictions are still absent from possession. |
| Ordinary person born above the first dhyāna | The attainment of separation from Desire Realm afflictions is relinquished. | Again those afflictions do not return to possession. |

**`Ardha` — half, here rendered “partly”**

The literal reading retains “half.” The prose brings in grades
(*prakāra*). The example requires some summit afflictions already
abandoned. It gives no count of the grades abandoned, so the study
leaves the count open.

**`Ajñāpaka` — failing to establish the point**

This is the commentary's verdict on the proposed reason in 6.46.
The first comparison breaks the inference even in the absence of a
mundane attainment. The second shows the same difficulty in an ordinary
person's rebirth. Neither example decides every possible argument for
the twofold acquisition proposed by *eke*.

**`Anāgamya / sāmantaka` — first access and access in general**

[8.22](../08-samapatti/VAK_8.22_bhasya.md) identifies *anāgamya* as
the first access concentration. The qualification *anāsrava* matters
here. The closing question widens the discussion to someone relying on
a *sāmantaka*. Must every liberation Path arise from that access
concentration? The answer is negative. [6.48](VAK_6.48.md) supplies
the distinctions.

## 8. Logical Determination

The grammar supplies two contextual referents at clause level,
`disputed` from the argument in 6.46 and `path` from the instrumental
construction. *Tu* marks the reply. *-Vat* connects
two examples to it. `Regains` concerns the particular afflictions at
issue in each case. The two example checks are independent of the
answer given for the disputed case.

The Path is represented by type. `CanDetachFrom` expresses the
availability of dispassion from each ground. The inventory of nine
grounds comes from [367|16] in the next unit. The claim leaves open
how many acts are needed. `BasedOn` gives the supporting concentration.
The last test asks what happens if we substitute that relation for
the range of dispassion.

```nltk-sem
comparison : (ComparedWith(disputed,partial) & ComparedWith(disputed,reborn))
answer : -Regains(disputed)
means : (Uncontaminated(path) & BasedOn(path,access))
range : (all y.(Ground(y) -> CanDetachFrom(path,y)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ComparedWith(disputed,partial) & ComparedWith(disputed,reborn) & -Regains(disputed) & Uncontaminated(path) & BasedOn(path,access) & (all y.(Ground(y) -> CanDetachFrom(path,y))))
# THEORY summit_example
# EXPECT summit_example T
(ChangesFaculties(partial) & -MundaneAttainment(partial) & LosesAttainment(partial) & -Regains(partial))
# THEORY rebirth_example
# EXPECT rebirth_example T
(BornAboveFirst(reborn) & LosesAttainment(reborn) & -Regains(reborn))
# THEORY inference
# EXPECT inference F
(all x.(LosesAttainment(x) -> Regains(x)))
# THEORY limit
# EXPECT limit T
(Ground(summit) & CanDetachFrom(path,summit))
# THEORY substitution
# EXPECT substitution F
(all y.(CanDetachFrom(path,y) -> BasedOn(path,y)))
```

```nltk-valuation
disputed => disputed
partial => partial
reborn => reborn
path => path
access => access
summit => summit
ComparedWith => {(disputed,partial),(disputed,reborn)}
Regains => {}
ChangesFaculties => {partial}
MundaneAttainment => {}
LosesAttainment => {partial,reborn}
BornAboveFirst => {reborn}
Uncontaminated => {path}
BasedOn => {(path,access)}
Ground => {desire,first,second,third,fourth,space,consciousness,nothingness,summit}
CanDetachFrom => {(path,desire),(path,first),(path,second),(path,third),(path,fourth),(path,space),(path,consciousness),(path,nothingness),(path,summit)}
```

## 9. Interpretive Note

In 6.46 the two judgments concerned the same person but changed
the object of possession. Here the comparison changes persons while
holding one relation fixed. In each example the person loses an
attainment of separation without regaining the afflictions concerned.
The comparison has to preserve that relation for the reply to work.

The commentary then asks a fresh question. The instrumental *bhūmyā*
and the ablatival *kutaḥ* let us hear two uses of “ground” in a single
sentence. In the Organon reading, this is a second task for the
Copular Middle. We must say **on what** the Path depends and **from
what** it frees. The mundane Path cannot free one from the summit (6.45). The
uncontaminated Path of first access can.

## 10. OWL++ Seed

```text
Class: DisputedCase
Class: PartialSummitRelease
Class: HigherRebirth
Class: AttainmentOfSeparation
  SanskritLabel: visaṃyogaprāpti
Class: FirstAccessConcentration
  SanskritLabel: anāgamya
Class: UncontaminatedPath
Class: SummitOfExistence
  SanskritLabel: bhavāgra

ObjectProperty: comparedWith
ObjectProperty: basedOn
ObjectProperty: canProduceDispassionFrom
ObjectProperty: doesNotEntail

DisputedCase comparedWith PartialSummitRelease
DisputedCase comparedWith HigherRebirth
LossOfSeparationAttainment doesNotEntail RenewedPossessionOfAffliction
UncontaminatedPathOfFirstAccess basedOn FirstAccessConcentration
UncontaminatedPathOfFirstAccess canProduceDispassionFrom SummitOfExistence

KārikāRule: The reply invokes two comparisons for non-possession.
BhāṣyaRule: The range of sarvataḥ includes the summit.
ProjectRule: Keep the basis of the Path distinct from the grounds from which it frees.
```
