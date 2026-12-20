# VAK_6.23 — Closed Futures and Lineage Limits

## 1. Sanskrit (Devanāgarī)

```sanskrit
मूर्धलाभी न मूलच्छित् क्षान्तिलाभ्यनपायगः ।
शिष्यगोत्रान्निवर्त्य द्वे बुद्धः स्यात् त्रीण्यपीतरः ॥ ६.२३ ॥
```

## 2. Sanskrit (IAST)

```text
mūrdhalābhī na mūlacchit kṣāntilābhy anapāyagaḥ |
śiṣyagotrān nivartya dve buddhaḥ syāt trīṇy apītaraḥ || 6.23 ||
```

[6.22](VAK_6.22.md) asked what remains true after a loss.
Here the first line distinguishes the futures excluded by two
attainments. The second asks which changes of lineage remain possible.

The study resolves *śiṣyagotrā nnivartya* in `vakobhau.txt`,
lines 1050–1051, as *śiṣyagotrān nivartya*. Compare
[Pradhan, p. 348, VI.23 and nn. 6–7](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=184)
with [Gokhale, p. 93, VI.24](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12),
who reads *śiṣyagotrād vivartya*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *mūrdha-lābhī* | masculine nominative singular in *-in* | one who has attained the Summits |
| *na* | negative particle | negates severance |
| *mūla-cchit* | masculine nominative singular, root noun from √*chid* | one who severs roots |
| *kṣānti-lābhī* | masculine nominative singular in *-in* | one who has attained Acceptance |
| *an-apāya-gaḥ* | masculine nominative singular, negative compound | one who does not go to a painful destiny |
| *śiṣya-gotrāt* | neuter ablative singular | from the disciple lineage |
| *nivartya* | causative absolutive of *ni* + √*vṛt* | having redirected |
| *dve* | neuter accusative dual | two preparatory roots |
| *buddhaḥ* | masculine nominative singular | a Buddha |
| *syāt* | third singular active optative of √*as* | one could become |
| *trīṇi* | neuter accusative plural | three preparatory roots |
| *api* | additive particle | even |
| *itaraḥ* | masculine nominative singular | the other, a Pratyekabuddha |

```text
# tokens: mūrdha-lābhī na mūla-cchit kṣānti-lābhī an-apāya-gaḥ śiṣya-gotrāt nivartya dve buddhaḥ syāt trīṇi api itaraḥ
```

## 4. Grammar

**The two attainments.** Resolve *kṣāntilābhy anapāyagaḥ*
as *kṣāntilābhī anapāyagaḥ*. The final *ī* becomes *y*
before a vowel. In the first judgment the negative is a
separate *na*. In the second it belongs to *an-apāya-gaḥ*.
The commentary expands each predicate into a finite verb
and supplies a different concession for each.

**An ablative followed by two objects.** Final *t* in
*śiṣyagotrāt* assimilates to the following *n*. The gloss
*śrāvakagotrāt* confirms the singular ablative. The neuter
dual *dve* and plural *trīṇi* count what is redirected.
The ablative gives the lineage from which the roots arose.

**Recover the second optative.** *Trīṇi + api + itaraḥ*
gives *trīṇy apītaraḥ*. The commentary explicitly carries
the absolutive and *syāt* forward. The grammar applies one
possibility relation twice, changing the count and the goal.
*Syāt* leaves the outcome open.

