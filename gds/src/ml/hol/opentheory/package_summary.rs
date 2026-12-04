// Original TheoryGraph and PackageSummary sources copyright (c) 2009–2010 Joe Leslie-Hurd.
// Translated from OpenTheory, distributed under the MIT license.
// Copyright (c) 2012 Joe Leslie-Hurd
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

//! Package attribution for the sequents of a realized OpenTheory package.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    sequent::Sequent,
    theory::{NestedError, Node, TheoryId},
    theory_graph::{ArticleSummary, NativeTheoryBackend, PackageId, RealizedTheory},
};

/// A theory summary plus the sources attributed by the OpenTheory theory graph.
/// The source maps are partial. A sequent attributed to an article has no
/// package entry.
#[derive(Debug, PartialEq, Eq)]
pub struct PackageSummary {
    pub summary: ArticleSummary,
    pub require_sources: BTreeMap<Sequent, PackageId>,
    pub provide_sources: BTreeMap<Sequent, PackageId>,
}

impl PackageSummary {
    pub fn from_theory(theory: &RealizedTheory) -> Result<Self, NestedError> {
        let mut primitives = BTreeMap::new();
        collect_primitives(theory, &mut primitives, &mut BTreeSet::new());

        let mut required = BTreeMap::new();
        collect_requirements(theory, &primitives, &mut required)?;

        let mut visible = Vec::new();
        collect_visible(theory, &mut visible, &mut BTreeSet::new())?;
        let mut provides = BTreeMap::new();
        for source in visible {
            for sequent in &primitives[&source.id()].provides {
                provides
                    .entry(sequent.clone())
                    .or_insert_with(|| source.dest_package().cloned());
            }
        }

        Ok(Self {
            summary: theory.summary(&NativeTheoryBackend),
            require_sources: package_sources(required.remove(&theory.id()).unwrap_or_default()),
            provide_sources: package_sources(provides),
        })
    }
}

type Sources = BTreeMap<Sequent, Option<PackageId>>;

fn package_sources(sources: Sources) -> BTreeMap<Sequent, PackageId> {
    sources
        .into_iter()
        .filter_map(|(seq, package)| Some((seq, package?)))
        .collect()
}

// Inventory all primitives inside a theory, including local blocks outside main.
fn collect_primitives(
    theory: &RealizedTheory,
    summaries: &mut BTreeMap<TheoryId, ArticleSummary>,
    seen: &mut BTreeSet<TheoryId>,
) {
    if !seen.insert(theory.id()) {
        return;
    }
    if theory.is_primitive() {
        summaries.insert(theory.id(), theory.summary(&NativeTheoryBackend));
    } else {
        match theory.node() {
            Node::Package { nested, .. } => {
                for (_, block) in &nested.0 {
                    collect_primitives(block, summaries, seen);
                }
            }
            Node::Union => {
                for import in theory.imports() {
                    collect_primitives(import, summaries, seen);
                }
            }
            Node::Article { .. } => unreachable!("an article is primitive"),
        }
    }
}

// Providers are the primitives visible through the main block. The first
// visible provider wins, even if it is an article with no package identity.
fn collect_visible<'a>(
    theory: &'a RealizedTheory,
    visible: &mut Vec<&'a RealizedTheory>,
    seen: &mut BTreeSet<TheoryId>,
) -> Result<(), NestedError> {
    if !seen.insert(theory.id()) {
        return Ok(());
    }
    if theory.is_primitive() {
        visible.push(theory);
    } else {
        match theory.node() {
            Node::Package { nested, .. } => collect_visible(nested.main()?, visible, seen)?,
            Node::Union => {
                for import in theory.imports() {
                    collect_visible(import, visible, seen)?;
                }
            }
            Node::Article { .. } => unreachable!("an article is primitive"),
        }
    }
    Ok(())
}

fn collect_requirements(
    theory: &RealizedTheory,
    primitives: &BTreeMap<TheoryId, ArticleSummary>,
    cache: &mut BTreeMap<TheoryId, Sources>,
) -> Result<(), NestedError> {
    if cache.contains_key(&theory.id()) {
        return Ok(());
    }
    let mut sources = Sources::new();
    let summary = primitives.get(&theory.id());

    if summary.is_some() || theory.is_union() {
        for import in theory.imports() {
            collect_requirements(import, primitives, cache)?;
            for (seq, source) in &cache[&import.id()] {
                sources.entry(seq.clone()).or_insert_with(|| source.clone());
            }
        }
        if let Some(summary) = summary {
            for seq in &summary.requires {
                sources
                    .entry(seq.clone())
                    .or_insert_with(|| theory.dest_package().cloned());
            }
        }
    } else if let Node::Package { nested, .. } = theory.node() {
        let main = nested.main()?;
        collect_requirements(main, primitives, cache)?;
        sources.clone_from(&cache[&main.id()]);
    }

    cache.insert(theory.id(), sources);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{
        article::Article,
        interpretation::Interpretation,
        object_read::read_text,
        object_thms::ObjectThms,
        theory::{Nested, TheoryParts},
    };
    use super::*;

    fn article(variable: &str) -> RealizedTheory {
        let article = read_text(&format!(
            r#"nil "{variable}" "bool" typeOp nil opType var varTerm 0 def
               axiom nil 0 remove thm"#
        ))
        .unwrap();
        make_theory(
            Node::Article {
                filename: format!("{variable}.art"),
            },
            vec![],
            Article::from_parts(
                true,
                ObjectThms::from_exports(article.exports.values()).unwrap(),
                article.inferences,
            ),
        )
    }

    fn make_theory(
        node: Node<NativeTheoryBackend>,
        imports: Vec<RealizedTheory>,
        article: Article<NativeTheoryBackend>,
    ) -> RealizedTheory {
        RealizedTheory::mk(TheoryParts {
            imports,
            node,
            article,
            interpretation: Interpretation::natural(),
        })
    }

    fn package(name: &str, main: RealizedTheory, hidden: Option<RealizedTheory>) -> RealizedTheory {
        let article = Article::union_list(&NativeTheoryBackend, [main.article()]);
        // The aggregate has an unused included package as well as its main block.
        let mut blocks = vec![("main".into(), main)];
        blocks.extend(hidden.map(|theory| ("hidden".into(), theory)));
        make_theory(
            Node::Package {
                package: name.parse().unwrap(),
                checksum: None,
                nested: Nested(blocks),
            },
            vec![],
            article,
        )
    }

    fn union(imports: Vec<RealizedTheory>) -> RealizedTheory {
        let article = Article::union_list(
            &NativeTheoryBackend,
            imports.iter().map(RealizedTheory::article),
        );
        make_theory(Node::Union, imports, article)
    }

    #[test]
    fn attributes_to_the_first_visible_source_and_excludes_unused_blocks() {
        let first = package("first-1.0", article("P"), None);
        let second = package("second-1.0", article("P"), None);
        let hidden = package("hidden-1.0", article("Q"), None);
        let top = package(
            "top-1.0",
            union(vec![first.clone(), second.clone()]),
            Some(hidden),
        );
        let summary = PackageSummary::from_theory(&top).unwrap();
        assert_eq!(summary.summary.provides.len(), 1);
        let source = first.dest_package().unwrap();
        for sources in [summary.provide_sources, summary.require_sources] {
            assert_eq!(sources.values().collect::<Vec<_>>(), [source]);
        }

        let summary = PackageSummary::from_theory(&union(vec![article("P"), second])).unwrap();
        assert_eq!(summary.summary.provides.len(), 1);
        assert!(summary.provide_sources.is_empty());
        assert!(summary.require_sources.is_empty());
    }
}
