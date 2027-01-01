//! The Directory stores registered types and namespaces. Component declarations
//! come from the live Drivers. GQL can query them through an in-memory graph.
mod edit;
pub use edit::{register, revise};

use super::{
    base_frame::{
        api::{
            AstNode, BaseFrame, GraphSources, KnowledgeGraph, Link, LinkSource, Node, NodeSource,
            Path, SourceError, SourceResult, Statement, gql_col, gql_return, matching, node, outgoing,
        },
        gql_ir::OrderItem,
    },
    core::{FrameError, FrameSchema, Rows, Table, catalog::frame_components, idea::OCULUS},
    link::object::LinkColumn,
    node::object::NodeColumn,
    oculus::OculusHandle,
};
use crate::collections::dataframe::{GDSDataFrame, datatypes::parse_into_dtype, lit, pl::DataType};
use crate::frame_schema;
use std::collections::BTreeSet;

/// Construct the BaseFrame for the Rust writer.
pub fn build() -> Result<BaseFrame, FrameError> {
    build_with([])
}

/// Register application schemas under /schemas when creating a new Directory.
pub fn build_with(schemas: impl IntoIterator<Item = FrameSchema>) -> Result<BaseFrame, FrameError> {
    let mut rows = Declarations::directory();
    for schema in [
        frame_schema! { Directory { id: String, name: String } },
        frame_schema! { Schema { id: String, name: String, form: String } },
        frame_schema! { Field { id: String, name: String, position: Int64 } },
    ] {
        rows.object("/schemas", &schema, false);
    }
    for schema in schemas {
        let path = application_path(&schema)?;
        if rows.nodes.iter().any(|n| n.id == path) {
            return Err(FrameError::refused(
                "Directory",
                format!("{path} is occupied"),
            ));
        }
        rows.object("/schemas", &schema, false);
    }
    let (nodes, links) = rows.tables()?;
    from_tables(nodes, links)
}

/// Project the registered types and current Component declarations for GQL.
/// The result is a query source. Only `build_with` supplies the stored graph.
pub fn live(base: &BaseFrame) -> Result<BaseFrame, FrameError> {
    let registered = registered_types(base)
        .map_err(|e| FrameError::refused("Directory", e.to_string()))?;
    let types = Rows::of_base("Directory", "schemas", &registered);
    let mut rows = Declarations::directory();
    for (path, form) in types.text_pairs("path", "form")? {
        if form == "object" {
            rows.object("/schemas", &schema(base, &path)?, false);
        }
    }
    for component in frame_components() {
        let path = format!("/schemas/{}/{}", component.frame, component.name);
        for (table, optional) in component.tables() {
            rows.object(&path, table, optional);
        }
    }
    let (nodes, links) = rows.tables()?;
    from_tables(nodes, links)
}

fn application_path(schema: &FrameSchema) -> Result<String, FrameError> {
    let name = schema.name();
    let invalid = |part: &str| part.trim().is_empty() || part.contains('/');
    let path = format!("/schemas/{name}");
    if invalid(name) {
        return Err(FrameError::refused(
            "Directory",
            format!("Invalid schema name {name:?}"),
        ));
    }
    let mut seen = BTreeSet::new();
    for (field, dtype) in schema.columns() {
        if invalid(field) || !seen.insert(field) {
            return Err(FrameError::refused(
                "Directory",
                format!("Invalid or duplicate field {name}.{field}"),
            ));
        }
        if parse_into_dtype(dtype.to_string().as_str()).as_ref() != Ok(dtype) {
            return Err(FrameError::refused(
                "Directory",
                format!("Cannot restore type {dtype} for {name}.{field}"),
            ));
        }
    }
    Ok(path)
}

fn from_tables(nodes: GDSDataFrame, links: GDSDataFrame) -> Result<BaseFrame, FrameError> {
    let graph = KnowledgeGraph::new(nodes, links)
        .map_err(|e| FrameError::refused("Directory", e.to_string()))?;
    Ok(BaseFrame::from_components(
        Node::from_column(NodeColumn::new(graph.node_component().clone())),
        Link::from_column(LinkColumn::new(graph.link_component().clone())),
        Path::from_graph(graph.sources()),
    ))
}

