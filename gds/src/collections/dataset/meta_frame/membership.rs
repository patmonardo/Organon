//! Exact membership over a declared finite universe. See the key-set laws
//! in `examples/dataset_mf_suppliers.ml` and their Rust example alongside it.
use super::MetaFrame;
use crate::collections::dataframe::GDSExpr;
use crate::collections::dataset::{
    feature::{Feature, SetOperation},
    plan::Plan,
    BaseFrame, Table,
};
use std::{collections::BTreeSet, marker::PhantomData, sync::Arc};

/// A MetaFrame with the domain on which its Boolean answer is warranted.
#[derive(Debug, Clone)]
pub struct MembershipModel<K = String> {
    frame: MetaFrame,
    key: String,
    universe: Arc<BTreeSet<String>>,
    predicate: GDSExpr,
    element: PhantomData<fn() -> K>,
}

const MEMBER: &str = "is_member";

fn keys(base: &BaseFrame, key: &str) -> Result<BTreeSet<String>, String> {
    if base.node().has_property(MEMBER) {
        return Err(format!("input already supplies the Feature `{MEMBER}`"));
    }
    base.node().text_keys(key)
}

fn check_subset(ids: &BTreeSet<String>, universe: &BTreeSet<String>) -> Result<(), String> {
    if let Some(id) = ids.difference(universe).next() {
        return Err(format!("key `{id}` is outside the fitted universe"));
    }
    Ok(())
}

impl MetaFrame {
    /// BF → MF. Interpret the observed keys as the complete positive set,
    /// so absence within the universe means false. Only the keys of the
    /// observations enter the Feature. The ordinary fit records admission.
    pub fn fit_membership(
        key: &str,
        universe: &BaseFrame,
        members: &BaseFrame,
    ) -> Result<MembershipModel, String> {
        MembershipModel::fit(key, universe, members)
    }
}

impl<K> MembershipModel<K> {
    /// Declare the element type K at the boundary where text IDs acquire
    /// their meaning. For example, use `MembershipModel::<SupplierId>::fit`.
    pub fn fit(key: &str, universe: &BaseFrame, members: &BaseFrame) -> Result<Self, String> {
        let domain = keys(universe, key)?;
        let selected = members.node().text_keys(key)?;
        check_subset(&selected, &domain)?;
        let predicate = Feature::membership_expr(key, &selected);
        let mut model = Self::prepare(key, Arc::new(domain), predicate)?;
        model.frame = model
            .frame
            .fit(universe)
            .map_err(|error| error.to_string())?;
        Ok(model)
    }

    fn prepare(
        key: &str,
        universe: Arc<BTreeSet<String>>,
        predicate: GDSExpr,
    ) -> Result<Self, String> {
        let feature = Feature::additive(MEMBER, predicate.clone());
        let frame = feature
            .as_model(
                &format!("membership.{key}"),
                Plan::from_var("universe").select_where(MEMBER),
            )
            .map_err(|error| error.to_string())?;
        Ok(Self {
            frame,
            key: key.into(),
            universe,
            predicate,
            element: PhantomData,
        })
    }

    /// Compose without collecting rows. The derived MetaFrame has no fit
    /// receipt of its own. Its first prediction runs both predicates together.
    /// The type parameter rules out different sorts even with identical IDs.
    ///
    /// ```compile_fail
    /// use gds::collections::dataset::{meta_frame::MembershipModel, SetOperation};
    /// enum SupplierId {}
    /// enum OrderId {}
    /// fn mixed(a: MembershipModel<SupplierId>, b: MembershipModel<OrderId>) {
    ///     a.combine(SetOperation::Union, &b);
    /// }
    /// ```
    pub fn combine(&self, op: SetOperation, other: &Self) -> Result<Self, String> {
        if self.key != other.key || self.universe != other.universe {
            return Err("Set composition requires the same key and universe".into());
        }
        let predicate = op.apply(self.predicate.clone(), other.predicate.clone());
        Self::prepare(&self.key, self.universe.clone(), predicate)
    }

