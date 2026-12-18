# VAK 4.116 — The Distinction of the Thing Given

## 1. Sanskrit (Devanāgarī)

```sanskrit
वर्णादिसम्पदा वस्तु सुरूपत्वं यशस्वि वा ।
प्रियता सुकुमारर्तुसुखस्पर्शाङ्गता ततः ॥ ४.११६ ॥
```

## 2. Sanskrit (IAST)

```iast
varṇādisampadā vastu surūpatvaṃ yaśasvi vā /
priyatā sukumārartusukhasparśāṅgatā tataḥ // 4.116 //
```

The source witness reads `surūptvaṃ` where the repository kārikā has
`surūpatvaṃ`, and `...sparśāṅtā` where the study has `...sparśāṅgatā`;
the latter is supported by the prose's `aṅgāni`. The transmitted
`yaśasvi vā` is retained, while the Bhāṣya explains the result as
`yaśasvī bhavati`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `varṇādisampadā` | instrumental singular feminine compound | through excellence of color and the other qualities |
| `vastu` | nominative singular neuter | the thing given |
| `surūpatvam` | nominative singular neuter abstract noun | beauty of form |
| `yaśasvi` | transmitted neuter form; prose construes `yaśasvī` | renowned; possessing renown |
| `vā` | indeclinable | or; retained in the transmitted verse wording |
| `priyatā` | nominative singular feminine abstract noun | being beloved or agreeable |
| `sukumārartusukhasparśāṅgatā` | nominative singular feminine compound | having delicate limbs pleasant to touch according to the season |
| `tataḥ` | ablatival adverb | from that; consequently |

The Bhāṣya specifies `varṇādi` as color, smell, taste, and touch, and says
excellence in any one of these can distinguish the thing given. Its
`yathākramam` governs the correspondence with the stated results.

```text
# tokens: varṇa-ādi-sampadā vastu surūpatvam yaśasvi vā priyatā sukumāra-ṛtu-sukha-sparśa-aṅgatā tataḥ
```

## 4. Grammar

Supply the predicate of distinction from IV.115. Expand the instrumental
*varṇādisampadā* into four respects. Keep the transmitted *yaśasvi vā*. The
commentary associates both descriptions of the limbs with touch.

```nltk-fcfg
% start S
# tokens: varṇa-ādi-sampadā vastu surūpatvam yaśasvi vā priyatā sukumāra-ṛtu-sukha-sparśa-aṅgatā tataḥ
S[SEM=<(?object & ?results)>] -> OBJECT[SEM=?object, COLOR=?ref_color, SMELL=?ref_smell, TASTE=?ref_taste, TOUCH=?ref_touch] RESULTS[SEM=?results, COLOR=?ref_color, SMELL=?ref_smell, TASTE=?ref_taste, TOUCH=?ref_touch]
OBJECT[SEM=<(Quality(?object,?color) & Quality(?object,?smell) & Quality(?object,?taste) & Quality(?object,?touch))>, COLOR=?color, SMELL=?smell, TASTE=?taste, TOUCH=?touch] -> EXCELLENCE[CASE=ins, NUM=sg, SEM=?color, SECOND=?smell, THIRD=?taste, FOURTH=?touch] THING[CASE=nom, NUM=sg, SEM=?object]
EXCELLENCE[CASE=ins, NUM=sg, SEM=<color>, SECOND=<smell>, THIRD=<taste>, FOURTH=<touch>] -> 'varṇa-ādi-sampadā'
THING[CASE=nom, NUM=sg, SEM=<object>] -> 'vastu'
RESULTS[SEM=<(Yields(?color,?beauty) & Yields(?smell,?renown) & Yields(?taste,?beloved) & Yields(?touch,?delicacy) & Yields(?touch,?seasonal_comfort))>, COLOR=?color, SMELL=?smell, TASTE=?taste, TOUCH=?touch] -> FORMRESULT[CASE=nom, NUM=sg, SEM=?beauty] REPUTATION[FORM=transmitted, SEM=?renown] OR[FORM=particle] BELOVED[CASE=nom, NUM=sg, SEM=?beloved] LIMBS[CASE=nom, NUM=sg, SEM=?delicacy, SECOND=?seasonal_comfort] THENCE[FORM=adverb]
FORMRESULT[CASE=nom, NUM=sg, SEM=<beauty>] -> 'surūpatvam'
REPUTATION[FORM=transmitted, SEM=<renown>] -> 'yaśasvi'
OR[FORM=particle] -> 'vā'
BELOVED[CASE=nom, NUM=sg, SEM=<beloved>] -> 'priyatā'
LIMBS[CASE=nom, NUM=sg, SEM=<delicacy>, SECOND=<seasonal_comfort>] -> 'sukumāra-ṛtu-sukha-sparśa-aṅgatā'
THENCE[FORM=adverb] -> 'tataḥ'
```

```nltk-dep
'vastu' -> 'varṇa-ādi-sampadā' | 'sukumāra-ṛtu-sukha-sparśa-aṅgatā'
'sukumāra-ṛtu-sukha-sparśa-aṅgatā' -> 'surūpatvam' | 'yaśasvi' | 'vā' | 'priyatā' | 'tataḥ'
```

## 5. Translation

