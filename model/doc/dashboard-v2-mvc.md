# Organon Dashboard MVC

The [Organon Dashboard](../workbench/README.md) keeps its routes, persistence
and rendering inside the application. Start with these two paths.

## Reading totals

The [dashboard route](../workbench/app/(controller)/dashboard/page.tsx)
calls the [controller](../workbench/app/controller/dashboard.tsx).
The [model](../workbench/app/model/dashboard.ts) reads customer and
invoice totals in a PostgreSQL transaction. The [view](../workbench/app/view/dashboard.ts)
formats cents as dollars and supplies card properties. A failed read displays
an unavailable message.

## Saving a Contact

The [server action](../workbench/app/(controller)/contacts/actions.ts)
passes the bound record ID and form data to the [controller](../workbench/app/controller/contact.ts).
The [shared save function](../workbench/app/controller/record.ts)
extracts only declared fields and validates them before the
[model](../workbench/app/model/contact.ts) calls Prisma. A rejected
save returns the submitted values with field or form errors. The
[React form](../workbench/app/graphics/form/record.tsx) displays
those errors and keeps the draft available for correction.
