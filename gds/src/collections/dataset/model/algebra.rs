//! The relational algebra over formed tables: the traditional operators, bound by the Form.
//!
//! A [`FormedFrame`] has a Form, and the Form is a norm: it says what the table's attributes may
//! hold. An operator is not free of it. Each one is first measured against the Form (or the two
//! Forms, for a join), and is refused with its ground if the Form does not allow it: a join on
//! keys that cannot be the same kind of thing, a filter on a value the attribute can never hold,
//! a total over something that is not a number. If it is allowed, the operator derives the Form
//! of its result, BaseFrame executes it on the appearance, and the result is taken under the derived
//! Form row by row ([`FormedFrame::over`]). A row the derived Form refuses would mean the rule
//! and the engine disagree, and is reported as [`AlgebraRefusal::Unsound`], not hidden.
//!
//! Keys compare by equality (`joined_with`) or through the sort hierarchy (`joined_under`: a
//! `bolt` is below `hardware`). A result that is not a table of the same things (a join, a group)
//! has no key. Every result remembers how it was told ([`FormedFrame::sentence`]).
//!
//! This is the MetaFrame's own game: the relational side, bound by the Form, with no Corpus and
//! no Language in it.

use std::collections::BTreeMap;
use std::fmt;

use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataframe::{col, lit, JoinType};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::feature::featstruct::{FeatStruct, FeatValue};
use crate::collections::dataset::core::taxonomy::TaxonomyError;
use crate::collections::dataset::model::appropriateness::{Meaning, MeaningSchema, Relation};
use crate::collections::dataset::model::formed::{FormedFrame, Row, RowRefusal};

/// Why an operator was refused. The tables are unchanged.
#[derive(Debug)]
pub enum AlgebraRefusal {
    /// The Form has no such attribute.
    NotAnAttribute { step: String, attribute: String },
    /// A filter by a flag, on an attribute that is not one.
    NotAFlag { attribute: String },
    /// A total, minimum or maximum over an attribute that is not a number.
    NotANumber { attribute: String },
    /// A filter on a value the attribute can never hold: it would keep nothing, whatever the rows.
    NeverHolds { attribute: String, value: String },
    /// Two keys that cannot be the same kind of thing.
    KeysDoNotMeet { left: String, right: String, why: String },
    /// A name on both sides that would be two columns of one name.
    Collision { attribute: String },
    /// A step through the hierarchy, on an attribute that is not a sort of one.
    NotASort { attribute: String },
    /// A step through the hierarchy, and a Form that has none.
    NoHierarchy,
    /// Two Forms whose hierarchies are not the same one.
    HierarchiesDiffer,
    /// A sort the hierarchy does not have.
    UnknownSort { sort: String },
    /// Nothing to show, or nothing to group by.
    Empty { step: String },
    /// The derived Form refused what the engine produced: the rule and the engine disagree.
    Unsound { step: String, source: RowRefusal },
    Rows(RowRefusal),
    Polars(PolarsError),
    Taxonomy(TaxonomyError),
}

impl fmt::Display for AlgebraRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnAttribute { step, attribute } => {
                write!(f, "{step}: the Form has no attribute `{attribute}`")
            }
            Self::NotAFlag { attribute } => write!(f, "`{attribute}` is not a flag, so it cannot decide which rows are kept"),
            Self::NotANumber { attribute } => write!(f, "`{attribute}` is not a number, so it cannot be totalled"),
            Self::NeverHolds { attribute, value } => write!(
                f,
                "`{attribute}` can never hold `{value}` under this Form, so keeping it would keep nothing"
            ),
            Self::KeysDoNotMeet { left, right, why } => {
                write!(f, "`{left}` and `{right}` cannot be the same kind of thing: {why}")
            }
            Self::Collision { attribute } => {
                write!(f, "`{attribute}` is on both sides; show only one of them first")
            }
            Self::NotASort { attribute } => write!(f, "`{attribute}` does not hold a sort of the hierarchy"),
            Self::NoHierarchy => write!(f, "the Form has no sort hierarchy to go through"),
            Self::HierarchiesDiffer => write!(f, "the two Forms do not share one sort hierarchy"),
            Self::UnknownSort { sort } => write!(f, "the hierarchy has no sort `{sort}`"),
            Self::Empty { step } => write!(f, "{step}: nothing was named"),
            Self::Unsound { step, source } => write!(
                f,
                "{step}: the derived Form does not admit what the engine produced ({source}): the rule and the engine disagree"
            ),
            Self::Rows(error) => write!(f, "{error}"),
            Self::Polars(error) => write!(f, "{error}"),
            Self::Taxonomy(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for AlgebraRefusal {}

impl From<RowRefusal> for AlgebraRefusal {
    fn from(error: RowRefusal) -> Self {
        Self::Rows(error)
    }
}

impl From<PolarsError> for AlgebraRefusal {
    fn from(error: PolarsError) -> Self {
        Self::Polars(error)
    }
}

impl From<TaxonomyError> for AlgebraRefusal {
    fn from(error: TaxonomyError) -> Self {
        Self::Taxonomy(error)
    }
}

/// Which rows of the left a join keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keeping {
    /// Only the rows that found a partner.
    Matched,
    /// Every row; what found no partner leaves the right's attributes unsaid.
    All,
}

