//! The graph exposed by MetaFrameMaterialization::typed_stage_sources. Validate
//! names without reading a stage, then let BaseFrame evaluate the pattern.
use crate::collections::dataframe::lit;
use crate::collections::dataset::base_frame::gql_ir::{AstNode, Property};
use crate::collections::dataset::dsl::functions::graph::gql_col;
use crate::collections::graphframe::gql::parse_selection;
use std::collections::{BTreeMap, BTreeSet};

// The count Model exposes the four labels below. Their properties and
// relationships drive both the Shell check and the Designer's choices.
const NODES: &[(&str, &[&str])] = &[
    (
        "Feature",
        &["name", "status", "ground", "modality", "subject"],
    ),
    ("Plan", &["name"]),
    ("Model", &["name"]),
    ("MetaFrame", &["mode", "beginning", "end"]),
];
const LINKS: &[(&str, &str, &str)] = &[
    ("Feature", "DEPENDS_ON", "Feature"),
    ("Plan", "CONSIDERS", "Feature"),
    ("Plan", "UNDER_MODEL", "Model"),
    ("MetaFrame", "HAS_PLAN", "Plan"),
    ("MetaFrame", "HAS_MODEL", "Model"),
    ("MetaFrame", "HAS_FEATURE", "Feature"),
];
const COMMON: &[&str] = &["id", "label", "beginning", "end", "mode"];
const LINK_FIELDS: &[&str] = &["id", "kind", "source", "target"];
const DEPENDENCY_FIELDS: &[&str] = &["column", "requires", "provides", "typing"];
const MAX_LINKS: usize = 3;
const MAX_FIELDS: usize = 8;

pub(crate) fn vocabulary() -> serde_json::Value {
    serde_json::json!({
        "nodes": NODES, "links": LINKS, "common": COMMON, "linkFields": LINK_FIELDS,
        "fieldsByLink":{"DEPENDS_ON":DEPENDENCY_FIELDS},
        "maxLinks":MAX_LINKS, "maxFields": MAX_FIELDS,
    })
}

pub(super) fn compile(text: &str) -> Result<(AstNode, Vec<String>), String> {
    if text.len() > 4096 {
        return Err("Use at most 4096 bytes of GQL".into());
    }
    let query = parse_selection(text).map_err(|e| e.to_string())?;
    if query.links.len() > MAX_LINKS || query.fields.len() > MAX_FIELDS {
        return Err("Use up to 3 links and 8 returned properties".into());
    }
    let mut bindings = BTreeMap::new();
    let mut bind = |var: &str, label: Option<&str>| {
        let fields = match label {
            None => None,
            Some(label) => Some(
                NODES
                    .iter()
                    .find(|(name, _)| *name == label)
                    .ok_or_else(|| format!("Unknown stage label {label}"))?
                    .1,
            ),
        };
        if bindings.insert(var.to_owned(), fields).is_some() {
            return Err(format!("Choose a distinct variable for {var}"));
        }
        Ok(())
    };
    bind(&query.start.variable, query.start.label.as_deref())?;
    for link in &query.links {
        bind(&link.target.variable, link.target.label.as_deref())?;
    }
    let mut edges = BTreeMap::new();
    for link in &query.links {
        if let Some(var) = &link.variable {
            if bindings.contains_key(var) || edges.insert(var.clone(), link.label.clone()).is_some()
            {
                return Err(format!("Choose a distinct variable for {var}"));
            }
        }
        if let Some(kind) = &link.label {
            if !LINKS.iter().any(|(_, name, _)| name == kind) {
                return Err(format!("Unknown stage relationship {kind}"));
            }
        }
    }
    let check = |property: &Property| {
        let name = property.name.as_str();
        let ok = if let Some(kind) = edges.get(&property.variable) {
            LINK_FIELDS.contains(&name)
                || (matches!(kind.as_deref(), None | Some("DEPENDS_ON"))
                    && DEPENDENCY_FIELDS.contains(&name))
        } else {
            let fields = bindings
                .get(&property.variable)
                .ok_or_else(|| format!("Unbound variable {}", property.variable))?;
            COMMON.contains(&name)
                || match fields {
                    Some(fields) => fields.contains(&name),
                    None => NODES.iter().any(|(_, fields)| fields.contains(&name)),
                }
        };
        if !ok {
            return Err(format!(
                "Unknown stage property {}.{name}",
                property.variable
            ));
        }
        Ok(())
    };
    let mut input = AstNode::Match {
        start: query.start,
        links: query.links,
    };
    if let Some((field, equal, value)) = query.predicate {
        check(&field)?;
        let column = gql_col(&field.variable, &field.name);
        input = input.where_expr(if equal {
            column.eq(lit(value))
        } else {
            column.neq(lit(value))
        });
    }
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();
    let mut columns = Vec::new();
    for field in query.fields {
        check(&field)?;
        let name = format!("{}.{}", field.variable, field.name);
        if !seen.insert(name.clone()) {
            return Err(format!("Repeated property {name}"));
        }
        names.push(name.clone());
        columns.push(field.alias(name));
    }
    Ok((
        AstNode::Return {
            input: Box::new(input),
            columns,
        },
        names,
    ))
}
