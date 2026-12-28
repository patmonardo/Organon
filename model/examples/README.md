# Model examples

| Project | Purpose |
| --- | --- |
| [Studio](studio/README.md) | Explore the Kernel through Plugins and widgets. |

The [Directory reader](../../gds/Directory/README.md) and [Doctrine](../../gds/Doctrine/README.md) are standalone GDS tools.

From the repository root, `corepack pnpm check:examples` verifies Studio's generated Runtime and Plugins.

[Business Dashboard](business-dashboard/README.md) is a legacy installation.
Its generator is archived and its Contact design is absent. Keep any local
`app/` and `.frame/` together.

## Standalone studies

- [AppFrame preview](app-frame-preview.ts) inspects a plan without starting a job.
- [Contact referrals](contact-referrals.ts) runs PageRank on synthetic links.
- [HOL](hol.ts) emits a proposition and a version without its hypothesis.
