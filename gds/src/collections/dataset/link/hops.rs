//! FlowQuery Hops configuration; traversal scheduling is not implemented here.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hops {
    pub min: usize,
    /// -1 is FlowQuery's unbounded marker.
    pub max: i64,
}
impl Default for Hops {
    fn default() -> Self {
        Self { min: 0, max: 1 }
    }
}
impl Hops {
    /// Cursor levels start at zero. The first traversed Link has length one.
    pub(crate) fn reaches_minimum(&self, level: usize) -> bool {
        level + 1 >= self.min
    }
    pub(crate) fn can_extend(&self, level: usize) -> bool {
        self.max == -1 || level + 1 < self.max as usize
    }
    pub fn multi(&self) -> bool {
        self.max > 1 || self.max == -1
    }
}
