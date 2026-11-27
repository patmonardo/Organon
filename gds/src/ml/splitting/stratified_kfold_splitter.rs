use super::training_examples_split::{ReadOnlyHugeLongArray, TrainingExamplesSplit};
use rand::prelude::SliceRandom;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StratifiedSplitError {
    #[error("Expected between 2 and {examples} validation folds, got {folds}")]
    InvalidFoldCount { folds: usize, examples: usize },
    #[error("Example ID {id} must be nonnegative")]
    NegativeExampleId { id: i64 },
    #[error("Example ID {id} occurs more than once in the split input")]
    DuplicateExampleId { id: i64 },
    #[error("Example ID {id} has target {target}, which is missing from the target set")]
    UnknownTarget { id: i64, target: i64 },
}

/// Splits examples into stratified folds using the Java GDS round-robin order.
/// Each fold's test set is one bucket and its train set contains all other buckets.
pub struct StratifiedKFoldSplitter {
    k: usize,
    ids: ReadOnlyHugeLongArray,
    targets: Box<dyn Fn(i64) -> i64 + Send + Sync>,
    random: StdRng,
    distinct_internal_targets: BTreeSet<i64>,
}

impl StratifiedKFoldSplitter {
    /// Creates a new StratifiedKFoldSplitter
    pub fn new(
        k: usize,
        ids: ReadOnlyHugeLongArray,
        targets: impl Fn(i64) -> i64 + Send + Sync + 'static,
        random_seed: Option<u64>,
        distinct_internal_targets: BTreeSet<i64>,
    ) -> Self {
        let random = match random_seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };

        Self {
            k,
            ids,
            targets: Box::new(targets),
            random,
            distinct_internal_targets,
        }
    }

    /// Creates stratified splits, panicking if the split input is invalid.
    #[track_caller]
    pub fn splits(self) -> Vec<TrainingExamplesSplit> {
        match self.try_splits() {
            Ok(splits) => splits,
            Err(error) => panic!("{error}"),
        }
    }

    /// Creates stratified splits with nonempty, disjoint train and validation sets.
    pub fn try_splits(mut self) -> Result<Vec<TrainingExamplesSplit>, StratifiedSplitError> {
        let node_count = self.ids.len();
        if self.k < 2 || self.k > node_count {
            return Err(StratifiedSplitError::InvalidFoldCount {
                folds: self.k,
                examples: node_count,
            });
        }

        let mut ids_by_target: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
        let mut seen = HashSet::with_capacity(node_count);
        for &id in self.ids.iter() {
            if id < 0 {
                return Err(StratifiedSplitError::NegativeExampleId { id });
            }
            if !seen.insert(id) {
                return Err(StratifiedSplitError::DuplicateExampleId { id });
            }

            let target = (self.targets)(id);
            if !self.distinct_internal_targets.contains(&target) {
                return Err(StratifiedSplitError::UnknownTarget { id, target });
            }
            ids_by_target.entry(target).or_default().push(id);
        }
        drop(seen);

        let (mut train_sets, mut test_sets): (Vec<_>, Vec<_>) = (0..self.k)
            .map(|fold| {
                let test_size = node_count / self.k + usize::from(fold < node_count % self.k);
                (
                    Vec::with_capacity(node_count - test_size),
                    Vec::with_capacity(test_size),
                )
            })
            .unzip();

        // Carry the round-robin offset across classes so small classes
        // do not all start in the same fold.
        for (position, id) in ids_by_target.into_values().flatten().enumerate() {
            let validation_fold = position % self.k;
            test_sets[validation_fold].push(id);
            for (fold, train) in train_sets.iter_mut().enumerate() {
                if fold != validation_fold {
                    train.push(id);
                }
            }
        }

        Ok(train_sets
            .into_iter()
            .zip(test_sets)
            .map(|(mut train, mut test)| {
                train.shuffle(&mut self.random);
                test.shuffle(&mut self.random);
                TrainingExamplesSplit::of(Arc::new(train), Arc::new(test))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn seeded_folds_partition_examples_and_balance_each_class() {
        let rows = [
            (45, -2),
            (3, 4),
            (0, -2),
            (67, 9),
            (103, -2),
            (1, 4),
            (81, -2),
            (7, -2),
            (50, 4),
            (52, -2),
            (59, -2),
        ];
        let targets = Arc::new(BTreeMap::from(rows));
        let ids = Arc::new(rows.iter().map(|&(id, _)| id).collect::<Vec<_>>());
        let expected_ids = ids.iter().copied().collect::<BTreeSet<_>>();
        let target_reads = Arc::new(AtomicUsize::new(0));
        let split = || {
            let targets = Arc::clone(&targets);
            let target_reads = Arc::clone(&target_reads);
            StratifiedKFoldSplitter::new(
                4,
                Arc::clone(&ids),
                move |id| {
                    target_reads.fetch_add(1, Ordering::Relaxed);
                    targets[&id]
                },
                Some(42),
                BTreeSet::from([-2, 4, 9, 20]),
            )
            .try_splits()
            .unwrap()
        };
        let folds = split();
        assert_eq!(target_reads.load(Ordering::Relaxed), ids.len());
        let repeated = split();
        let mut validation_ids = BTreeSet::new();
        let mut sizes = Vec::new();
        let mut counts_by_target = BTreeMap::<_, Vec<usize>>::new();

        for (fold, repeated) in folds.iter().zip(repeated) {
            let train = fold.train_set();
            let test = fold.test_set();
            assert_eq!(train, repeated.train_set());
            assert_eq!(test, repeated.test_set());
            sizes.push(test.len());

            let train_ids: BTreeSet<_> = train.iter().copied().collect();
            let test_ids: BTreeSet<_> = test.iter().copied().collect();
            assert_eq!(train_ids.len(), train.len());
            assert_eq!(test_ids.len(), test.len());
            assert!(test_ids.is_subset(&expected_ids));
            assert_eq!(
                train_ids,
                expected_ids.difference(&test_ids).copied().collect()
            );
            assert!(test_ids.iter().all(|&id| validation_ids.insert(id)));

            for target in [-2, 4, 9] {
                counts_by_target
                    .entry(target)
                    .or_default()
                    .push(test.iter().filter(|id| targets[id] == target).count());
            }
        }
        assert_eq!(validation_ids, expected_ids);
        assert_eq!(sizes, vec![3, 3, 3, 2]);
        for counts in counts_by_target.values() {
            assert!(counts.iter().max().unwrap() - counts.iter().min().unwrap() <= 1);
        }
    }

    #[test]
    fn rejects_incomplete_targets_duplicate_examples_and_empty_folds() {
        let split = |folds, ids| {
            StratifiedKFoldSplitter::new(
                folds,
                Arc::new(ids),
                |id| id % 2,
                Some(42),
                BTreeSet::from([0]),
            )
            .try_splits()
            .unwrap_err()
        };

        assert_eq!(
            split(2, vec![10, 11]),
            StratifiedSplitError::UnknownTarget { id: 11, target: 1 }
        );
        assert_eq!(
            split(2, vec![10, 10]),
            StratifiedSplitError::DuplicateExampleId { id: 10 }
        );
        assert_eq!(
            split(2, vec![10, -1]),
            StratifiedSplitError::NegativeExampleId { id: -1 }
        );
        for folds in [0, 1, 3] {
            assert_eq!(
                split(folds, vec![10, 12]),
                StratifiedSplitError::InvalidFoldCount { folds, examples: 2 }
            );
        }
    }
}
