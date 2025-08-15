pub enum Limit {
    Norm,
    Min,
    Max,
}
impl Limit {
    pub fn suffix(&self) -> &'static str {
        match self {
            Limit::Norm => "",
            Limit::Min => " MIN",
            Limit::Max => " MAX",
        }
    }
}
