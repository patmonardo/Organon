//! Bind the admitted business concepts to the original Dashboard components.
//! Shared files are embedded at build time. Every specialization checks the
//! expected source boundary so a changed upstream pattern fails visibly.
use super::{study, *};
use design::{Design, Entity};
use std::fmt::Write;

macro_rules! original {
    ($($part:literal),+) => { include_str!(concat!("../../../../model/dashboard/app/", $($part),+)) };
}
macro_rules! shared {
    ($files:ident, $($path:literal),+ $(,)?) => { $(
        $files.insert(concat!("app/",$path).into(),original!($path).into());
    )+ };
}

fn replace(text: &mut String, old: &str, new: &str) -> Result<()> {
    if text.matches(old).count() != 1 {
        return Err(format!("Dashboard pattern changed at {old:?}").into());
    }
    *text = text.replacen(old, new, 1);
    Ok(())
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Result<&'a str> {
    let (_, rest) = text
        .split_once(start)
        .ok_or_else(|| format!("Missing Dashboard pattern {start:?}"))?;
    Ok(rest
        .split_once(end)
        .ok_or_else(|| format!("Missing Dashboard boundary {end:?}"))?
        .0)
}

// Retain the authored React controls, customer lookup and default values.
// Reorder the controls and their section identifiers as a single operation.
fn form(source: &str, entity: &Entity) -> Result<String> {
    let mut text = source.to_owned();
    let ids = between(source, "fieldIds: [", "]")?;
    let fields = between(source, "      fields: [\n", "      ],\n      state:")?;
    let mut ordered = String::new();
    for field in &entity.fields {
        let key = &field.id;
        let start = format!("        {{\n          id: \"{key}\",\n");
        let body = between(fields, &start, "\n        },")?;
        ordered.push_str(&start);
        if let Some(max) = field.max_length {
            writeln!(ordered, "          maxLength: {max},")?;
        }
        writeln!(ordered, "{body}\n        }},")?;
    }
    replace(&mut text, fields, &ordered)?;
    replace(
        &mut text,
        ids,
        &entity
            .fields
            .iter()
            .map(|f| format!("\"{}\"", f.id))
            .collect::<Vec<_>>()
            .join(", "),
    )?;
    Ok(text)
}

fn without_delete(text: &mut String, signature: &str) -> Result<()> {
    let start = text
        .find(signature)
        .ok_or("Missing Dashboard delete method")?;
    let end = start
        + text[start..]
            .find("\n  }\n")
            .ok_or("Unclosed Dashboard delete method")?
        + 5;
    text.replace_range(start..end, "");
    Ok(())
}

