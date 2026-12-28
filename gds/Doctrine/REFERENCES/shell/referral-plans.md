# Why does WCC wait for PageRank?

A prerequisite can tell us which version of the graph a call must see.
It does not, by itself, tell us which properties that call reads.

## PageRank in mutate mode

PageRank adds a rank property to the working graph. Weakly connected
components (WCC) follows the links and ignores those scores. It still
waits for PageRank so that it sees the graph after the change.

## PageRank in stream mode

Both calls read the original graph. WCC has no prerequisite. The two
calls can still appear in the same order in the plan. An empty list of
prerequisites makes no promise about parallel execution.

## Try it

Preview the referral program in Automation. Change only PageRank to
stream and preview again. Which entry in the plan changed for WCC?

## Read the evidence

The [two recorded previews](../../../fixtures.old/collections/shell/referral_plans.json)
pair each session-free request with the returned `task.gdsl` plan.
In the [compiler](../../../src/shell/graph.rs), a mutation preserves
the order of calls on either side of the change. In the plan each
`requires` entry is the zero-based index of a prerequisite. Thus
`[0]` names step 1 in the editor.

To refresh, open [Automation](http://127.0.0.1:3000/automation?pipeline=referrals)
with a running Application Server. For each case copy **Next request**
from **Pipeline IR** before preview, then copy **AppFrame → task → gdsl**
after preview. Keep the sample graph and settings. The editor removes
`mutateProperty` when you switch to `stream`. Neither preview submits a job.

For a different kind of dependency, follow the [FastRP and K-Means example](../../../examples.old/shell_successor_graph.rs).
K-Means actually reads the embedding FastRP writes.