```nltk-fcfg
% start S
# tokens: mūrdha-lābhī na mūla-cchit kṣānti-lābhī an-apāya-gaḥ śiṣya-gotrāt nivartya dve buddhaḥ syāt trīṇi api itaraḥ
S[SEM=<(?neg(?cut(?s)) & ?safe(?k) & ?may(?turn(?from,?two,?b)) & ?may(?turn(?from,?three,?p)))>] -> SUMMIT[CASE=nom,NUM=?n,SEM=?s] NEG[SEM=?neg] CUT[CASE=nom,NUM=?n,SEM=?cut] ACCEPT[CASE=nom,NUM=?m,SEM=?k] SAFE[CASE=nom,NUM=?m,SEM=?safe] FROM[CASE=abl,NUM=sg,SEM=?from] TURN[FORM=abs,SEM=?turn] TWO[CASE=acc,GEN=n,NUM=du,SEM=?two] BUDDHA[CASE=nom,NUM=?v,SEM=?b] MAY[MOOD=opt,NUM=?v,SEM=?may] THREE[CASE=acc,GEN=n,NUM=pl,SEM=?three] EVEN OTHER[CASE=nom,NUM=?v,SEM=?p]
SUMMIT[CASE=nom,NUM=sg,SEM=<summitattainer>] -> 'mūrdha-lābhī'
NEG[SEM=<\P.-P>] -> 'na'
CUT[CASE=nom,NUM=sg,SEM=<\x.CanSever(x,wholesome)>] -> 'mūla-cchit'
ACCEPT[CASE=nom,NUM=sg,SEM=<acceptanceattainer>] -> 'kṣānti-lābhī'
SAFE[CASE=nom,NUM=sg,SEM=<\x.-CanEnter(x,painful)>] -> 'an-apāya-gaḥ'
FROM[CASE=abl,NUM=sg,SEM=<disciple>] -> 'śiṣya-gotrāt'
TURN[FORM=abs,SEM=<\x y z P.P(x,y,z)>] -> 'nivartya'
TWO[CASE=acc,GEN=n,NUM=du,SEM=<two>] -> 'dve'
BUDDHA[CASE=nom,NUM=sg,SEM=<buddha>] -> 'buddhaḥ'
MAY[MOOD=opt,NUM=sg,SEM=<\P.P(\x y z.Route(x,y,z))>] -> 'syāt'
THREE[CASE=acc,GEN=n,NUM=pl,SEM=<three>] -> 'trīṇi'
EVEN -> 'api'
OTHER[CASE=nom,NUM=sg,SEM=<pratyeka>] -> 'itaraḥ'
```

```nltk-dep
'syāt' -> 'mūrdha-lābhī' | 'kṣānti-lābhī' | 'nivartya' | 'buddhaḥ' | 'itaraḥ'
'mūrdha-lābhī' -> 'mūla-cchit'
'mūla-cchit' -> 'na'
'kṣānti-lābhī' -> 'an-apāya-gaḥ'
'nivartya' -> 'śiṣya-gotrāt' | 'dve'
'itaraḥ' -> 'trīṇi'
'trīṇi' -> 'api'
```

## 5. Translation

### Literal Translation

> One who has attained the Summits does not sever the roots.
> One who has attained Acceptance does not go to a painful destiny.
> Having redirected two from the disciple lineage, one could become
> a Buddha. [Having redirected] even three, the other.

### Bhāṣya-informed study translation

> Even after regression from the Summits one cannot sever the
> wholesome roots. Even after relinquishing Acceptance one cannot
> return to a painful destiny. Redirecting Heat and the Summits
> from the disciple lineage, one may become a Buddha. Redirecting
> even the first three, one may become a Pratyekabuddha.

## 6. Philosophical Translation

> What I have attained changes which futures remain possible.
> To know what I can still become, one must ask both how far
> I have come and in which direction I can still turn.

This Organon reading follows two different questions in the
text. What can no longer arise? What can still be redirected?

## 7. Technical Vocabulary

