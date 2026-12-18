//! The original business demo has named, typed ports. Changing an amount to
//! a string must refuse its consumers, even when the React pattern exists.
use super::*;
use gds::collections::dataframe::{col, pl::NULL, when};
use gds::collections::dataset::model::MeaningSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub id: String,
    pub datatype: String,
    pub kind: String,
    pub required: bool,
    pub unique: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    pub choices: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "id", rename_all = "lowercase")]
pub enum Operation {
    List {
        #[serde(rename = "pageSize")]
        page_size: usize,
        order: String,
        direction: String,
    },
    Search {
        fields: Vec<String>,
    },
    Create,
    Edit,
    Delete,
    Monthly {
        limit: usize,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Entity {
    pub name: String,
    pub fields: Vec<Field>,
    pub plans: Vec<Operation>,
}

impl Entity {
    pub fn deletes(&self) -> bool {
        self.plans.iter().any(|p| matches!(p, Operation::Delete))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Design {
    pub entities: BTreeMap<String, Entity>,
    pub panels: Vec<String>,
    pub navigation: Vec<String>,
    #[serde(default)]
    pub gallery: Vec<String>,
    pub latest: usize,
    pub targets: BTreeMap<String, Vec<String>>,
}

fn positive(value: &str) -> Result<usize> {
    let n: usize = value.parse()?;
    if !(1..=10_000).contains(&n) {
        return Err(format!("Expected a positive size up to 10000, got {value}").into());
    }
    Ok(n)
}

pub fn derived(name: &str, inputs: &[String], text: String) -> JudgmentInput {
    let ready = inputs
        .iter()
        .fold(lit(true), |all, input| all.and(col(input).is_not_null()));
    JudgmentInput::contingent(Feature::additive(
        name,
        when(ready).then(lit(text)).otherwise(lit(NULL)),
    ))
}

// These are the contracts of the original typed Customer, Invoice and
// Revenue components. Field order and limits belong to the GDSL program.
pub(super) fn ports(name: &str) -> Result<&'static [(&'static str, &'static str)]> {
    Ok(match name {
        "Customer" => &[
            ("name", "string as text"),
            ("email", "string as email unique"),
            ("imageUrl?", "string as localImage"),
        ],
        "Invoice" => &[
            ("customerId", "Customer as select"),
            ("amount", "cents as dollars"),
            ("status", "enum as select PENDING PAID OVERDUE DRAFT"),
            ("date", "date as calendar"),
        ],
        "Revenue" => &[
            ("month", "date as month"),
            ("revenue", "cents as dollars"),
            ("expenses", "cents as dollars"),
        ],
        _ => return Err(format!("Unknown business component {name}").into()),
    })
}

pub fn prepare(folder: &FrameFolder, language: &Architecture, source: &str) -> Result<MetaFrame> {
    let program = DatasetToolChain::program_features_from_gdsl_source(source)?;
    let lines: Vec<_> = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .map(|line| line.strip_suffix(';').unwrap_or(line))
        .collect();
    if !lines.starts_with(&[
        "module business.dashboard",
        "use MVC",
        "use business.contacts",
    ]) || program.features.len() != lines.len()
    {
        return Err("Expected business.dashboard importing MVC and business.contacts".into());
    }
    let mut design = Design {
        entities: BTreeMap::new(),
        panels: vec![],
        navigation: vec![],
        gallery: vec![],
        latest: 0,
        targets: BTreeMap::new(),
    };
    let mut schema = folder
        .read_model(1)?
        .schema
        .unwrap_or_else(MeaningSchema::new);
    let mut marks = vec![
        output("dashboard_gdsl", source.into()),
        derived(
            "Contact",
            &["record".into(), "shape".into()],
            "business.contacts".into(),
        ),
    ];
    let mut lines = lines[3..].iter().copied().peekable();
    for expected in ["Customer", "Invoice", "Revenue"] {
        let Some(name) = lines.next().and_then(|l| l.strip_prefix("concept ")) else {
            return Err(format!("Expected concept {expected}").into());
        };
        if name != expected {
            return Err(format!("Expected {expected} before {name}").into());
        }
        let name = expected;
        let mut entity = Entity {
            name: name.into(),
            fields: vec![],
            plans: vec![],
        };
        let mut dependencies = Vec::new();
        while let Some(line) = lines.next_if(|l| l.starts_with("subfeature ")) {
            let (key, declaration) = line["subfeature ".len()..]
                .split_once(": ")
                .ok_or("Malformed field")?;
            let (_, rule) = ports(name)?
                .iter()
                .find(|(id, _)| *id == key)
                .ok_or_else(|| format!("Unknown field {name}.{key}"))?;
            let id = key.trim_end_matches('?').to_string();
            if entity.fields.iter().any(|f| f.id == id) {
                return Err(format!("Duplicate {name}.{id}").into());
            }
            let field = format!("{name}_{id}");
            let mut words: Vec<_> = declaration.split_whitespace().collect();
            let mut max_length = None;
            if name == "Customer" && matches!(key, "name" | "email") {
                if words.get(3) != Some(&"max") || words.len() < 5 {
                    return Err(format!("Expected max for {key}").into());
                }
                max_length = Some(positive(words[4])?);
                words.drain(3..5);
            }
            schema = schema.atoms(&field, [*rule]);
            let value = if *rule == "Customer as select" {
                when(col("Customer").is_not_null())
                    .then(lit(words.join(" ")))
                    .otherwise(lit(NULL))
            } else {
                lit(words.join(" "))
            };
            marks.push(JudgmentInput::required(
                Feature::additive(&field, value),
                FeatStruct::Dict([(field.clone(), FeatValue::text(words.join(" ")))].into()),
            ));
            dependencies.push(field);
            let [datatype, "as", kind, tail @ ..] = words.as_slice() else {
                return Err(format!("Malformed {name}.{id}").into());
            };
            entity.fields.push(Field {
                id,
                datatype: datatype.to_string(),
                kind: kind.to_string(),
                required: !key.ends_with('?'),
                unique: tail.contains(&"unique"),
                max_length,
                choices: if *datatype == "enum" {
                    tail.iter().map(|s| s.to_string()).collect()
                } else {
                    vec![]
                },
            });
        }
        if entity.fields.len() != ports(name)?.len() {
            return Err(format!("Incomplete {name} fields").into());
        }

        let mut seen = std::collections::BTreeSet::new();
        let fields = dependencies.clone();
        while let Some(line) = lines.next_if(|l| l.starts_with("procedure ")) {
            let words: Vec<_> = line.split_whitespace().skip(1).collect();
            let (op, providers) = operation(name, &words, &fields)?;
            let id = words[0];
            if !seen.insert(id) {
                return Err(format!("Duplicate {name} {id}").into());
            }
            let key = format!("{name}_{id}");
            marks.push(derived(&key, &providers, serde_json::to_string(&op)?));
            dependencies.push(key);
            entity.plans.push(op);
        }
        let required: &[&str] = if name == "Revenue" {
            &["monthly"]
        } else {
            &["list", "search", "create", "edit"]
        };
        for id in required {
            if !seen.contains(id) {
                return Err(format!("{name} requires {id}").into());
            }
        }
        marks.push(derived(
            name,
            &dependencies,
            serde_json::to_string(&entity)?,
        ));
        design.entities.insert(name.into(), entity);
    }

    let mut available = vec!["Contact", "Customer", "Invoice", "Revenue"];
    available.extend(
        language
            .components
            .iter()
            .filter(|name| name.starts_with("Agent."))
            .map(String::as_str),
    );
    for line in lines {
        let words: Vec<_> = line.split_whitespace().collect();
        let ["derive", name, "=", inputs @ ..] = words.as_slice() else {
            return Err(format!("Unexpected declaration {line}").into());
        };
        if available.contains(name) {
            return Err(format!("Duplicate {name}").into());
        }
        // The gallery names React exports. Their Agent providers belong to
        // the next stage, where we can check the actual emitted artifacts.
        if *name == "Gallery" {
            if inputs.is_empty() {
                return Err("Gallery requires at least one component".into());
            }
            for id in inputs {
                gallery::binding(id)?;
                if design.gallery.iter().any(|item| item == id) {
                    return Err(format!("Duplicate gallery component {id}").into());
                }
                design.gallery.push(id.to_string());
            }
            marks.push(derived(
                name,
                &["dashboard_gdsl".into()],
                serde_json::to_string(&design.gallery)?,
            ));
            available.push(name);
            continue;
        }
        let providers = match (*name, inputs) {
            ("Totals", ["Customer", "Invoice"]) => inputs,
            ("Latest", ["Invoice", "limit", n]) => {
                design.latest = positive(n)?;
                &inputs[..1]
            }
            ("Overview", panels)
                if !panels.is_empty()
                    && panels
                        .iter()
                        .all(|p| matches!(*p, "Totals" | "Revenue" | "Latest")) =>
            {
                design.panels = panels.iter().map(|p| p.to_string()).collect();
                panels
            }
            (
                "Business",
                ["Contact", "Customer", "Invoice", "Revenue", "Totals", "Latest", "Overview"],
            ) => inputs,
            ("Agent.Business", ["Business", "Agent.Record", "Agent.Context"])
            | (
                "Agent.Customers",
                ["Customer", "Agent.Business", "Agent.Prisma", "Agent.Form", "Agent.Table"],
            )
            | ("Agent.Invoices", ["Invoice", "Agent.Business", "Agent.Customers"])
            | ("Agent.Revenue", ["Revenue", "Agent.Business"])
            | (
                "Agent.Overview",
                ["Overview", "Agent.Business", "Agent.Invoices", "Agent.Revenue"],
            )
            | ("Agent.Navigation", ["Navigation", "Agent.Overview", "Agent.Next"])
            | (
                "Agent.Gallery",
                ["Gallery", "Agent.Navigation", "Agent.Form", "Agent.Table", "Agent.Overview", "Agent.Revenue"],
            )
            | ("Agent.Study", ["Agent.Business", "Agent.Context", "Agent.Navigation"]) => inputs,
            ("Navigation", routes)
                if routes.len() == 5
                    && ["Overview", "Contact", "Customer", "Invoice", "Revenue"]
                        .iter()
                        .all(|r| routes.contains(r)) =>
            {
                design.navigation = routes.iter().map(|p| p.to_string()).collect();
                routes
            }
            _ => return Err(format!("Invalid Dashboard composition {line}").into()),
        };
        let mut deps = vec![];
        for p in providers {
            if !available.contains(p) || deps.iter().any(|d| d == p) {
                return Err(format!("Missing or duplicate provider {p} for {name}").into());
            }
            deps.push(p.to_string());
        }
        if name.starts_with("Agent.") {
            design.targets.insert(name.to_string(), deps);
        } else {
            let value = match *name {
                "Business" => super::business::specification(&design).to_string(),
                "Latest" => json!({"limit":design.latest}).to_string(),
                _ => line.into(),
            };
            marks.push(derived(name, &deps, value));
        }
        available.push(name);
    }
    if design.navigation.is_empty() || design.latest == 0 || !available.contains(&"Totals") {
        return Err("Expected Totals, Latest, Overview and Navigation".into());
    }
    let mut roots = vec![
        "Business".into(),
        "Navigation".into(),
        "Revenue".into(),
        "Totals".into(),
        "Latest".into(),
    ];
    if !design.gallery.is_empty() {
        roots.push("Gallery".into());
    }
    if !design.targets.contains_key("Agent.Navigation") {
        return Err("The application requires an Agent.Navigation component".into());
    }
    marks.push(derived(
        "composition",
        &roots,
        serde_json::to_string(&design)?,
    ));
    Ok(folder
        .resume()?
        .then(mvc::model("MVC.Dashboard"), marks, |p| {
            p.named("compose business records and reports")
        })?
        .with_schema(schema))
}

// Qualify the actual consumers. Searching Invoice by customer.email reads
// the foreign key and the Customer Feature. Delete only takes a bound id.
fn operation(name: &str, words: &[&str], fields: &[String]) -> Result<(Operation, Vec<String>)> {
    let mut providers = fields.to_vec();
    let op = match (name, words) {
        ("Revenue", ["monthly", limit]) => Operation::Monthly {
            limit: positive(limit)?,
        },
        ("Revenue", _) => return Err("Revenue only supports monthly".into()),
        (_, ["list", size, "by", field, direction @ ("asc" | "desc")])
            if fields.contains(&format!("{name}_{field}")) =>
        {
            Operation::List {
                page_size: positive(size)?,
                order: field.to_string(),
                direction: direction.to_string(),
            }
        }
        (_, ["search", keys @ ..]) if !keys.is_empty() => {
            providers.clear();
            let mut ids = Vec::new();
            for key in keys {
                let provider = match (name, *key) {
                    ("Customer", "email" | "name") | ("Invoice", "status" | "amount") => {
                        format!("{name}_{key}")
                    }
                    ("Invoice", "customer.name" | "customer.email") => {
                        if !providers.iter().any(|p| p == "Invoice_customerId") {
                            providers.push("Invoice_customerId".into());
                        }
                        format!("Customer_{}", &key["customer.".len()..])
                    }
                    _ => return Err(format!("Unsupported search Feature {name}.{key}").into()),
                };
                if providers.contains(&provider) {
                    return Err(format!("Duplicate search Feature {key}").into());
                }
                providers.push(provider);
                ids.push(key.to_string());
            }
            Operation::Search { fields: ids }
        }
        (_, ["create"]) => Operation::Create,
        (_, ["edit"]) => Operation::Edit,
        (_, ["delete"]) => {
            providers.clear();
            Operation::Delete
        }
        _ => return Err(format!("Unsupported {name} Plan {words:?}").into()),
    };
    Ok((op, providers))
}
