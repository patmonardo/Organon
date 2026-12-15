# Getting started with @organon/model

From the workspace root, install dependencies with `corepack pnpm install`.
Use Node 22.12 or later in the 22.x series for the dashboard.

## Inspect the Model

Run the [local dashboard](../examples/dashboard/README.md) on Linux with the
PostgreSQL client and server tools installed.

```sh
corepack pnpm --filter dashboard-v4 run demo
```

Open [Model & Features](http://127.0.0.1:3000/contacts/design) and compare
the [Contact form](http://127.0.0.1:3000/contacts/create) with its
[Agent context](http://127.0.0.1:3000/contacts/schema). Both start from the
same [declaration](../examples/dashboard/app/data/schema/contact.ts).

## Check the package

```sh
corepack pnpm --filter @organon/model run test
corepack pnpm --filter @organon/model run build
```

The test command builds the Logic and Task dependencies. Model tests run
without a database. The dashboard has its own [database tests](../examples/dashboard/scripts/test-db.sh)
that use a temporary database in the running demo's private PostgreSQL cluster.
