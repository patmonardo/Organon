# Organon Dashboard MVC

The [Organon Dashboard](../dashboard/README.md) keeps its routes, persistence
and rendering inside the application. Start with these two paths.

## Reading totals

The [dashboard route](../dashboard/app/(controller)/dashboard/page.tsx)
calls the [controller](../dashboard/app/controller/dashboard.tsx).
The [model](../dashboard/app/model/dashboard.ts) reads customer and
invoice totals in a PostgreSQL transaction. The [view](../dashboard/app/view/dashboard.ts)
formats cents as dollars and supplies card properties. A failed read displays
an unavailable message.

## Saving a Contact

The [server action](../dashboard/app/(controller)/contacts/actions.ts)
passes the bound record ID and form data to the [controller](../dashboard/app/controller/contact.ts).
The [shared save function](../dashboard/app/controller/record.ts)
extracts only declared fields and validates them before the
[model](../dashboard/app/model/contact.ts) calls Prisma. A rejected
save returns the submitted values with field or form errors. The
[React form](../dashboard/app/graphics/form/record.tsx) displays
those errors and keeps the draft available for correction.