fn editor(design: &Design, name: &str) -> Result<Files> {
    let entity = &design.entities[name];
    let mut files = Files::new();
    macro_rules! bindings {
        ($id:literal,$route:literal) => {{
            macro_rules! page {
                ($p:literal) => {
                    files.insert(
                        concat!("app/(controller)/", $route, "/", $p).into(),
                        original!("(controller)/", $route, "/", $p).into(),
                    );
                };
            }
            page!("page.tsx");
            page!("create/page.tsx");
            page!("[id]/edit/page.tsx");
            page!("[id]/edit/not-found.tsx");
            page!("actions/create.tsx");
            page!("actions/update.tsx");
            page!("actions/cancel.tsx");
            page!("error.tsx");
            if entity.deletes() {
                page!("actions/delete.tsx");
                page!("[id]/delete/page.tsx");
            }
            files.insert(
                concat!("app/view/", $id, ".ts").into(),
                original!("view/", $id, ".ts").into(),
            );
            files.insert(
                concat!("app/graphics/form/", $id, ".ts").into(),
                form(original!("graphics/form/", $id, ".ts"), entity)?,
            );
            (
                original!("model/", $id, ".ts").to_owned(),
                original!("controller/", $id, ".tsx").to_owned(),
                original!("graphics/table/", $id, ".tsx").to_owned(),
            )
        }};
    }
    let (mut model, mut controller, mut table) = if name == "Customer" {
        // Agent.Invoices reuses the Customer avatar through Agent.Customers.
        shared!(
            files,
            "graphics/schema/image.ts",
            "graphics/image/image.ts",
            "graphics/image/avatar.ts",
            "graphics/image/customer.ts",
            "graphics/image/renderer.tsx",
        );
        let mut schema = original!("data/schema/customer.ts").to_owned();
        let mut graphics = original!("graphics/schema/customer.ts").to_owned();
        for field in &entity.fields {
            let key = &field.id;
            let Some(limit) = field.max_length else {
                continue;
            };
            let input = format!("{key}: z.string().trim()");
            replace(&mut schema, &input, &format!("{input}.max({limit})"))?;
        }
        replace(
            &mut graphics,
            "  required: z.boolean().default(false),",
            "  required: z.boolean().default(false),\n  maxLength: z.int().positive().optional(),",
        )?;
        files.insert("app/data/schema/customer.ts".into(), schema);
        files.insert("app/graphics/schema/customer.ts".into(), graphics);
        bindings!("customer", "customers")
    } else {
        shared!(
            files,
            "data/schema/invoice.ts",
            "graphics/schema/invoice.ts",
            "(controller)/invoices/status.tsx"
        );
        bindings!("invoice", "invoices")
    };
    let id = name.to_lowercase();
    let plan_import = "import { requirePlan } from '@data/business-program';\n";
    let list = format!("requirePlan('{id}', 'list')");
    let size = format!("{list}.pageSize");
    controller.insert_str(0, plan_import);
    for (signature, operation) in [
        ("createForm(): Promise<ReactNode> {", "'create'"),
        ("editForm(id: string): Promise<ReactNode> {", "'edit'"),
        (
            "save(id: string | null, form: FormData) {",
            "id === null ? 'create' : 'edit'",
        ),
    ] {
        replace(
            &mut controller,
            signature,
            &format!("{signature}\n    requirePlan('{id}', {operation});"),
        )?;
    }
    if entity.deletes() {
        let signature = format!("delete{name}(id: string): Promise<void> {{");
        replace(
            &mut controller,
            &signature,
            &format!("{signature}\n    requirePlan('{id}', 'delete');"),
        )?;
    }
    let (end, order) = if name == "Customer" {
        replace(
            &mut controller,
            "pageSize: 10",
            &format!("pageSize: {size}"),
        )?;
        replace(
            &mut controller,
            "this.totalPages(10, query)",
            &format!("this.totalPages({size}, query)"),
        )?;
        ("function saveFailure", "orderBy: { name: 'asc' },")
    } else {
        replace(
            &mut controller,
            "getLatestWithCustomers(5)",
            "getLatestWithCustomers()",
        )?;
        replace(
            &mut model,
            "limit = 5",
            "limit = requirePlan('invoice', 'latest').limit",
        )?;
        ("export class InvoiceModel", "orderBy: { date: \"desc\" },")
    };
    // The original Customer selector and Latest report have their own order.
    let start = model
        .find(&format!("function {id}Filter("))
        .ok_or("Missing query filter")?;
    let stop = model.find(end).ok_or("Missing query boundary")?;
    model.replace_range(start..stop, &format!("const list = {list};\n\n"));
    if name == "Invoice" {
        replace(
            &mut model,
            "  InvoiceStatusSchema,\n  parseAmountInCents,\n",
            "",
        )?;
    }
    model.insert_str(
        0,
        &format!("{plan_import}import {{ {id}Filter }} from './filter';\n"),
    );
    let start = model
        .find("static async findAll(")
        .ok_or("Missing list operation")?;
    let at = model[start..].find(order).ok_or("Missing list order")? + start;
    model.replace_range(
        at..at + order.len(),
        "orderBy: [{ [list.orderBy.featureId]: list.orderBy.direction }, { id: 'asc' }],",
    );
    model = model.replace("pageSize = 10", "pageSize = list.pageSize");
    controller = controller.replace("pageSize = 10", &format!("pageSize = {size}"));
    if !entity.deletes() {
        without_delete(&mut model, "  static async delete(")?;
        without_delete(&mut controller, &format!("  static async delete{name}("))?;
        replace(
            &mut table,
            "        { id: \"delete\", type: \"delete\", label: \"Delete\", icon: \"trash\", variant: \"danger\" },\n",
            "",
        )?;
        let branch = "          } else if (action.type === \"delete\") {\n";
        let link = between(&table, branch, "\n")?;
        let obsolete = format!("{branch}{link}\n");
        replace(&mut table, &obsolete, "")?;
    }
    files.insert(format!("app/model/{id}.ts"), model);
    files.insert(format!("app/controller/{id}.tsx"), controller);
    files.insert(format!("app/graphics/table/{id}.tsx"), table);
    Ok(files)
}

