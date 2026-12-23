use std::fmt;

/// A failure of the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "store: {}", self.0)
    }
}

impl std::error::Error for StoreError {}

/// Why a batch was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntakeError {
    /// An observation of the batch lacks what every observation carries.
    Invalid {
        /// The position of the observation in the batch.
        index: usize,
        /// What it lacks.
        reason: &'static str,
    },
    /// The repository failed.
    Store(StoreError),
}

impl fmt::Display for IntakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { index, reason } => write!(f, "observation {index}: {reason}"),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for IntakeError {}

impl From<StoreError> for IntakeError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Why a query failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    /// The repository failed.
    Store(StoreError),
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for QueryError {}

impl From<StoreError> for QueryError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Why a scope was not defined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefineError {
    /// The name is empty, longer than 64 characters, or holds a character other than a letter, a
    /// digit, `.`, `_`, or `-`.
    InvalidName,
    /// Its allowed ranges hold more addresses than the limit.
    TooLarge {
        /// How many addresses they hold.
        size: u128,
        /// How many they may hold at most.
        limit: u128,
    },
    /// Its hop limit lies over the bound a run follows at most.
    HopLimitOver {
        /// The hop limit it names.
        hop_limit: u32,
        /// The most neighbour steps a run follows.
        bound: u32,
    },
    /// The repository failed.
    Store(StoreError),
}

impl fmt::Display for DefineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => write!(
                f,
                "a scope's name must be 1 to 64 letters, digits, '.', '_', or '-'"
            ),
            Self::TooLarge { size, limit } => write!(
                f,
                "the allowed ranges hold {size} addresses, more than the limit of {limit}"
            ),
            Self::HopLimitOver { hop_limit, bound } => write!(
                f,
                "the hop limit {hop_limit} lies over the bound of {bound}"
            ),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for DefineError {}

impl From<StoreError> for DefineError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}
