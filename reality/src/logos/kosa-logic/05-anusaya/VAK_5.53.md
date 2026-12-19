# VAK_5.53 — Where the Sixteen Upakleśas Occur

## 1. Sanskrit (Devanāgarī)

```sanskrit
माया शाठ्यं च कामाद्यध्यानयोर्ब्रह्मवञ्चनात् ।
स्त्यानौद्धत्यमदा धातुत्रयेऽन्ये कामधातुजाः ॥ ५.५३ ॥
```

## 2. Sanskrit (IAST)

```text
māyā śāṭhyaṃ ca kāmādya-dhyānayor brahma-vañcanāt |
styānauddhatya-madā dhātu-traye 'nye kāma-dhātujāḥ || 5.53 ||
```

VAK 5.53 completes the upakleśa analysis by distributing the sixteen factors
across realms. The Bhāṣya gives three ranges and then explicitly closes the
discussion of kleśas and upakleśas.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `māyā` | nominative singular feminine | deceit |
| `śāṭhyam` | nominative singular neuter | crookedness or duplicity |
| `ca` | conjunction | and |
| `kāma-ādya-dhyānayoḥ` | locative dual compound | in the Desire Realm and first dhyāna |
| `brahma-vañcanāt` | ablative singular neuter compound | because of the deception of Brahmā |
| `styāna-auddhatya-madāḥ` | nominative plural masculine coordinative compound | torpor, excitation, and intoxication |
| `dhātu-traye` | locative singular neuter | in the three realms |
| `anye` | nominative plural masculine | the others |
| `kāma-dhātu-jāḥ` | nominative plural masculine compound | arising or occurring in the Desire Realm |

The locative dual does not mean the Desire Realm and all meditative states. It
specifically joins `kāma` with `ādya-dhyāna`, the first dhyāna.

```text
# tokens: māyā śāṭhyam ca kāma-ādya-dhyānayoḥ brahma-vañcanāt styāna-auddhatya-madāḥ dhātu-traye anye kāma-dhātu-jāḥ
```

## 4. Grammar

**What does the dual join?** Read *kāmādya-dhyānayor* as the locative dual
*kāma-ādya-dhyānayoḥ* before *brahma-*. Supply “Realm” with desire. The
second location is the first dhyāna. The ablative *brahma-vañcanāt* supplies
evidence for extending the range that far.

Compare singular *dhātu-traye*, “in the triad of Realms.” *Anye* then
collects everything left. The final *-jāḥ* agrees with these others.

```nltk-fcfg
% start S
# tokens: māyā śāṭhyam ca kāma-ādya-dhyānayoḥ brahma-vañcanāt styāna-auddhatya-madāḥ dhātu-traye anye kāma-dhātu-jāḥ
S[SEM=<(?s0 & ?s1 & ?s2)>] -> PAIR[SEM=?s0] TRIO[SEM=?s1] OTHERS[SEM=?s2]
PAIR[SEM=<(ReachesFirst(?deceit) & ReachesFirst(?crookedness) & Example(brahma,?deceit))>] -> DECEIT[CASE=nom,NUM=sg,SEM=?deceit] CROOKEDNESS[CASE=nom,NUM=sg,SEM=?crookedness] AND LEVELS[CASE=loc,NUM=du] EVIDENCE[CASE=abl,NUM=sg]
TRIO[SEM=<(AllRealms(torpor) & AllRealms(excitation) & AllRealms(intoxication))>] -> GROUP[CASE=nom,NUM=pl] REALMS[CASE=loc,NUM=sg]
OTHERS[SEM=<DesireOnly(?others)>] -> OTHER[CASE=nom,NUM=pl,SEM=?others] BORN[CASE=nom,NUM=pl]
DECEIT[CASE=nom,NUM=sg,SEM=<deceit>] -> 'māyā'
CROOKEDNESS[CASE=nom,NUM=sg,SEM=<crookedness>] -> 'śāṭhyam'
AND -> 'ca'
LEVELS[CASE=loc,NUM=du] -> 'kāma-ādya-dhyānayoḥ'
EVIDENCE[CASE=abl,NUM=sg] -> 'brahma-vañcanāt'
GROUP[CASE=nom,NUM=pl] -> 'styāna-auddhatya-madāḥ'
REALMS[CASE=loc,NUM=sg] -> 'dhātu-traye'
OTHER[CASE=nom,NUM=pl,SEM=<others>] -> 'anye'
BORN[CASE=nom,NUM=pl] -> 'kāma-dhātu-jāḥ'
```

