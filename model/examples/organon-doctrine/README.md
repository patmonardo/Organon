# Organon Doctrine

Two Knowledge Base Designer experiments share [one GDSL design](doctrine.gdsl)
and the same React Form components. Citation counts studies dependencies in
[the count model](../../../gds/Doctrine/DATASET/model.json). The NLP designer
studies how token boundaries affect a judgment about documents.

From the repository root with Rust and workspace dependencies installed, run

```sh
cd model/examples/organon-doctrine
corepack pnpm demo
```

## NLP designer

Open [NLP designer](http://127.0.0.1:3012/nlp). Keep the three documents
and the exact token `logic`. Switch to **Whitespace** and choose **Analyze**.

| Tokenizer | Matching documents | Some | All |
| --- | --- | --- | --- |
| WordPunct | 3 of 3 | true | true |
| Whitespace | 1 of 3 | true | false |

Whitespace keeps `logic.` and `logic?` intact. Only the middle document has
the exact token. Select a token to highlight its exact occurrence
in the source and read its UTF-8 byte range. The arrow keys move between
tokens and Escape clears the highlight. The [token display](components/graphics/token-line.tsx)
uses the Kernel’s byte offsets, including for repeated words. The
[interpretation panel](components/graphics/evidence.tsx) uses ∃ and ∀ for
the two sentences. Open **LogicFrame evidence · JSON** for the original
sentences, spans and source identities.
The Form accepts 1–24 nonblank lines and a single case-sensitive token.

The [Rust study](../../../gds/examples/dataset_doctrine/nlp.rs) tokenizes
the Corpus and counts matches. MetaFrame realizes the Boolean Feature
`has_token` from `matches > 0`. LogicFrame derives a Structure from the
Feature and checks admission of its Language module. The Structure
interprets `Contains(x)` for each document. The Kernel evaluates the two
first-order sentences over this finite domain.

The rule and sentences are fixed in Rust. The GDSL declares the procedure,
tokenizer choices and component dependencies. To try a restricted design,
change the declaration to `subfeature tokenizer: Whitespace;` and run
`corepack pnpm preview`. In the candidate, both the generated Zod enum
and the installed Kernel specification allow only Whitespace. The design
is recorded in `.frame`. The submitted text and judgments stay in memory.

## Citation counts

Open [Citation counts](http://127.0.0.1:3012). Expand **Installed design**
to inspect the GDSL saved in the local Dataset. Open **Model input** to see
the proposal sent to the Kernel.

1. Fit the initial `CitationCount` proposal. The output column `total`
   should read 8, 10, 12.
2. Select `Quantity` and choose **Review**. The AppFrame marks the edge
   from `citations` to `references` as ill-typed. The edge from
   `references` to `total` is still well-typed.
3. Choose **Fit Quantity**. Read the grounds for both refusals. The missing
   input blocks `total` even though its own dependency types agree.
   The independent `notes` column survives.

## Component boundaries

| Component | What to inspect |
| --- | --- |
| Kernel.Form | The selected provider and initial sort specialize the count model. |
| Kernel.AppFrame | [FormServer preparation](../../../gds/examples/dataset_doctrine/main.rs) supplies the model review. The Dataset records the initial review. |
| Kernel.LogicFrame | [The installed study](../../../gds/examples/dataset_doctrine/design.rs) constrains the tokenizer used for analysis. |
| Agent.Evidence | [Evidence](components/graphics/evidence.tsx) displays tokens, document judgments and the truth of each sentence. |
| NLP Form and controller | [The schema](components/data/schema/nlp.ts.in) supplies choices to [the Form](components/graphics/form/nlp.ts). [The Next action](components/controller/nlp.ts) calls [the server model](components/model/nlp.ts). |
| Agent.Zod | [The schema](components/data/schema/doctrine.ts.in) receives the declared sorts. Its enum drives both validation and the select options. |
| Agent.Model | [The server model](components/model/doctrine.ts) invokes the local Rust example and validates its reply. |
| Agent.Form and Agent.View | [DoctrineForm](components/graphics/form/doctrine.ts) supplies a Form Shape. [DoctrineView](components/view/doctrine.ts) binds the original FormView. |
| Agent.Controller and Agent.Next | [The controller](components/controller/doctrine.ts) prepares the page. [Next actions](components/%28controller%29/actions.ts) handle submissions and redirects. |
| Agent.Review and Agent.Receipt | [Review](components/graphics/review.tsx) displays Kernel link judgments. [Receipt](components/graphics/receipt.tsx) requests a separate Fit of the displayed proposal. |

The [component generator](../../../gds/examples/dataset_doctrine/design.rs)
uses a small GDSL vocabulary and explicit, hand-authored implementations.
The Business Dashboard and Doctrine share [the original Form components](../../../gds/examples/dataset_mvc/form_target.rs).
Oculus evaluates the declared component dependencies and records the
source, initial model, review and component files in `.frame`. Generation
reads back the recorded files to install `app/`. Run `corepack pnpm scaffold`
to verify them and list each component's files.

The live process reads the installed design and model from `.frame`.
Each review or Fit prepares a fresh AppFrame. Fit executes in memory and
returns the SML result from its receipt. Interactive results are transient.
This local example needs the Rust executable and the Dataset at runtime.

## Try a smaller app

Remove these two declarations from `doctrine.gdsl`.

```gdsl
procedure fit;
derive Agent.Receipt = Agent.Model;
```

Change the final declaration to `derive Agent.Next = Agent.Controller Agent.Review;`.
Run `corepack pnpm preview` and inspect the printed candidate directory.
The new app has no Fit action or receipt component. The running app keeps
its installed design. To install a candidate, stop the demo, run
`corepack pnpm regenerate`, then restart the demo. Regeneration keeps
the previous app and Dataset together in the printed backup directory.

`corepack pnpm test` exercises both studies and builds a second candidate
with one tokenizer and no Fit. `corepack pnpm typecheck` checks the
installed application against its current design.
