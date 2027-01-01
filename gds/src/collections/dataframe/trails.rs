//! A replayable list operation over a directed transition table. The caller
//! supplies the equality keys and typed payloads. Each input row is an
//! independent search, with the transition columns in traversal order.
use polars::prelude::*;
use polars_core::chunked_array::builder::get_list_builder;
use std::collections::{HashMap, HashSet};

pub(super) fn output(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    // The packed columns are start keys and payloads, eligible end keys,
    // transition source and target keys, reached payloads, transition keys
    // and payloads, followed by the minimum length and closure constraint.
    let [starts, initial, ends, from, to, reached, keys, steps, _, _] = fields else {
        polars_bail!(InvalidOperation: "invalid trail inputs");
    };
    polars_ensure!(
        [starts, ends, from, to, keys].iter().all(|f| f.dtype() == &DataType::List(Box::new(DataType::String)))
        && initial.dtype() == reached.dtype() && initial.dtype().is_list() && steps.dtype().is_list(),
        SchemaMismatch: "invalid trail keys or payloads"
    );
    let result = output_type(initial.dtype(), steps.dtype(), keys.dtype());
    Ok(Field::new(
        starts.name().clone(),
        DataType::List(Box::new(result)),
    ))
}

pub(super) fn search_output(schema: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    polars_ensure!(fields.len() == 13, InvalidOperation: "invalid trail search inputs");
    output(schema, &fields[..10])
}

fn output_type(states: &DataType, steps: &DataType, keys: &DataType) -> DataType {
    DataType::Struct(vec![
        Field::new("states".into(), states.clone()),
        Field::new("steps".into(), steps.clone()),
        Field::new("keys".into(), keys.clone()),
    ])
}

pub(super) fn evaluate(columns: &mut [Column]) -> PolarsResult<Column> {
    let n = columns[0].len();
    let dtype = output_type(columns[1].dtype(), columns[7].dtype(), columns[6].dtype());
    let mut out = get_list_builder(&dtype, n, n, columns[0].name().clone());
    for i in 0..n {
        let row = |j: usize| if columns[j].len() == 1 { 0 } else { i };
        let list = |j: usize| {
            columns[j]
                .list()?
                .get_as_series(row(j))
                .ok_or_else(|| PolarsError::ComputeError("null transition table".into()))
        };
        let starts = list(0)?;
        let mut states = list(1)?;
        let ends = list(2)?;
        let from = list(3)?;
        let to = list(4)?;
        let reached = list(5)?;
        let keys = list(6)?;
        let steps = list(7)?;
        let min = columns[8]
            .u64()?
            .get(row(8))
            .ok_or_else(|| PolarsError::ComputeError("missing trail minimum".into()))?
            as usize;
        let closed = columns[9].bool()?.get(row(9)).unwrap_or(false);
        let max = if columns.len() == 13 {
            columns[10].u64()?.get(row(10)).unwrap_or(u64::MAX) as usize
        } else {
            usize::MAX
        };
        let shortest = columns.len() == 13 && columns[11].bool()?.get(row(11)) == Some(true);
        let all = columns.len() == 13 && columns[12].bool()?.get(row(12)) == Some(true);
        let aligned = [to.len(), reached.len(), keys.len(), steps.len()]
            .iter()
            .all(|&len| len == from.len());
        polars_ensure!(starts.len() == states.len() && aligned, ShapeMismatch: "unaligned transition columns");
        polars_ensure!(states.len().saturating_add(reached.len()) <= IdxSize::MAX as usize,
            ComputeError: "trail table exceeds the Polars index size");
        let offset = states.len();
        states.append(&reached)?;
        let mut visits = get_list_builder(states.dtype(), 0, 0, "states".into());
        let mut links = get_list_builder(steps.dtype(), 0, 0, "steps".into());
        let mut claims = get_list_builder(keys.dtype(), 0, 0, "keys".into());
        let mut count = 0;
        enumerate(
            starts.str()?,
            ends.str()?,
            [from.str()?, to.str()?, keys.str()?],
            Search {
                min,
                max,
                closed,
                shortest,
                all,
            },
            |start, path| {
                let edges =
                    IdxCa::from_iter_values(PlSmallStr::EMPTY, path.iter().map(|&j| j as IdxSize));
                let nodes = IdxCa::from_iter_values(
                    PlSmallStr::EMPTY,
                    std::iter::once(start as IdxSize)
                        .chain(path.iter().map(|&j| (offset + j) as IdxSize)),
                );
                visits.append_series(&states.take(&nodes)?)?;
                links.append_series(&steps.take(&edges)?)?;
                claims.append_series(&keys.take(&edges)?)?;
                count += 1;
                Ok(())
            },
        )?;
        let payload = [
            visits.finish().into_series(),
            links.finish().into_series(),
            claims.finish().into_series(),
        ];
        let result = StructChunked::from_series(PlSmallStr::EMPTY, count, payload.iter())?;
        out.append_series(&result.into_series())?;
    }
    Ok(out.finish().into_column())
}

