# ADR 0003 — Try curation before expanding the Agent

**Proposed** · 2026-12-17 · [TAW decisions](README.md)

**Layer** — Agent with Logic as the source of reasons

**Target** — Empirical adequacy of the proposed work and reflexive consistency of its Method

## Decision under consideration

Use ordinary Kośa reading as the first experiment. Compare what an editor
can recover from the committed documents with what TAW would have to add.
Require an observed loss of a judgment, a reason or a needed follow-up
before proposing a new persistent mechanism.

The current alternatives are to continue with Markdown and Git alone, to
use the existing optional review of completed turns, or to build a durable
curatorial Workflow. The first two are available for comparison today.
The third is the hypothesis under examination.

## Trial A · Can a reader resume a question?

Start with the [morning reading](README.md#first-morning--indriya-253).
Retain the current wording and its difficulty. On a later reading, without
access to the prior conversation, try to recover the two senses of support,
the counterexample and the unresolved editorial decision. A second reader
should be able to challenge the proposed clarification without reconstructing
the entire study.

The relevant observation is the **first thing the reader cannot recover**.
If the missing item is a gloss, fix the gloss. If a live question is
repeatedly lost between sessions even though the passage is clear, we have
a reason to consider how Workflow carries unfinished business.

## Trial B · Can we localize a correction?

Use [the Indriya 2.50 case](0001-kosa-knowledge-base.md#test-the-decision-on-indriya-250).
Consider these hypothetical changes independently. Leave the committed
studies intact.

| Change | Expected judgment | What would count against the design |
| --- | --- | --- |
| An earlier paragraph moves the evidence for secondary marks down two lines. | Relocate the same words and repair the reference. | A line move silently substitutes different evidence or invalidates the argument by itself. |
| The evidence for the exception disappears in a proposed reading. | Reopen the two Workbook claims about the secondary marks and the Distillation's counterexample. Keep the old reading available. | The system infers the converse from loss of evidence or withdraws every positive case. |
| A graph adds a reverse edge despite an unchanged, qualified Workbook. | Reject the projection rule and retest both kinds of pair. | The editor has to alter sound source material to repair a generated error. |
| The new Base differs from the one the editor reviewed. | Compare the changed passage with the grounds actually used before carrying the judgment forward. | An old decision becomes current merely because the claim identifier survived. |

The links from 2.51 and 2.65 point to the positive implication in 2.50.
A changed exception also bears on the discussion in
[Agency](../../../reality/src/logos/kosa-logic/workbooks/AGENCY.md) even
though that essay refers to the Distillation in prose. An index limited to
`targetClaimIds` would miss that use. Check both forms of dependence.

## Trial C · Can the Agent's own Method be refused?

Run this local [worked example](../../../reality/src/logos/kosa-logic/workbooks/loka-3.27/CONCEPT.md#reviewing-the-result)
from the repository root.

```sh
node_modules/.bin/tsx reality/src/logos/kosa-logic/workbooks/loka-3.27/review.ts
```

At `a7694cf` the join returns 81 candidates. Nine pairs occur in the selected
examples. Craving → Formations fits the kinds. The [Bhāṣya](../../../reality/src/logos/kosa-logic/03-loka/VAK_3.27_bhasya.md#L76-L82)
names Ignorance → Formations. The other 72 candidates remain unwitnessed
**in this selection**. Their impossibility has not been established.

The [replay](../../../reality/src/logos/kosa-logic/workbooks/loka-3.27/review.ts)
reads a prepared judgment from the Idea and deliberately tries the named
pairs. This demonstrates the effect of changing Method. It supplies no
evidence of independent discovery or a human decision to adopt it.

Now change the Task on paper. Suppose an editor actually wants the space of
possible pairs for further investigation. The 81 are useful again. A
controller that always suppresses them would repeat the original mistake
in reverse. A judgment about faithful attribution has a scope.

## Decision after the trial

- **Keep** the smallest practice that allows a reader to reproduce a
  judgment, refuse the Method and resume an open question.
- **Revise** one proposal where a named case fails. Preserve the failed
  expectation alongside the reason for the revision.
- **Reject** a proposal that makes an ordinary reading session depend on
  maintaining a parallel system, or that turns agreement with an Agent
  into a condition of continuing the work.

If the experiment is abandoned, retain the textual findings, counterexamples
and human decisions with their evidence. Mark the failed ADR rejected or
superseded. No proposed database, generated identifier, UI or event type
is required to read the material again.

Any later MVC integration needs its own decision. The existing
[TAW events in Model](../../../model/src/sdsl/taw-schema.ts) already expose
the Task vocabulary. A View that presents a review and an Agent capable
of revising the grounds of a Task still require separate demonstrations.