```nltk-dep
'kāma-ādya-dhyānayoḥ' -> 'dhātu-traye' | 'kāma-dhātu-jāḥ' | 'māyā' | 'śāṭhyam' | 'ca' | 'brahma-vañcanāt'
'dhātu-traye' -> 'styāna-auddhatya-madāḥ'
'kāma-dhātu-jāḥ' -> 'anye'
```

## 5. Translation

### Literal Translation

> Deceit and crookedness occur in the Desire Realm and the first dhyāna,
> because of the deception of Brahmā. Torpor, excitation, and intoxication
> occur in the three realms; the others arise in the Desire Realm.

### Bhāṣya-informed study translation

> Deceit and crookedness occur in the Desire Realm and the first dhyāna.
> Brahmā’s attempted deception illustrates the latter. Torpor, excitation
> and intoxication occur in all three Realms. The other eleven occur only in
> the Desire Realm.

## 6. Philosophical Translation

> Class-membership does not determine range of occurrence. Two upakleśas cross
> from the Desire Realm into the first dhyāna; three range through the entire
> three-realm field; eleven remain restricted to the Desire Realm. These
> ranges are additional determinations alongside origin, operation, ethical
> value, and mode of abandonment. The Brahmā case also grounds possibility by
> an attested doctrinal example: higher cosmological position does not by itself
> negate deceit. The stated ranges constrain where these factors can occur;
> they do not by themselves explain abandonment.

The Bhāṣya states the distribution but does not here supply a general causal
theory explaining why each of the three universal factors can occur throughout
all realms.

## 7. Technical Vocabulary

**`Kutastya` — belonging where or to which realm**

The Bhāṣya's question that opens the range analysis: how many of these factors
are to be understood as belonging to which locations?

**`Māyā` — deceit**

Occurs in the Desire Realm and first dhyāna. Its first-dhyāna occurrence is
supported by Mahābrahmā's attempted deception of Aśvajit.

**`Śāṭhya` — crookedness or duplicity**

Shares the same two-realm range. The Bhāṣya notes that it is stated again
because it has become relevant to the present topic (`prasaṅgāgata`).

**`Brahma-vañcana` — deception of Brahmā**

The kārikā's compressed reference to the Brahmā-world example. The Bhāṣya's
subject is Mahābrahmā as the one undertaking deception, not Brahmā as its
victim.

**`Vitathātma-saṃdarśanatā` — false self-presentation**

Presenting oneself as other than one actually is. This characterizes
Mahābrahmā's attempted deception in the cited narrative.

**`Styāna` — torpor**

One of three factors explicitly declared `traidhātuka`, capable of occurrence
in all three realms.

**`Auddhatya` — excitation or restlessness**

The second factor with three-realm range. The Bhāṣya asserts the range here
without a further local explanation of its compatibility with higher
meditative states.

**`Mada` — intoxication**

The third factor occurring across all three realms.

**`Traidhātuka` — belonging to all three realms**

Range over `kāmadhātu`, `rūpadhātu`, and `ārūpyadhātu`. It does not mean that
the factor has the same ethical value in each realm; VAK 5.52 determines that
axis separately.

**`Kāmāvacara` / `kāmadhātuja` — Desire Realm occurrence**

The restricted range of the remaining eleven upakleśas.

**Exact range arithmetic**

```text
16 total upakleśas
− 5 with range beyond Desire Realm
= 11 Desire Realm-only upakleśas
```

The five removed are deceit, crookedness, torpor, excitation, and intoxication.

## 8. Logical Determination

**What does Brahmā establish?** His attempted deception supplies a case
outside the Desire Realm. An example in the first dhyāna cannot establish
occurrence in every higher attainment.

Count by widest range. Two reach the first dhyāna. Three occur in all three
Realms. Removing these five from the sixteen leaves eleven restricted to the
Desire Realm. A count of all who occur in the Desire Realm would include the
five again.