impl Keeping {
    fn join_type(self) -> JoinType {
        match self {
            Keeping::Matched => JoinType::Inner,
            Keeping::All => JoinType::Left,
        }
    }

    fn said(self) -> &'static str {
        match self {
            Keeping::Matched => "",
            Keeping::All => " keeping every row",
        }
    }
}

/// What a group totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Total {
    /// How many rows are in the group: `count`.
    Count,
    /// The sum of a number attribute: `sum_<attribute>`.
    Sum(String),
    /// The smallest: `min_<attribute>`.
    Min(String),
    /// The largest: `max_<attribute>`.
    Max(String),
}

impl Total {
    pub fn sum(attribute: &str) -> Self {
        Total::Sum(attribute.to_string())
    }

    pub fn min(attribute: &str) -> Self {
        Total::Min(attribute.to_string())
    }

    pub fn max(attribute: &str) -> Self {
        Total::Max(attribute.to_string())
    }

    /// The attribute the total is called in the result.
    pub fn called(&self) -> String {
        match self {
            Total::Count => "count".to_string(),
            Total::Sum(attribute) => format!("sum_{attribute}"),
            Total::Min(attribute) => format!("min_{attribute}"),
            Total::Max(attribute) => format!("max_{attribute}"),
        }
    }

    fn over(&self) -> Option<&str> {
        match self {
            Total::Count => None,
            Total::Sum(attribute) | Total::Min(attribute) | Total::Max(attribute) => Some(attribute),
        }
    }
}

