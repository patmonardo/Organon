# VAK 4.117 — Recipient-Field Distinctions

## 1. Sanskrit (Devanāgarī)

```sanskrit
गतिदुःखोपकारित्वगुणैः क्षेत्रं विशिष्यते ।
अग्रं मुक्तस्य मुक्ताय बोधिसत्त्वस्य चाष्टमम् ॥ ४.११७ ॥
```

## 2. Sanskrit (IAST)

```iast
gatiduḥkhopakāritvaguṇaiḥ kṣetraṃ viśiṣyate /
agraṃ muktasya muktāya bodhisattvasya cāṣṭamam // 4.117 //
```

The second half is compressed. Its referents and divisions are supplied
through the Bhāṣya and should not be read as one undifferentiated ranking.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `gati-duḥkha-upakāritva-guṇaiḥ` | instrumental plural compound | by destiny, suffering, beneficence, and qualities |
| `kṣetram` | nominative singular neuter | recipient field |
| `viśiṣyate` | third-person singular present passive of `vi-√śiṣ` | is distinguished |
| `agram` | nominative singular neuter | foremost |
| `muktasya` | genitive singular masculine | of one who is free |
| `muktāya` | dative singular masculine | to one who is free |
| `bodhisattvasya` | genitive singular masculine | concerning a Bodhisattva; the Bhāṣya supplies “gift to a Bodhisattva” |
| `ca` | indeclinable conjunction | and; also |
| `aṣṭamam` | nominative singular neuter ordinal | the eighth; the Bhāṣya supplies “gift” |

The compound's four grounds are elaborated as the recipient's destination,
present suffering, prior benefit to the giver, and qualities. The Bhāṣya
then separates three foremost-gift claims: one concerning gifts between
those free from passion, one concerning a gift to a Bodhisattva, and one
within another eightfold classification.

```text
# tokens: gati-duḥkha-upakāritva-guṇaiḥ kṣetram viśiṣyate agram muktasya muktāya bodhisattvasya ca aṣṭamam
```

## 4. Grammar

The instrumental plural names four grounds for distinguishing the field. In
*muktasya muktāya* the genitive identifies the giver and the dative the recipient.
Supply “gift” with the ordinal at the end.

```nltk-fcfg
% start S
# tokens: gati-duḥkha-upakāritva-guṇaiḥ kṣetram viśiṣyate agram muktasya muktāya bodhisattvasya ca aṣṭamam
S[SEM=<(?field & ?rank)>] -> FIELD[SEM=?field] RANK[SEM=?rank]
FIELD[SEM=<(By(?field,?destiny) & By(?field,?suffering) & By(?field,?beneficence) & By(?field,?qualities))>] -> GROUNDS[CASE=ins, NUM=pl, SEM=?destiny, SECOND=?suffering, THIRD=?beneficence, FOURTH=?qualities] FIELDTERM[CASE=nom, NUM=sg, SEM=?field] DISTINGUISHED[FORM=passive]
GROUNDS[CASE=ins, NUM=pl, SEM=<destiny>, SECOND=<suffering>, THIRD=<beneficence>, FOURTH=<qualities>] -> 'gati-duḥkha-upakāritva-guṇaiḥ'
FIELDTERM[CASE=nom, NUM=sg, SEM=<field>] -> 'kṣetram'
DISTINGUISHED[FORM=passive] -> 'viśiṣyate'
RANK[SEM=<(ForemostPair(?free_giver,?free_recipient) & ForemostRecipient(?bodhisattva) & ForemostAmongEight(?eighth))>] -> FOREMOST[CASE=nom, NUM=sg] DONOR[CASE=gen, NUM=sg, SEM=?free_giver] RECIPIENT[CASE=dat, NUM=sg, SEM=?free_recipient] OTHER[CASE=gen, NUM=sg, SEM=?bodhisattva] ALSO[FORM=particle] ORDINAL[CASE=nom, NUM=sg, SEM=?eighth]
FOREMOST[CASE=nom, NUM=sg] -> 'agram'
DONOR[CASE=gen, NUM=sg, SEM=<free_giver>] -> 'muktasya'
RECIPIENT[CASE=dat, NUM=sg, SEM=<free_recipient>] -> 'muktāya'
OTHER[CASE=gen, NUM=sg, SEM=<bodhisattva>] -> 'bodhisattvasya'
ALSO[FORM=particle] -> 'ca'
ORDINAL[CASE=nom, NUM=sg, SEM=<eighth>] -> 'aṣṭamam'
```

```nltk-dep
'viśiṣyate' -> 'gati-duḥkha-upakāritva-guṇaiḥ' | 'kṣetram' | 'agram'
'agram' -> 'muktasya' | 'muktāya' | 'bodhisattvasya' | 'ca' | 'aṣṭamam'
```

## 5. Translation

### Literal Translation
> The recipient field is distinguished by destiny, suffering, beneficence,
> and qualities. Foremost is the gift from one who is free to one who is
> free; a gift to a Bodhisattva is also foremost; and, in another set of
> eight gifts, the eighth is foremost.

### Bhāṣya-informed study translation

> The recipient field is distinguished by destiny, suffering, beneficence, and
> qualities. Foremost is the gift from one who is free to one who is free; a gift to
> a Bodhisattva is also foremost; and, in another set of eight gifts, the eighth is
> foremost.

## 6. Philosophical Translation