    /// Derived sets have a prepared predicate and no invented fit receipt.
    pub(crate) fn derived(
        key: &str,
        universe: BTreeSet<String>,
        members: BTreeSet<String>,
    ) -> Result<Self, String> {
        check_subset(&members, &universe)?;
        Self::prepare(
            key,
            Arc::new(universe),
            Feature::membership_expr(key, &members),
        )
    }

    /// Evaluate even a composed predicate on its declared finite domain.
    pub(crate) fn extension_on<'a>(
        &self,
        key: &str,
        domain: impl Iterator<Item = &'a String>,
    ) -> Result<BTreeSet<String>, String> {
        if key != self.key || !self.universe.iter().eq(domain) {
            return Err(format!("expected the complete `{key}` universe"));
        }
        let base = Table::new("universe")
            .text(key, self.universe.iter())
            .build_base()
            .map_err(|error| error.to_string())?;
        self.frame
            .predict(&base)
            .map_err(|error| error.to_string())?
            .node()
            .text_keys(key)
    }

    /// Inspect the fitted Model, Feature, Plan and admission record.
    pub fn frame(&self) -> &MetaFrame {
        &self.frame
    }

    /// MF → BF. Select members in this scope, retaining current record
    /// values and the named Boolean Feature. New identities require a refit.
    pub fn predict(&self, scope: &BaseFrame) -> Result<BaseFrame, String> {
        check_subset(&keys(scope, &self.key)?, &self.universe)?;
        self.frame.predict(scope).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::core::table::{Rows, Table};

    fn records(ids: &[&str]) -> BaseFrame {
        Table::new("supplier")
            .text("id", ids.iter().copied())
            .build_base()
            .unwrap()
    }

    #[test]
    fn prediction_recovers_every_shortlist_and_its_restrictions() {
        let ids = ["alder", "birch", "cedar"];
        let directory = records(&ids);
        let subsets: Vec<_> = (0..8)
            .map(|mask| {
                records(
                    &ids.iter()
                        .enumerate()
                        .filter_map(|(i, &id)| (mask & (1 << i) != 0).then_some(id))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        for selected in &subsets {
            let model = MetaFrame::fit_membership("id", &directory, selected).unwrap();
            let receipt = model.frame().last_fit().unwrap();
            assert!(receipt.admission.is_admitted(MEMBER));
            assert_eq!(receipt.rows, selected.row_count());
            let members = selected.node().text_keys("id").unwrap();
            for scope in &subsets {
                let keys = scope.node().text_keys("id").unwrap();
                let answer = model.predict(scope).unwrap();
                assert_eq!(answer.node().text_keys("id").unwrap(), &members & &keys);
            }
        }
        let empty = records(&[]);
        let model = MetaFrame::fit_membership("id", &empty, &empty).unwrap();
        assert_eq!(model.predict(&empty).unwrap().row_count(), 0);
    }

    #[test]
    fn composition_is_closed_and_predicts_on_a_reordered_scope() {
        enum SupplierId {}
        type Suppliers = MembershipModel<SupplierId>;
        let directory = records(&["a", "b", "c", "d"]);
        let left = Suppliers::fit("id", &directory, &records(&["a", "b"])).unwrap();
        let right =
            Suppliers::fit("id", &records(&["d", "c", "b", "a"]), &records(&["b", "c"])).unwrap();
        for (op, expected) in [
            (SetOperation::Intersection, vec!["b"]),
            (SetOperation::Union, vec!["a", "b", "c"]),
            (SetOperation::Difference, vec!["a"]),
            (SetOperation::Symmetric, vec!["a", "c"]),
        ] {
            let combined = left.combine(op, &right).unwrap();
            assert!(combined.frame().last_fit().is_none());
            let result = combined.predict(&directory).unwrap();
            assert_eq!(
                Rows::of_base("supplier", "result", &result)
                    .text("id")
                    .unwrap(),
                expected
            );
            let refit = Suppliers::fit("id", &directory, &result).unwrap();
            let scope = records(&["c", "a"]);
            let answer = combined.predict(&scope).unwrap();
            assert_eq!(
                refit.predict(&scope).unwrap().fingerprint(),
                answer.fingerprint()
            );
            assert_eq!(
                answer.path().collect().unwrap().fingerprint(),
                answer.fingerprint()
            );
        }
        let union = left.combine(SetOperation::Union, &right).unwrap();
        let empty = union.combine(SetOperation::Difference, &union).unwrap();
        assert_eq!(empty.predict(&directory).unwrap().row_count(), 0);
        assert!(left.frame().last_fit().is_some());
    }

    #[test]
    fn composition_requires_a_common_key_and_universe() {
        let ids = records(&["a", "b"]);
        let other = Table::new("supplier")
            .text("code", ["a", "b"])
            .build_base()
            .unwrap();
        let subset = records(&["a"]);
        let left = MetaFrame::fit_membership("id", &ids, &subset).unwrap();
        let different_key = MetaFrame::fit_membership("code", &other, &other).unwrap();
        let different_domain = MetaFrame::fit_membership("id", &subset, &subset).unwrap();
        for right in [different_key, different_domain] {
            assert!(left.combine(SetOperation::Intersection, &right).is_err());
        }
    }

    #[test]
    fn search_and_prediction_keep_current_records_and_replay_the_path() {
        let directory = records(&["a", "b", "c"]);
        let model = MetaFrame::fit_membership("id", &directory, &records(&["a", "c"])).unwrap();
        let current = Table::new("supplier")
            .text("id", ["c", "b", "a"])
            .text("name", ["New Co.", "New Co.", "Other"])
            .opt_text("address", vec![None, None, Some("S. Ave".into())])
            .build_base()
            .unwrap();
        let fields = ["name", "address"];
        let scope = current.search_text(&fields, " CO. ").unwrap();
        assert_eq!(scope.row_count(), 2);
        let result = model.predict(&scope).unwrap();
        let rows = Rows::of_base("supplier", "shortlist", &result);
        assert_eq!(rows.text("id").unwrap(), ["c"]);
        assert_eq!(rows.text("name").unwrap(), ["New Co."]);
        assert_eq!(rows.bool(MEMBER).unwrap(), [true]);
        assert_eq!(
            result.path().collect().unwrap().fingerprint(),
            result.fingerprint()
        );
        // The returned Base can itself determine the next Model. Fitting
        // the narrowed list must leave the original list intact.
        let narrowed = MetaFrame::fit_membership("id", &current, &result).unwrap();
        let replay = narrowed.predict(&current).unwrap();
        assert_eq!(replay.fingerprint(), result.fingerprint());
        assert_eq!(model.predict(&current).unwrap().row_count(), 2);
        assert_eq!(current.search_text(&fields, ".*").unwrap().row_count(), 0);
        assert_eq!(current.search_text(&fields, "ave").unwrap().row_count(), 1);
        assert_eq!(current.search_text(&fields, " ").unwrap().row_count(), 3);
    }

    #[test]
    fn unknown_or_invalid_identities_and_feature_collisions_are_refused() {
        let directory = records(&["a", "b"]);
        let model = MetaFrame::fit_membership("id", &directory, &records(&["a"])).unwrap();
        for invalid in [
            records(&["unknown"]),
            records(&["a", "a"]),
            Table::new("null")
                .opt_text("id", vec![None])
                .build_base()
                .unwrap(),
            Table::new("number")
                .u64("id", vec![1])
                .build_base()
                .unwrap(),
            Table::new("missing")
                .text("name", ["a"])
                .build_base()
                .unwrap(),
        ] {
            assert!(MetaFrame::fit_membership("id", &directory, &invalid).is_err());
            assert!(model.predict(&invalid).is_err());
        }
        let collision = Table::new("collision")
            .text("id", ["b"])
            .bool(MEMBER, vec![true])
            .build_base()
            .unwrap();
        assert!(MetaFrame::fit_membership("id", &collision, &records(&["b"])).is_err());
        assert!(model.predict(&collision).is_err());
    }
}
