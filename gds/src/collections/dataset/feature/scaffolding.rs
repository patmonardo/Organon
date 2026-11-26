//! Draft row types for Feature specs, grammar, and Model bindings.
//! The Feature stage driver does not use these types.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureSpecRow {
    pub feature_id: String,
    pub role: String,
    pub dtype: String,
    pub property: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatureSpecFrame {
    rows: Vec<FeatureSpecRow>,
}

impl FeatureSpecFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatureSpecRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatureSpecRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatureSpecRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureGrammarRow {
    pub grammar_id: String,
    pub feature_id: String,
    pub production: String,
    pub constraint: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatureGrammarFrame {
    rows: Vec<FeatureGrammarRow>,
}

impl FeatureGrammarFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatureGrammarRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatureGrammarRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatureGrammarRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFeatureBindingRow {
    pub model_id: String,
    pub feature_id: String,
    pub relation: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelFeatureBindingFrame {
    rows: Vec<ModelFeatureBindingRow>,
}

impl ModelFeatureBindingFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<ModelFeatureBindingRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: ModelFeatureBindingRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[ModelFeatureBindingRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_spec_frame_tracks_rows() {
        let mut frame = FeatureSpecFrame::new();
        frame.push(FeatureSpecRow {
            feature_id: "feature:pos".to_string(),
            role: "projection".to_string(),
            dtype: "string".to_string(),
            property: Some("tag".to_string()),
            path: Some("offsets:[0]".to_string()),
        });
        assert_eq!(frame.len(), 1);
    }
}