> The recipient field is distinguished by destiny, suffering, beneficence, and qualities. Foremost is the gift from one who is free to one who is free; a gift to a Bodhisattva is also foremost; and, in another set of eight gifts, the eighth is foremost.

## 7. Technical Vocabulary

- **`Kṣetra-viśeṣa`** — distinction of the recipient field, the third
  determinant named in 4.114.
- **`Gati`** — destination or mode of rebirth. The Bhāṣya contrasts a
  recipient in an animal destination with an undisciplined human recipient.
- **`Duḥkha`** — suffering. The examples include sick people and those
  attending them.
- **`Upakāritva`** — beneficence, specifically prior benefit received from
  parents and other benefactors.
- **`Guṇa`** — qualities; the example is a recipient who is disciplined.
- **`Vītarāga`** — one free from passion; the quoted comparison concerns
  a giver and recipient both so described.
- **`Bodhisattva`** — the recipient in a gift directed toward the benefit
  of all living beings, the Bhāṣya's stated rationale for its rank.
- **`Yogasaṃbhāra`** — equipment for yoga, among the purposes in the
  separate eightfold gift-list.
- **`Cittālaṅkāra` / `cittapariṣkāra`** — adornment and refinement of
  Consciousness, named in the final purpose-cluster of that list.
- **`Vipāka`** — maturation; the Bhāṣya's cited comparisons state
  hundredfold, thousandfold, and hundred-thousandfold measures.

## 8. Logical Determination

Keep the comparisons separate. The gift for all beings to a bodhisattva can rank
foremost while both parties still have passion. The damaged list leaves the
numbering of the intervening gifts uncertain.

```nltk-sem
field : By(field,destiny) & By(field,suffering) & By(field,beneficence) & By(field,qualities)
rank : ForemostPair(free_giver,free_recipient) & ForemostRecipient(bodhisattva) & ForemostAmongEight(eighth)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(By(field,destiny) & By(field,suffering) & By(field,beneficence) & By(field,qualities)) & (ForemostPair(free_giver,free_recipient) & ForemostRecipient(bodhisattva) & ForemostAmongEight(eighth))

# THEORY two_settings
# EXPECT two_settings T
Foremost(for_all) & -FreePair(for_all)

# THEORY one_standard
# EXPECT one_standard F
all x.(Foremost(x) -> FreePair(x))
```

```nltk-valuation
field => field_d
destiny => destiny_d
suffering => suffering_d
beneficence => beneficence_d
qualities => qualities_d
free_giver => free_giver_d
free_recipient => free_recipient_d
bodhisattva => bodhisattva_d
eighth => eighth_d
material => material_d
for_all => for_all_d
By => {(field_d,destiny_d), (field_d,suffering_d), (field_d,beneficence_d), (field_d,qualities_d)}
ForemostPair => {(free_giver_d,free_recipient_d)}
ForemostRecipient => {bodhisattva_d}
ForemostAmongEight => {eighth_d}
Foremost => {material_d, for_all_d}
FreePair => {material_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya clarifies that the first case is foremost among gifts of
material things and concerns those free from passion. The Bodhisattva gift
is foremost because the Bodhisattva is a cause of benefit to all living
beings, even when both giver and recipient are not yet free. In the
separate eightfold classification, the eighth gift is for the adornment
and refinement of Consciousness, as equipment for yoga and for attaining the
highest goal.

The examples grounding the four field-distinctions and the separate
eightfold list are supplied by the Bhāṣya.

VAK 4.114 named the giver, thing given, and recipient field as distinct
determinants of giving. The sequence through 4.115–4.117 has now considered
each in turn. This verse makes the field relational: a recipient's suffering
or prior beneficence is not the same ground as destination or qualities.
The Bodhisattva case adds a further rationale—the action's reach toward the
benefit of all beings—without collapsing that rationale into one of the
four compound members.

This analysis concerns relations in the giving-event, not Mind itself.
Bases gather content and frames; they are not Mind. The verse does not
name `cetanā`; the field's role belongs within the chapter's wider account
of volitional action, without being silently inserted into the translation.

The source span is `[270|04]–[270|25–26]`. The witness has `viśipyate`
at `[270|04]` and a difficult form at `[270|08]`, both handled in the
Bhāṣya study. The passage at `[270|21–25]` gives a compressed eightfold
list and explicitly explains only its first two entries; the next topic
begins at `[270|26]`.

**Former Philosophical Translation.**
> The recipient is not an incidental endpoint of an already complete
> giving. The recipient's destination, need, relation to the giver, and
> qualities help determine what this action is. The Bhāṣya also presents
> causal reach as a distinct ground for the Bodhisattva gift's rank, and
> places the final gift in a separate classification of purposes. These
> distinctions keep the giver, object, recipient field, and purpose in
> relation without reducing them to one another.

## 10. OWL++ Seed

```text
Class: DistinguishedRecipientField
Class: Destination
Class: Suffering
Class: PriorBeneficence
Class: RecipientQualities
Class: GiftFromFreeToFree
Class: GiftToBodhisattva
Class: EighthGiftInSeparateClassification

Rule: RecipientFieldGrounds
  DistinguishedRecipientField -> Destination
  DistinguishedRecipientField -> Suffering
  DistinguishedRecipientField -> PriorBeneficence
  DistinguishedRecipientField -> RecipientQualities

Attribution: ForemostGiftClaims
  source = Bhāṣya
```
