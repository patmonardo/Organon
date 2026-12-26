# Concept · What warrants a transition?

The [Workbook](WORKBOOK.md) supplies the argument. The [Idea](IDEA.md)
proposes how an Agent could use it. Here we distinguish two judgments in
the [finite interpretation of 3.27](../../03-loka/VAK_3.27.md#L149-L211).

## Relations

The first two columns give `AllowsTransition` between kinds. Each pair
in the last column is a separate `MemberTransition` taken from the
[Bhāṣya examples](../../03-loka/VAK_3.27_bhasya.md#L76-L82). Names follow
the study's valuation. These nine examples are a selection.

| From kind | To kind | Named pairs |
| --- | --- | --- |
| affliction | affliction | craving → appropriation |
| affliction | karma | appropriation → becoming, ignorance → formations |
| karma | vastu | formations → cognition, becoming → birth |
| vastu | vastu | cognition → name_form, contact → feeling, birth → aging_death |
| vastu | affliction | feeling → craving |

## Judgment

Given a named pair and the kinds of its two members, check the corresponding
kind relation. The reverse inference would generate pairs for which the
commentary supplied no example. The two boundary explanations stay in the
[Workbook](WORKBOOK.md#the-reply) outside the named pairs.

| Query | Kinds allowed | Pair in this selection |
| --- | --- | --- |
| Ignorance → Formations | Yes | Yes |
| Craving → Formations | Yes | No |
| Aging-and-Death → Ignorance | Yes | No |

## Try the inquiry in Studio

Open **Agent → Loka 3.27 → Inquiry** or use
`/agent?verse=3.27&study=inquiry`. Start with Craving → Formations.
Compare it with Ignorance → Formations and open the numbered sources.
Switch between **Attribution** and **Exploration** while keeping the
same pair in view.

The [shared exercise](inquiry.ts) runs two local Agent turns. The first
finds candidates by kind. The review proposes a method for the second
turn according to the question you chose. Enter your reason or leave
the field blank to try the worked example. Review text never executes.
**Inspect the two turns** shows which candidates the method retained.

Each task and pair keeps its own reason while the study is open.
Download the judgment to keep the two results and their citations.
The trial leaves the Workbook and its review status unchanged.

## TypeScript preview

From the repository root run

```sh
node_modules/.bin/tsx reality/src/logos/kosa-logic/workbooks/loka-3.27/preview.ts
```

The preview reads the two block quotations and the Relations table. It
validates the result against Task's TopicModel and prints a TypeScript
module to standard output. The graph distinguishes kinds, members and
their relations. The Organon proposal stays separately attributed.
The output is draft knowledge for review. It authorizes no action.

## Reviewing the result

Run the [editorial case](IDEA.md#review-of-the-method) locally from the
repository root.

```sh
node_modules/.bin/tsx reality/src/logos/kosa-logic/workbooks/loka-3.27/review.ts
```

The first Task joins the members represented here by allowed kinds.
It returns 81 candidates. The review compares these with the nine
named pairs. A reader presented with all 81 as quotations would have
no means to distinguish the 72 additional inferences. The proposed
correction applies to the Method of extraction across the whole graph.

The second Task takes the named pairs first and checks that their kinds
are allowed. It keeps Ignorance → Formations. Craving → Formations
remains possible under the kind rule and unwitnessed in this selection.

The [shared projection](projection.ts) reads the Workbook and checks
the relations against the local study. The [review](review.ts) reads
the proposed judgment from the Idea. These checks test fidelity to the
selected material. Responsibility for attributing a claim to the text
still belongs to the editor.
