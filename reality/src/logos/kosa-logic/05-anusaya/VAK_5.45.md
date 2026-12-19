# VAK_5.45 — Five Higher Fetters and Three Bonds

## 1. Sanskrit (Devanāgarī)

```sanskrit
पञ्चधैवोर्ध्वभागीयं द्वौ रागौ रूप्यरूपिजौ ।
औद्धत्यमानमोहाश्च विद्वशाद् बन्धनत्रयम् ॥ ५.४५ ॥
```

## 2. Sanskrit (IAST)

```text
pañcadhaivordhvabhāgīyaṃ dvau rāgau rūpyarūpijau |
auddhatyamānamohāś ca vidvaśād bandhanatrayam || 5.45 ||
```

VAK 5.45 completes the fetter classification with five higher-part fetters and
then begins the classification of three bonds. The Bhāṣya is indispensable
because this classificatory boundary is compressed within the kārikā.

**Textual caution.** The working witness reads `vidvaśād`, while the Bhāṣya
prose explains the bond-triad through dependence upon the three feelings. The
transmitted kārikā reading is preserved here without silent emendation; its
precise restoration requires comparison with critical and printed witnesses.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `pañcadhā eva` | indeclinable adverb with restrictive particle | precisely fivefold |
| `ūrdhva-bhāgīyam` | nominative singular neuter collective adjective | belonging to the higher part |
| `dvau rāgau` | nominative dual masculine | two attachments |
| `rūpi-arūpi-jau` | nominative dual masculine compound | arising in the form and formless domains |
| `auddhatya-māna-mohāḥ ca` | nominative plural coordinative expression | and excitation, conceit, and delusion or ignorance |
| `vid-vaśāt` | transmitted ablative form, textually suspect | exact lexical force unresolved; prose points to governance by the three feelings |
| `bandhana-trayam` | nominative singular neuter compound | triad of bonds |

The first five items are fixed by the Bhāṣya as form-attachment, formless-
attachment, excitation, conceit, and ignorance. `Bandhana-trayam` does not
refer to the immediately preceding three nouns; it begins a new classification
whose members are attachment, hostility, and delusion.

```text
# tokens: pañcadhā eva ūrdhva-bhāgīyam dvau rāgau rūpi-arūpi-jau auddhatya-māna-mohāḥ ca vid-vaśāt bandhana-trayam
```

## 4. Grammar

**Stop at *ca*.** Resolve *pañcadhaivordhva-* as *pañcadhā eva ūrdhva-*. The
dual runs through *dvau rāgau* to *-jau*. The plural compound ending in
*-mohāḥ* adds three names. Two and three complete the five.

The Bhāṣya explicitly closes the discussion of fetters here. The final
ablative *vid-vaśāt* gives the principle of a new triad. Its sense comes
from the prose on the three Feelings. Only *bandhana-trayam* names what is
being counted.

```nltk-fcfg
% start S
# tokens: pañcadhā eva ūrdhva-bhāgīyam dvau rāgau rūpi-arūpi-jau auddhatya-māna-mohāḥ ca vid-vaśāt bandhana-trayam
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> HIGHER[SEM=?s0] ATTACHMENTS[SEM=?s1] OTHERS[SEM=?s2] BONDS[SEM=?s3]
HIGHER[SEM=<Count(?higher,?five)>] -> FIVEFOLD[SEM=?five] ALSO HIGHERCLASS[CASE=nom,NUM=sg,GEN=n,SEM=?higher]
ATTACHMENTS[SEM=<(Higher(form_attachment) & Higher(formless_attachment))>] -> TWO[CASE=nom,NUM=du,GEN=m] LEXATTACHMENTS[CASE=nom,NUM=du,GEN=m] BORN[CASE=nom,NUM=du,GEN=m]
OTHERS[SEM=<(Higher(excitation) & Higher(conceit) & Higher(ignorance))>] -> TRIO[CASE=nom,NUM=pl] AND
BONDS[SEM=<DividedBy(?bonds,?feeling)>] -> FEELING[CASE=abl,NUM=sg,SEM=?feeling] BONDTRIAD[CASE=nom,NUM=sg,GEN=n,SEM=?bonds]
FIVEFOLD[SEM=<five>] -> 'pañcadhā'
ALSO -> 'eva'
HIGHERCLASS[CASE=nom,NUM=sg,GEN=n,SEM=<higher>] -> 'ūrdhva-bhāgīyam'
TWO[CASE=nom,NUM=du,GEN=m] -> 'dvau'
LEXATTACHMENTS[CASE=nom,NUM=du,GEN=m] -> 'rāgau'
BORN[CASE=nom,NUM=du,GEN=m] -> 'rūpi-arūpi-jau'
TRIO[CASE=nom,NUM=pl] -> 'auddhatya-māna-mohāḥ'
AND -> 'ca'
FEELING[CASE=abl,NUM=sg,SEM=<feeling>] -> 'vid-vaśāt'
BONDTRIAD[CASE=nom,NUM=sg,GEN=n,SEM=<bonds>] -> 'bandhana-trayam'
```

