# The job succeeded. Did the Form?

A job receipt tells us what ran. The Form asks a second question. Did the
result come back with everything the Program required?

## Follow the declaration

Open the [Workbench](http://127.0.0.1:3000/workbench). Both recordings
declare `algo.pagerank` followed by `form.return`. Both plans use
`mutate` on the same five-node referral graph. Follow the two calls
through the [recorded evidence](../../../../model/workbench/app/data/contact-referrals.json).
The difference lies in what the caller asked to keep.

## Named graph

[Inspect the named return](http://127.0.0.1:3000/forms?run=published).
The job receipt names `ranked-contacts`. We even have the scores read
from that graph. The return judgment reports that a required
`dataset_artifact` is missing. We can affirm that PageRank ran and a
graph was published. We cannot affirm that the Form's contract was met.

## In memory

[Inspect the in-memory return](http://127.0.0.1:3000/forms?run=ephemeral).
No named output was requested. In this recording the job receipt
satisfied the return contract. The Agent has no grounds here for
asserting that the working graph was published.

## Read as an Agent

Compare the [named graph facts](http://127.0.0.1:3000/forms/context?run=published)
and the [in-memory facts](http://127.0.0.1:3000/forms/context?run=ephemeral).
Find the job ID, then read the return judgment on the same run.
What would a single success flag have concealed?

Each view reads a recording. Opening one submits no job.
