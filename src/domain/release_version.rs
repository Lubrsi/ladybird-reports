use std::fmt;

use crate::domain::IssueId;

/// A Ladybird release, such as `2026.48.1`: the year, the release's number within it, and the patch release. Versions
/// are ordered by those parts, in that order. Source builds and other version texts are not releases.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ReleaseVersion {
    year: u16,
    number: u16,
    patch: u16,
}

impl ReleaseVersion {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let (year, number, patch) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }

        let digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
            (lengths.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| part.parse::<u16>().ok())
                .flatten()
        };
        Some(Self {
            year: digits(year, 4..=4)?,
            number: digits(number, 1..=3)?,
            patch: digits(patch, 1..=4)?,
        })
    }
}

impl fmt::Display for ReleaseVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.year, self.number, self.patch)
    }
}

/// What becomes of a crash report whose stack signature is on reports of other issues.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SignatureMatch {
    /// It is linked to the one open issue with its signature.
    Open(IssueId),
    /// It is linked to the one resolved issue with its signature, whose fix its release predates.
    Fixed(IssueId),
    /// It stays in triage: its release has the fix of the one resolved issue with its signature.
    PossibleRegression(IssueId),
    /// It stays in triage: no issue matches, or more than one does, or its version isn't a release.
    None,
}

impl SignatureMatch {
    /// `open` are the open issues with the signature, and `fixed` the resolved issues with it that say which release
    /// fixed them. An open issue is preferred, since the crash is still being worked on there.
    pub fn of(open: &[IssueId], fixed: &[(IssueId, ReleaseVersion)], client_version: &str) -> Self {
        match (open, fixed) {
            ([issue], _) => Self::Open(*issue),
            ([], [(issue, fixed_in)]) => match ReleaseVersion::parse(client_version) {
                Some(version) if version < *fixed_in => Self::Fixed(*issue),
                Some(_) => Self::PossibleRegression(*issue),
                None => Self::None,
            },
            _ => Self::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> ReleaseVersion {
        ReleaseVersion::parse(text).unwrap()
    }

    #[test]
    fn releases_are_ordered_by_year_number_and_patch() {
        assert!(version("2026.47.8") < version("2026.48.0"));
        assert!(version("2026.48.0") < version("2026.48.1"));
        assert!(version("2026.9.3") < version("2026.10.0"));
        assert!(version("2026.52.4") < version("2027.1.0"));
        assert_eq!(version("2026.48.1").to_string(), "2026.48.1");
    }

    #[test]
    fn only_release_versions_parse() {
        for text in [
            "0.1.0",
            "1.0",
            "Unknown Ladybird version",
            "Ladybird Nightly 2026-09-15",
            "2026.48",
            "2026.48.1.2",
            "2026.48.1-rc1",
            "2026.48.-1",
            "26.48.1",
            "2026.1234.1",
            " 2026.48.1",
            "",
        ] {
            assert_eq!(ReleaseVersion::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_report_older_than_the_fix_is_linked_and_a_newer_one_is_flagged() {
        let open = IssueId::new();
        let fixed = IssueId::new();
        let fixed_in = [(fixed, version("2026.48.1"))];

        assert_eq!(
            SignatureMatch::of(&[], &fixed_in, "2026.47.8"),
            SignatureMatch::Fixed(fixed)
        );
        assert_eq!(
            SignatureMatch::of(&[], &fixed_in, "2026.48.1"),
            SignatureMatch::PossibleRegression(fixed)
        );
        assert_eq!(
            SignatureMatch::of(&[], &fixed_in, "2026.49.0"),
            SignatureMatch::PossibleRegression(fixed)
        );
        assert_eq!(
            SignatureMatch::of(&[], &fixed_in, "0.1.0"),
            SignatureMatch::None
        );

        // An open issue is preferred over a resolved one, and two of either are ambiguous.
        assert_eq!(
            SignatureMatch::of(&[open], &fixed_in, "2026.47.8"),
            SignatureMatch::Open(open)
        );
        assert_eq!(
            SignatureMatch::of(&[open, IssueId::new()], &fixed_in, "2026.47.8"),
            SignatureMatch::None
        );
        assert_eq!(
            SignatureMatch::of(
                &[],
                &[fixed_in[0], (IssueId::new(), version("2026.49.0"))],
                "2026.47.8"
            ),
            SignatureMatch::None
        );
    }
}