```nltk-dep
'ūrdhva-bhāgīyam' -> 'rūpi-arūpi-jau' | 'auddhatya-māna-mohāḥ' | 'bandhana-trayam' | 'pañcadhā' | 'eva'
'rūpi-arūpi-jau' -> 'dvau' | 'rāgau'
'auddhatya-māna-mohāḥ' -> 'ca'
'bandhana-trayam' -> 'vid-vaśāt'
```

## 5. Translation

### Literal Translation

> The higher [group] too is fivefold. Two attachments arise in the Form and
> Formless Realms. Excitation, conceit and delusion complete the five. The
> three bonds accord with Feeling.

### Bhāṣya-informed study translation

> The five higher fetters are attachment to the Form Realm, attachment to
> the Formless Realm, excitation, conceit and ignorance. The three bonds are
> distinguished according to Feeling.

## 6. Philosophical Translation

> Passage beyond the Desire Realm does not itself end bondage: five subtler
> fetters retain the continuum within the higher domains until they too are
> abandoned. Yet the verse then changes its question. It no longer asks what
> prevents cosmological transcendence, but how affliction binds across the
> three feelings. Attachment, hostility, and delusion correspond to
> pleasant, painful, and neutral feeling, not as identical terms but as
> afflictive modes related to them. The classifications can overlap in members,
> while their extensions and stated grounds differ: non-transcendence of the
> higher domains in the first case, relation to feeling in the second.

This reconstruction follows the Bhāṣya's discourse boundary and does not infer
taxonomy from mere proximity in the verse.

## 7. Technical Vocabulary

**`Ūrdhvabhāgīya-saṃyojana` — higher-part fetter**

One of five fetters whose non-abandonment prevents passage beyond the higher
domains. “Higher” concerns the domains to which they bind, not ethical approval
of the fetters themselves.

**The five higher fetters**

```text
rūpa-rāga       attachment to the Form Realm
ārūpya-rāga     attachment to the Formless Realm
auddhatya       restlessness or excitation
māna            conceit
avidyā           ignorance
```

The Bhāṣya's explicit enumeration controls the compressed kārikā syntax.

**`Ūrdhvadhātv-anatikrama` — failure to pass beyond the higher domains**

The common function of the five when unabandoned. It supplies the rationale
for their classification as higher-part fetters.

**`Samāptaḥ saṃyojana-prasaṅgaḥ` — the fetter discussion is complete**

A decisive discourse marker. It separates the five higher fetters from the
three bonds that follow within the same verse.

**`Bandhana` — bond**

A new functional classification comprising all attachment, all hostility, and all
delusion. It must not be restricted to excitation, conceit, and ignorance.

**`Trivedanā` — the three feelings**

Pleasant, painful, and neither-painful-nor-pleasant feeling. Their complete
threefold field supplies the ground for the threefold bond classification.

**`Trivedanāvaśārttīṇi` — under the sway of the three feelings (provisional)**

The working prose form is uncertain. Its immediate explanation relates the
three bonds to pleasant, painful, and neither-painful-nor-pleasant feeling;
it does not identify the feelings with the bonds.

**`Ālambana` and `saṃprayoga` — Support and conjunction**

Attachment lies along with pleasant feeling in both ways. The passage
then correlates hostility with painful feeling and delusion with neutral
feeling.

**`Svāsāṃtānika-ālambana` — Support belonging to one's own continuum**

The Bhāṣya records this as an alternative basis for the restriction or fixed
correspondence (`niyama`). The exact referent of that Support is not specified
in this short clause; the alternative remains distinct from the primary
three-feeling mapping.

## 8. Logical Determination

**Which three?** Cover the prose and take the last three nouns before *ca*
as the bonds. That would make conceit a bond in this list and leave out
hostility. Now read the question following the close of the fetters. It
supplies attachment, hostility and delusion.

The account pairs attachment with pleasure, hostility with pain, and
delusion with neither. In the first case the text explicitly distinguishes
taking Feeling as Support from being conjoined with it. The wider range of
conjunctions in 5.55–56 will test any claim of exclusivity.