#[derive(Clone, Copy)]
struct Search {
    min: usize,
    max: usize,
    closed: bool,
    shortest: bool,
    all: bool,
}

// Each stack frame resumes its siblings after releasing the entering key.
// No recursion limit or guessed maximum. A state can occur many times.
fn enumerate(
    starts: &StringChunked,
    ends: &StringChunked,
    [from, to, keys]: [&StringChunked; 3],
    search: Search,
    mut emit: impl FnMut(usize, &[usize]) -> PolarsResult<()>,
) -> PolarsResult<()> {
    let Search {
        min,
        max,
        closed,
        shortest,
        ..
    } = search;
    if min > keys.len() || min > max || ends.is_empty() {
        return Ok(());
    }
    let eligible: HashSet<_> = ends.iter().flatten().collect();
    let mut outgoing = HashMap::<_, Vec<usize>>::new();
    for (row, key) in from.iter().enumerate() {
        if let Some(key) = key {
            outgoing.entry(key).or_default().push(row);
        }
    }
    if shortest {
        let graph = Transitions {
            outgoing,
            to,
            keys,
            eligible,
        };
        for (i, start) in starts.iter().enumerate() {
            let Some(start) = start else { continue };
            if min == 0 && graph.eligible.contains(start) {
                emit(i, &[])?;
            }
            if !closed && graph.eligible.len() > usize::from(graph.eligible.contains(start)) {
                graph.breadth_first(start, false, search, |path| emit(i, path))?;
            }
            if min == 1 && graph.eligible.contains(start) {
                graph.breadth_first(start, true, search, |path| emit(i, path))?;
            }
        }
        return Ok(());
    }
    let choices = |id: &str| {
        outgoing
            .get(id)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
    };
    let mut path = Vec::new();
    let mut used = HashSet::new();
    for (i, start) in starts.iter().enumerate() {
        let Some(start) = start else { continue };
        if closed && !eligible.contains(start) {
            continue;
        }
        if min == 0 && eligible.contains(start) {
            emit(i, &[])?;
        }
        if max == 0 {
            continue;
        }
        let mut stack = vec![choices(start)];
        while let Some(frame) = stack.last_mut() {
            let Some(&row) = frame.next() else {
                stack.pop();
                if let Some(last) = path.pop() {
                    if let Some(key) = keys.get(last) {
                        used.remove(key);
                    }
                }
                continue;
            };
            let (Some(next), Some(key)) = (to.get(row), keys.get(row)) else {
                continue;
            };
            if !used.insert(key) {
                continue;
            }
            path.push(row);
            if path.len() >= min && (!closed || start == next) && eligible.contains(next) {
                emit(i, &path)?;
            }
            if path.len() == max {
                path.pop();
                used.remove(key);
            } else {
                stack.push(choices(next));
            }
        }
    }
    Ok(())
}

struct Transitions<'a> {
    outgoing: HashMap<&'a str, Vec<usize>>,
    to: &'a StringChunked,
    keys: &'a StringChunked,
    eligible: HashSet<&'a str>,
}

struct Visit<'a> {
    node: &'a str,
    first: Option<&'a str>,
    depth: usize,
    // Previous visit and transition row, in discovery order.
    parents: Vec<(usize, usize)>,
}