fn overview(design: &Design) -> Result<Files> {
    let mut files = Files::new();
    shared!(
        files,
        "graphics/card/card.tsx",
        "graphics/style/skeletons.tsx",
        "model/dashboard.ts",
        "view/dashboard.ts",
        "controller/dashboard.tsx",
        "(controller)/dashboard/loading.tsx"
    );
    let import = "import { requirePlan } from '@data/business-program';\n";
    let dashboard = files.get_mut("app/model/dashboard.ts").unwrap();
    dashboard.insert_str(0, import);
    replace(dashboard, "const prisma = getPrisma();", "requirePlan('customer', 'count');\n    requirePlan('invoice', 'totals');\n    const prisma = getPrisma();")?;
    let source = original!("(controller)/dashboard/page.tsx");
    let (header, _) = source
        .split_once("      {/* Cards row */}")
        .ok_or("Missing overview header")?;
    let mut page = header.to_owned();
    page.push_str("      <div className=\"grid gap-6 grid-cols-1 md:grid-cols-2 mb-6\">\n");
    for panel in &design.panels {
        let (skeleton, component) = match panel.as_str() {
            "Totals" => ("CardsSkeleton", "DashboardController.displayCards"),
            "Revenue" => ("RevenueChartSkeleton", "RevenueController.displayChart"),
            "Latest" => ("LatestInvoicesSkeleton", "InvoiceController.latestInvoices"),
            _ => return Err("Unknown overview panel".into()),
        };
        if panel == "Totals" {
            page.push_str("        <div className=\"col-span-full grid gap-6 grid-cols-1 sm:grid-cols-2 xl:grid-cols-4\">\n");
        }
        writeln!(page,"        <Suspense fallback={{<{skeleton} />}}>\n          <{component} />\n        </Suspense>")?;
        if panel == "Totals" {
            page.push_str("        </div>\n");
        }
    }
    page.push_str("      </div>\n    </main>\n  );\n}\n");
    files.insert("app/(controller)/dashboard/page.tsx".into(), page);
    Ok(files)
}

fn navigation(design: &Design) -> Result<Files> {
    let mut files = Files::new();
    shared!(
        files,
        "(controller)/layout.tsx",
        "graphics/list/sidenav.tsx",
        "graphics/schema/link.ts",
        "graphics/schema/list.ts",
        "graphics/list/link.tsx",
        "graphics/list/items.tsx",
        "graphics/list/list.tsx",
        "graphics/list/render.tsx",
        "graphics/style/logo.tsx"
    );
    let mut layout = original!("layout.tsx").to_owned();
    replace(
        &mut layout,
        "Run graph algorithms, monitor jobs, and inspect Organon forms and records.",
        "Business overview, contacts, customers and invoices.",
    )?;
    files.insert("app/layout.tsx".into(), layout);
    let source = original!("graphics/list/navlinks.tsx");
    let mut nav = source.to_owned();
    let groups = between(source, "const groups = [\n", "\n];")?;
    let mut group = String::from("  { title: 'Business demo', collapsible: false, items: [\n");
    for route in &design.navigation {
        if route == "Revenue" {
            writeln!(
                group,
                "    {{ name: 'Revenue', href: '/revenue', icon: ChartBarIcon }},"
            )?;
            continue;
        }
        let label = if route == "Overview" {
            route.clone()
        } else {
            format!("{route}s")
        };
        let item = groups
            .lines()
            .find(|line| line.contains(&format!("name: '{label}'")))
            .ok_or_else(|| format!("Missing navigation link for {label}"))?;
        writeln!(group, "{item}")?;
    }
    group.push_str("  ] },");
    let study = design.targets.contains_key("Agent.Study");
    let gallery = design.targets.contains_key("Agent.Gallery");
    if study || gallery {
        group.push_str("\n  { title: 'Design', collapsible: false, items: [\n");
        if study {
            group.push_str("    { name: 'Business models', href: '/dashboard/design', icon: RectangleStackIcon },\n");
        }
        if gallery {
            group.push_str("    { name: 'Component gallery', href: '/dashboard/components', icon: PuzzlePieceIcon },\n");
        }
        group.push_str("  ] },");
    }
    replace(&mut nav, groups, &group)?;
    files.insert("app/graphics/list/navlinks.tsx".into(), nav);
    Ok(files)
}