```nltk-sem
higher : Count(higher,five)
attachments : (Higher(form_attachment) & Higher(formless_attachment))
others : (Higher(excitation) & Higher(conceit) & Higher(ignorance))
bonds : DividedBy(bonds,feeling)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(higher,five) & (Higher(form_attachment) & Higher(formless_attachment)) & (Higher(excitation) & Higher(conceit) & Higher(ignorance)) & DividedBy(bonds,feeling))

# THEORY triad
# EXPECT triad T
Bond(attachment) & Bond(hostility) & Bond(delusion)

# THEORY last_three
# EXPECT last_three F
Bond(excitation) & Bond(conceit) & Bond(delusion)

# THEORY feelings
# EXPECT feelings T
all x.(Bond(x) -> exists y.Paired(x,y))
```

```nltk-valuation
attachment => attachment
bonds => bonds
conceit => conceit
delusion => delusion
excitation => excitation
feeling => feeling
five => five
form_attachment => form_attachment
formless_attachment => formless_attachment
higher => higher
hostility => hostility
ignorance => ignorance
Count => {(higher,five)}
Higher => {form_attachment, formless_attachment, excitation, conceit, ignorance}
DividedBy => {(bonds,feeling)}
Bond => {attachment, hostility, delusion}
Paired => {(attachment,pleasure), (hostility,pain), (delusion,neutral)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya first enumerates five higher fetters and
grounds them in failure to transcend the higher domains. It then declares the
fetter discussion complete, asks a new question about bonds, and identifies
the bond-triad as attachment, hostility, and delusion.

**Textual caution.** `Vidvaśād` remains unresolved at the kārikā level. The
prose makes the intended doctrinal relation to the three feelings clear, but a
semantic control is not permission to manufacture a critical emendation. The
official study therefore keeps witness and interpretation visibly distinct.

**Three feelings, three bonds.** The correspondence differentiates modes of
bondage across the whole hedonic field:

```text
pleasant
    → attachment

painful
    → hostility

neither-painful-nor-pleasant
    → delusion
```

This is a correspondence in which attachment is explicitly said to lie along
with pleasant feeling by Support and conjunction. The terse clauses for the
other two bonds do not spell out both modes; the feelings are not themselves
identified with the afflictions.

**Transition in the chapter.** VAK 5.45 is a hinge in the fivefold sequence of
VAK 5.41:

```text
saṃyojana completed
    → bandhana defined
        → anuśaya already explained
            → upakleśa becomes the next topic
```

**Organon interpretation.** A proposed Dataset could record discourse and rationale
boundaries rather than derive membership from textual adjacency:

```text
ClassificationAssertion
    preserves SourceSpan
    preserves ClassificationPrinciple
    preserves BhāṣyaBoundary
    preserves TextualUncertainty
```

The same afflictive factor may enter multiple Views, but only under the relation
that warrants each membership. This is a project-level formalization of the
Bhāṣya's correction, not a new source doctrine.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Fetter
Class: HigherPartFetter
    SubClassOf: Fetter
Class: Bond
Class: Feeling
Class: PleasantFeeling
    SubClassOf: Feeling
Class: PainfulFeeling
    SubClassOf: Feeling
Class: NeutralFeeling
    SubClassOf: Feeling
Class: HigherDomain
Class: ClassificationAssertion
Class: TextualWitnessIssue

ObjectProperty: preventsTranscendenceOf
    Domain: HigherPartFetter
    Range: HigherDomain

ObjectProperty: hasClassificationRationale
    Domain: ClassificationAssertion

ObjectProperty: supportedByBhasyaBoundary
    Domain: ClassificationAssertion

ObjectProperty: hasTextualWitnessIssue
    Domain: ClassificationAssertion
    Range: TextualWitnessIssue

Rule: FormAttachment(?x)
    OR FormlessAttachment(?x)
    OR Restlessness(?x)
    OR Conceit(?x)
    OR Ignorance(?x)
    -> HigherPartFetter(?x)

Rule: Attachment(?x)
    -> Bond(?x)

Rule: Hostility(?x)
    -> Bond(?x)

Rule: Delusion(?x)
    -> Bond(?x)

Mapping: PleasantFeeling -> AttachmentLiesAlongBy(Support, Conjunction)
Mapping: PainfulFeeling -> HostilityCorrespondence
Mapping: NeutralFeeling -> DelusionCorrespondence

Constraint: TextualAdjacency(?x, ?classLabel)
    doesNotEntail MemberOf(?x, ?classLabel)

View: HigherFetterClassification
    Reason: NonTranscendenceOfHigherDomains

View: BondClassification
    Reason: RelationToThreeFeelings
    Preserves: Support, Conjunction, AlternativeRestriction,
               TextualUncertainty, BhāṣyaProvenance
```

The seed preserves the internal taxonomic boundary and treats the unresolved
kārikā reading as provenance-bearing uncertainty rather than silently
normalizing it.