impl FormedFrame {
    /// Keep the rows where a flag attribute is true.
    pub fn keeping(&self, flag: &str) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("keeping {flag}");
        match self.form().entries().get(flag) {
            None => return Err(not_an_attribute(&step, flag)),
            Some(Meaning::Flag) => {}
            Some(_) => return Err(AlgebraRefusal::NotAFlag { attribute: flag.to_string() }),
        }
        let kept = self.appearance()?.filter(col(flag))?;
        self.derived(&step, self.form().clone(), self.key(), kept)
    }

    /// Keep the rows where an attribute holds exactly this value. A value the Form says the
    /// attribute can never hold is refused: it would keep nothing.
    pub fn keeping_value(&self, attribute: &str, value: FeatValue) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("keeping {attribute} = {}", show(&value));
        if !self.form().entries().contains_key(attribute) {
            return Err(not_an_attribute(&step, attribute));
        }
        let probe = FeatStruct::Dict(Row::from([(attribute.to_string(), value.clone())]));
        if !self.form().admits(&probe) {
            return Err(AlgebraRefusal::NeverHolds {
                attribute: attribute.to_string(),
                value: show(&value),
            });
        }
        let equal = match &value {
            FeatValue::Text(text) => col(attribute).eq(lit(text.as_str())),
            FeatValue::Number(number) => col(attribute).eq(lit(*number)),
            FeatValue::Bool(flag) => col(attribute).eq(lit(*flag)),
            _ => return Err(AlgebraRefusal::NeverHolds { attribute: attribute.to_string(), value: show(&value) }),
        };
        let kept = self.appearance()?.filter(equal)?;
        self.derived(&step, self.form().clone(), self.key(), kept)
    }

    /// Keep the rows whose attribute is the sort `sort` or any sort below it.
    pub fn keeping_under(&self, attribute: &str, sort: &str) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("keeping {attribute} under {sort}");
        let taxonomy = self.form().taxonomy().ok_or(AlgebraRefusal::NoHierarchy)?;
        match self.form().entries().get(attribute) {
            None => return Err(not_an_attribute(&step, attribute)),
            Some(Meaning::Sort(_)) => {}
            Some(_) => return Err(AlgebraRefusal::NotASort { attribute: attribute.to_string() }),
        }
        if !taxonomy.contains(sort) {
            return Err(AlgebraRefusal::UnknownSort { sort: sort.to_string() });
        }
        let probe = FeatStruct::Dict(Row::from([(attribute.to_string(), FeatValue::text(sort))]));
        if !self.form().admits(&probe) {
            return Err(AlgebraRefusal::NeverHolds { attribute: attribute.to_string(), value: sort.to_string() });
        }
        let mut below: Vec<String> = taxonomy.descendants(sort)?.into_iter().collect();
        below.push(sort.to_string());
        let sorts = Table::new("model").text("sort", below).build_base().map_err(RowRefusal::Frame)?;
        let kept = BaseFrame::materialize(self.appearance()?.lazyframe().clone().join(
            sorts.lazyframe().clone(),
            vec![col(attribute)],
            vec![col("sort")],
            JoinType::Semi.into(),
        ))?;
        self.derived(&step, self.form().clone(), self.key(), kept)
    }

    /// Show only these attributes. The key stays a key if it is shown.
    pub fn showing(&self, attributes: &[&str]) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("showing {}", attributes.join(", "));
        if attributes.is_empty() {
            return Err(AlgebraRefusal::Empty { step });
        }
        for attribute in attributes {
            if !self.form().entries().contains_key(*attribute) {
                return Err(not_an_attribute(&step, attribute));
            }
        }
        let kept: BTreeMap<String, Meaning> = self
            .form()
            .entries()
            .iter()
            .filter(|(name, _)| attributes.contains(&name.as_str()))
            .map(|(name, meaning)| (name.clone(), meaning.clone()))
            .collect();
        let form = form_of(kept, self.form().relations(), self.form().taxonomy());
        let key = self.key().filter(|key| attributes.contains(key));
        let shown = BaseFrame::materialize(
            self.appearance()?.lazyframe().clone()
                .select_exprs(attributes.iter().map(|attribute| col(*attribute)).collect()),
        )?;
        self.derived(&step, form, key, shown)
    }

    /// Join to another table where this table's `left` equals the other's `right`.
    pub fn joined_with(
        &self,
        other: &FormedFrame,
        left: &str,
        right: &str,
        keeping: Keeping,
    ) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("joined with {} on {left} = {right}{}", other.sentence(), keeping.said());
        self.meet(other, left, right, false, &step)?;
        // the right's key is the left's, and is not said twice
        let form = self.joined_form(other, Some(right), &step)?;
        let joined = BaseFrame::materialize(self.appearance()?.lazyframe().clone().join(
            other.appearance()?.lazyframe().clone(),
            vec![col(left)],
            vec![col(right)],
            keeping.join_type().into(),
        ))?;
        self.derived(&step, form, None, joined)
    }

    /// Join to another table where this table's `left` is the sort `right` holds or any sort
    /// below it: a `bolt` finds the family of `hardware`. Both Forms share one hierarchy. The sort
    /// it was found under stays, as the other table's `right`.
    pub fn joined_under(
        &self,
        other: &FormedFrame,
        left: &str,
        right: &str,
        keeping: Keeping,
    ) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!("joined under {} on {left} below {right}{}", other.sentence(), keeping.said());
        self.meet(other, left, right, true, &step)?;
        let form = self.joined_form(other, None, &step)?;
        let taxonomy = self.form().taxonomy().ok_or(AlgebraRefusal::NoHierarchy)?;
        let mut nodes = Vec::new();
        let mut ancestors = Vec::new();
        for sort in taxonomy.sorts() {
            for ancestor in taxonomy.ancestors(sort)?.into_iter().chain(std::iter::once(sort.clone())) {
                nodes.push(sort.clone());
                ancestors.push(ancestor);
            }
        }
        let at_or_above = Table::new("model")
            .text("node", nodes)
            .text("ancestor", ancestors)
            .build_base()
            .map_err(RowRefusal::Frame)?;
        // Find the partners before the outer join so it retains an unmatched row once.
        let partners = at_or_above.lazyframe().clone().join(
            other.appearance()?.lazyframe().clone(),
            vec![col("ancestor")],
            vec![col(right)],
            JoinType::Inner.into(),
        );
        let joined = BaseFrame::materialize(
            self.appearance()?.lazyframe().clone()
                .join(partners, vec![col(left)], vec![col("node")], keeping.join_type().into())
                .rename(&["ancestor"], &[right], true),
        )?;
        self.derived(&step, form, None, joined)
    }

    /// Group by these attributes and total. The result has the keys and a number for each total,
    /// and no key of its own.
    pub fn grouped(&self, by: &[&str], totals: &[Total]) -> Result<FormedFrame, AlgebraRefusal> {
        let step = format!(
            "grouped by {} totalling {}",
            by.join(", "),
            totals.iter().map(Total::called).collect::<Vec<_>>().join(", ")
        );
        if by.is_empty() || totals.is_empty() {
            return Err(AlgebraRefusal::Empty { step });
        }
        let mut attributes: BTreeMap<String, Meaning> = BTreeMap::new();
        for attribute in by {
            match self.form().entries().get(*attribute) {
                Some(meaning) => {
                    attributes.insert((*attribute).to_string(), meaning.clone());
                }
                None => return Err(not_an_attribute(&step, attribute)),
            }
        }
        let mut aggregates = Vec::new();
        for total in totals {
            if let Some(attribute) = total.over() {
                match self.form().entries().get(attribute) {
                    None => return Err(not_an_attribute(&step, attribute)),
                    Some(Meaning::Number) => {}
                    Some(_) => return Err(AlgebraRefusal::NotANumber { attribute: attribute.to_string() }),
                }
            }
            let called = total.called();
            if attributes.contains_key(&called) {
                return Err(AlgebraRefusal::Collision { attribute: called });
            }
            attributes.insert(called.clone(), Meaning::Number);
            aggregates.push(match total {
                Total::Count => col(by[0]).len().alias(called.as_str()),
                Total::Sum(attribute) => col(attribute.as_str()).sum().alias(called.as_str()),
                Total::Min(attribute) => col(attribute.as_str()).min().alias(called.as_str()),
                Total::Max(attribute) => col(attribute.as_str()).max().alias(called.as_str()),
            });
        }
        let form = form_of(attributes, &[], self.form().taxonomy());
        let grouped = BaseFrame::materialize(
            self.appearance()?.lazyframe().clone()
                .group_by(by.iter().map(|attribute| col(*attribute)).collect(), false)
                .agg(aggregates),
        )?;
        self.derived(&step, form, None, grouped)
    }

    /// Whether the two keys can be the same kind of thing, by the two Forms.
    fn meet(
        &self,
        other: &FormedFrame,
        left: &str,
        right: &str,
        through_hierarchy: bool,
        step: &str,
    ) -> Result<(), AlgebraRefusal> {
        let on_left = self.form().entries().get(left).ok_or_else(|| not_an_attribute(step, left))?;
        let on_right = other.form().entries().get(right).ok_or_else(|| not_an_attribute(step, right))?;
        let refuse = |why: &str| AlgebraRefusal::KeysDoNotMeet {
            left: left.to_string(),
            right: right.to_string(),
            why: why.to_string(),
        };
        if through_hierarchy || matches!((on_left, on_right), (Meaning::Sort(_), Meaning::Sort(_))) {
            let (Meaning::Sort(x), Meaning::Sort(y)) = (on_left, on_right) else {
                return Err(AlgebraRefusal::NotASort {
                    attribute: if matches!(on_left, Meaning::Sort(_)) { right } else { left }.to_string(),
                });
            };
            let (a, b) = (
                self.form().taxonomy().ok_or(AlgebraRefusal::NoHierarchy)?,
                other.form().taxonomy().ok_or(AlgebraRefusal::NoHierarchy)?,
            );
            if a.fingerprint()? != b.fingerprint()? {
                return Err(AlgebraRefusal::HierarchiesDiffer);
            }
            // sorts that share nothing below them can never meet
            if matches!(a.unify(x, y)?, None) {
                return Err(refuse(&format!("`{x}` and `{y}` clash in the hierarchy")));
            }
            return Ok(());
        }
        match (on_left, on_right) {
            (Meaning::Number, Meaning::Number) | (Meaning::Flag, Meaning::Flag) => Ok(()),
            (Meaning::Atoms(a), Meaning::Atoms(b)) if a.intersection(b).next().is_some() => Ok(()),
            (Meaning::Atoms(_), Meaning::Atoms(_)) => Err(refuse("their atoms share nothing")),
            _ => Err(refuse("they hold different kinds of meaning")),
        }
    }

    /// The Form of a join: the left's attributes and the right's, the key `coalesced` on the
    /// right not said twice; a name on both sides is a collision.
    fn joined_form(
        &self,
        other: &FormedFrame,
        coalesced: Option<&str>,
        step: &str,
    ) -> Result<MeaningSchema, AlgebraRefusal> {
        let mut attributes = self.form().entries().clone();
        for (name, meaning) in other.form().entries() {
            if Some(name.as_str()) == coalesced {
                continue;
            }
            if attributes.contains_key(name) {
                return Err(AlgebraRefusal::Collision { attribute: name.clone() });
            }
            attributes.insert(name.clone(), meaning.clone());
        }
        let mut relations: Vec<Relation> = self.form().relations().to_vec();
        for relation in other.form().relations() {
            if !relations.contains(relation) {
                relations.push(relation.clone());
            }
        }
        let taxonomy = match (self.form().taxonomy(), other.form().taxonomy()) {
            (Some(a), Some(b)) if a.fingerprint()? != b.fingerprint()? => {
                return Err(AlgebraRefusal::HierarchiesDiffer)
            }
            (Some(a), _) => Some(a.clone()),
            (None, b) => b.cloned(),
        };
        let form = form_of(attributes, &relations, taxonomy.as_ref());
        let issues = form.issues();
        if !issues.is_empty() {
            return Err(AlgebraRefusal::Unsound {
                step: step.to_string(),
                source: RowRefusal::Inappropriate(Vec::new()),
            });
        }
        Ok(form)
    }

    /// Take what the engine produced under the Form the rule derived. The rows must be admitted.
    fn derived(
        &self,
        step: &str,
        form: MeaningSchema,
        key: Option<&str>,
        produced: BaseFrame,
    ) -> Result<FormedFrame, AlgebraRefusal> {
        let table = FormedFrame::over(form, &produced, key).map_err(|source| AlgebraRefusal::Unsound {
            step: step.to_string(),
            source,
        })?;
        let mut trail = self.trail().to_vec();
        trail.push(step.to_string());
        Ok(table.with_trail(trail))
    }
}

