//! A relation is a set of pairs over two declared key sets. Its image uses
//! existential membership. Its converse can find additional witnesses.
use super::{FunctionImage, Plan};
use crate::collections::dataset::{meta_frame::MembershipModel, BaseFrame, Rows, Table};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

struct Carrier {
    key: String,
    ids: BTreeSet<String>,
}

impl Carrier {
    fn read((key, base): (&str, &BaseFrame)) -> Result<Self, String> {
        if key == "is_member" {
            return Err("is_member is reserved for the membership Feature".into());
        }
        Ok(Self {
            key: key.into(),
            ids: base.node().text_keys(key)?,
        })
    }
}

pub struct RelationPlan<A, B> {
    source: Carrier,
    target: Carrier,
    pairs: BTreeSet<(String, String)>,
    sorts: PhantomData<fn(A) -> B>,
}

impl Plan {
    /// Supply the full directories so an ID with no link is still a valid
    /// member of its carrier. The link columns use the same names as the keys.
    pub fn relation<A, B>(
        source: (&str, &BaseFrame),
        target: (&str, &BaseFrame),
        links: &BaseFrame,
    ) -> Result<RelationPlan<A, B>, String> {
        if source.0 == target.0 {
            return Err("A relation needs distinct endpoint column names".into());
        }
        let source = Carrier::read(source)?;
        let target = Carrier::read(target)?;
        let rows = Rows::of_base("relation", "links", links)
            .text_pairs(&source.key, &target.key)
            .map_err(|e| e.to_string())?;
        let mut pairs = BTreeSet::new();
        for (a, b) in rows {
            for (carrier, id) in [(&source, &a), (&target, &b)] {
                if !carrier.ids.contains(id) {
                    return Err(format!("unknown `{}` endpoint `{id}`", carrier.key));
                }
            }
            pairs.insert((a, b));
        }
        Ok(RelationPlan {
            source,
            target,
            pairs,
            sorts: PhantomData,
        })
    }

    /// Inline Studio plans use the two projections of the link table as
    /// their carriers. A source predicate must agree on every occurrence.
    pub(crate) fn trace_relation_images(
        links: &BaseFrame,
        input: &str,
        output: &str,
        predicates: &[String],
    ) -> Result<Vec<FunctionImage>, String> {
        enum Source {}
        enum Target {}
        let rows = Rows::of_base("relation", "links", links);
        let inputs = rows.text(input).map_err(|e| e.to_string())?;
        let outputs = rows.text(output).map_err(|e| e.to_string())?;
        let directory = |name: &str, ids: &[String]| {
            Table::new("carrier")
                .text(name, ids.iter().collect::<BTreeSet<_>>())
                .build_base()
                .map_err(|e| e.to_string())
        };
        let left = directory(input, &inputs)?;
        let right = directory(output, &outputs)?;
        let relation = Self::relation::<Source, Target>((input, &left), (output, &right), links)?;
        predicates
            .iter()
            .map(|predicate| {
                let mut verdicts = BTreeMap::new();
                for (key, flag) in inputs
                    .iter()
                    .zip(rows.bool(predicate).map_err(|e| e.to_string())?)
                {
                    if verdicts
                        .insert(key, flag)
                        .is_some_and(|previous| previous != flag)
                    {
                        return Err(format!("predicate `{predicate}` disagrees for `{key}`"));
                    }
                }
                let selected = verdicts
                    .into_iter()
                    .filter_map(|(id, flag)| flag.then_some(id));
                let subset = Table::new("selected")
                    .text(input, selected)
                    .build_base()
                    .map_err(|e| e.to_string())?;
                let set = MembershipModel::fit(input, &left, &subset)?;
                let image = relation.image(&set)?;
                let preimage = relation.preimage(&image)?;
                Ok(FunctionImage {
                    predicate: predicate.clone(),
                    values: image.predict(&right)?.node().text_keys(output)?,
                    preimage: preimage.predict(&left)?.node().text_keys(input)?,
                })
            })
            .collect()
    }
}

impl<A, B> RelationPlan<A, B> {
    /// All targets related to at least one selected source.
    pub fn image(&self, set: &MembershipModel<A>) -> Result<MembershipModel<B>, String> {
        let selected = set.extension_on(&self.source.key, self.source.ids.iter())?;
        let reached = self
            .pairs
            .iter()
            .filter(|(a, _)| selected.contains(a))
            .map(|(_, b)| b.clone())
            .collect();
        MembershipModel::derived(&self.target.key, self.target.ids.clone(), reached)
    }

    /// All sources related to at least one selected target.
    pub fn preimage(&self, set: &MembershipModel<B>) -> Result<MembershipModel<A>, String> {
        let selected = set.extension_on(&self.target.key, self.target.ids.iter())?;
        let reached = self
            .pairs
            .iter()
            .filter(|(_, b)| selected.contains(b))
            .map(|(a, _)| a.clone())
            .collect();
        MembershipModel::derived(&self.source.key, self.source.ids.clone(), reached)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    enum Supplier {}
    enum Product {}

    fn keys(name: &str, ids: &[&str]) -> BaseFrame {
        Table::new("keys")
            .text(name, ids.iter().copied())
            .build_base()
            .unwrap()
    }

    #[test]
    fn many_to_many_handles_duplicates_isolates_and_all_subsets() {
        let suppliers = keys("supplier", &["a", "b", "c"]);
        let products = keys("product", &["pen", "paper", "ink"]);
        let links = Table::new("offers")
            .text("supplier", ["a", "a", "b", "a"])
            .text("product", ["pen", "paper", "paper", "pen"])
            .build_base()
            .unwrap();
        let offers = Plan::relation::<Supplier, Product>(
            ("supplier", &suppliers),
            ("product", &products),
            &links,
        )
        .unwrap();
        assert!(Plan::function::<Supplier, Product>("supplier", "product", &links).is_err());
        for mask in 0..8 {
            let subset: Vec<_> = ["a", "b", "c"]
                .into_iter()
                .enumerate()
                .filter_map(|(i, id)| (mask & (1 << i) != 0).then_some(id))
                .collect();
            let selected =
                MembershipModel::fit("supplier", &suppliers, &keys("supplier", &subset)).unwrap();
            let coverage = offers.image(&selected).unwrap();
            let ids = coverage
                .predict(&products)
                .unwrap()
                .node()
                .text_keys("product")
                .unwrap();
            assert_eq!(ids.contains("pen"), subset.contains(&"a"));
            assert_eq!(ids.contains("paper"), mask & 3 != 0);
            assert!(!ids.contains("ink"));
            let alternatives = offers
                .preimage(&coverage)
                .unwrap()
                .predict(&suppliers)
                .unwrap();
            assert_eq!(alternatives.row_count(), if mask & 3 != 0 { 2 } else { 0 });
        }
        let bad = keys("supplier", &["a"]);
        assert!(Plan::relation::<Supplier, Product>(
            ("supplier", &bad),
            ("product", &products),
            &links
        )
        .is_err());
    }
}