### Literal Translation
> The thing given is distinguished by excellence of color and the other
> qualities. From giving such a thing arise beauty, renown, belovedness,
> delicacy of limbs, and limbs pleasant to touch according to the seasons.

### Bhāṣya-informed study translation

> The thing given is distinguished by excellence of color and the other qualities.
> From giving such a thing arise beauty, renown, belovedness, delicacy of limbs,
> and limbs pleasant to touch according to the seasons.

## 6. Philosophical Translation

> The thing given is distinguished by excellence of color and the other qualities. From giving such a thing arise beauty, renown, belovedness, delicacy of limbs, and limbs pleasant to touch according to the seasons.

## 7. Technical Vocabulary

- **`Vastu-viśeṣa`** — distinction of the thing given, the second
  determinant named in 4.114.
- **`Varṇādisampad`** — excellence of color and the other qualities; the
  Bhāṣya expands these as smell, taste, and touch.
- **`Surūpatva`** — beauty of form, paired with a gift excellent in color.
- **`Yaśas`** — renown, paired with a fragrant gift; the Bhāṣya compares
  fame spreading through the directions to fragrance.
- **`Priyatā`** — being beloved or agreeable, paired with excellence of
  taste.
- **`Sukumārāṅgatā`** — delicacy of limbs, one of the outcomes paired with
  excellence of touch.
- **`Ṛtusukhasparśāṅgatā`** — limbs pleasant to touch according to the
  seasons, the other outcome paired with excellence of touch.
- **`Yathākramam`** — “in order,” the Bhāṣya's instruction for matching
  the four qualities with the results.

## 8. Logical Determination

The commentary compares the spread of fragrance to the spread of renown. At the
end of the list one quality supplies two descriptions of a result. Try imposing a
one-to-one pairing.

```nltk-sem
object : Quality(object,color) & Quality(object,smell) & Quality(object,taste) & Quality(object,touch)
results : Yields(color,beauty) & Yields(smell,renown) & Yields(taste,beloved) & Yields(touch,delicacy) & Yields(touch,seasonal_comfort)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Quality(object,color) & Quality(object,smell) & Quality(object,taste) & Quality(object,touch)) & (Yields(color,beauty) & Yields(smell,renown) & Yields(taste,beloved) & Yields(touch,delicacy) & Yields(touch,seasonal_comfort))

# THEORY fragrance
# EXPECT fragrance T
Yields(smell,renown) & -Yields(taste,renown)

# THEORY single_result
# EXPECT single_result F
all x y z.((Yields(x,y) & Yields(x,z)) -> (y = z))
```

```nltk-valuation
object => object_d
color => color_d
smell => smell_d
taste => taste_d
touch => touch_d
beauty => beauty_d
renown => renown_d
beloved => beloved_d
delicacy => delicacy_d
seasonal_comfort => seasonal_comfort_d
Quality => {(object_d,color_d), (object_d,smell_d), (object_d,taste_d), (object_d,touch_d)}
Yields => {(color_d,beauty_d), (smell_d,renown_d), (taste_d,beloved_d), (touch_d,delicacy_d), (touch_d,seasonal_comfort_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya names color, smell, taste, and touch and
matches them in order with beauty, renown, belovedness, and the two bodily
results associated with touch. Excellence in any one quality is enough
to distinguish the thing given.

VAK 4.115 considered the giver and manner of giving; 4.116 considers the
thing given. The giving-event thus has distinct relational determinations:
volition is not the thing given, and neither the thing nor the recipient
is Mind itself. In the project's terms, Bases articulate content and frames;
they are not Mind. Here the material and sensible qualities of the thing
make the deed's recipient-facing content specific, while the Bhāṣya traces
those distinctions into its account of maturation.

This passage does not itself name `cetanā`; the volitional dimension is
carried forward from the chapter's broader analysis of giving, not inserted
as a term in this kārikā. The source span is `[269|20]–[270|03]`. At
`[269|22–23]`, the witness's `dadvarṇa...` is separated and repaired as
`tad varṇa...`; at `[269|24–25]`, it reads `surūptvaṃ` and
`...sparśāṅtā`, while the study follows `surūpatvaṃ` and
`...sparśāṅgatā`. The next recipient-field question
begins at `[270|04]`.

**Former Philosophical Translation.**
> Giving does not become determinate through intention alone: the thing
> given has its own qualities and makes a particular form of benefit
> available. The Bhāṣya reads maturation as corresponding to those
> qualities, including two bodily outcomes from touch. This extends the
> giver-side analysis of 4.115 without collapsing the giver, the thing given,
> or its results into one undifferentiated event.

## 10. OWL++ Seed

```text
Class: DistinguishedThingGiven
Class: ExcellentColor
Class: ExcellentSmell
Class: ExcellentTaste
Class: ExcellentTouch
Class: BeautyOfForm
Class: Renown
Class: Belovedness
Class: DelicateLimbs
Class: SeasonallyPleasantTouch

Rule: ThingGivenQualityResults
  ExcellentColor -> BeautyOfForm
  ExcellentSmell -> Renown
  ExcellentTaste -> Belovedness
  ExcellentTouch -> DelicateLimbs
  ExcellentTouch -> SeasonallyPleasantTouch

Attribution: ThingGivenQualityResults
  source = Bhāṣya
```