/// The Path binds the graph's Node and Link sources, including after reopening.
pub fn query(base: &BaseFrame, query: AstNode) -> SourceResult<BaseFrame> {
    let sources = base
        .path()
        .graph_sources()
        .ok_or_else(|| SourceError::Request("Directory BaseFrame has no graph sources".into()))?;
    OculusHandle::new().gql(&Statement::new(query, sources.clone()), None, None)
}

/// Include open tables with no prescribed columns. Primitive declarations
/// have no table flags.
pub fn schemas(base: &BaseFrame) -> SourceResult<BaseFrame> {
    declarations(base, None, None)
}

/// Types registered directly under /schemas, independent of the Component snapshot.
pub fn registered_types(base: &BaseFrame) -> SourceResult<BaseFrame> {
    declarations(base, Some("/schemas"), None)
}

fn declarations(base: &BaseFrame, owner: Option<&str>, path: Option<&str>) -> SourceResult<BaseFrame> {
    let mut directory = node("d").with_label("Directory");
    if let Some(owner) = owner {
        directory = directory.with_identity(lit(owner.to_owned()));
    }
    let mut schema = node("s").with_label("Schema");
    if let Some(path) = path {
        schema = schema.with_identity(lit(path.to_owned()));
    }
    let declared = matching(
        directory,
        [outgoing("r", schema).with_type("DECLARES")],
    );
    query(
        base,
        gql_return!(declared; s.id as path, s.name as name, s.form as form,
            r.open as open, r.optional as optional),
    )
}

/// Recover a table declaration from the graph so FrameSchema can check a BaseFrame's data.
pub fn schema(base: &BaseFrame, path: &str) -> Result<FrameSchema, FrameError> {
    let refused = |reason: SourceError| FrameError::refused("Directory", reason.to_string());
    let declared = declarations(base, None, Some(path)).map_err(refused)?;
    let rows = Rows::of_base("Directory", "schemas", &declared);
    if rows.len() != 1 {
        return Err(FrameError::refused(
            "Directory",
            format!("Expected one declaration for {path}, found {}", rows.len()),
        ));
    }
    let open = rows.opt_bool("open")?[0]
        .ok_or_else(|| FrameError::refused("Directory", format!("{path} is not a table")))?;
    let name = rows.text("name")?[0].clone();
    let result = fields(base, path).map_err(refused)?;
    let rows = Rows::of_base("Directory", "fields", &result);
    let mut columns = Vec::new();
    for (field, dtype) in rows.text("field")?.into_iter().zip(rows.text("dtype")?) {
        let ty = parse_into_dtype(dtype.as_str())
            .map_err(|e| FrameError::refused("Directory", format!("{path}/{field}: {e}")))?;
        columns.push((field, ty));
    }
    Ok(if open {
        FrameSchema::open(name, columns)
    } else {
        FrameSchema::closed(name, columns)
    })
}

/// Bind a virtual graph to two Directory declarations. Resolve the output
/// columns of both computations before MATCH, without collecting their rows.
/// Use `GraphSources::collect_graph` to check identities and endpoints too.
pub fn graph_sources(
    base: &BaseFrame,
    (node_path, nodes): (&str, NodeSource),
    (link_path, links): (&str, LinkSource),
) -> Result<GraphSources, FrameError> {
    for (path, mut scan) in [(node_path, nodes.scan()), (link_path, links.scan())] {
        let declaration = schema(base, path)?;
        let actual = scan.collect_schema()?;
        declaration
            .check_schema(&actual)
            .map_err(|ground| FrameError::schema("Directory", path, ground))?;
    }
    Ok(GraphSources::new(nodes, links))
}

