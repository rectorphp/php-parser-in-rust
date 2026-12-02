use std::fmt;

/// PHP language version, `major.minor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionError {
    /// The string is not `major.minor`.
    InvalidSemVer,
    /// The version is outside the range a parser supports.
    Unsupported,
}

impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VersionError::InvalidSemVer => f.write_str("invalid semantic version"),
            VersionError::Unsupported => f.write_str("the version is out of supported range"),
        }
    }
}

impl std::error::Error for VersionError {}

impl Version {
    pub const fn new(major: u64, minor: u64) -> Self {
        Version { major, minor }
    }

    /// Parse a `major.minor` string such as "8.3".
    pub fn parse(version: &str) -> Result<Version, VersionError> {
        let (major, minor) = version.split_once('.').ok_or(VersionError::InvalidSemVer)?;
        let major = major.parse().map_err(|_| VersionError::InvalidSemVer)?;
        let minor = minor.parse().map_err(|_| VersionError::InvalidSemVer)?;
        Ok(Version { major, minor })
    }

    /// Ok when a parser supports the version: 5.0-5.6, 7.0-7.4 or 8.0 and later.
    pub fn validate(&self) -> Result<(), VersionError> {
        if self.in_range(&Version::new(5, 0), &Version::new(5, 6))
            || self.in_range(&Version::new(7, 0), &Version::new(7, 4))
            || self.greater_or_equal(&Version::new(8, 0))
        {
            return Ok(());
        }
        Err(VersionError::Unsupported)
    }

    pub fn in_range(&self, start: &Version, end: &Version) -> bool {
        self >= start && self <= end
    }

    pub fn greater(&self, other: &Version) -> bool {
        self > other
    }

    pub fn greater_or_equal(&self, other: &Version) -> bool {
        self >= other
    }

    pub fn less(&self, other: &Version) -> bool {
        self < other
    }

    pub fn less_or_equal(&self, other: &Version) -> bool {
        self <= other
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}