**Anutpattidharmatā — the condition of no longer being liable
to arise.** The gloss uses *pratilabhate*, “one acquires.”
The acquisition here concerns the impossibility of specific
future occurrences. The [list in the commentary](VAK_6.23_bhasya.md#3-continuous-translation)
specifies the extent of this claim.

**Gotra — lineage.** Here the governing distinction concerns
the paths of the disciple, the Pratyekabuddha and the Buddha.
The commentary uses *śrāvaka* for the verse's *śiṣya*.
The qualification about types of Pratyekabuddha follows in
[6.24](VAK_6.24_bhasya.md).

## 8. Logical Determination

**Two different limits.** The practitioner who has attained
the Summits can still commit an act with immediate retribution.
The protection concerns severing wholesome roots. At weak
Acceptance painful destinies are excluded. Strong Acceptance
adds the other five classes of exclusion.

*Route* means a possible transition from a specified lineage
after the specified number of preparations. The model tests
the two destinations separately at the third root. The
reported explanation about service to others and the reply
about lineage are kept under separate attributions.

```nltk-sem
summits : -CanSever(summitattainer,wholesome)
acceptance : -CanEnter(acceptanceattainer,painful)
routes : (Route(disciple,two,buddha) & Route(disciple,three,pratyeka))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-CanSever(summitattainer,wholesome) & -CanEnter(acceptanceattainer,painful) & Route(disciple,two,buddha) & Route(disciple,three,pratyeka))
# THEORY after_regression
# EXPECT after_regression T
(Regressed(summitattainer) & CanEnter(summitattainer,painful) & CanCommit(summitattainer,immediate))
# THEORY after_relinquishment
# EXPECT after_relinquishment T
(Relinquished(acceptanceattainer) & -CanEnter(acceptanceattainer,painful))
# THEORY weak
# EXPECT weak T
(FirstExcluded(weak,destinies) & all x.(FirstExcluded(weak,x) -> (x = destinies)))
# THEORY strong
# EXPECT strong T
all x.(FirstExcluded(strong,x) <-> ((x = births) | (x = rebirths) | (x = bases) | (x = laterlives) | (x = afflictions)))
# THEORY third_root
# EXPECT third_root F
(Route(disciple,three,buddha) & Route(disciple,three,pratyeka))
# THEORY reasons
# EXPECT reasons T
(ReportedReason(buddha,closed) & ReplyReason(buddha,irreversible))
```

```nltk-valuation
summitattainer => summitattainer
wholesome => wholesome
acceptanceattainer => acceptanceattainer
painful => painful
disciple => disciple
two => two
three => three
buddha => buddha
pratyeka => pratyeka
immediate => immediate
weak => weak
strong => strong
destinies => destinies
births => births
rebirths => rebirths
bases => bases
laterlives => laterlives
afflictions => afflictions
closed => closed
irreversible => irreversible
CanSever => {}
CanEnter => {(summitattainer,painful)}
CanCommit => {(summitattainer,immediate)}
Regressed => {summitattainer}
Relinquished => {acceptanceattainer}
FirstExcluded => {(weak,destinies),(strong,births),(strong,rebirths),(strong,bases),(strong,laterlives),(strong,afflictions)}
Route => {(disciple,two,buddha),(disciple,three,pratyeka)}
ReportedReason => {(buddha,closed)}
ReplyReason => {(buddha,irreversible)}
```

## 9. Interpretive Note

In [6.22](VAK_6.22.md) non-possession could follow either
regression or relinquishment. The commentary now uses the
appropriate term for each root. Acceptance can be relinquished
even though regression from it was excluded. The distinction
lets us read *vihīnāyām api* without contradicting 6.22.

## 10. OWL++ Seed

```text
Class: SummitAttainment
Class: AcceptanceAttainment
Class: SeveranceOfWholesomeRoots
Class: PainfulDestiny
Class: NonArisingCondition
  SanskritLabel: anutpattidharmatā

Class: SpiritualLineage
Class: ŚrāvakaLineage
  SubClassOf: SpiritualLineage
Class: PratyekabuddhaLineage
  SubClassOf: SpiritualLineage
Class: BuddhaLineage
  SubClassOf: SpiritualLineage

ObjectProperty: permanentlyExcludes
ObjectProperty: belongsToLineage
ObjectProperty: mayRedirectToward
ObjectProperty: becomesNonReversibleAt
ObjectProperty: remainsEffectiveAfterLoss

SummitAttainment Facts:
  permanentlyExcludes SeveranceOfWholesomeRoots
  remainsEffectiveAfterLoss true

AcceptanceAttainment Facts:
  permanentlyExcludes PainfulDestiny
  remainsEffectiveAfterLoss true

ŚrāvakaAfterTwoPreparations mayRedirectToward BuddhaLineage
ŚrāvakaAfterThreePreparations mayRedirectToward PratyekabuddhaLineage

Constraint: Summit attainment does not exclude every grave action or painful destiny.
Constraint: Weak Acceptance excludes painful destinies; strong Acceptance excludes the further specified states.
Constraint: Lineage redirection is stage-dependent and becomes progressively restricted.
BhāṣyaRule: The impossibility of later Buddha-lineage redirection is grounded in lineage non-reversibility.
```
