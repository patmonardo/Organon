//! The gallery can inspect only selected UI files from the generated target.
//! Never resolve a filename supplied by the browser or read an installed app.
use super::*;

pub fn binding(id: &str) -> Result<(&'static str, &'static [&'static str])> {
    Ok(match id {
        "Button" => ("Agent.Table", &["button/renderer.tsx", "schema/button.ts"]),
        "Link" => ("Agent.Navigation", &["list/link.tsx", "schema/link.ts"]),
        "List" => (
            "Agent.Navigation",
            &[
                "list/render.tsx",
                "list/items.tsx",
                "list/list.tsx",
                "schema/list.ts",
                "list/link.tsx",
                "schema/link.ts",
            ],
        ),
        "Card" => ("Agent.Overview", &["card/card.tsx"]),
        "ContactForm" => (
            "Agent.Form",
            &[
                "form/contact.ts",
                "form/record.tsx",
                "schema/contact.ts",
                "form/renderer.tsx",
                "form/field.tsx",
            ],
        ),
        "RevenueChart" => ("Agent.Revenue", &["chart/revenue.tsx", "schema/revenue.ts"]),
        "ContactTable" => (
            "Agent.Table",
            &["table/contact.tsx", "table/renderer.tsx", "schema/table.ts"],
        ),
        _ => return Err(format!("Unknown gallery component {id}").into()),
    })
}

pub fn pages(
    selection: &[String],
    providers: &[String],
    components: &BTreeMap<String, Files>,
) -> Result<Files> {
    let mut entries = vec![];
    for id in selection {
        let (provider, paths) = binding(id)?;
        if !providers.iter().any(|p| p == provider) {
            return Err(format!("Gallery requires {provider} for {id}").into());
        }
        let mut sources = vec![];
        for path in paths {
            let file = format!("app/graphics/{path}");
            let text = components
                .get(provider)
                .and_then(|files| files.get(&file))
                .ok_or_else(|| format!("{provider} did not generate {file}"))?;
            sources.push(json!({"path":file,"text":text}));
        }
        entries.push(json!({"id":id, "provider":provider, "sources":sources}));
    }
    let mut files = Files::new();
    files.insert(
        "app/data/gallery.json".into(),
        serde_json::to_string_pretty(&json!({"entries":entries, "providers": providers}))?,
    );
    macro_rules! template {
        ($path:literal, $name:literal) => {
            files.insert(
                concat!("app/", $path).into(),
                include_str!(concat!("templates/gallery/", $name, ".in")).into(),
            );
        };
    }
    template!("data/schema/gallery.ts", "schema.ts");
    template!("model/gallery.ts", "model.ts");
    template!("graphics/gallery/inspector.tsx", "inspector.tsx");
    template!("graphics/gallery/review.tsx", "review.tsx");
    template!("graphics/gallery/controls.tsx", "controls.tsx");
    template!("graphics/gallery/contacts.tsx", "contacts.tsx");
    template!("graphics/gallery/navigation.tsx", "navigation.tsx");
    template!("graphics/gallery/gallery.tsx", "gallery.tsx");
    template!("(controller)/dashboard/components/page.tsx", "page.tsx");
    Ok(files)
}
