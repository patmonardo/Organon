//! Kernel scheduling for dependent reads within one MATCH. The traversal
//! owns the specialized elements. Only the resolver is borrowed across yields.
use super::*;
use crate::collections::dataframe::{
    lit,
    pl::{AnyValue, NULL},
};
use crate::collections::dataset::base_frame::data_resolver::arguments::{bind_row, scalar};
use crate::collections::dataset::base_frame::source_provider::SourcePredicate;

pub(in crate::collections::dataset::path) struct Reads<'a> {
    pub resolver: &'a mut DataResolver,
    pub args: Option<&'a SourceArguments>,
}

impl PatternElement {
    pub(super) fn specialize(
        &mut self,
        lookup: &mut impl FnMut(&str, &str) -> PolarsResult<GDSExpr>,
    ) -> PolarsResult<()> {
        let mut properties = match self {
            Self::Node(node) => {
                if let Some(identity) = node.identity() {
                    node.set_identity(Some(bind_row(identity, lookup)?));
                }
                node.properties().clone()
            }
            Self::Link(link) => link.properties().clone(),
        };
        for expr in properties.values_mut() {
            *expr = bind_row(expr, lookup)?;
        }
        match self {
            Self::Node(node) => node.set_properties(properties),
            Self::Link(link) => link.set_properties(properties),
        }
        Ok(())
    }
}

impl Pattern {
    /// Validate the whole clause before opening a source. Only Nodes carry
    /// across comma-separated patterns. A variable-length Link is a list.
    pub(in crate::collections::dataset::path) fn plan_reads(
        &mut self,
        nodes: &mut BTreeSet<String>,
        resolver: &DataResolver,
        args: Option<&SourceArguments>,
        independent: bool,
        terms: &mut BTreeMap<String, Vec<SourcePredicate>>,
    ) -> PolarsResult<()> {
        let mut reversible = independent && self.identifier.is_none() && self.chain.len() >= 3;
        let mut links = BTreeSet::new();
        for (index, element) in self.chain.iter().enumerate() {
            let mut dependent = false;
            let (properties, identity) = match element {
                PatternElement::Node(node) => (node.properties(), node.identity()),
                PatternElement::Link(link) => (link.properties(), None),
            };
            for expr in properties.values().chain(identity) {
                reversible &= matches!(expr, GDSExpr::Literal(_))
                    || matches!(expr, GDSExpr::Column(name) if name.starts_with("$args."));
                let _ = bind_row(expr, &mut |alias, field| {
                    if !nodes.contains(alias) && !links.contains(alias) {
                        return Err(error(format!(
                            "MATCH dependency {alias}.{field} requires an earlier Node or single Link in scope"
                        )));
                    }
                    dependent = true;
                    Ok(lit(NULL))
                })?;
            }
            if dependent {
                self.deferred.insert(index, element.clone());
            }
            match element {
                PatternElement::Node(n) => {
                    if let Some(name) = n.identifier() {
                        reversible &= nodes.insert(name.to_owned());
                    }
                }
                PatternElement::Link(l) if !l.hops().multi() => {
                    reversible &= resolver.can_expand_hop(l.direction().reversed());
                    if let Some(name) = l.identifier() {
                        reversible &= links.insert(name.to_owned());
                    }
                }
                _ => reversible = false,
            }
        }
        // The first occurrence supplies the published binding for a repeated alias.
        for element in &mut self.chain {
            if let PatternElement::Node(node) = element {
                if let Some(hints) = node.identifier().and_then(|name| terms.remove(name)) {
                    node.where_terms = hints;
                }
            }
        }
        if reversible && self.deferred.is_empty() {
            self.traversal_plan =
                resolver.plan_traversal(self.start_node()?, self.end_node()?, args)?;
            // Only this execution copy changes. Plan provider reads in walk order.
            if self.reversed() {
                self.chain.reverse();
                for element in &mut self.chain {
                    if let PatternElement::Link(link) = element {
                        link.set_direction(link.direction().reversed());
                    }
                }
            }
        }
        for index in (1..self.chain.len()).step_by(2).rev() {
            let PatternElement::Link(link) = &self.chain[index] else {
                unreachable!()
            };
            // Only eager ranges need a complete table from the preceding
            // position. Provider ranges fetch their own intermediate Nodes.
            let feeds_eager_range = matches!(self.chain.get(index+2), Some(PatternElement::Link(next)) if next.hops().multi())
                && !self.provider_elements.contains(&(index + 2));
            if !feeds_eager_range
                && !self.deferred.contains_key(&index)
                && !self.deferred.contains_key(&(index + 1))
                && resolver.can_expand_hop(link.direction())
            {
                self.provider_elements.extend([index, index + 1]);
            }
        }
        Ok(())
    }

    pub(in crate::collections::dataset::path) fn reversed(&self) -> bool {
        self.traversal_plan
            .is_some_and(|plan| plan.start == TraversalStart::Last)
    }

    /// A null dependency rejects just this prefix. Never reuse the data or
    /// bound expressions installed for a previous candidate.
    pub(super) fn read_dependent(
        &mut self,
        index: usize,
        reads: Option<&mut Reads<'_>>,
    ) -> PolarsResult<bool> {
        let Some(template) = self.deferred.get(&index) else {
            return Ok(true);
        };
        let reads = reads.ok_or_else(|| error("dependent MATCH needs a live resolver"))?;
        let mut fresh = template.clone();
        let mut missing = false;
        fresh.specialize(&mut |alias, field| {
            let value = if let Some(binding) = self.outer_bindings.get(alias) {
                match binding {
                    Some(node) => node.property(field)?,
                    None => AnyValue::Null,
                }
            } else {
                let record = self.chain[..index]
                    .iter()
                    .find_map(|element| match element {
                        PatternElement::Node(n) if n.identifier() == Some(alias) => {
                            n.value().map(|v| v.property(field))
                        }
                        PatternElement::Link(l) if l.identifier() == Some(alias) => {
                            l.matches().first().map(|v| v.record.property(field))
                        }
                        _ => None,
                    });
                record
                    .ok_or_else(|| error(format!("unbound MATCH dependency {alias}.{field}")))??
            };
            if matches!(value, AnyValue::Null) {
                missing = true;
                return Ok(lit(NULL));
            }
            Ok(scalar(&format!("{alias}.{field}"), value)?.expression())
        })?;
        if missing {
            return Ok(false);
        }
        match &mut fresh {
            PatternElement::Node(n) => n.bind_arguments(reads.args)?,
            PatternElement::Link(l) => l.bind_arguments(reads.args)?,
        }
        self.chain[index] = fresh;
        self.resolve_element(index, reads.resolver, reads.args)?;
        Ok(true)
    }
}
