# Exemplar 038 — How far does a refusal travel?

## Principle

A Feature can have a perfectly good formula and still lack the column
it needs. Follow each missing column back to its provider. The first
refusal has a different ground from the refusals it causes.

## Begin at the end

Open [the Feature study](http://127.0.0.1:3000/doctrine/features). Restore
all four Features and select input **2** in the table. The two branches
give us 3 and 8, so the report is 11.

```text
             double = 4  →  quad = 8
value = 2                             ↘
                                        report = 11
             plus = 3  ───────────────↗
```

The [example](../../../examples.old/dataset_mf_feature_dag.rs) proposes
`quad` first. Try computing its value before `double` exists. The
Plan reads the dependencies and places providers before readers.
Where either order would work, it respects the order of writing.

## Change one mark

The Model starts with `[unit='count']`. Each proposal carries the same
mark until we give one Feature `[unit='seconds']`. These are declarations
in a small exercise. The Model checks their agreement. It does no unit
conversion.

Select **double**. Its mark contradicts the Model. That leaves **quad**
without its input. Now **report** cannot read **quad**, even though
**plus** still supplies its own column. A row with a missing value and
a column that was never produced are different observations.

Before you select **plus**, predict whether **quad** will survive. Then
select **report**. What did the three earlier Features need from it?

## Two checks on one network

The [recording helper](../../../examples.old/support/feature_recording.rs)
asks the dependency graph which Features are downstream before each fit.
After execution it compares that prediction, including the chosen Feature,
with the actual refusal set. The [recording](../../../fixtures.old/collections/dataset/metaframe/dataset_mf_feature_dag.json)
keeps the input proposal, the returned columns, the missing providers
and the ground of each refusal.

In the live Workbench choose **Preview Model** and open **Model IR**.
The Form supplies the values, additions and marks from the selected
proposal. The expected order and refusal grounds stay in the recording.
Choose **Run Model** to compare those observations with a fresh fit.
For example, the Shell receives `quad` before `double` and must work out
which one to evaluate first.

The diagram draws the flow of columns from provider to reader. The
[Plan](../../../src/collections/dataset/plan/dependency.rs) stores a
dependency in the opposite direction so that a reader can ask what it
needs. The mark explains the initial disagreement. The dependencies
explain how far its effects travel.

## Reproduce

```sh
cargo run --locked -p gds --example dataset_mf_feature_dag
```

Append `-- --record` to refresh all five fits. The final cycle in the
console example is a separate question. It fails while building a
MetaFrame, before any run can supply columns.

Return to [Exemplar 037](037-document-judgment.md). The Model refused
`is_bird`. If the mammal rule needed that Feature, which part of our
earlier argument would have to change?
