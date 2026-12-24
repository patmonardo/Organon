# MVC as a language

What can Oculus say about MVC before it encounters Contacts?

The [language Model](../../src/collections/dataset/lab/mvc.rs) gives a field
a value type, a semantic kind, a maximum length and two independent flags.
It also licenses a vocabulary of procedures. The Model can be saved and
reopened without a business record or a database.

Compare two programs written against that Model.

| Program | Declaration | Capabilities |
| --- | --- | --- |
| [Contacts](../../../model/examples/business-forms/contact.gdsl) | `email: string as email max 254 unique` | List, search, create, edit, delete |
| [Depot directory](directory.gdsl) | `manager?: string as email max 254` | List, search |

Both fields hold strings and use email validation. The programmer chooses
the name, whether the field is required and whether storage must enforce
uniqueness. The directory uses an email field without a field named
`email`. Its Form describes the record even when no editor is requested.

## From a requirement to a rule

Every Contact must have an email address. Two Contacts with the same
normalized email must have the same identity. These are separate claims.
For a first-order reading, let `Email(c, e)` relate a Contact to its stored,
normalized email.

```text
∀c (Contact(c) → ∃e Email(c, e))
∀c ∀d ∀e ((Contact(c) ∧ Contact(d) ∧ Email(c, e) ∧ Email(d, e)) → c = d)
```

The required string and email validator check one submission. The unique
index checks a relation across rows. This reading explains the two
enforcement sites. The lab starts from explicit GDSL. Natural-language
interpretation and first-order proof remain design work.

## How generation works

1. The [MVC architecture](mvc.gdsl) declares field types, semantic kinds,
   procedures and components. In this lab a `derive` declaration names a
   component on the left and its providers on the right. The
   [Kernel](../../src/collections/dataset/lab/mvc.rs) checks each component's
   minimum inputs and their order. It constructs the MeaningSchema and
   MetaFrame. Oculus evaluates the dependency graph and the driver saves
   the language Dataset.
2. The [driver](main.rs) reopens that Dataset. `Kernel.Program` prepares
   `MVC.Program` from the [Contact source](../../../model/examples/business-forms/contact.gdsl).
   Oculus judges field and Plan declarations. Changing `email: string` to
   `email: number` refuses that field and four dependent Plans. Delete
   uses only the route-bound ID. The refusal is recorded and emission stops.
3. `Kernel.Form` builds `MVC.Form` with the admitted record and the
   [Kernel Shape](../../src/form/program.rs). A read-only program can stop here.
4. The [renderer](typescript.rs) applies the selected Agent components to
   the saved record. `Agent.Zod` generates the data schema first.
   The [patterns](templates), [Model Graphics](../../../model/src/graphics/README.md)
   and original Dashboard sources supply the
   Prisma, React and Next.js components. The driver records their exact
   text and dependencies in `MVC.TypeScript`, then writes the verified files.
   Removing `Agent.Context` from the architecture omits the context route.

The generator implements the original Dashboard Customer and Invoice
pattern. See the [Contact walkthrough](../../../model/examples/business-forms/README.md#follow-one-field).
The transactional table needs List, Create, Edit and Delete. Search is
optional. List uses ten rows per page and sorts by the first field.
Optional strings default to the empty string. The PostgreSQL target
refuses optional unique strings until a storage policy is defined.

The implementations of the component rules, templates and stage driver
are handwritten. Oculus evaluates the supplied rules. Admission of a
source artifact alone establishes neither TypeScript correctness nor
transactional behavior. The application checks below exercise those claims.

## Run and inspect

From the repository root, use a fresh directory for each Dataset.
The output directories include a hidden `.frame` folder.

```bash
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -p gds --example dataset_mvc
mvc=target/debug/examples/dataset_mvc
src=gds/examples/dataset_mvc
study=$(mktemp -d)
"$mvc" --init "$study/language" "$src/mvc.gdsl"
"$mvc" --form "$study/language" "$src/directory.gdsl" "$study/directory"
"$mvc" --generate "$study/language" model/examples/business-forms/contact.gdsl "$study/contact"
"$mvc" --inspect "$study/contact"
```

## Verify the example

The [Rust tests](tests.rs) compare shared components byte for byte with
the sources in [the Agent component map](form_target.rs). They also check
a changed program, vocabulary, component graph and output set, a refused type and a changed file.
The [TypeScript checks](../../../model/examples/business-forms/check.test.ts)
exercise the generated form, Agent context and controller. The database test
uses its own disposable PostgreSQL cluster.

```bash
CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked -p gds --example dataset_mvc
cd model/examples/business-forms
corepack pnpm typecheck
corepack pnpm test:db
```
