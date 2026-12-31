use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterOption {
    All(String),
    Value(String),
}

impl fmt::Display for FilterOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All(label) | Self::Value(label) => write!(f, "{label}"),
        }
    }
}
