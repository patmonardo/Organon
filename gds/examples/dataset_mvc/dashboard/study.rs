use super::*;

// One implementation per component. Next route files supply only a Model id.
macro_rules! template {
    ($files:ident, $path:literal, $template:literal) => {
        $files.insert(
            concat!("app/", $path).into(),
            include_str!(concat!("templates/", $template, ".in")).into(),
        );
    };
}

pub fn program(spec: &serde_json::Value) -> Result<Files> {
    let mut files = Files::new();
    files.insert(
        "app/data/business.json".into(),
        serde_json::to_string_pretty(spec)?,
    );
    template!(files, "data/schema/business.ts", "business-schema.ts");
    template!(files, "data/business-program.ts", "business-program.ts");
    template!(files, "model/filter.ts", "filter.ts");
    template!(files, "controller/business.ts", "business-controller.ts");
    Ok(files)
}

pub fn revenue() -> Files {
    let mut files = Files::new();
    template!(files, "(controller)/revenue/page.tsx", "revenue.tsx");
    template!(files, "data/schema/revenue.ts", "revenue-schema.ts");
    template!(files, "model/revenue.ts", "revenue-model.ts");
    files
}

pub fn pages() -> Files {
    let mut files = Files::new();
    template!(files, "graphics/design/model.tsx", "model.tsx");
    template!(files, "graphics/design/trace.tsx", "trace.tsx");
    template!(files, "graphics/design/navigation.tsx", "navigation.tsx");
    template!(
        files,
        "(controller)/dashboard/design/page.tsx",
        "overview.tsx"
    );

    for (id, route) in [
        ("contact", "contacts"),
        ("customer", "customers"),
        ("invoice", "invoices"),
        ("revenue", "revenue"),
    ] {
        for (path, source) in [
            ("layout.tsx", include_str!("templates/layout.tsx.in")),
            (
                "design/page.tsx",
                include_str!("templates/design-page.tsx.in"),
            ),
            (
                "trace/page.tsx",
                include_str!("templates/trace-page.tsx.in"),
            ),
            (
                "schema/route.ts",
                include_str!("templates/schema-route.ts.in"),
            ),
            (
                "trace/context/route.ts",
                include_str!("templates/context-route.ts.in"),
            ),
        ] {
            files.insert(
                format!("app/(controller)/{route}/{path}"),
                source.replace("{{model}}", id),
            );
        }
    }
    files
}
