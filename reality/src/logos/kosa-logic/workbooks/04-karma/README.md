# Karma · A first knowledge graph

[Kośa Workbooks](../README.md) · [Review IV.1–45](REVIEW.md) · [Courses IV.45–95](COURSES.md) · [Completion IV.96–127](COMPLETION.md) · [Distillation](OPENING-DISTILLATION.md) · [Workbook](OPENING-WORKBOOK.md) · [Volume II terminology](../../essays/technical-expressions-vol-ii.md#volume-ii-technical-expressions-for-loka-and-karma)

Begin with the [interrupted warning](OPENING-DISTILLATION.md). Can an
editor have acted when the editor has yet to say a word? Pick one link
below and follow it back to the claim that warrants it.

```mermaid
flowchart LR
  C["Cetanā"] -->|is| M["Mental action"]
  C -->|produces| V["Verbal action"]
  C -->|produces| B["Bodily action"]
  B -->|has_mode| D["Manifestation"]
  B -->|has_mode| A["Non-disclosing continuity"]
  V -->|has_mode| D
  V -->|has_mode| A
```

## Read one path

1. A **Node** here denotes a concept. Start at Cetanā. There are three
   outgoing **Links**. Follow only those labelled `produces`. Why does
   [mental action](../../04-karma/VAK_4.01.md#L92-L94) drop out?
2. Take the **Path** from Cetanā through verbal action to non-disclosing
   continuity. Its first Link is [karma-401-action-c4](OPENING-WORKBOOK.md#entry-karma-401-action--how-do-two-become-three).
   Its second is [karma-402-modes-c4](OPENING-WORKBOOK.md#entry-karma-402-modes--which-actions-does-the-dual-resume).
   The second depends on [the commentary's *pratyekaṃ*](../../04-karma/VAK_4.02_bhasya.md#L22-L24).
3. Can we now add a direct `produces` Link from Cetanā to non-disclosing
   continuity? Neither passage states that composition rule. Retain the
   two steps. A further argument would have to supply the missing ground.

The [Workbook](OPENING-WORKBOOK.md) is the editable knowledge base.
Each of its 16 claims becomes a directed Link. The claim ID, voice,
modality, evidence location, quoted warrant and passage travel with it.
The relations between claims and the [Kantian comparison](OPENING-DISTILLATION.md#cetanā-as-willing-itself)
remain available for reading in the Markdown. They have different standing
from the 16 links. This selection covers 4.01 and the opening of 4.02
through *pratyekam*. The account of configuration and motion is still open.

## What to review in the earlier studies

| Study | Exercise | Proposed upgrade |
| --- | --- | --- |
| [Dhātu 1.12–13](../01-dhatu/SCIENCE-OF-PRINCIPLES.md#a-clod-of-earth) | Point out earth, feel hardness, ask what supports. | Keep designation, own-character and function distinct when choosing predicates. |
| [Indriya 2.50](../02-indriya/VAK_2.50-WORKBOOK.md) | Reverse a causal link for mind and its followers, then try a secondary mark. | Preserve the commentary's explicit denial of the reverse. An omitted edge alone cannot express that denial. |
| [Loka 3.27](../loka-3.27/CONCEPT.md#reviewing-the-result) | Reproduce the 81 candidate pairs and find the nine selected examples. | Keep the kind relation and the named example separate. Attach its exact passage to each example when extending the graph. |
| [Karma 4.01–02a](OPENING-WORKBOOK.md) | Compare three grounds assigned respectively with two modes assigned to each product. | Check the endpoints, the speaker and the word that licenses the distribution. |

## Generate the reader and graph

Run from the repository root. The reader is a single local file. Open
`target/kosa/karma-opening.html` in a browser, choose **Three actions**,
then select the first claim to compare Willing with what it produces.
Move between **Respectively** and **Each**. Select a link below the diagram
to highlight its ground in the study translation.

```sh
study=reality/src/logos/kosa-logic/workbooks/04-karma
mkdir -p target/kosa
node_modules/.bin/tsx "$study/preview.ts" --html > target/kosa/karma-opening.html
node_modules/.bin/tsx "$study/preview.ts" > target/kosa/karma-opening.json
CARGO_PROFILE_DEV_DEBUG=0 cargo run -p gds --example dataset_bf_link_kosa < target/kosa/karma-opening.json
```

The [preview](preview.ts) checks each warrant against the cited lines,
checks the selected pairs, and validates the graph with the
[Knowledge graph schema](../../../../../../agent/src/schema/graph.ts). The
[Rust example](../../../../../../gds/examples/dataset_bf_link_kosa.rs)
loads the Node and Link tables into a BaseFrame KnowledgeGraph and runs
three GQL queries in memory. Expect three outgoing links from Cetanā, three
attributed classifications and four paths through the two products.
No server or graph registration is required. Rebuild both outputs after
a Workbook change. A passing check leaves the reading open to challenge.
