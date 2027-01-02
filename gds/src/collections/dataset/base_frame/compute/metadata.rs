//! Structural subset of FlowQuery compute/runner.ts and
//! parsing/statement_info_crawler.ts. MIT notice in ../FLOWQUERY-LICENSE.
//! Inspect authored bindings before lowering introduces physical column names.

use super::super::gql_ir::{
    AstNode, BindingKind, EntityField, FileFormat, FileUri, Property, RowModifier,
};
use crate::collections::dataframe::{pl::FunctionExpr, GDSExpr};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RunnerMetadata {
    pub info: StatementInfo,
    /// Names used by scalar expressions, LOAD and row-driven writes across the program.
    pub binding_names: BTreeSet<String>,
    /// Authored file sources. Inspection performs no I/O.
    pub files: BTreeSet<(String, FileFormat)>,
    /// Argument names for dynamic file sources, independent of the current values.
    pub file_arguments: BTreeSet<(String, FileFormat)>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StatementInfo {
    pub node_labels: BTreeSet<String>,
    pub relationship_types: BTreeSet<String>,
    pub node_properties: BTreeMap<String, BTreeSet<String>>,
    pub relationship_properties: BTreeMap<String, BTreeSet<String>>,
    pub returns: BTreeMap<String, ColumnLineage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnLineage {
    pub kind: ColumnKind,
    pub references: BTreeSet<ColumnReference>,
    /// Original reducer name, even when a downstream projection renames it.
    pub reducer_alias: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    /// FlowQuery's no-property-lookup case, including parameter-only expressions.
    Literal,
    Property,
    Expression,
    Aggregate(super::super::gql_ir::Reducer),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ColumnReference {
    pub alias: String,
    pub kind: BindingKind,
    pub labels: BTreeSet<String>,
    pub property: String,
    /// A graph operation reads the entity itself, even when a user
    /// property has the same name.
    pub entity: Option<EntityField>,
    /// Physical Link slot of the named Path, including unnamed hops.
    /// An open segment expands to all its runtime occurrences in the trace.
    pub path_link: Option<usize>,
}

// Direct entity reads inherit the decision that selected their input.
// Generated null guards inside labels(), keys(), etc. are not user choices.
pub(super) fn choice_alias(name: &str) -> Option<&str> {
    if let Some((_, alias)) = EntityField::parse(name) {
        return Some(alias);
    }
    let (prefix, field) = name.split_once('.')?;
    match prefix {
        "$with" => Some(field),
        "$args" | "$let" => None,
        alias => Some(alias),
    }
}

/// Authored counterparts of the physical CaseProbe paths. Direct WITH
/// aliases share their original decision tree even after a rebinding.
enum Selection {
    Inputs(BTreeSet<ColumnReference>),
    Coalesce(Vec<Arc<Selection>>),
    Branch {
        predicate: BTreeSet<ColumnReference>,
        yes: Arc<Selection>,
        no: Arc<Selection>,
    },
}

#[derive(Default)]
pub(super) struct Dependencies {
    cases: BTreeMap<String, Arc<Selection>>,
    pub file: Option<(FileUri, FileFormat)>,
    pub records: BTreeSet<String>,
    pub record_fields: BTreeSet<String>,
    pub file_fields: BTreeMap<String, BTreeSet<String>>,
    pub scalars: BTreeSet<String>,
}

impl Dependencies {
    pub fn selected(
        &self,
        name: &str,
        path: &[Option<bool>],
    ) -> Option<BTreeSet<&ColumnReference>> {
        let mut path = path.iter().copied();
        let mut references = BTreeSet::new();
        self.cases
            .get(name)?
            .collect_inputs(&mut path, &mut references)?;
        path.next().is_none().then_some(references)
    }
}

impl Selection {
    fn collect_inputs<'a>(
        &'a self,
        path: &mut impl Iterator<Item = Option<bool>>,
        references: &mut BTreeSet<&'a ColumnReference>,
    ) -> Option<()> {
        match self {
            Self::Inputs(inputs) => references.extend(inputs),
            Self::Branch { predicate, yes, no } => {
                references.extend(predicate);
                let selected = if path.next()? == Some(true) { yes } else { no };
                selected.collect_inputs(path, references)?;
            }
            Self::Coalesce(candidates) => {
                for candidate in candidates {
                    candidate.collect_inputs(path, references)?;
                    if path.next()?? {
                        break;
                    }
                }
            }
        }
        Some(())
    }
}

#[derive(Default)]
struct Crawler {
    link_count: usize,
    cases: BTreeMap<String, Arc<Selection>>,
    dependencies: Dependencies,
    metadata: RunnerMetadata,
    bindings: BTreeMap<String, (BindingKind, BTreeSet<String>)>,
    variables: BTreeMap<String, ColumnLineage>,
}

impl RunnerMetadata {
    /// Accumulate graph reads across statements, with fresh alias scope and
    /// a separate refresh list for each. Only the final projection is visible.
    pub(super) fn inspect(&mut self, ast: &AstNode) -> Dependencies {
        let mut crawler = Crawler::default();
        self.info.returns.clear();
        crawler.metadata.info = std::mem::take(&mut self.info);

        // A file can only drive the main input, never a correlated branch.
        if let Some(AstNode::LoadFile { uri, format, .. }) =
            std::iter::successors(Some(ast), |node| node.children().next()).last()
        {
            match uri {
                FileUri::Literal(uri) => {
                    self.files.insert((uri.clone(), *format));
                }
                FileUri::Argument(name) => {
                    self.file_arguments.insert((name.clone(), *format));
                }
                FileUri::Template(parts) => {
                    for part in parts {
                        crawler.inspect_expression(part, Some(*format));
                    }
                }
            }
            crawler.dependencies.file = Some((uri.clone(), *format));
        }
        crawler.visit(ast);
        self.file_arguments
            .append(&mut crawler.metadata.file_arguments);
        self.info = crawler.metadata.info;
        let deps = crawler.dependencies;
        self.binding_names
            .extend(deps.records.union(&deps.scalars).cloned());
        deps
    }
}

impl Crawler {
    fn bind(&mut self, alias: Option<&str>, kind: BindingKind, label: Option<&str>) {
        let info = &mut self.metadata.info;
        if let Some(label) = label {
            match kind {
                BindingKind::Node => &mut info.node_labels,
                BindingKind::Link => &mut info.relationship_types,
                BindingKind::Record => unreachable!(),
            }
            .insert(label.to_owned());
        }
        if let Some(alias) = alias {
            let (_, labels) = self
                .bindings
                .entry(alias.to_owned())
                .or_insert_with(|| (kind, BTreeSet::new()));
            labels.extend(label.map(str::to_owned));
        }
    }

    fn read(&mut self, alias: &str, property: &str) -> Option<ColumnReference> {
        let (kind, labels) = self.bindings.get(alias)?;
        if *kind == BindingKind::Record {
            if let Some(fields) = self.dependencies.file_fields.get_mut(alias) {
                fields.insert(property.into());
            } else {
                self.dependencies.record_fields.insert(property.into());
            }
        }
        let info = &mut self.metadata.info;
        for label in labels {
            let properties = match kind {
                BindingKind::Node => &mut info.node_properties,
                BindingKind::Link => &mut info.relationship_properties,
                BindingKind::Record => continue,
            };
            properties
                .entry(label.clone())
                .or_default()
                .insert(property.to_owned());
        }
        Some(ColumnReference {
            alias: alias.to_owned(),
            kind: *kind,
            labels: labels.clone(),
            property: property.to_owned(),
            entity: None,
            path_link: None,
        })
    }

    fn project(&mut self, alias: String, property: &Property) {
        if let Some(case) = self.cases.get(&property.variable) {
            self.dependencies.cases.insert(alias.clone(), case.clone());
        }
        let references = match self.variables.get(&property.variable) {
            Some(value) => value.references.clone(),
            None => self
                .read(&property.variable, &property.name)
                .into_iter()
                .collect(),
        };
        self.metadata.info.returns.insert(
            alias,
            ColumnLineage {
                kind: ColumnKind::Property,
                reducer_alias: None,
                references,
            },
        );
    }

    fn expression(&mut self, expr: &GDSExpr) -> ColumnLineage {
        self.inspect_expression(expr, None)
    }

    fn inspect_expression(&mut self, expr: &GDSExpr, file: Option<FileFormat>) -> ColumnLineage {
        let mut references = BTreeSet::new();
        let mut lookup = false;
        for node in expr {
            use crate::collections::dataframe::pl::{DataTypeExpr, DataTypeFunction};
            if let GDSExpr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(input), _)) =
                node
            {
                let probe = self.inspect_expression(input, file);
                lookup |= probe.kind != ColumnKind::Literal;
                references.extend(probe.references);
                continue;
            }
            let GDSExpr::Column(name) = node else {
                continue;
            };
            if let Some((op, alias)) = EntityField::parse(name) {
                lookup = true;
                if let Some((kind, labels)) = self.bindings.get(alias) {
                    references.insert(ColumnReference {
                        alias: alias.to_owned(),
                        kind: *kind,
                        labels: labels.clone(),
                        property: op.name().into(),
                        entity: Some(op),
                        path_link: None,
                    });
                } else if let Some(value) = self.variables.get(alias) {
                    // UNWIND keeps the Path witnesses. The actual visit is
                    // captured separately as an indexed row occurrence.
                    references.extend(value.references.iter().cloned());
                }
                continue;
            }
            let Some((alias, property)) = name.split_once('.') else {
                continue;
            };
            if alias == "$with" {
                if let Some(lineage) = self.variables.get(property) {
                    if matches!(expr, GDSExpr::Column(_)) {
                        return lineage.clone();
                    }
                    lookup |= lineage.kind != ColumnKind::Literal;
                    references.extend(lineage.references.iter().cloned());
                }
                continue;
            }
            if alias == "$let" {
                self.dependencies.scalars.insert(property.to_owned());
                continue;
            }
            if alias == "$args" {
                if let Some(format) = file {
                    self.metadata
                        .file_arguments
                        .insert((property.to_owned(), format));
                }
                continue;
            }
            lookup = true;
            if let Some(value) = self.variables.get(alias) {
                references.extend(value.references.iter().cloned());
            } else {
                references.extend(self.read(alias, property));
            }
        }
        let kind = if !lookup {
            ColumnKind::Literal
        } else if matches!(expr, GDSExpr::Column(_))
            && references.len() == 1
            && references.first().is_some_and(|r| r.entity.is_none())
        {
            ColumnKind::Property
        } else {
            ColumnKind::Expression
        };
        ColumnLineage {
            kind,
            references,
            reducer_alias: None,
        }
    }

    fn arm(&mut self, expr: &GDSExpr) -> Arc<Selection> {
        self.selection(expr)
            .unwrap_or_else(|| Arc::new(Selection::Inputs(self.expression(expr).references)))
    }

    fn selection(&mut self, expr: &GDSExpr) -> Option<Arc<Selection>> {
        match expr {
            GDSExpr::Alias(inner, _) => self.selection(inner),
            GDSExpr::Column(name) => self.cases.get(choice_alias(name)?).cloned(),
            GDSExpr::Function {
                function: FunctionExpr::Coalesce,
                input,
            } => Some(Arc::new(Selection::Coalesce(
                input.iter().map(|candidate| self.arm(candidate)).collect(),
            ))),
            GDSExpr::Ternary {
                predicate,
                truthy,
                falsy,
            } => {
                let yes = self.arm(truthy);
                let no = self.arm(falsy);
                Some(Arc::new(Selection::Branch {
                    predicate: self.expression(predicate).references,
                    yes,
                    no,
                }))
            }
            _ => None,
        }
    }

    fn record_path<'a>(
        &mut self,
        alias: &str,
        nodes: impl IntoIterator<Item = &'a super::super::gql_ir::NodePattern>,
        links: impl ExactSizeIterator<Item = &'a super::super::gql_ir::LinkPattern>,
    ) {
        let mut references = BTreeSet::new();
        for node in nodes {
            references.extend(
                self.expression(&EntityField::Id.column(&node.variable))
                    .references,
            );
        }
        let first = self.link_count - links.len();
        for (index, link) in links.enumerate() {
            references.insert(ColumnReference {
                alias: link.variable.clone().unwrap_or_else(|| alias.to_owned()),
                kind: BindingKind::Link,
                labels: link.label.iter().cloned().collect(),
                property: "id".into(),
                entity: Some(EntityField::Id),
                path_link: Some(first + index),
            });
        }
        self.variables.insert(
            alias.to_owned(),
            ColumnLineage {
                kind: ColumnKind::Expression,
                references,
                reducer_alias: None,
            },
        );
    }

    fn inspect_order(&mut self, modifier: &RowModifier) {
        if let RowModifier::OrderBy(keys) | RowModifier::OrderByCypher(keys) = modifier {
            for key in keys {
                self.expression(&key.expression);
            }
        }
    }

    fn visit(&mut self, ast: &AstNode) {
        let (ast, order) = ast.split_ordered_with();
        if let AstNode::Exists { input, pattern, .. } | AstNode::Subquery { input, pattern, .. } =
            ast
        {
            self.visit(input);
            // Retain graph reads, restoring the outer alias scope after the branch.
            let bindings = std::mem::take(&mut self.bindings);
            let variables = std::mem::take(&mut self.variables);
            let link_count = std::mem::take(&mut self.link_count);
            let cases = std::mem::take(&mut self.cases);
            // Use the same lexical dependencies as the lazy plan, including
            // ancestors read only inside a descendant pattern.
            let names = ast.branch_names();
            let mut references = BTreeSet::new();
            for name in names.values {
                if let Some(value) = variables.get(&name) {
                    references.extend(value.references.iter().cloned());
                    self.variables.insert(name, value.clone());
                }
            }
            for name in names.graph {
                if let Some(binding) = bindings.get(&name) {
                    self.bindings.insert(name.clone(), binding.clone());
                    if !names.from_outer
                        && binding.0 != BindingKind::Record
                        && matches!(ast, AstNode::Subquery { .. })
                    {
                        references.extend(self.read(&name, "id"));
                    }
                }
            }
            if names.from_outer || names.comprehension {
                // Only outer bindings are visible here, including LOAD records
                // with no graph ID. Local matches live in the branch trace.
                for (alias, property) in names.properties {
                    references.extend(self.read(&alias, &property));
                }
            }
            self.visit(pattern);
            if let AstNode::Subquery {
                value:
                    super::super::gql_ir::SubqueryValue::Collect(expr)
                    | super::super::gql_ir::SubqueryValue::Comprehension(expr),
                ..
            } = ast
            {
                self.expression(expr);
            }
            self.bindings = bindings;
            self.variables = variables;
            self.link_count = link_count;
            self.cases = cases;
            if let AstNode::Subquery { alias, .. } = ast {
                self.cases.remove(alias);
                // Keep the result connected to its outer inputs.
                self.variables.insert(
                    alias.clone(),
                    ColumnLineage {
                        kind: ColumnKind::Expression,
                        references,
                        reducer_alias: None,
                    },
                );
            }
            return;
        }
        for input in ast.children() {
            self.visit(input);
        }
        match ast {
            AstNode::OuterRow => {}
            AstNode::Match { start, links } | AstNode::MatchNext { start, links, .. } => {
                let nodes = std::iter::once(start).chain(links.iter().map(|link| &link.target));
                // A repeated variable can acquire its label at a later hop.
                for node in nodes.clone() {
                    self.bind(
                        Some(&node.variable),
                        BindingKind::Node,
                        node.label.as_deref(),
                    );
                }
                for node in nodes {
                    for key in node.properties.keys() {
                        self.read(&node.variable, key);
                    }
                }
                self.link_count += links.len();
                for link in links {
                    self.bind(
                        link.variable.as_deref(),
                        BindingKind::Link,
                        link.label.as_deref(),
                    );
                }
            }
            AstNode::LoadEach {
                parts,
                format,
                variable,
                ..
            } => {
                for part in parts {
                    self.inspect_expression(part, Some(*format));
                }
                self.dependencies
                    .file_fields
                    .entry(variable.clone())
                    .or_default();
                self.bind(Some(variable), BindingKind::Record, None);
            }
            AstNode::LoadFile { variable, .. } => {
                self.bind(Some(variable), BindingKind::Record, None)
            }
            AstNode::LoadBinding { name, variable } => {
                self.dependencies.records.insert(name.clone());
                self.bind(Some(variable), BindingKind::Record, None);
            }
            AstNode::NamedPath { input, alias } => {
                let (AstNode::Match { start, links } | AstNode::MatchNext { start, links, .. }) =
                    input.as_ref()
                else {
                    return; // MATCH lowering reports invalid placement.
                };
                self.record_path(
                    alias,
                    std::iter::once(start).chain(links.iter().map(|l| &l.target)),
                    links.iter(),
                );
            }
            AstNode::MatchRange { alias, start, .. }
            | AstNode::MatchRanges { alias, start, .. }
            | AstNode::OptionalPath { alias, start, .. } => {
                let segments = ast.path_segments();
                let nodes = std::iter::once(start).chain(segments.iter().map(|s| &s.link.target));
                for node in nodes.clone() {
                    self.bind(
                        Some(&node.variable),
                        BindingKind::Node,
                        node.label.as_deref(),
                    );
                    for key in node.properties.keys() {
                        self.read(&node.variable, key);
                    }
                }
                let mut anchor = start;
                let mut links = Vec::new();
                for segment in segments.iter() {
                    let link = &segment.link;
                    let count = segment.width();
                    self.link_count += count;
                    let occurrences = std::iter::repeat_n(link, count);
                    if segment.hops.is_some() {
                        self.bind(None, BindingKind::Link, link.label.as_deref());
                        if let Some(name) = &link.variable {
                            self.record_path(name, [anchor, &link.target], occurrences.clone());
                        }
                    } else {
                        self.bind(
                            link.variable.as_deref(),
                            BindingKind::Link,
                            link.label.as_deref(),
                        );
                    }
                    links.extend(occurrences);
                    anchor = &link.target;
                }
                self.record_path(alias, nodes, links.into_iter());
            }
            AstNode::OptionalLink { variable, kind, .. } => {
                self.link_count += 1;
                self.bind(Some(variable), BindingKind::Link, kind.as_deref())
            }
            AstNode::Exists { .. } | AstNode::Subquery { .. } | AstNode::IsNull { .. } => {} // Entity identity test, no authored property.
            AstNode::ArgumentEquals { property, .. } => {
                self.read(&property.variable, &property.name);
            }
            AstNode::Unwind {
                items, position, ..
            } => {
                self.cases.remove(&items.alias);
                if let Some(name) = position {
                    self.cases.remove(name);
                }
                let mut lineage = self.expression(&items.expression);
                // An element and its position depend on the list, but neither
                // is a direct property or the entire upstream reducer result.
                lineage.kind = ColumnKind::Expression;
                lineage.reducer_alias = None;
                if let Some(name) = position {
                    self.variables.insert(name.clone(), lineage.clone());
                }
                self.variables.insert(items.alias.clone(), lineage);
            }
            AstNode::With { columns, .. }
            | AstNode::WithOnly { columns, .. }
            | AstNode::GroupResults { columns, .. } => {
                let incoming: Vec<_> = columns
                    .iter()
                    .map(|item| (item.alias.clone(), self.expression(&item.expression)))
                    .collect();
                let cases: Vec<_> = columns
                    .iter()
                    .map(|item| (item.alias.clone(), self.selection(&item.expression)))
                    .collect();
                if let Some(order) = order {
                    // Record properties used only for sorting before dropping
                    // their bindings. They do not contribute to output values.
                    self.inspect_order(order);
                }
                let keep = match ast {
                    AstNode::WithOnly { keep, .. } => Some(keep.as_slice()),
                    AstNode::GroupResults { .. } => Some([].as_slice()),
                    _ => None,
                };
                if let Some(keep) = keep {
                    self.bindings.retain(|alias, _| keep.contains(alias));
                    self.variables.clear();
                    self.cases.clear();
                }
                for (alias, case) in cases {
                    if let Some(case) = case {
                        self.cases.insert(alias, case);
                    } else {
                        self.cases.remove(&alias);
                    }
                }
                self.variables.extend(incoming);
            }
            AstNode::Modify { modifier, .. } => self.inspect_order(modifier),
            AstNode::Where { predicate, .. } => {
                self.expression(predicate);
            }
            AstNode::Project { property, .. } => {
                self.project(format!("{}.{}", property.variable, property.name), property)
            }
            AstNode::Return { columns, .. } => {
                for column in columns {
                    self.project(column.alias.clone(), &column.property);
                }
            }
            AstNode::Aggregate {
                keys, aggregates, ..
            }
            | AstNode::AggregatedWith {
                keys, aggregates, ..
            } => {
                let mut outputs = BTreeMap::new();
                for key in keys {
                    let mut lineage = self.expression(&key.expression);
                    if lineage.reducer_alias.take().is_some() {
                        lineage.kind = ColumnKind::Expression;
                    }
                    outputs.insert(key.alias.clone(), lineage);
                }
                for item in aggregates {
                    let mut lineage = self.expression(&item.input.expression);
                    lineage.kind = ColumnKind::Aggregate(item.reducer);
                    lineage.reducer_alias = Some(item.input.alias.clone());
                    outputs.insert(item.input.alias.clone(), lineage);
                }
                if matches!(ast, AstNode::AggregatedWith { .. }) {
                    self.bindings.clear();
                    self.cases.clear();
                    self.variables = outputs;
                } else {
                    self.metadata.info.returns = outputs;
                }
            }
            AstNode::ReturnExpressions { columns, .. } => {
                for column in columns {
                    if let Some(case) = self.selection(&column.expression) {
                        self.dependencies.cases.insert(column.alias.clone(), case);
                    }
                    let lineage = self.expression(&column.expression);
                    self.metadata
                        .info
                        .returns
                        .insert(column.alias.clone(), lineage);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};

    #[test]
    fn property_projection_tracks_optional_link_and_repeated_node_scope() {
        let pattern = matching(
            node("a").with_property("name", lit("alpha")),
            [outgoing("r", node("a").with_label("Item")).with_type("REPEATS")],
        );
        let optional = AstNode::OptionalLink {
            input: Box::new(pattern),
            source: "a".into(),
            target: "a".into(),
            variable: "s".into(),
            kind: Some("USES".into()),
        };
        let filtered = AstNode::ArgumentEquals {
            input: Box::new(optional),
            property: Property::new("a", "score"),
            argument: "wanted".into(),
        };
        let query = AstNode::Project {
            input: Box::new(filtered),
            property: Property::new("s", "weight"),
        };
        let mut metadata = RunnerMetadata::default();
        metadata.inspect(&query);
        let info = metadata.info;
        assert_eq!(
            info.node_properties["Item"],
            ["name".into(), "score".into()].into()
        );
        assert_eq!(
            info.relationship_types,
            ["REPEATS".into(), "USES".into()].into()
        );
        assert_eq!(
            info.relationship_properties["USES"],
            ["weight".into()].into()
        );
        assert_eq!(info.returns["s.weight"].kind, ColumnKind::Property);
    }
}
