# ADR 0002 — How a judgment changes the next Task

**Proposed** · 2026-12-17 · [TAW decisions](README.md)

**Layer** — Agent

**Target** — Rationale coherence across activity, judgment and revision

## Decision under consideration

Make a disputed reading the subject of a Workflow that can outlive any
one execution. Give the human editor the decision about what enters the
Knowledge Base. TAW would maintain the evidence, alternatives, consequences
and next work needed to carry that decision out.

[ADR 0001](0001-kosa-knowledge-base.md) distinguishes the determinations
of what we study. The following movement concerns **the activity of studying
and caring for it**. All three moments can bear on the same Workbook.

| Movement | In a review of Indriya 2.53 |
| --- | --- |
| Being → Model → Task | I take the terminology guide to distinguish a Faculty from an object. I undertake to check what “one support” means in this passage. |
| Essence → View → Agent | My own method of treating identical English words as identical relations comes into view. Could it cause a reader to infer association across two people? |
| Concept → Controller → Workflow | Keep the goal of an intelligible translation. Test the distinction against the commentary, decide where a clarification belongs, then revisit other uses of the same method. |

Here the Model is the TaskMaster. It determines what initially counts as
a discrepancy. The result can call that very determination into question.
This is the Reciprocity to test. Repeating an unchanged Task would tell us
little about it.

## What must survive until the next morning?

Consider an editor who closes the book before resolving a dispute. On
return the editor should be able to recover the following from the work.

1. **The question and the stakes.** What did we intend to establish?
   Who might rely on it, and what difference could a mistake make?
2. **The grounds.** Which revision, passages, claims and counterexamples
   did we examine? What did our method assume? Distinguish a quotation,
   a report of another position and our own inference.
3. **The judgment so far.** Which reading is proposed, which alternative
   remains live, and why? The editor may accept a qualification, reject
   the proposal or leave the question open. Record the scope of the
   decision and the reason for it.
4. **The return to work.** Which reading, method or use changes as a
   consequence? What would establish that the correction worked? A
   reasoned decision to leave the material unchanged is a possible outcome.

These are questions for the trial. Start with the existing Markdown and
revision history. A short note at the point of dispute can carry an
unresolved issue. The judgment belongs where the next reader will encounter
it. Avoid copying the Knowledge Base into a second store to record a review.

## Two decisions that can come apart

The [editorial case](../../../reality/src/logos/kosa-logic/workbooks/AGENCY.md)
describes an editor who keeps checking a doubtful attribution while a
colleague is about to rely on it. There may be enough evidence to recommend
warning the colleague and too little to declare the attribution false.
The editor can decide each question independently. A recommendation to
warn conveys no permission to contact anyone.

This is a test of moral agency. If checking succeeds and the warning is
omitted, a list of performed actions can look flawless. A human must be
able to raise **what was left undone**, give reasons for treating it as a
live obligation, and dispute that interpretation. Silence in a trace alone
establishes neither omission nor motive. The distinction comes into focus
in [2.28 on remorse](../../../reality/src/logos/kosa-logic/workbooks/02-indriya/VAK_2.28-DISTILLATION.md).

## Boundary of the committed implementation

At `a7694cf`, [reviewTurn](../../src/agent/review.ts) requires an act and a
result. It records a reflective hypothesis. [RootAgent.step](../../src/agent/RootAgent.ts)
carries the latest reviewed View in memory after absorption. The
[Workflow unity schema](../../src/schema/workflow.ts) provides a goal and
controller steps. Those facilities leave decisions about adoption, a
review after restart and an unperformed act to the host.

Keep the optional callback available for a completed action. A reader
may also open a question directly from a passage. Do not fabricate a
successful action and result to fit the callback. An accepted reading,
authority to edit, and evidence that an edit reached the reader are three
separate judgments.

## When to abandon the proposal

If a reviewer can recover every consequential judgment from the text and
its history, retain that simpler practice. If a change can be explained
only by consulting a vanished Agent session, this design has failed its
first practical obligation. If the Workflow forces the editor to resolve
a disputed reading just to finish a morning's work, discard that control
rule and keep the dispute open.
