//! Short, controlled utterances. Variables are local to a production and
//! receive ground values from its children. Preserve every complete reading.
use super::{
    read_feature_grammar, tree::TreeValue, FeatureGrammar, FeatureRhsItem, GrammarError, Language,
    Token, Tokenizer, WordPunctTokenizer, TYPE_FEATURE,
};
use crate::collections::dataset::feature::featstruct::{
    format_featstruct, unify_featstruct, FeatBindings, FeatDict, FeatStruct, FeatValue,
};
use std::{collections::HashSet, sync::LazyLock};

#[derive(Debug)]
pub struct LanguageReading {
    pub features: FeatDict,
    pub tree: TreeValue,
}

impl Language {
    /// Token offsets refer to UTF-8 bytes of the original text.
    pub fn tokenize(text: &str) -> Vec<Token> {
        WordPunctTokenizer::new().tokenize(text)
    }

    /// The first category is the start symbol. Limit the public grammar
    /// to flat features and quoted terminals before invoking the FCFG reader.
    pub fn grammar(source: &str) -> Result<FeatureGrammar, GrammarError> {
        static RULE: LazyLock<regex::Regex> = LazyLock::new(|| {
            let name = r"[a-zA-Z][a-zA-Z0-9_]*";
            let pair = format!(r"{name}\s*=\s*(?:\??{name}|[0-9]{{1,9}})");
            let nt = format!(r"{name}(?:\[{pair}(?:\s*,\s*{pair})*\])?");
            let item = format!(r"(?:{nt}|'[^'\s#|]+')");
            let alt = format!(r"{item}(?:\s+{item})*");
            regex::Regex::new(&format!(r"^{nt}\s*->\s*{alt}(?:\s*\|\s*{alt})*$")).unwrap()
        });
        if source.len() > 8192 {
            return Err(GrammarError("Use at most 8192 grammar bytes".into()));
        }
        for (i, line) in source.lines().enumerate() {
            let line = line.trim();
            if !line.is_empty() && !RULE.is_match(line) {
                return Err(GrammarError(format!(
                    "Expected a flat feature rule on line {}",
                    i + 1
                )));
            }
            // The FCFG reader injects the category under TYPE. Keep that
            // key reserved and reject accidental overwrites in a feature list.
            for part in line.split('\'').step_by(2) {
                for group in part.split('[').skip(1) {
                    let mut keys = HashSet::new();
                    for pair in group.split(']').next().unwrap().split(',') {
                        let key = pair.split('=').next().unwrap().trim();
                        if key == TYPE_FEATURE || !keys.insert(key) {
                            return Err(GrammarError(format!(
                                "Reserved or duplicate feature {key} on line {}",
                                i + 1
                            )));
                        }
                    }
                }
            }
        }
        let grammar = read_feature_grammar(source, None)?;
        if grammar.productions().len() > 128
            || grammar.productions().iter().any(|p| p.rhs().len() > 16)
        {
            return Err(GrammarError(
                "Use at most 128 rules and 16 items per rule".into(),
            ));
        }
        Ok(grammar)
    }

    pub fn parse(
        grammar: &FeatureGrammar,
        words: &[String],
    ) -> Result<Vec<LanguageReading>, GrammarError> {
        if words.is_empty() || words.len() > 64 {
            return Err(GrammarError("Expected 1–64 tokens".into()));
        }
        let mut parser = Reader {
            grammar,
            words,
            remaining: 4096,
        };
        let results = parser.category(&grammar.start().symbol(), 0, 0)?;
        Ok(results
            .into_iter()
            .filter_map(|(end, reading)| (end == words.len()).then_some(reading))
            .collect())
    }
}

struct Reader<'a> {
    grammar: &'a FeatureGrammar,
    words: &'a [String],
    remaining: usize,
}

#[derive(Clone, Default)]
struct Match {
    end: usize,
    bindings: FeatBindings,
    children: Vec<TreeValue>,
}

impl Reader<'_> {
    fn category(
        &mut self,
        name: &str,
        start: usize,
        depth: usize,
    ) -> Result<Vec<(usize, LanguageReading)>, GrammarError> {
        if start >= self.words.len() {
            return Ok(vec![]);
        }
        if depth >= 12 {
            return Err(GrammarError(
                "Grammar exceeds 12 levels. Check for left recursion.".into(),
            ));
        }
        let mut readings = Vec::new();
        for rule in self.grammar.productions_for_type(name) {
            let mut states = vec![Match {
                end: start,
                ..Default::default()
            }];
            for item in rule.rhs() {
                let mut next = Vec::new();
                for mut state in states {
                    self.remaining = self
                        .remaining
                        .checked_sub(1)
                        .ok_or_else(|| GrammarError("Grammar search limit exceeded".into()))?;
                    match item {
                        FeatureRhsItem::Terminal(word) => {
                            if self.words.get(state.end) == Some(word) {
                                state.children.push(TreeValue::leaf(word.clone()));
                                state.end += 1;
                                next.push(state);
                            }
                        }
                        FeatureRhsItem::Nt(nt) => {
                            for (end, child) in self.category(&nt.symbol(), state.end, depth + 1)? {
                                let mut branch = state.clone();
                                if unify_featstruct(
                                    nt.fs(),
                                    &FeatStruct::Dict(child.features),
                                    Some(&mut branch.bindings),
                                )
                                .is_some()
                                {
                                    branch.children.push(child.tree);
                                    branch.end = end;
                                    next.push(branch);
                                    if next.len() > 32 {
                                        return Err(GrammarError(
                                            "Too many competing parses".into(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                states = next;
                if states.is_empty() {
                    break;
                }
            }
            for state in states {
                let FeatStruct::Dict(mut features) = rule.lhs().fs().clone() else {
                    return Err(GrammarError(
                        "Expected a category with named features".into(),
                    ));
                };
                for value in features.values_mut() {
                    if let FeatValue::Variable(var) = value {
                        *value = state.bindings.get(var).cloned().ok_or_else(|| {
                            GrammarError(format!("Unbound variable ?{var} in {name}"))
                        })?;
                    }
                }
                let mut visible = features.clone();
                visible.remove(TYPE_FEATURE);
                let label = if visible.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name}{}", format_featstruct(&FeatStruct::Dict(visible)))
                };
                readings.push((
                    state.end,
                    LanguageReading {
                        features,
                        tree: TreeValue::node(label, state.children),
                    },
                ));
                if readings.len() > 32 {
                    return Err(GrammarError("Too many competing parses".into()));
                }
            }
        }
        Ok(readings)
    }
}