fn form_of(
    attributes: BTreeMap<String, Meaning>,
    relations: &[Relation],
    taxonomy: Option<&crate::collections::dataset::core::taxonomy::Taxonomy>,
) -> MeaningSchema {
    // an agreement survives only where both its paths do
    let relations = relations
        .iter()
        .filter(|relation| {
            let Relation::Agree { left, right } = relation;
            attributes.contains_key(left.split('.').next().unwrap_or(left))
                && attributes.contains_key(right.split('.').next().unwrap_or(right))
        })
        .cloned()
        .collect();
    MeaningSchema::from_parts(attributes, relations, taxonomy.cloned())
}

fn not_an_attribute(step: &str, attribute: &str) -> AlgebraRefusal {
    AlgebraRefusal::NotAnAttribute {
        step: step.to_string(),
        attribute: attribute.to_string(),
    }
}

fn show(value: &FeatValue) -> String {
    match value {
        FeatValue::Text(text) => text.clone(),
        FeatValue::Number(number) => number.to_string(),
        FeatValue::Bool(flag) => flag.to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::model::builder::FormBuilder;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn hierarchy(builder: &mut FormBuilder) {
        builder.root_sort("part").unwrap();
        for (sort, under) in [
            ("hardware", "part"),
            ("electronic", "part"),
            ("fastener", "hardware"),
            ("bolt", "fastener"),
            ("resistor", "electronic"),
        ] {
            builder.sort_under(sort, under).unwrap();
        }
    }

    fn parts() -> FormedFrame {
        let mut builder = FormBuilder::new();
        hierarchy(&mut builder);
        builder.license_sort("kind", "part").unwrap();
        builder.license_atoms("material", ["steel", "copper"]).unwrap();
        builder.license_number("sku").unwrap();
        builder.license_number("qty").unwrap();
        builder.license_flag("stocked").unwrap();
        let mut table = FormedFrame::define(builder.build().unwrap(), Some("sku")).unwrap().named("parts");
        for (sku, kind, material, qty, stocked) in [
            (1, "bolt", "steel", 40, true),
            (2, "fastener", "steel", 60, false),
            (3, "resistor", "copper", 900, true),
            (4, "hardware", "steel", 5, true),
        ] {
            table
                .insert(Row::from([
                    (s("sku"), FeatValue::Number(sku)),
                    (s("kind"), FeatValue::text(kind)),
                    (s("material"), FeatValue::text(material)),
                    (s("qty"), FeatValue::Number(qty)),
                    (s("stocked"), FeatValue::Bool(stocked)),
                ]))
                .unwrap();
        }
        table
    }

    fn families() -> FormedFrame {
        let mut builder = FormBuilder::new();
        hierarchy(&mut builder);
        builder.license_sort("sort", "part").unwrap();
        builder.license_atoms("family", ["mechanical", "electrical"]).unwrap();
        let mut table = FormedFrame::define(builder.build().unwrap(), Some("sort")).unwrap().named("families");
        for (sort, family) in [("hardware", "mechanical"), ("electronic", "electrical")] {
            table
                .insert(Row::from([(s("sort"), FeatValue::text(sort)), (s("family"), FeatValue::text(family))]))
                .unwrap();
        }
        table
    }

    fn text(table: &FormedFrame, at: usize, attribute: &str) -> Option<FeatValue> {
        table.rows()[at].get(attribute).cloned()
    }

    #[test]
    fn keeping_filters_by_a_flag_a_value_or_a_sort_and_keeps_the_key() {
        let stocked = parts().keeping("stocked").unwrap();
        assert_eq!(stocked.len(), 3);
        assert_eq!(stocked.key(), Some("sku"));
        let steel = parts().keeping_value("material", FeatValue::text("steel")).unwrap();
        assert_eq!(steel.len(), 3);
        let hardware = parts().keeping_under("kind", "hardware").unwrap();
        let skus: Vec<_> = hardware.rows().iter().map(|row| row["sku"].clone()).collect();
        assert_eq!(skus, [FeatValue::Number(1), FeatValue::Number(2), FeatValue::Number(4)]);
    }

    #[test]
    fn the_form_refuses_what_the_attribute_can_never_hold_or_is_not() {
        let table = parts();
        assert!(matches!(table.keeping("qty"), Err(AlgebraRefusal::NotAFlag { .. })));
        assert!(matches!(table.keeping("colour"), Err(AlgebraRefusal::NotAnAttribute { .. })));
        assert!(matches!(
            table.keeping_value("material", FeatValue::text("wood")),
            Err(AlgebraRefusal::NeverHolds { .. })
        ));
        assert!(matches!(table.keeping_under("material", "hardware"), Err(AlgebraRefusal::NotASort { .. })));
        assert!(matches!(table.keeping_under("kind", "gizmo"), Err(AlgebraRefusal::UnknownSort { .. })));
    }

    #[test]
    fn showing_restricts_the_form_and_keeps_the_key_only_if_it_is_shown() {
        let shown = parts().showing(&["sku", "qty"]).unwrap();
        assert_eq!(shown.key(), Some("sku"));
        assert_eq!(shown.form().entries().len(), 2);
        let keyless = parts().showing(&["kind"]).unwrap();
        assert_eq!(keyless.key(), None);
        assert!(matches!(parts().showing(&[]), Err(AlgebraRefusal::Empty { .. })));
    }

    #[test]
    fn a_join_on_equality_cannot_see_below_a_sort_and_a_join_under_can() {
        let by_equality = parts().joined_with(&families(), "kind", "sort", Keeping::Matched).unwrap();
        assert_eq!(by_equality.len(), 1, "only the `hardware` row has the sort itself");
        let under = parts().joined_under(&families(), "kind", "sort", Keeping::Matched).unwrap();
        assert_eq!(under.len(), 4);
        let at = under.rows().iter().position(|row| row["sku"] == FeatValue::Number(1)).unwrap();
        assert_eq!(text(&under, at, "family"), Some(FeatValue::text("mechanical")));
        assert_eq!(text(&under, at, "sort"), Some(FeatValue::text("hardware")), "the sort it was found under");
    }

    #[test]
    fn keeping_every_row_leaves_the_unmatched_unsaid() {
        let mut builder = FormBuilder::new();
        hierarchy(&mut builder);
        builder.license_sort("sort", "part").unwrap();
        builder.license_atoms("family", ["mechanical"]).unwrap();
        let mut only = FormedFrame::define(builder.build().unwrap(), Some("sort")).unwrap().named("mechanics");
        only.insert(Row::from([(s("sort"), FeatValue::text("hardware")), (s("family"), FeatValue::text("mechanical"))])).unwrap();
        let all = parts().joined_under(&only, "kind", "sort", Keeping::All).unwrap();
        assert_eq!(all.len(), 4);
        let resistor = all.rows().iter().find(|row| row["sku"] == FeatValue::Number(3)).unwrap();
        assert!(!resistor.contains_key("family"), "no partner: unsaid");
        let matched = parts().joined_under(&only, "kind", "sort", Keeping::Matched).unwrap();
        assert_eq!(matched.len(), 3);
    }

    #[test]
    fn keys_that_cannot_be_the_same_kind_are_refused_with_the_reason() {
        let refused = parts().joined_with(&families(), "qty", "family", Keeping::Matched).unwrap_err();
        assert!(matches!(refused, AlgebraRefusal::KeysDoNotMeet { .. }), "{refused}");
        let atoms = parts().joined_with(&families(), "material", "family", Keeping::Matched).unwrap_err();
        assert!(atoms.to_string().contains("share nothing"), "{atoms}");
        let not_sort = parts().joined_under(&families(), "material", "sort", Keeping::Matched).unwrap_err();
        assert!(matches!(not_sort, AlgebraRefusal::NotASort { .. }), "{not_sort}");
        // the same name on both sides is a collision, said before Polars hears of it
        let collide = parts().joined_with(&parts(), "sku", "sku", Keeping::Matched).unwrap_err();
        assert!(matches!(collide, AlgebraRefusal::Collision { .. }), "{collide}");
    }

    #[test]
    fn hierarchies_that_are_not_one_refuse_the_join_under() {
        let mut builder = FormBuilder::new();
        builder.root_sort("thing").unwrap();
        builder.license_sort("sort", "thing").unwrap();
        let other = FormedFrame::define(builder.build().unwrap(), None).unwrap();
        let refused = parts().joined_under(&other, "kind", "sort", Keeping::Matched).unwrap_err();
        assert!(matches!(refused, AlgebraRefusal::HierarchiesDiffer), "{refused}");
    }

    #[test]
    fn a_group_totals_numbers_and_the_result_is_again_a_formed_table() {
        let grouped = parts()
            .grouped(&["material"], &[Total::Count, Total::sum("qty"), Total::max("qty")])
            .unwrap();
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped.key(), None);
        let steel = grouped.rows().iter().find(|row| row["material"] == FeatValue::text("steel")).unwrap();
        assert_eq!(steel["count"], FeatValue::Number(3));
        assert_eq!(steel["sum_qty"], FeatValue::Number(105));
        assert_eq!(steel["max_qty"], FeatValue::Number(60));
        assert!(matches!(
            parts().grouped(&["material"], &[Total::sum("kind")]),
            Err(AlgebraRefusal::NotANumber { .. })
        ));
    }

    #[test]
    fn a_chain_is_told_as_a_sentence() {
        let told = parts()
            .keeping("stocked")
            .unwrap()
            .joined_under(&families(), "kind", "sort", Keeping::Matched)
            .unwrap()
            .grouped(&["family"], &[Total::sum("qty")])
            .unwrap();
        assert_eq!(
            told.sentence(),
            "parts, keeping stocked, joined under families on kind below sort, grouped by family totalling sum_qty"
        );
        let mechanical = told.rows().iter().find(|row| row["family"] == FeatValue::text("mechanical")).unwrap();
        assert_eq!(mechanical["sum_qty"], FeatValue::Number(45));
    }
}
