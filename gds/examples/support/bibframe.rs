//! Pinakes displays the validated Runner bindings. Resolve display titles only
//! after counting so variant titles cannot multiply contributions.
use gds::collections::{
    dataframe::{pl::DataType, GDSDataFrame},
    dataset::base_frame::{compute::Runner, kg::KnowledgeGraph, BaseFrame},
};
use serde::Serialize;
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    error::Error,
    io::{self, Write},
};

#[derive(Serialize)]
struct Field {
    name: String,
    dtype: String,
    nulls: usize,
    distinct: usize,
}

fn schema(frame: &GDSDataFrame) -> Result<Vec<Field>, Box<dyn Error>> {
    frame
        .column_names()
        .into_iter()
        .map(|name| {
            let col = frame.get_column(&name)?;
            Ok(Field {
                name,
                dtype: format!("{:?}", col.dtype()),
                nulls: col.null_count(),
                distinct: col.n_unique()?,
            })
        })
        .collect()
}

#[derive(Serialize)]
struct Witness<'a> {
    hub: &'a str,
    uri: &'a str,
    title: Option<&'a str>,
    contribution: &'a str,
    primary: bool,
    links: [&'a str; 3],
}

#[derive(Serialize)]
struct Agent<'a> {
    id: &'a str,
    uri: &'a str,
    paths: Vec<Witness<'a>>,
    hubs: usize,
}

#[derive(Serialize)]
pub struct Components {
    columns: Vec<Field>,
    rows: usize,
    link: Vec<&'static str>,
    path: Vec<&'static str>,
    result: String,
    replay: String,
}

pub fn inspect(base: &BaseFrame) -> Result<Components, Box<dyn Error>> {
    let node = base.node();
    let link = base.link();
    let path = base.path();
    let result = node.fingerprint();
    let replay = path.collect()?.fingerprint();
    if result != replay {
        return Err("Path replay differs from its result Node".into());
    }
    Ok(Components {
        columns: schema(node.dataframe())?,
        rows: node.dataframe().row_count(),
        link: link.lazyframe().plan().kinds(),
        path: path.plan().kinds(),
        result,
        replay,
    })
}

// Validate the second Statement independently against the first Runner’s
// original bindings. The two projections need not have the same row order.
pub fn check_hubs(
    runner: &Runner,
    distinct: &BaseFrame,
) -> Result<HashMap<String, usize>, Box<dyn Error>> {
    let table = distinct.dataframe().dataframe();
    let ids = table.column("id")?.str()?;
    let counts = table.column("hubs")?.cast(&DataType::UInt64)?;
    let counts = counts.u64()?;
    let mut by_agent = HashMap::new();
    for i in 0..table.height() {
        let id = ids.get(i).ok_or("Missing Agent")?;
        let n = usize::try_from(counts.get(i).ok_or("Missing Hub count")?)?;
        if by_agent.insert(id.to_owned(), n).is_some() {
            return Err("Duplicate Agent group".into());
        }
    }
    if by_agent.len() != runner.provenance().len() {
        return Err("The two counts disagree on the Agent population".into());
    }
    for group in runner.provenance() {
        let agent = group
            .rows()
            .next()
            .and_then(|r| r.binding("agent"))
            .and_then(|b| b.id.as_deref())
            .ok_or("Missing Agent witness")?;
        let hubs = group
            .rows()
            .map(|r| {
                r.binding("hub")
                    .and_then(|b| b.id.as_deref())
                    .ok_or("Missing Hub witness")
            })
            .collect::<Result<HashSet<_>, _>>()?;
        if by_agent.get(agent) != Some(&hubs.len()) {
            return Err("Distinct Hub count disagrees with path witnesses".into());
        }
    }
    Ok(by_agent)
}

// A catalog entry is independent of the contribution walk. Include Hubs that
// have no matched Agent, and distinguish the catalog title from its variants.
#[derive(Serialize)]
struct Hub<'a> {
    id: &'a str,
    uri: &'a str,
    titles: Vec<&'a str>,
    variants: Vec<&'a str>,
    headings: Vec<&'a str>,
    languages: Vec<&'a str>,
    citations: Vec<&'a str>,
    identifiers: Vec<&'a str>,
    relations: Vec<(&'a str, &'a str)>,
}

#[derive(Serialize)]
struct Study<'a> {
    catalog: Vec<Hub<'a>>,
    components: [Components; 2],
    schemas: [Vec<Field>; 3],
    class: &'a str,
    nodes: usize,
    links: usize,
    hubs: usize,
    paths: usize,
    agents: Vec<Agent<'a>>,
}

