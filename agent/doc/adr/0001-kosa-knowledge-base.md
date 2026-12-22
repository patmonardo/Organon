# ADR 0001 — What TAW curates in the Kośa Knowledge Base

**Proposed** · 2026-12-17 · [TAW decisions](README.md)

**Layer** — Agent in relation to Logic

**Target** — Conceptual validity of a reading and coherence of its grounds

## Decision under consideration

Give Task, Agent and Workflow (TAW) responsibility for maintaining the
relations by which a reader can **recover, challenge and revise a Principle**.
Keep the knowledge itself in the [Kośa master workspace](../../../reality/src/logos/kosa-logic/README.md).
A reader should be able to do the philosophical work even if the experimental
Agent is removed.

For this inquiry we take **Base : Essence :: Principle** in the following sense.

| Determination | Where to study it | What the curator must be able to recover |
| --- | --- | --- |
| Base | Kārikā together with Bhāṣya | What is stated, by whom, in answer to which question, with which qualifications? |
| Essence | Workbook | Which distinctions and relations between claims make the passage intelligible? Where is the evidence for each? |
| Principle | Distillation | What can we now determine in another case? What would defeat that determination? |

The Workbook is the Essence of the kārikā as worked out with its Bhāṣya.
The Distillation is the Principle insofar as it lets a reader exercise
that discrimination again. Its value can be tested by changing the case.
A shorter paraphrase might retain every noun and still lose the inference.

These are Organon determinations of the work of study. The Sanskrit witness,
an edited reading, a translation and an Organon judgment retain distinct
authority under the [corpus curator account](../../../gds/doc/SCIENCE-CORPORA-CURATOR.md#authority-and-acceptance).
A proposed change to a study leaves the underlying witness intact.

## Test the decision on Indriya 2.50

**Read from the Base.** The [verse study](../../../reality/src/logos/kosa-logic/02-indriya/VAK_2.50.md#L83-L86)
invites a reciprocal reading. The [commentary](../../../reality/src/logos/kosa-logic/02-indriya/VAK_2.50_bhasya.md#L33-L46)
gives positive cases and then a dharma that causes its secondary marks.
The marks do not stand in that causal relation to the dharma.

**Find the Essence.** In the [Workbook](../../../reality/src/logos/kosa-logic/workbooks/02-indriya/VAK_2.50-WORKBOOK.md),
`indriya-250-reciprocity-c1` gives the implication from mutual result to
co-arisen causation. Claim `indriya-250-reciprocity-c2` defeats its converse.
The qualification belongs to the commentary. Merging both into a sentence
attributed to the verse would falsify the record even if the conclusion held.

**Exercise the Principle.** The [Distillation](../../../reality/src/logos/kosa-logic/workbooks/02-indriya/VAK_2.50-DISTILLATION.md)
asks which pairs really are reciprocal. Test a proposed graph rule that
adds a reverse edge for every co-arisen cause. It works for Mind and its
followers. It fails for secondary marks. The failure tells the curator
which rule to withdraw and which positive cases to keep.

**Read back from the Principle.** If the reverse edge appears in a graph,
inspect its stated ground. Is the reverse direction witnessed, inferred by
a rule, or introduced by the projection? Check the cited direction before
reopening the text. A faulty projection can be corrected while leaving a
sound Workbook and Distillation in place.

## Consequences for maintenance

- Start at whichever determination raised the question. A counterexample
  found while teaching from a Distillation can reopen a Workbook claim and
  send us back to the Base. It gives no license to edit the Base into agreement.
- Use the passage, claim identifier and reviewed revision to follow evidence.
  Line numbers help a reader locate a passage. Verify the words again after
  an edit moves them.
- Treat dependencies as invitations to examine a particular use. Both
  [2.51](../../../reality/src/logos/kosa-logic/workbooks/02-indriya/VAK_2.51-WORKBOOK.md)
  and [2.65](../../../reality/src/logos/kosa-logic/workbooks/02-indriya/VAK_2.65-WORKBOOK.md)
  refer to the first claim. The former tests other supporting causes. The
  latter asks whether a return through maturation is the same relation.
  A change to the second claim alone cannot decide either question.
- Keep Idea and Concept work explicitly attributed. A notebook, graph or
  TypeScript rendering may expose an error. Its successful execution cannot
  settle the reading.

## What could overturn this design?

A folder of independent summaries is cheaper to maintain. Try it against
the reverse-edge case. If readers can recover the same ground, speaker and
counterexample without a separately maintained relation, drop the proposed
extra bookkeeping.

Conversely, if two defensible Principles emerge from one passage, preserve
both arguments and their scope. Abandon any implementation that enforces
one file, one claim or one settled Principle per verse. The
[opening Workbook](../../../reality/src/logos/kosa-logic/workbooks/01-dhatu/OPENING-WORKBOOK.md)
already spans three verses. The philosophical distinction has no dependence
on a particular file count.
