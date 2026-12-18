//! Specialize the admitted business Features and Plans for the Agent.
//! Contact is imported from Agent.Record, including its own list and search.
use super::design::{Design, Operation};
use serde_json::{json, Value};

pub fn specification(design: &Design) -> Value {
    let mut models = Vec::new();
    let mut features = Vec::new();
    let mut plans = Vec::new();
    for entity in design.entities.values() {
        let model = entity.name.to_lowercase();
        let route = if model == "revenue" {
            model.clone()
        } else {
            format!("{model}s")
        };
        models.push(json!({"id":model, "label":entity.name, "route":route}));
        for field in &entity.fields {
            let mut feature = json!(field);
            let label = match field.id.as_str() {
                "imageUrl" => "Image URL".into(),
                "customerId" => "Customer".into(),
                "amount" => "Amount ($)".into(),
                id => format!("{}{}", id[..1].to_uppercase(), &id[1..]),
            };
            feature["modelId"] = json!(model);
            feature["label"] = json!(label);
            if field.datatype == "Customer" {
                feature["references"] = json!("customer");
            }
            features.push(feature);
        }
        for op in &entity.plans {
            let mut plan = json!(op);
            let id = plan["id"].as_str().unwrap().to_owned();
            plan["modelId"] = json!(model);
            plan["label"] = json!(format!("{}{}", id[..1].to_uppercase(), &id[1..]));
            match op {
                Operation::List {
                    order,
                    direction,
                    page_size,
                } => {
                    plan = json!({"id":"list","label":"List","modelId":model,"pageSize":page_size,
                        "orderBy":{"featureId":order,"direction":direction}});
                }
                Operation::Search { fields } => {
                    plan =
                        json!({"id":"search","label":"Search","modelId":model,"featureIds":fields});
                }
                _ => {}
            }
            plans.push(plan);
        }
    }
    // The report components have separate read Plans. They never introduce
    // mutation capabilities on the independent monthly series.
    plans.push(json!({"modelId":"customer","id":"count","label":"Customer count"}));
    plans.push(json!({"modelId":"invoice","id":"totals","label":"Invoice totals"}));
    plans.push(
        json!({"modelId":"invoice","id":"latest","label":"Latest invoices","limit":design.latest}),
    );
    json!({"models":models, "features":features, "plans":plans, "panels":design.panels})
}
