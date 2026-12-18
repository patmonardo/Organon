//! Dashboard components selected by the MVC architecture.
use gds::collections::dataset::lab::mvc::Record;
use std::{collections::BTreeMap, fmt::Write};

pub type Files = BTreeMap<String, String>;

// Embed the original Dashboard sources at build time. The scaffold runs without
// loading a Dashboard application, package, server or database.
macro_rules! dashboard {
    ($path:literal) => {
        include_str!(concat!("../../../model/dashboard/app/", $path))
    };
}

fn title(id: &str) -> String {
    let mut label = id.to_owned();
    label[..1].make_ascii_uppercase();
    label
}

// A composed dashboard gets its root layout from Agent.Navigation.
pub enum Target {
    Standalone,
    Dashboard,
}

pub fn render(
    record: &Record,
    components: &[String],
    target: Target,
) -> Result<Vec<(String, Files)>, String> {
    // The editor target is narrower than the language. Keep unsupported
    // declarations out of emitted code, including server-managed columns.
    for field in &record.fields {
        if field.datatype != "string"
            || !matches!(field.kind.as_str(), "text" | "email" | "address")
            || matches!(field.id.as_str(), "id" | "createdAt" | "updatedAt")
        {
            return Err(format!("Unsupported Dashboard field {}", field.id));
        }
    }
    let name = &record.concept;
    let id = format!("{}{}", name[..1].to_ascii_lowercase(), &name[1..]);
    let module = &record.module;
    let route = module.rsplit('.').next().unwrap();
    let heading = title(route);
    if matches!(
        id.as_str(),
        "base" | "form" | "table" | "record" | "button" | "constructor"
    ) || route == "context"
    {
        return Err("Name conflicts with Dashboard infrastructure".into());
    }
    let mut fields = String::new();
    let mut plans = String::new();
    for field in &record.fields {
        let unique = if field.unique { ", unique: true" } else { "" };
        writeln!(fields, "    {{ modelId: '{id}', id: '{}', label: '{}', kind: '{}', required: {}{unique}, maxLength: {} }},",
            field.id, title(&field.id), field.kind, field.required, field.max_length).unwrap();
    }
    for plan in &record.plans {
        let options = match plan.as_str() {
            "list" => format!(
                ", pageSize: 10, orderBy: {{ featureId: '{}', direction: 'asc' }}",
                record.fields[0].id
            ),
            "search" => {
                let fields = record
                    .fields
                    .iter()
                    .map(|f| format!("'{}'", f.id))
                    .collect::<Vec<_>>();
                format!(", featureIds: [{}]", fields.join(", "))
            }
            _ => String::new(),
        };
        writeln!(
            plans,
            "    {{ modelId: '{id}', id: '{plan}', label: '{}'{options} }},",
            title(plan)
        )
        .unwrap();
    }
    if components.iter().any(|c| c == "Agent.Controller")
        && !components.iter().any(|c| c == "Agent.Next")
    {
        return Err("The Dashboard controller requires the Next action bindings".into());
    }
    if components.iter().any(|c| c == "Agent.Table") {
        for required in ["list", "create", "edit", "delete"] {
            if !record.plans.iter().any(|p| p == required) {
                return Err(format!(
                    "The transactional Dashboard template requires {required}"
                ));
            }
        }
    }
    if record
        .plans
        .iter()
        .any(|p| !matches!(p.as_str(), "list" | "search" | "create" | "edit" | "delete"))
    {
        return Err("Unsupported Dashboard operation".into());
    }

    let mut values = String::new();
    let mut errors = String::new();
    let mut input = String::new();
    let mut editors = String::new();
    let mut columns = String::new();
    let mut ids = vec![];
    let mut unique = vec![];
    let mut controls = vec![];
    for field in &record.fields {
        let key = &field.id;
        let label = title(key);
        let max = field.max_length;
        let control = if field.kind == "address" {
            "textarea"
        } else {
            &field.kind
        };
        let quoted = format!(r#""{key}""#);
        ids.push(quoted.clone());
        if field.unique {
            if !field.required {
                return Err(format!(
                    "Optional unique field {key} needs a nullable storage policy"
                ));
            }
            unique.push(quoted);
        }
        let quoted_control = format!(r#""{control}""#);
        if !controls.contains(&quoted_control) {
            controls.push(quoted_control);
        }
        let required = field.required;
        let mut rule = format!("z.string().max({max})");
        if required {
            write!(rule, r#".min(1, "{label} is required")"#).unwrap();
        }
        if field.kind == "email" {
            rule.push_str(r#".email("Enter a valid email address")"#);
            if !required {
                rule.push_str(r#".or(z.literal(""))"#);
            }
        }
        writeln!(values, "  {key}: {rule},").unwrap();
        writeln!(errors, "    {key}: z.array(z.string()).optional(),").unwrap();
        let normalize = if field.kind == "email" {
            ".toLowerCase()"
        } else {
            ""
        };
        let default = if required { "" } else { r#".default("")"# };
        writeln!(
            input,
            "  {key}: z.string().trim(){normalize}.pipe({name}Schema.shape.{key}){default},"
        )
        .unwrap();
        let suffix = if required { "" } else { " (optional)" };
        writeln!(editors, r#"        {{ id: "{key}", type: "{control}", label: "{label}{suffix}", required: {required}, maxLength: {max}, defaultValue: isCreate ? "" : this.{id}?.{key} ?? "" }},"#).unwrap();
        let attr = if field.unique {
            "   @unique"
        } else if !required {
            r#"   @default("")"#
        } else {
            ""
        };
        writeln!(columns, "  {key:9} String{attr}").unwrap();
    }
    let bind = |template: &str| {
        template
            .replace("{{model}}", name)
            .replace("{{id}}", &id)
            .replace("{{module}}", module)
            .replace("{{route}}", route)
            .replace("{{heading}}", &heading)
            .replace("{{first}}", &record.fields[0].id)
    };
    let mut result = Vec::new();
    for component in components {
        let mut files = super::form_target::shared(component);
        macro_rules! shared {
            ($($path:literal),+) => { $(files.insert(concat!("app/", $path).into(), dashboard!($path).into());)+ };
        }
        macro_rules! pattern {
            ($path:literal, $template:literal $(, $key:literal => $value:expr)*) => {{
                let source = bind(include_str!(concat!("templates/", $template, ".in")))
                    $(.replace(concat!("{{", $key, "}}"), $value))*;
                files.insert(bind($path), source);
            }};
        }
        match component.as_str() {
            "Kernel.Program" | "Kernel.Form" => continue,
            "Agent.Zod" => {
                pattern!("app/data/schema/{{id}}.ts", "schema.ts", "values" => &values, "errors" => &errors, "input" => &input);
            }
            "Agent.Record" => {
                pattern!("app/data/{{id}}-program.ts", "record.ts", "fields" => &fields, "plans" => &plans);
            }
            "Agent.Prisma" => {
                shared!("model/base.ts");
                files.insert(
                    "app/data/client.ts".into(),
                    dashboard!("data/client.ts")
                        .replace("dashboardPrisma", "businessFormsPrisma")
                        .replace("the dashboard demo", "pnpm demo"),
                );
                pattern!("app/model/{{id}}.ts", "model.ts", "unique" => &unique.join(", "));
                pattern!("prisma/schema.prisma", "schema.prisma", "columns" => &columns);
            }
            "Agent.Form" => {
                pattern!("app/graphics/schema/{{id}}.ts", "graphics.ts", "controls" => &controls.join(", "));
                pattern!("app/graphics/form/{{id}}.ts", "form.ts", "ids" => &ids.join(", "), "editors" => &editors);
            }
            "Agent.Table" => {
                shared!(
                    "globals.css",
                    "graphics/schema/table.ts",
                    "graphics/table/table.tsx",
                    "graphics/table/adapter.tsx",
                    "graphics/table/renderer.tsx",
                    "graphics/search/search.tsx",
                    "graphics/list/pagination.tsx",
                    "graphics/button/renderer.tsx",
                    "graphics/schema/button.ts"
                );
                pattern!("app/graphics/table/{{id}}.tsx", "table.tsx");
            }
            "Agent.View" => {
                pattern!("app/view/{{id}}.ts", "view.ts");
            }
            "Agent.Controller" => {
                pattern!("app/controller/{{id}}.tsx", "controller.tsx");
            }
            "Agent.Next" => {
                if matches!(target, Target::Standalone) {
                    pattern!("app/layout.tsx", "layout.tsx");
                    pattern!("app/styles.css", "styles.css");
                }
                // Specialize the original Customer page and action signatures.
                macro_rules! route_file {
                    ($($path:literal),+) => { $(
                        let template = include_str!(concat!("../../../model/dashboard/app/(controller)/customers/", $path))
                            .replace("Customers", "{{heading}}").replace("customers", "{{route}}")
                            .replace("Customer", "{{model}}").replace("customer", "{{id}}");
                        files.insert(format!("app/(controller)/{route}/{}", $path), bind(&template));
                    )+ };
                }
                route_file!(
                    "page.tsx",
                    "create/page.tsx",
                    "[id]/edit/page.tsx",
                    "actions/create.tsx",
                    "actions/update.tsx",
                    "actions/delete.tsx",
                    "actions/cancel.tsx"
                );
                pattern!(
                    "app/(controller)/{{route}}/[id]/delete/page.tsx",
                    "delete.tsx"
                );
                files.insert(
                    "app/page.tsx".into(),
                    bind(
                        r#"import { redirect } from "next/navigation";

export default function Page() {
  redirect("/{{route}}");
}
"#,
                    ),
                );
            }
            "Agent.Context" => {
                pattern!("app/context/route.ts", "context.ts");
            }
            _ => return Err(format!("No Dashboard implementation for {component}")),
        }
        result.push((component.clone(), files));
    }
    if result.is_empty() {
        return Err("This architecture has no Agent target".into());
    }
    Ok(result)
}
