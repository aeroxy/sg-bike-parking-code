//! The codes printed on parking QR stickers, and whose stickers they are.
//!
//! LTA's QR code parking system puts a sticker at every bicycle parking zone,
//! and a ride on any operator's bike can end there. Its code is three letters
//! and four letters or digits, the first of them 0 (`TPY-012A`). Operators
//! also print stickers of their own, for zones only their bikes may use.
//! HelloRide's are four letters and three digits (`GRAB-001`); Anywheel's are
//! three letters and four digits that don't start with 0 (`GRW-1001`). No code
//! fits two of these, so a code alone says whose sticker it is, and nobody has
//! to vote on it.
//!
//! That first digit is all that tells Anywheel's codes from LTA's: the codes
//! look alike, and the QR codes on both stickers hold just the code. The rule
//! comes from the stickers reported so far, where every LTA code has a 0 after
//! the dash and both Anywheel ones a 1. An Anywheel sticker numbered from 0
//! would pass as LTA's.
//!
//! The API takes codes only with their dash, which the page places for the
//! sticker the reporter picks.

use serde::Serialize;

/// The shared operator id for LTA's stickers, which every operator honours.
pub const LTA: &str = "lta";

/// Operators someone can be riding with, for the map's filter. LTA's stickers
/// show for all of them; an operator's own stickers only for its riders.
pub const RIDING: &[&str] = &["helloride", "anywheel"];

/// One kind of sticker. The page builds its sticker switch, the code field's
/// mask and its error message from these, through `GET /api/formats`, so the
/// two can't disagree about what a code looks like.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Format {
    /// Whose sticker: [`LTA`], or the operator that alone honours it.
    pub operator: &'static str,
    /// The sticker switch's label.
    pub label: &'static str,
    /// Who can end a ride there, in a few words.
    pub scope: &'static str,
    /// Letters before the dash.
    pub head: usize,
    /// Characters after it.
    pub tail: usize,
    /// Whether the characters after the dash are digits only, rather than
    /// letters or digits.
    pub tail_digits_only: bool,
    /// The characters the part after the dash may start with: all that tells
    /// LTA's codes, which start with 0, from Anywheel's.
    pub tail_start: &'static str,
    pub example: &'static str,
    /// The format in words, for the code field's error message.
    pub hint: &'static str,
}

pub const FORMATS: &[Format] = &[
    Format {
        operator: LTA,
        label: "LTA",
        scope: "Any operator",
        head: 3,
        tail: 4,
        tail_digits_only: false,
        tail_start: "0",
        example: "ABC-0123",
        hint: "3 letters + 4 letters or digits, starting with 0",
    },
    Format {
        operator: "helloride",
        label: "HelloRide",
        scope: "HelloRide only",
        head: 4,
        tail: 3,
        tail_digits_only: true,
        tail_start: "0123456789",
        example: "GRAB-001",
        hint: "4 letters + 3 digits",
    },
    Format {
        operator: "anywheel",
        label: "Anywheel",
        scope: "Anywheel only",
        head: 3,
        tail: 4,
        tail_digits_only: true,
        tail_start: "123456789",
        example: "GRW-1001",
        hint: "3 letters + 4 digits, not starting with 0",
    },
];

impl Format {
    fn fits(&self, code: &str) -> bool {
        let Some((head, tail)) = code.split_once('-') else {
            return false;
        };
        head.len() == self.head
            && tail.len() == self.tail
            && head.bytes().all(|b| b.is_ascii_uppercase())
            && tail.bytes().all(|b| b.is_ascii_digit() || (!self.tail_digits_only && b.is_ascii_uppercase()))
            && tail.bytes().next().is_some_and(|b| self.tail_start.as_bytes().contains(&b))
    }
}

/// The code in its stored form (trimmed, upper case) and its sticker's
/// format, or None when it isn't any sticker's code.
pub fn parse(input: &str) -> Option<(String, &'static Format)> {
    let code = input.trim().to_ascii_uppercase();
    let format = FORMATS.iter().find(|format| format.fits(&code))?;
    Some((code, format))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operator(code: &str) -> Option<&'static str> {
        parse(code).map(|(_, format)| format.operator)
    }

    #[test]
    fn a_code_says_whose_sticker_it_is() {
        assert_eq!(operator("ABC-0123"), Some(LTA));
        assert_eq!(operator("TPY-012A"), Some(LTA));
        assert_eq!(operator("NOV-00CE"), Some(LTA));
        assert_eq!(operator("GRAB-001"), Some("helloride"));
        assert_eq!(operator("GRW-1001"), Some("anywheel"));
        assert_eq!(operator("PRI-1010"), Some("anywheel"));
    }

    #[test]
    fn the_first_character_after_the_dash_tells_lta_from_anywheel() {
        assert_eq!(operator("GRW-0001"), Some(LTA));
        assert_eq!(operator("GRW-1001"), Some("anywheel"));
        assert_eq!(operator("TPY-9999"), Some("anywheel"));
        // LTA's start with 0 and Anywheel's are digits only, so these are neither.
        for neither in ["ABC-1A2B", "ABC-A012", "ABC-O123", "GRA-B001"] {
            assert_eq!(operator(neither), None, "{neither:?}");
        }
    }

    #[test]
    fn codes_are_stored_upper_case_and_trimmed() {
        assert_eq!(parse(" grab-001 ").map(|(code, _)| code).as_deref(), Some("GRAB-001"));
        assert_eq!(parse("abc-01cd").map(|(code, _)| code).as_deref(), Some("ABC-01CD"));
    }

    #[test]
    fn the_dash_must_be_there() {
        for code in ["GRAB001", "ABC0123", "GRW1001"] {
            assert_eq!(operator(code), None, "{code:?}");
        }
    }

    #[test]
    fn anything_else_is_no_code() {
        for bad in [
            "", "-", "AB-1234", "ABCD-1234", "ABC-123", "ABC-12345", "A1C-1234", "ABC-12-4",
            "GRAB-00A", "GRA1-001", "GRAB-0001", "ÀBC-1234", "ABC 1234",
        ] {
            assert_eq!(operator(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn examples_fit_their_own_format_and_no_other() {
        for format in FORMATS {
            let fitting: Vec<&str> =
                FORMATS.iter().filter(|other| other.fits(format.example)).map(|other| other.operator).collect();
            assert_eq!(fitting, [format.operator], "{}", format.example);
        }
    }

    #[test]
    fn riders_choose_among_operators_not_lta() {
        assert!(!RIDING.contains(&LTA));
        for format in FORMATS.iter().filter(|format| format.operator != LTA) {
            assert!(RIDING.contains(&format.operator), "{}", format.operator);
        }
    }
}
