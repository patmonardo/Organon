# Kośa · Review one claim

**Design for critique** · A possible study in [Doctrine](../organon-doctrine/README.md).
The curator asks **“Do those words warrant this link?”** The application
keeps the words and the proposed link together while the curator decides.

[Open the local study](../../../target/kosa/review.html) after building it
from the repository root. It works offline without a server or an AI.

```sh
mkdir -p target/kosa
node_modules/.bin/tsx reality/src/logos/kosa-logic/workbooks/04-karma/preview.ts \
  | node_modules/.bin/tsx model/examples/kosa/preview.ts > target/kosa/review.html
```

## Try to break the reading

1. Select **is Mental action**. The [literal translation](../../../reality/src/logos/kosa-logic/04-karma/VAK_4.01.md#L92-L94)
   supplies the words “Volition is mental action.”
2. Select **produces Verbal action**. The [study translation](../../../reality/src/logos/kosa-logic/04-karma/VAK_4.01.md#L98-L100)
   says “bodily and verbal action are born from it.” Is *produces* a good
   predicate here? Write an objection.
3. Select **produces Bodily action**. The same words stay highlighted.
   The objection stays with verbal action. Return to it and download your notes.
4. Try the interrupted warning in the [Distillation](../../../reality/src/logos/kosa-logic/workbooks/04-karma/OPENING-DISTILLATION.md).
   Decide whether the colleague has been warned before revealing the Organon reading.

The **Entry** gives us a question. Each **Claim** is a separate proposal
we can challenge. The **Distillation** tries the Principle on a further case.
Changing claims keeps that case in view. Two claims can share one warrant,
so a citation alone cannot identify the subject of a critique.

## Four small Components

These are the proposed application interfaces. The [page](review.html.in)
tries them in one local study before we settle a reusable TypeScript API.

| Component | What I ask it to do | Smallest interface |
| --- | --- | --- |
| Workbook · Essence | Show the claims about Cetanā in this Entry. | `entry.claims("cetana") → Claim[]` |
| Evidence · Base | Show the passages cited for this claim. | `claim.evidence → Passage[]` |
| Distillation · Principle | Let me try the case, then read the interpretation. | `study.distillation.question` and `study.distillation.reading` |
| Review | Keep my words with the claim I selected. | `notes.set(claim.id, text)`, `notes.get(claim.id)` |

A Claim has an ID, subject, predicate, object, voice, modality and evidence.
Each Passage has a source location, the cited text and a warrant when supplied.
The [Karma opening](../../../reality/src/logos/kosa-logic/workbooks/04-karma/OPENING-WORKBOOK.md#entry-karma-401-action--how-do-two-become-three)
has one passage per claim. [Dhātu 1.04](../../../reality/src/logos/kosa-logic/workbooks/01-dhatu/VAK_1.04-WORKBOOK.md)
already needs two for a single claim and leaves voice and warrant unspecified.
Show gaps as gaps. Preserve competing claims and their attributions.

## Where automation belongs

The **Agent** keeps the selected claim, evidence and critique together.
The target is **conceptual validity**. The [existing projection](../../../reality/src/logos/kosa-logic/workbooks/04-karma/preview.ts)
checks that the cited words occur. The [prototype](preview.ts) selects
three of its sixteen links. A successful check leaves every claim
`review_pending`. Notes live in the open tab until reload or close.
The Markdown download is a separate draft. Only a curator revises the Workbook.

The first **Kernel** operation I would try is **follow a claim into a Path**.
The [BaseFrame example](../../../gds/examples/dataset_bf_link_kosa.rs)
already returns both claim IDs for each two-Link Path. A useful Shell
Oculus Component would take the graph and a Path request and return the
IDs in order. Selecting either ID should open the same Evidence and
Review Components above. A missing ID should leave a visible gap in
the explanation. An Agent and the page could use the same operation.

That operation is a proposal. The prototype makes no Shell calls.
Its source is the curated Workbook. An analysis can suggest a connection,
and the curator can ask for its grounds before adding it.