```nltk-sem
pair : (ReachesFirst(deceit) & ReachesFirst(crookedness) & Example(brahma,deceit))
trio : (AllRealms(torpor) & AllRealms(excitation) & AllRealms(intoxication))
others : DesireOnly(others)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((ReachesFirst(deceit) & ReachesFirst(crookedness) & Example(brahma,deceit)) & (AllRealms(torpor) & AllRealms(excitation) & AllRealms(intoxication)) & DesireOnly(others))

# THEORY limited
# EXPECT limited T
DesireOnly(sleepiness) & InDesire(deceit)

# THEORY leap
# EXPECT leap F
all x.(ReachesFirst(x) -> AllRealms(x))
```

```nltk-valuation
brahma => brahma
crookedness => crookedness
deceit => deceit
excitation => excitation
intoxication => intoxication
others => others
sleepiness => sleepiness
torpor => torpor
ReachesFirst => {deceit, crookedness}
Example => {(brahma,deceit)}
AllRealms => {torpor, excitation, intoxication}
DesireOnly => {others, sleepiness}
InDesire => {deceit, sleepiness}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya explicitly asks for the location of the
upakleśas, assigns three ranges, performs the arithmetic, and then marks the
analysis of kleśas and upakleśas as complete.

**The Brahmā example.** `Brahma-vañcanāt` is potentially misleading if rendered
only as “because Brahmā is deceived.” The prose says Mahābrahmā attempted to
deceive Aśvajit through false self-presentation. The episode demonstrates the
possibility of deceit in the first-dhyāna Brahmā world.

**No inferred universal mechanism.** The source states that torpor, excitation,
and intoxication occur in all three realms but does not here explain each
range through “reflexivity,” “appropriation of attainment,” or another general
theory. Such hypotheses must not displace the stated classification.

**The completed multidimensional field.** VAK 5.46–5.53 has determined the
upakleśas by several independent relations:

```text
class
origin
operation
mode of abandonment
ethical value
realm-range
```

**Organon interpretation.** Realm range belongs in its own provenance-bearing
assertion:

```text
RangeAssertion
    hasFactor
    includesRealm
    hasScopeQualification
    supportedBy TextualSource
```

A proposed system would check range before assigning a factor to a realm.
This is an architectural reconstruction of the
Bhāṣya's matrix, not a new cosmological doctrine.

## 10. OWL++ Seed

```text
Class: Upaklesa
Class: Realm
Class: DesireRealm
    SubClassOf: Realm
Class: FormRealm
    SubClassOf: Realm
Class: FormlessRealm
    SubClassOf: Realm
Class: FirstDhyana
    SubClassOf: FormRealm
Class: RealmRange
Class: RangeAssertion
Class: DoctrinalExample

ObjectProperty: rangeOf
    Domain: RangeAssertion
    Range: Upaklesa

ObjectProperty: includesRealm
    Domain: RangeAssertion
    Range: Realm

ObjectProperty: includesDhyana
    Domain: RangeAssertion
    Range: FirstDhyana

ObjectProperty: supportedByExample
    Domain: RangeAssertion
    Range: DoctrinalExample

DataProperty: hasMemberCount
    Range: Integer

Fact: Range(Maya, {DesireRealm, FirstDhyana})
Fact: Range(Crookedness, {DesireRealm, FirstDhyana})
Fact: Range(Torpor, {DesireRealm, FormRealm, FormlessRealm})
Fact: Range(Excitation, {DesireRealm, FormRealm, FormlessRealm})
Fact: Range(Intoxication, {DesireRealm, FormRealm, FormlessRealm})
Fact: hasMemberCount(DesireRealmOnlyUpaklesas, 11)

Rule: RangeAssertion(?r)
    AND rangeOf(?r, ?factor)
    AND includesRealm(?r, ?realm)
    -> MayOccurIn(?factor, ?realm)

Constraint: Upaklesa(?x)
    doesNotEntail OneGlobalRealmRange(?x)

Constraint: RealmTransition(?transition)
    doesNotEntail RemovesAllUpaklesas(?transition)

View: UpaklesaRealmMatrix
    Preserves: FactorIdentity, RealmRange, DhyānaRestriction,
               DoctrinalExample, ArithmeticComplement, SourceProvenance
```

The seed treats realm-range as an independent relation and preserves the
concrete example through which first-dhyāna deceit is established.
