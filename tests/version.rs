use php_parser::version::{Version, VersionError};

#[test]
fn parse_version() {
    assert_eq!(Ok(Version { major: 7, minor: 4 }), Version::parse("7.4"));
}

#[test]
fn leading_zero() {
    assert_eq!(Ok(Version { major: 7, minor: 4 }), Version::parse("07.04"));
}

#[test]
fn validate() {
    for version in ["5.6", "7.4", "8.0", "8.2", "8.4", "9.0"] {
        let parsed = Version::parse(version).expect("valid version string");
        assert_eq!(Ok(()), parsed.validate(), "{version}");
    }

    for version in ["4.9", "6.0"] {
        let parsed = Version::parse(version).expect("valid version string");
        let error = parsed.validate().expect_err(version);
        assert_eq!(VersionError::Unsupported, error);
        assert_eq!("the version is out of supported range", error.to_string());
    }
}

#[test]
fn in_range() {
    let start = Version::parse("7.0").unwrap();
    let end = Version::parse("7.4").unwrap();

    for version in ["7.0", "7.2", "7.4"] {
        assert!(
            Version::parse(version).unwrap().in_range(&start, &end),
            "{version}"
        );
    }
}