/// Follow HAS_FIELD and OF_TYPE in declaration order. The full path
/// distinguishes tables with the same local name in different Components.
pub fn fields(base: &BaseFrame, path: &str) -> SourceResult<BaseFrame> {
    let fields = matching(
        node("s")
            .with_label("Schema")
            .with_identity(lit(path.to_owned())),
        [
            outgoing("h", node("f").with_label("Field")).with_type("HAS_FIELD"),
            outgoing("r", node("t").with_label("Schema")).with_type("OF_TYPE"),
        ],
    );
    let projection = gql_return!(fields; f.name as field, f.position as position,
            t.id as type_id, t.form as dtype);
    query(
        base,
        projection.order_by([OrderItem::asc(gql_col("f", "position"))]),
    )
}

/// Search the live Directory projection for a field across all nine Components.
/// Keep the owner and full table path even when names or types coincide.
pub fn field_types(base: &BaseFrame, field: &str) -> SourceResult<BaseFrame> {
    let pattern = matching(
        node("root")
            .with_label("Directory")
            .with_identity(lit("/schemas")),
        [
            outgoing("a", node("frame").with_label("Directory")).with_type("CONTAINS"),
            outgoing("c", node("component").with_label("Directory")).with_type("CONTAINS"),
            outgoing("d", node("table").with_label("Schema")).with_type("DECLARES"),
            outgoing(
                "h",
                node("f")
                    .with_label("Field")
                    .with_property("name", lit(field.to_owned())),
            )
            .with_type("HAS_FIELD"),
            outgoing("r", node("t").with_label("Schema")).with_type("OF_TYPE"),
        ],
    );
    let projection = gql_return!(pattern; frame.name as frame, component.name as component,
        table.id as path, f.name as field, t.id as type_id, t.form as dtype);
    query(
        base,
        projection.order_by([OrderItem::asc(gql_col("table", "id"))]),
    )
}

pub(crate) fn primitive_name(dtype: &DataType) -> String {
    match dtype {
        DataType::String => "String".to_owned(),
        DataType::Int64 => "Int".to_owned(),
        _ => dtype.to_string(),
    }
}

struct Entry {
    id: String,
    label: &'static str,
    name: String,
    form: Option<String>,
    position: Option<i64>,
}

struct Relation {
    source: String,
    kind: &'static str,
    target: String,
    table: Option<(bool, bool)>,
}

#[derive(Default)]
struct Declarations {
    nodes: Vec<Entry>,
    links: Vec<Relation>,
    types: BTreeSet<String>,
}

impl Declarations {
    fn directory() -> Self {
        let mut rows = Self::default();
        rows.namespace("/", "Directory", None);
        rows.namespace("/schemas", "Schemas", Some("/"));
        for frame in OCULUS.members() {
            let path = format!("/schemas/{}", frame.name);
            rows.namespace(&path, frame.name, Some("/schemas"));
            for driver in frame.concept.members() {
                let child = format!("{path}/{}", driver.component);
                rows.namespace(&child, driver.component, Some(&path));
            }
        }
        rows
    }

    fn link(
        &mut self,
        source: &str,
        kind: &'static str,
        target: &str,
        table: Option<(bool, bool)>,
    ) {
        self.links.push(Relation {
            source: source.into(),
            kind,
            target: target.into(),
            table,
        });
    }

    fn namespace(&mut self, id: &str, name: &str, parent: Option<&str>) {
        self.nodes.push(Entry {
            id: id.into(),
            label: "Directory",
            name: name.into(),
            form: None,
            position: None,
        });
        if let Some(parent) = parent {
            self.link(parent, "CONTAINS", id, None);
        }
    }

    fn object(&mut self, parent: &str, schema: &FrameSchema, optional: bool) {
        let id = format!("{parent}/{}", schema.name());
        self.nodes.push(Entry {
            id: id.clone(),
            label: "Schema",
            name: schema.name().into(),
            form: Some("object".into()),
            position: None,
        });
        self.link(parent, "DECLARES", &id, Some((schema.is_open(), optional)));
        for (position, (name, dtype)) in schema.columns().iter().enumerate() {
            let field = format!("{id}/{name}");
            self.nodes.push(Entry {
                id: field.clone(),
                label: "Field",
                name: name.clone(),
                form: None,
                position: Some(position as i64),
            });
            self.link(&id, "HAS_FIELD", &field, None);
            let ty = primitive_name(dtype);
            let target = format!("/schemas/{ty}");
            if self.types.insert(target.clone()) {
                self.nodes.push(Entry {
                    id: target.clone(),
                    label: "Schema",
                    name: ty,
                    form: Some(dtype.to_string()),
                    position: None,
                });
                self.link("/schemas", "DECLARES", &target, None);
            }
            self.link(&field, "OF_TYPE", &target, None);
        }
    }