pub fn write(
    graph: &KnowledgeGraph,
    runner: &Runner,
    paths: usize,
    by_agent: &HashMap<String, usize>,
    components: [Components; 2],
) -> Result<(), Box<dyn Error>> {
    let nodes = graph.nodes().dataframe();
    let links = graph.links().dataframe();
    let values = nodes.column("value")?.str()?;
    let labels = nodes.column("label")?.str()?;
    let sources = links.column("source")?.str()?;
    let targets = links.column("target")?.str()?;
    let kinds = links.column("kind")?.str()?;
    let value = |id: &str| -> Result<&str, Box<dyn Error>> {
        let row = graph.node(id)?.ok_or("Missing RDF Node")?.row();
        Ok(values.get(row).ok_or("Missing RDF value")?)
    };
    let mut hub_ids = Vec::new();
    let mut class = None;
    let mut primary = HashSet::new();
    let mut variants = HashSet::new();
    let mut edges: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for (i, kind) in kinds.iter().enumerate() {
        let (Some(source), Some(target), Some(kind)) = (sources.get(i), targets.get(i), kind)
        else {
            continue;
        };
        if kind == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type" {
            let row = graph.node(target)?.ok_or("Missing type")?.row();
            if labels.get(row) == Some("Iri") {
                match values.get(row) {
                    Some("http://id.loc.gov/ontologies/bibframe/Hub") => {
                        hub_ids.push(source);
                        class = Some(target);
                    }
                    Some("http://id.loc.gov/ontologies/bibframe/VariantTitle") => {
                        variants.insert(source);
                    }
                    Some("http://id.loc.gov/ontologies/bibframe/PrimaryContribution") => {
                        primary.insert(source);
                    }
                    _ => {}
                }
            }
            continue;
        }
        let property = match kind {
            "http://id.loc.gov/ontologies/bflc/marcKey" => "marcKey",
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#value" => "value",
            _ => match kind.strip_prefix("http://id.loc.gov/ontologies/bibframe/") {
                Some(
                    key @ ("title" | "mainTitle" | "language" | "note" | "preferredCitation"
                    | "identifiedBy" | "relation" | "relationship" | "associatedResource"),
                ) => key,
                _ => continue,
            },
        };
        edges.entry(source).or_default().push((property, target));
    }
    let mut catalog = Vec::with_capacity(hub_ids.len());
    let mut by_hub = HashMap::new();
    for id in hub_ids {
        let mut hub = Hub {
            id,
            uri: value(id)?,
            titles: vec![],
            variants: vec![],
            headings: vec![],
            languages: vec![],
            citations: vec![],
            identifiers: vec![],
            relations: vec![],
        };
        for &(key, target) in edges.get(id).into_iter().flatten() {
            let children = |property: &'static str| {
                edges
                    .get(target)
                    .into_iter()
                    .flatten()
                    .filter_map(move |&(k, child)| (k == property).then_some(child))
            };
            match key {
                "title" => {
                    for child in children("mainTitle") {
                        let text = value(child)?;
                        // Preserve the original first-match title for path studies.
                        by_hub.entry(id).or_insert(text);
                        if variants.contains(target) {
                            hub.variants.push(text);
                        } else {
                            hub.titles.push(text);
                        }
                    }
                }
                "marcKey" => hub.headings.push(value(target)?),
                "language" => hub.languages.push(value(target)?),
                "note" => {
                    for child in children("preferredCitation") {
                        hub.citations.push(value(child)?);
                    }
                }
                "identifiedBy" => {
                    for child in children("value") {
                        hub.identifiers.push(value(child)?);
                    }
                }
                "relation" => {
                    for rel in children("relationship") {
                        for resource in children("associatedResource") {
                            hub.relations.push((value(rel)?, value(resource)?));
                        }
                    }
                }
                _ => {}
            }
        }
        catalog.push(hub);
    }
    let mut agents = Vec::new();
    for group in runner.provenance() {
        let mut witnesses = Vec::new();
        for row in group.rows() {
            let id = |alias| {
                row.binding(alias)
                    .and_then(|b| b.id.as_deref())
                    .ok_or("Missing GQL binding")
            };
            let hub = id("hub")?;
            witnesses.push(Witness {
                hub,
                uri: value(hub)?,
                title: by_hub.get(hub).copied(),
                contribution: id("contribution")?,
                primary: primary.contains(id("contribution")?),
                links: [id("t")?, id("r")?, id("s")?],
            });
        }
        witnesses.sort_by_key(|p| (p.uri, p.links));
        let id = group
            .rows()
            .next()
            .and_then(|row| row.binding("agent"))
            .and_then(|b| b.id.as_deref())
            .ok_or("Missing Agent")?;
        agents.push(Agent {
            id,
            hubs: by_agent[id],
            uri: value(id)?,
            paths: witnesses,
        });
    }
    agents.sort_by_key(|a| (Reverse(a.paths.len()), a.uri, a.id));
    let study = Study {
        components,
        schemas: [
            schema(graph.nodes())?,
            schema(graph.links())?,
            schema(runner.base().ok_or("Missing result")?.dataframe())?,
        ],
        class: class.ok_or("No bf:Hub type in the source")?,
        nodes: nodes.height(),
        links: links.height(),
        hubs: catalog.len(),
        catalog,
        paths,
        agents,
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    serde_json::to_writer(&mut out, &study)?;
    out.flush()?;
    Ok(())
}