impl Transitions<'_> {
    // Each endpoint needs only its minimum depth. Keep alternative parents
    // for ties and reconstruct only requested results, even on a layered DAG
    // with exponentially many paths to an ineligible intermediate Node.
    fn breadth_first(
        &self,
        start: &str,
        cycle: bool,
        search: Search,
        mut emit: impl FnMut(&[usize]) -> PolarsResult<()>,
    ) -> PolarsResult<()> {
        let mut visits = vec![Visit {
            node: start,
            first: None,
            depth: 0,
            parents: Vec::new(),
        }];
        let mut seen = HashMap::new();
        let mut remaining = if cycle {
            1
        } else {
            self.eligible.len() - usize::from(self.eligible.contains(start))
        };
        let mut index = 0;
        let mut limit = search.max;
        while index < visits.len() {
            let Visit {
                node, first, depth, ..
            } = visits[index];
            let target = if cycle {
                node == start
            } else {
                self.eligible.contains(node)
            };
            if depth > 0 && target {
                emit_paths(&visits, index, &mut emit)?;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
            if depth < limit {
                for &row in self.outgoing.get(node).into_iter().flatten() {
                    let (Some(next), Some(key)) = (self.to.get(row), self.keys.get(row)) else {
                        continue;
                    };
                    // Ordinary shortest paths are simple. For a nonempty
                    // return, separate searches by the first Link so that
                    // its reverse cannot masquerade as a two-hop cycle.
                    if (!cycle && next == start) || first == Some(key) {
                        continue;
                    }
                    let origin = if cycle && next != start {
                        first.or(Some(key))
                    } else {
                        None
                    };
                    let at = *seen.entry((next, origin)).or_insert_with(|| {
                        let at = visits.len();
                        visits.push(Visit {
                            node: next,
                            first: origin,
                            depth: depth + 1,
                            parents: Vec::new(),
                        });
                        if cycle && next == start {
                            limit = depth + 1;
                        }
                        at
                    });
                    let visit = &mut visits[at];
                    if visit.depth == depth + 1 && (search.all || visit.parents.is_empty()) {
                        visit.parents.push((index, row));
                    }
                }
            }
            index += 1;
        }
        Ok(())
    }
}

// Walk the predecessor DAG iteratively. Parallel transitions between the
// same two visits have different row indices and therefore different Paths.
fn emit_paths(
    visits: &[Visit<'_>],
    end: usize,
    emit: &mut impl FnMut(&[usize]) -> PolarsResult<()>,
) -> PolarsResult<()> {
    let mut path = vec![0; visits[end].depth];
    let mut stack = vec![visits[end].parents.iter()];
    while let Some(parents) = stack.last_mut() {
        let Some(&(previous, row)) = parents.next() else {
            stack.pop();
            continue;
        };
        path[visits[previous].depth] = row;
        if previous == 0 {
            emit(&path)?;
        } else {
            stack.push(visits[previous].parents.iter());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_paths_agree_with_exhaustive_trails_on_small_graphs() {
        // A triangle, parallel edges, a bridge and a self-loop. Compare
        // the two searches for every endpoint pair, including returns.
        let nodes = ["a", "b", "c", "d"];
        for undirected in [false, true] {
            let mut edges = vec![
                ("a", "b", "1"),
                ("a", "b", "2"),
                ("b", "c", "3"),
                ("c", "a", "4"),
                ("c", "d", "5"),
                ("a", "a", "6"),
            ];
            if undirected {
                for (a, b, key) in edges.clone() {
                    if a != b {
                        edges.push((b, a, key));
                    }
                }
            }
            let from: StringChunked = edges.iter().map(|e| e.0).map(Some).collect();
            let to: StringChunked = edges.iter().map(|e| e.1).map(Some).collect();
            let keys: StringChunked = edges.iter().map(|e| e.2).map(Some).collect();
            let starts: StringChunked = nodes.into_iter().map(Some).collect();
            for end in nodes {
                let ends: StringChunked = [end].into_iter().map(Some).collect();
                for min in [0, 1] {
                    for max in min..=5 {
                        let run = |shortest, all| {
                            let mut out = vec![Vec::new(); nodes.len()];
                            let search = Search {
                                min,
                                max,
                                closed: false,
                                shortest,
                                all,
                            };
                            enumerate(&starts, &ends, [&from, &to, &keys], search, |i, path| {
                                out[i].push(path.to_vec());
                                Ok(())
                            })
                            .unwrap();
                            out
                        };
                        let mut expected = run(false, true);
                        let mut tied = run(true, true);
                        let single = run(true, false);
                        for i in 0..nodes.len() {
                            let best = expected[i].iter().map(Vec::len).min();
                            expected[i].retain(|p| Some(p.len()) == best);
                            expected[i].sort();
                            tied[i].sort();
                            assert_eq!(
                                tied[i], expected[i],
                                "{} to {end}, {min}..={max}",
                                nodes[i]
                            );
                            assert_eq!(single[i].len(), expected[i].len().min(1));
                            if let Some(one) = single[i].first() {
                                assert!(expected[i].contains(one));
                            }
                        }
                    }
                }
            }
        }
    }
}