    fn tables(self) -> Result<(GDSDataFrame, GDSDataFrame), FrameError> {
        let nodes = Table::new("Directory")
            .text("id", self.nodes.iter().map(|n| &n.id))
            .text("label", self.nodes.iter().map(|n| n.label))
            .text("name", self.nodes.iter().map(|n| &n.name))
            .opt_text("form", self.nodes.iter().map(|n| n.form.clone()).collect())
            .opt_i64("position", self.nodes.iter().map(|n| n.position).collect())
            .build()?;
        let links = Table::new("Directory")
            .text(
                "id",
                self.links
                    .iter()
                    .map(|r| format!("{}:{}:{}", r.source, r.kind, r.target)),
            )
            .text("source", self.links.iter().map(|r| &r.source))
            .text("kind", self.links.iter().map(|r| r.kind))
            .text("target", self.links.iter().map(|r| &r.target))
            .opt_bool(
                "open",
                self.links.iter().map(|r| r.table.map(|t| t.0)).collect(),
            )
            .opt_bool(
                "optional",
                self.links.iter().map(|r| r.table.map(|t| t.1)).collect(),
            )
            .build()?;
        Ok((nodes, links))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Result = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn a_saved_schema_checks_the_data_after_reopening() -> Result {
        use super::super::core::FrameFolder;
        let section = frame_schema! { Section { id: String, name: String, position: Int64 } };
        let dot = std::env::temp_dir().join(format!("directory-{}", uuid::Uuid::new_v4()));
        FrameFolder::open(&dot)?.store_base(&build_with([section])?)?;
        let saved = FrameFolder::open_existing(&dot)?.load_base()?;
        let registered = registered_types(&saved)?;
        let paths = Rows::of_base("Directory", "schemas", &registered).text("path")?;
        assert!(paths.iter().any(|p| p == "/schemas/Section"));
        assert!(paths.iter().all(|p| p.split('/').count() == 3));
        let section = schema(&saved, "/schemas/Section")?;
        assert_eq!(section.name(), "Section");
        assert!(!section.is_open());
        let row = || {
            Table::new("Section")
                .text("id", ["s1"])
                .text("name", ["Model"])
        };
        section.check(&row().opt_i64("position", vec![Some(36)]).build()?)?;
        assert_eq!(
            section.check(&row().build()?).unwrap_err(),
            "column `position` is missing"
        );
        assert!(
            section
                .check(&row().text("position", ["36"]).build()?)
                .is_err()
        );
        assert!(schema(&saved, "/schemas/BaseFrame/node/properties").is_err());
        let current = live(&saved)?;
        assert!(schema(&current, "/schemas/BaseFrame/node/properties")?.is_open());
        assert_eq!(schema(&current, "/schemas/Section")?.columns(), section.columns());
        assert!(schema(&saved, "/schemas/String").is_err());
        assert!(schema(&saved, "/schemas/Missing").is_err());
        std::fs::remove_dir_all(dot)?;
        Ok(())
    }

    #[test]
    fn registration_refuses_duplicate_names() {
        let section = frame_schema! { Section { id: String } };
        assert!(build_with([section.clone(), section]).is_err());
        assert!(build_with([frame_schema! { Schema { id: String } }]).is_err());
        assert!(build_with([frame_schema! { Section { id: String, id: Int64 } }]).is_err());
    }

    #[test]
    fn the_directory_describes_its_own_schema() -> Result {
        let directory = build()?;
        let schema = fields(&directory, "/schemas/Schema")?;
        let rows = Rows::of_base("Directory", "fields", &schema);
        assert_eq!(rows.text("field")?, ["id", "name", "form"]);
        assert_eq!(rows.text("type_id")?, ["/schemas/String"; 3]);
        assert_eq!(rows.opt_i64("position")?, [Some(0), Some(1), Some(2)]);
        assert!(
            schema
                .path()
                .collect()?
                .dataframe()
                .equals(schema.dataframe())
        );
        let field = fields(&directory, "/schemas/Field")?;
        assert_eq!(
            Rows::of_base("Directory", "fields", &field).text("type_id")?[2],
            "/schemas/Int"
        );
        assert_eq!(fields(&directory, "/schemas/Unknown")?.row_count(), 0);
        Ok(())
    }

    #[test]
    fn the_stored_base_is_readable_without_any_stage() -> Result {
        use super::super::core::FrameFolder;
        let dot = std::env::temp_dir().join(format!("directory-{}", uuid::Uuid::new_v4()));
        assert!(FrameFolder::open_existing(&dot).is_err());
        assert!(!dot.exists());
        let original = build()?;
        FrameFolder::open(&dot)?.store_base(&original)?;
        let folder = FrameFolder::open_existing(&dot)?;
        assert_eq!(folder.stage_count()?, 0);
        let saved = folder.load_base()?;
        assert!(saved.dataframe().equals(original.dataframe()));
        assert!(
            saved
                .link()
                .column()
                .unwrap()
                .dataframe()
                .equals(original.link().column().unwrap().dataframe())
        );
        assert!(
            saved
                .path()
                .collect()?
                .dataframe()
                .equals(saved.dataframe())
        );
        assert!(
            schemas(&original)?
                .dataframe()
                .equals(schemas(&saved)?.dataframe())
        );
        assert_eq!(fields(&saved, "/schemas/BaseFrame/link/properties")?.row_count(), 0);
        let result = fields(&live(&saved)?, "/schemas/BaseFrame/link/properties")?;
        assert_eq!(
            Rows::of_base("Directory", "fields", &result).text("field")?,
            ["id", "source", "target"]
        );
        let missing = folder.path().join("bf/node/base.properties.parquet");
        std::fs::remove_file(&missing)?;
        assert!(folder.load_base().is_err());
        assert!(!missing.exists());
        std::fs::remove_dir_all(dot)?;
        Ok(())
    }

    #[test]
    fn declared_object_tables_keep_their_component_and_column_order() -> Result {
        let saved = build()?;
        let registered = schemas(&saved)?;
        let registered = Rows::of_base("Directory", "schemas", &registered);
        assert!(registered.text("path")?.iter().all(|p| p.split('/').count() == 3));
        let directory = live(&saved)?;
        let schemas = schemas(&directory)?;
        let rows = Rows::of_base("Directory", "schemas", &schemas);
        let paths = rows.text("path")?;
        let optional = rows.opt_bool("optional")?;
        let open = rows.opt_bool("open")?;
        for component in frame_components() {
            for (tables, flag) in [(component.required, false), (component.optional, true)] {
                for table in tables {
                    let id = format!(
                        "/schemas/{}/{}/{}",
                        component.frame,
                        component.name,
                        table.name()
                    );
                    let i = paths
                        .iter()
                        .position(|p| p == &id)
                        .ok_or_else(|| format!("Missing {id}"))?;
                    assert_eq!(optional[i], Some(flag), "{id}");
                    assert_eq!(open[i], Some(table.is_open()), "{id}");
                    let result = fields(&directory, &id)?;
                    let fields = Rows::of_base("Directory", "fields", &result);
                    let actual: Vec<_> = fields
                        .text("field")?
                        .into_iter()
                        .zip(fields.text("dtype")?)
                        .collect();
                    let expected: Vec<_> = table
                        .columns()
                        .iter()
                        .map(|(k, t)| (k.clone(), t.to_string()))
                        .collect();
                    assert_eq!(actual, expected, "{id}");
                }
            }
        }
        Ok(())
    }
}