fn storage(schema: &mut String) -> Result<()> {
    // Keep the generated Contact model. Compose only the three business
    // tables and their relation, excluding the unrelated User table.
    schema.push_str("\nenum InvoiceStatus {\n  PENDING\n  PAID\n  OVERDUE\n  DRAFT\n}\n");
    for name in ["Customer", "Invoice", "Revenue"] {
        writeln!(
            schema,
            "\nmodel {name} {{\n  id String @id @default(uuid())"
        )?;
        // Preserve database column order when a designer moves a control.
        for (key, _) in design::ports(name)? {
            let field = key.trim_end_matches('?');
            let ty = match (name, field) {
                ("Customer", "name") => "String",
                ("Customer", "email") => "String @unique",
                ("Customer", "imageUrl") => "String?",
                ("Invoice", "customerId") => "String",
                ("Invoice", "status") => "InvoiceStatus @default(PENDING)",
                ("Invoice", "date") => "DateTime @default(now())",
                ("Invoice", "amount") | ("Revenue", "revenue" | "expenses") => "Int",
                ("Revenue", "month") => "DateTime",
                _ => return Err(format!("No storage projection for {name}.{field}").into()),
            };
            writeln!(schema, "  {field} {ty}")?;
        }
        if name == "Customer" {
            schema.push_str("  invoices Invoice[]\n");
        }
        if name == "Invoice" {
            schema.push_str("  customer Customer @relation(fields: [customerId], references: [id], onDelete: Restrict)\n");
        }
        if name != "Revenue" {
            schema.push_str(
                "  createdAt DateTime @default(now())\n  updatedAt DateTime @updatedAt\n",
            );
        }
        schema.push_str("}\n");
    }
    Ok(())
}

pub fn extend(
    components: &mut BTreeMap<String, Files>,
    design: &Design,
    spec: &serde_json::Value,
) -> Result<()> {
    let schema = components
        .get_mut("Agent.Prisma")
        .and_then(|files| files.get_mut("prisma/schema.prisma"))
        .ok_or("Missing Prisma component")?;
    storage(schema)?;
    let home = components
        .get_mut("Agent.Next")
        .and_then(|files| files.get_mut("app/page.tsx"))
        .ok_or("Missing Next component")?;
    replace(home, "/contacts", "/dashboard")?;
    components.insert("Agent.Customers".into(), editor(design, "Customer")?);
    components.insert("Agent.Invoices".into(), editor(design, "Invoice")?);
    components.insert("Agent.Overview".into(), overview(design)?);
    components.insert("Agent.Navigation".into(), navigation(design)?);
    components.insert("Agent.Business".into(), study::program(spec)?);
    if design.targets.contains_key("Agent.Study") {
        components.insert("Agent.Study".into(), study::pages());
    }
    let mut revenue = study::revenue();
    shared!(
        revenue,
        "graphics/schema/revenue.ts",
        "graphics/chart/revenue.tsx",
        "controller/revenue.tsx"
    );
    components.insert("Agent.Revenue".into(), revenue);
    let context = components
        .get_mut("Agent.Context")
        .ok_or("Missing context")?;
    let contact = context
        .remove("app/context/route.ts")
        .ok_or("Missing Contact context")?;
    context.insert("app/(controller)/contacts/context/route.ts".into(), contact);
    components.get_mut("Agent.Business").unwrap().insert("app/context/route.ts".into(),
        "import { agent } from '@controller/business';\nexport function GET() { return Response.json(agent().toContext()); }\n".into());
    Ok(())
}
