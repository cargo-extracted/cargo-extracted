//! From Cargo's `sources/registry/mod.rs` and `sources/registry/index/mod.rs`:
//! the crates.io constants and [`IndexSummary`].

use crate::workspace::{PackageId, Summary};

/// The `.cargo/registry/index` directory name.
pub const CRATES_IO_INDEX: &str = "https://github.com/rust-lang/crates.io-index";
pub const CRATES_IO_HTTP_INDEX: &str = "sparse+https://index.crates.io/";
pub const CRATES_IO_REGISTRY: &str = "crates-io";
pub const CRATES_IO_DOMAIN: &str = "crates.io";

/// Cargo's `RegistrySource`. Only named by an import here.
#[doc(hidden)]
pub struct RegistrySource;

/// A parsed representation of a summary from the index. This is usually parsed
/// from a line from a raw index file, or a JSON blob from on-disk index cache.
///
/// In addition to a full [`Summary`], we have information on whether it is `yanked`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum IndexSummary {
    /// Available for consideration
    Candidate(Summary),
    /// Unavailable within its registry
    Unavailable(Summary),
    /// Yanked within its registry
    Yanked(Summary),
    /// Not available as we are offline and create is not downloaded yet
    Offline(Summary),
    /// From a newer schema version and is likely incomplete or inaccurate
    Unsupported(Summary, u32),
    /// An error was encountered despite being a supported schema version
    Invalid(Summary),
}

impl IndexSummary {
    /// Extract the summary from any variant.
    ///
    /// You should not use this unless you know what you are doing.
    pub fn as_summary_unchecked(&self) -> &Summary {
        match self {
            IndexSummary::Candidate(sum)
            | IndexSummary::Unavailable(sum)
            | IndexSummary::Yanked(sum)
            | IndexSummary::Offline(sum)
            | IndexSummary::Unsupported(sum, _)
            | IndexSummary::Invalid(sum) => sum,
        }
    }

    pub fn map_summary(self, f: impl Fn(Summary) -> Summary) -> Self {
        match self {
            IndexSummary::Candidate(s) => IndexSummary::Candidate(f(s)),
            IndexSummary::Unavailable(s) => IndexSummary::Unavailable(f(s)),
            IndexSummary::Yanked(s) => IndexSummary::Yanked(f(s)),
            IndexSummary::Offline(s) => IndexSummary::Offline(f(s)),
            IndexSummary::Unsupported(s, v) => IndexSummary::Unsupported(f(s), v.clone()),
            IndexSummary::Invalid(s) => IndexSummary::Invalid(f(s)),
        }
    }

    /// Extract the package id from any variant
    pub fn package_id(&self) -> PackageId {
        self.as_summary_unchecked().package_id()
    }

    /// Returns `true` if the index summary is [`Unavailable`].
    ///
    /// [`Unavailable`]: IndexSummary::Unavailable
    #[must_use]
    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable(..))
    }

    /// Returns `true` if the index summary is [`Yanked`].
    ///
    /// This will return `false` if the index summary is [`Unavailable`],
    /// as this takes priority over `yanked: true`.
    ///
    /// [`Yanked`]: IndexSummary::Yanked
    /// [`Unavailable`]: IndexSummary::Unavailable
    #[must_use]
    pub fn is_yanked(&self) -> bool {
        matches!(self, Self::Yanked(..))
    }

    /// Returns `true` if the index summary is [`Offline`].
    ///
    /// [`Offline`]: IndexSummary::Offline
    #[must_use]
    pub fn is_offline(&self) -> bool {
        matches!(self, Self::Offline(..))
    }
}
