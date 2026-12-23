# VAK_6.46 — Two Attainments of Separation and a Failed Reason

## 1. Sanskrit (Devanāgarī)

```sanskrit
लौकिकेनार्यवैराग्ये विसंयोगाप्तयो द्विधा ।
लोकोत्तरेण चेत्येके त्यक्ते क्लेशासमन्वयात् ॥ ६.४६ ॥
```

## 2. Sanskrit (IAST)

```text
laukikenārya-vairāgye visaṃyogāptayo dvidhā |
lokottareṇa cety eke tyakte kleśāsamanvayāt || 6.46 ||
```

What does *dvidhā* count? In [6.45](VAK_6.45.md) there were two ways
to gain dispassion from a lower ground. Here the first line fixes **one**
way, *laukikena*, and distinguishes **two kinds of attainment**.

For *tyakte* see `Vasubandhu/Sources/vakobhau.txt`, lines 1096–1097,
[Pradhan, p. 366, VI.46](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=193)
and [Gokhale, p. 94, VI.47](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The [running transcription](VAK_6.46_bhasya.md#2-continuous-sanskrit)
has *tyavate* at [366|22]. Its own prose has *tyakte ca tasmin* at [367|04].

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **laukikena** | masculine instrumental singular, with *mārgeṇa* understood | by a mundane Path |
| **ārya-vairāgye** | neuter locative singular | on an Ārya's gaining dispassion |
| **visaṃyoga-āptayaḥ** | feminine nominative plural of *visaṃyogāpti* | attainments of separation |
| **dvidhā** | adverb | in two kinds |
| **lokottareṇa** | masculine instrumental singular | by a supramundane Path |
| **ca** | additive particle | also |
| **iti** | quotative particle | closes the reported extension |
| **eke** | masculine nominative plural of *eka* | some [say] |
| **tyakte** | past passive participle of √*tyaj*, locative singular masculine or neuter here | when [it] has been relinquished |
| **kleśa-asamanvayāt** | masculine ablative singular, causal | because of non-possession of the afflictions |

```text
# tokens: laukikena ārya-vairāgye visaṃyoga-āptayaḥ dvidhā lokottareṇa ca iti eke tyakte kleśa-asamanvayāt
```

## 4. Grammar

*Laukikena + ārya-* gives *laukikenārya-*. The Bhāṣya supplies
*mārgeṇa* and expands the circumstance expressed by the locative as
someone **gaining** dispassion (*vairāgyaṃ gacchataḥ*). The subject of
the main predication is feminine plural. The prose replaces *āptayaḥ*
with *prāptayaḥ* and supplies *utpadyante*, “arise.” Its *laukikyaḥ*
and *lokottarāḥ* agree with those attainments. *Dvidhā* classifies
them by kind. There is no dual ending here.

*Ca + iti + eke* gives *cety eke*. Only the instrumental changes in
the reported clause. *Ca* adds the second means, *iti* closes the words
reported, and *eke* supplies the speakers. The commentary then asks
*kiṃ kāraṇam* before quoting the final pāda. The causal ablative gives
the speakers' reason even though it stands outside the quotation.

*Tyakte* forms a locative absolute with an understood noun. The prose
resumes it with *tasmin*. We supply *visaṃyoge* from the preceding
*visaṃyogena*. *Mārge* would also fit the form. A feminine *prāptau*
would take *tyaktāyām*, precisely the form used in the reply at
[367|07–09]. In *kleśa + asamanvayāt* the final *a* of *kleśa*
and initial *a* of *asamanvaya* coalesce to *ā*. The privative *a-* survives in the sense.

```nltk-fcfg
% start S
# tokens: laukikena ārya-vairāgye visaṃyoga-āptayaḥ dvidhā lokottareṇa ca iti eke tyakte kleśa-asamanvayāt
S[SEM=<(?both(text)(?who)(?first) & ?both(?speaker)(?who)(?second) & ?reason(?speaker))>] -> SETTING[WHO=?who,MEANS=?first] RESULT[SEM=?both] REPORT[SPEAKER=?speaker,MEANS=?second] REASON[SEM=?reason]
SETTING[WHO=?who,MEANS=?first] -> PATH[CASE=ins,GEN=m,NUM=sg,KIND=mundane,SEM=?first] DISPASSION[CASE=loc,GEN=n,NUM=sg,SEM=?who]
RESULT[SEM=<?two(?attain)>] -> ATTAIN[CASE=nom,GEN=f,NUM=pl,SEM=?attain] TWOFOLD[SEM=?two]
REPORT[SPEAKER=?speaker,MEANS=?second] -> PATH[CASE=ins,GEN=m,NUM=sg,KIND=supramundane,SEM=?second] ALSO QUOTE SOME[CASE=nom,GEN=m,NUM=pl,SEM=?speaker]
REASON[SEM=<?because(?loss)>] -> LOST[CASE=loc,NUM=sg,SEM=?loss] CAUSE[CASE=abl,NUM=sg,SEM=?because]
PATH[CASE=ins,GEN=m,NUM=sg,KIND=mundane,SEM=<mundane>] -> 'laukikena'
DISPASSION[CASE=loc,GEN=n,NUM=sg,SEM=<arya>] -> 'ārya-vairāgye'
ATTAIN[CASE=nom,GEN=f,NUM=pl,SEM=<\s x y z.Teaches(s,x,y,z)>] -> 'visaṃyoga-āptayaḥ'
TWOFOLD[SEM=<\P s x y.(P(s,x,y,mundane) & P(s,x,y,supramundane))>] -> 'dvidhā'
PATH[CASE=ins,GEN=m,NUM=sg,KIND=supramundane,SEM=<supramundane>] -> 'lokottareṇa'
ALSO -> 'ca'
QUOTE -> 'iti'
SOME[CASE=nom,GEN=m,NUM=pl,SEM=<others>] -> 'eke'
LOST[CASE=loc,NUM=sg,SEM=<relinquishment>] -> 'tyakte'
CAUSE[CASE=abl,NUM=sg,SEM=<\x s.Cites(s,x,nonpossession)>] -> 'kleśa-asamanvayāt'
```

```nltk-dep
'visaṃyoga-āptayaḥ' -> 'ārya-vairāgye' | 'dvidhā' | 'eke'
'ārya-vairāgye' -> 'laukikena'
'eke' -> 'iti' | 'kleśa-asamanvayāt'
'iti' -> 'lokottareṇa'
'lokottareṇa' -> 'ca'
'kleśa-asamanvayāt' -> 'tyakte'
```

## 5. Translation

### Literal Translation

> On an Ārya's dispassion by the mundane [Path], the attainments of
> separation are twofold. “Also by the supramundane,” [say] some,
> because of non-possession of the afflictions when [it] is relinquished.

### Bhāṣya-informed study translation

> When an Ārya gains dispassion by a mundane Path, two kinds of
> attainment of separation arise, mundane and supramundane. “By a
> supramundane Path as well,” say some. Their reason is that even when
> [that separation] is relinquished, the afflictions are not possessed again.

## 6. Philosophical Translation

What does the practitioner cease to possess? In the first judgment the
object is separation from an affliction. In the second it is the
affliction itself. To pass from “no longer possesses the separation” to
“once again possesses the affliction” requires a further premise. The
reply tests that premise against the history of two practitioners.

## 7. Technical Vocabulary

**`Visaṃyogāpti / visaṃyogaprāpti` — attainment of separation**

The verse uses *āpti*, the commentary *prāpti*. The distinction of
mundane and supramundane belongs to the acquisitions. The same
affliction need only be abandoned once in the case under discussion.

| Path by which the Ārya gains dispassion | Kinds of attainment of separation | Who says so? |
|---|---|---|
| Mundane | Mundane and supramundane | Opening assertion |
| Supramundane | Mundane and supramundane | *Eke*, glossed by *apare* |

**`Indriyasaṃcāra` — change of faculties**

The speakers consider an Ārya who has gained dispassion from the
Essence of nothingness (*ākiñcanyāyatana*) by the Noble Path and then
changes faculties in reliance on a dhyāna. The entire former Path is
relinquished and only the Path of the fruit acquired. Suppose no
mundane attainment of separation had arisen. What would preserve
separation from the afflictions of the higher grounds?

**`Asamanvaya / samanvāgama` — non-possession and possession**

The speakers start from continued non-possession of the afflictions.
Their argument supposes that without a mundane attainment to fall back
on, the practitioner **would** possess them again. The repeated *syāt*
marks the consequence they seek to avoid.

**`Ajñāpaka` — insufficient to establish the claim**

The reply begins in [6.47ab](VAK_6.47.md). Someone partly freed from
the summit lacks a mundane attainment and relinquishes the supramundane
one during a change of faculties. The abandoned afflictions do not
return to the person's possession. The second example changes both
the person and the occasion. An ordinary person born above the first
dhyāna loses the attainment of separation from Desire Realm afflictions
without possessing those afflictions again.

## 8. Logical Determination

`Teaches(s,x,y,z)` records that speaker *s* assigns an attainment of
kind *z* to dispassion gained by *x* through Path *y*. The grammar
applies the same predicate twice, changing speaker and Path together.
`Cites` records the reason offered. None of these predicates decides
the truth of the reported extension.

In the reply, `Loses(x,y)` concerns the attainment of separation and
`Regains(x,z)` the afflictions. `From(y,z)` links each attainment
to the afflictions from which the person gained separation. The summit
case tests the defender's specific conditional. Both cases test the
broader inference from loss alone. The ordinary person is outside
the scope of the rule about an Ārya. Only the first example specifies
the kind of attainment lost. The second test leaves its kind unrestricted.

```nltk-sem
opening : (Teaches(text,arya,mundane,mundane) & Teaches(text,arya,mundane,supramundane))
extension : (Teaches(others,arya,supramundane,mundane) & Teaches(others,arya,supramundane,supramundane))
reason : Cites(others,relinquishment,nonpossession)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Teaches(text,arya,mundane,mundane) & Teaches(text,arya,mundane,supramundane) & Teaches(others,arya,supramundane,mundane) & Teaches(others,arya,supramundane,supramundane) & Cites(others,relinquishment,nonpossession))
# THEORY attribution
# EXPECT attribution T
(-Teaches(text,arya,supramundane,mundane) & -Cites(text,relinquishment,nonpossession))
# THEORY proposed
# EXPECT proposed F
(all x y z.((ChangesFaculties(x) & -HasMundane(x,z) & Loses(x,y) & Supramundane(y) & From(y,z)) -> Regains(x,z)))
# THEORY loss_alone
# EXPECT loss_alone F
(all x y z.((Loses(x,y) & From(y,z)) -> Regains(x,z)))
# THEORY summit
# EXPECT summit T
(ChangesFaculties(summit) & -HasMundane(summit,upper) & Loses(summit,first) & Supramundane(first) & From(first,upper) & -Regains(summit,upper))
# THEORY rebirth
# EXPECT rebirth T
(Ordinary(reborn) & BornAboveFirst(reborn) & Loses(reborn,second) & From(second,desire) & -Regains(reborn,desire))
```

```nltk-valuation
text => text
others => others
arya => arya
mundane => mundane
supramundane => supramundane
relinquishment => relinquishment
nonpossession => nonpossession
summit => summit
reborn => reborn
first => first
second => second
upper => upper
desire => desire
Teaches => {(text,arya,mundane,mundane),(text,arya,mundane,supramundane),(others,arya,supramundane,mundane),(others,arya,supramundane,supramundane)}
Cites => {(others,relinquishment,nonpossession)}
ChangesFaculties => {summit}
HasMundane => {}
Loses => {(summit,first),(reborn,second)}
Supramundane => {first}
From => {(first,upper),(second,desire)}
Ordinary => {reborn}
BornAboveFirst => {reborn}
Regains => {}
```

## 9. Interpretive Note

For Organon the crucial change in the copula is audible in the prose.
First *visaṃyogena asamanvāgataḥ*, “not possessed of separation.”
Then *taiḥ kleśaiḥ samanvāgataḥ*, “possessed of those afflictions.”
Both predicates concern the same person. Changing the object while
reversing the polarity makes the second judgment look like a simple
restatement of the first. The counterexamples show exactly what that
move costs. We have to know what the course of the Path has accomplished
before we can judge what the person now possesses.

## 10. OWL++ Seed

```text
Class: AttainmentOfSeparation
  SanskritLabel: visaṃyogaprāpti
Class: MundaneAttainmentOfSeparation
Class: SupramundaneAttainmentOfSeparation
Class: FacultyTransformation
  SanskritLabel: indriyasaṃcāra
Class: ReportedExtension
Class: ProposedReason
Class: NonProbativeReason
  SanskritLabel: ajñāpaka

ObjectProperty: attributedTo
ObjectProperty: supportedByProposal
ObjectProperty: testedBy
ObjectProperty: qualifiesAs
ObjectProperty: doesNotEntail

ReportedExtension attributedTo Eke
ReportedExtension supportedByProposal ProposedReason
ProposedReason testedBy PartialSummitRelease
ProposedReason testedBy HigherRebirth
ProposedReason qualifiesAs NonProbativeReason
LossOfSeparationAttainment doesNotEntail RenewedPossessionOfAffliction

KārikāRule: For an Ārya the mundane Path yields two kinds of attainment of separation.
ReportedRule: Some extend the same two kinds to the supramundane Path.
BhāṣyaRule: Continued non-possession after relinquishment does not establish that extension.
ProjectRule: A judgment of possession must preserve the distinction between the two objects.
```
