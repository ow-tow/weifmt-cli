//! Turn integer wei amounts into readable ether strings without touching floats.

/// Number of wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Largest number of fractional digits the formatter keeps.
pub const MAX_DECIMALS: u32 = 18;

/// Raised when a wei amount cannot be formatted with the requested precision.
#[derive(Debug, PartialEq, Eq)]
pub enum FormatError {
    /// The caller asked for more precision than [`MAX_DECIMALS`].
    TooManyDecimals(u32),
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormatError::TooManyDecimals(n) => {
                write!(f, "decimals must be 0..={MAX_DECIMALS}, got {n}")
            }
        }
    }
}

impl std::error::Error for FormatError {}

/// Raised when an ether string cannot be turned back into wei.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or only whitespace.
    Empty,
    /// The input held something other than digits and a single dot.
    InvalidChar,
    /// More than [`MAX_DECIMALS`] fractional digits were supplied.
    TooPrecise,
    /// The amount does not fit in a `u128`.
    Overflow,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            ParseError::Empty => "the amount is empty",
            ParseError::InvalidChar => "only digits and a single dot are allowed",
            ParseError::TooPrecise => "at most 18 fractional digits are allowed",
            ParseError::Overflow => "the amount is too large for a u128",
        };
        f.write_str(text)
    }
}

impl std::error::Error for ParseError {}

/// Split `wei` into whole ethers and the leftover wei.
pub fn split_wei(wei: u128) -> (u128, u128) {
    (wei / WEI_PER_ETHER, wei % WEI_PER_ETHER)
}

/// Format `wei` as an ether string with at most `decimals` fractional digits.
///
/// Trailing zeros are trimmed, so `1.2500` prints as `1.25` and a whole
/// amount prints without a dot. With `decimals` set to 0 the value is rounded
/// half up instead of truncated.
pub fn format_wei(wei: u128, decimals: u32) -> Result<String, FormatError> {
    if decimals > MAX_DECIMALS {
        return Err(FormatError::TooManyDecimals(decimals));
    }
    let (whole, rest) = split_wei(wei);
    if decimals == 0 {
        let half = WEI_PER_ETHER / 2;
        let rounded = if rest >= half { whole + 1 } else { whole };
        return Ok(rounded.to_string());
    }
    let digits = format!("{rest:018}");
    let kept = &digits[..decimals as usize];
    let trimmed = kept.trim_end_matches('0');
    if trimmed.is_empty() {
        Ok(whole.to_string())
    } else {
        Ok(format!("{whole}.{trimmed}"))
    }
}

/// Format `wei` and append `symbol` when it is not empty.
pub fn format_with_symbol(wei: u128, decimals: u32, symbol: &str) -> Result<String, FormatError> {
    let mut out = format_wei(wei, decimals)?;
    if !symbol.is_empty() {
        out.push(' ');
        out.push_str(symbol);
    }
    Ok(out)
}

/// Parse a decimal ether string such as `1.2345` back into wei.
pub fn parse_ether(text: &str) -> Result<u128, ParseError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let (whole_text, frac_text) = match trimmed.split_once('.') {
        Some((whole, frac)) => (whole, frac),
        None => (trimmed, ""),
    };
    if frac_text.contains('.') {
        return Err(ParseError::InvalidChar);
    }
    if frac_text.len() > MAX_DECIMALS as usize {
        return Err(ParseError::TooPrecise);
    }
    let whole = if whole_text.is_empty() {
        0
    } else {
        whole_text.parse::<u128>().map_err(|_| ParseError::InvalidChar)?
    };
    let mut frac: u128 = 0;
    for ch in frac_text.chars() {
        let digit = ch.to_digit(10).ok_or(ParseError::InvalidChar)?;
        frac = frac * 10 + digit as u128;
    }
    let scale = 10u128.pow(MAX_DECIMALS - frac_text.len() as u32);
    whole
        .checked_mul(WEI_PER_ETHER)
        .and_then(|base| base.checked_add(frac * scale))
        .ok_or(ParseError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_whole_and_fraction() {
        assert_eq!(split_wei(0), (0, 0));
        assert_eq!(split_wei(1_500_000_000_000_000_000), (1, 500_000_000_000_000_000));
    }

    #[test]
    fn formats_the_readme_example() {
        let text = format_wei(1_234_500_000_000_000_000, 18).unwrap();
        assert_eq!(text, "1.2345");
    }

    #[test]
    fn drops_trailing_zeros() {
        assert_eq!(format_wei(2_500_000_000_000_000_000, 18).unwrap(), "2.5");
        assert_eq!(format_wei(3_000_000_000_000_000_000, 18).unwrap(), "3");
    }

    #[test]
    fn keeps_only_requested_digits() {
        assert_eq!(format_wei(1_234_567_890_000_000_000, 4).unwrap(), "1.2345");
        assert_eq!(format_wei(1_234_567_890_000_000_000, 2).unwrap(), "1.23");
    }

    #[test]
    fn rounds_to_whole_ethers() {
        assert_eq!(format_wei(1_499_999_999_999_999_999, 0).unwrap(), "1");
        assert_eq!(format_wei(1_500_000_000_000_000_000, 0).unwrap(), "2");
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert_eq!(format_wei(1, 19), Err(FormatError::TooManyDecimals(19)));
    }

    #[test]
    fn appends_symbols() {
        assert_eq!(
            format_with_symbol(1_000_000_000_000_000_000, 18, "ETH").unwrap(),
            "1 ETH"
        );
        assert_eq!(format_with_symbol(1_000_000_000_000_000_000, 18, "").unwrap(), "1");
    }

    #[test]
    fn parses_ether_strings() {
        assert_eq!(parse_ether("1.2345").unwrap(), 1_234_500_000_000_000_000);
        assert_eq!(parse_ether(" 7 ").unwrap(), 7_000_000_000_000_000_000);
        assert_eq!(parse_ether(".5").unwrap(), 500_000_000_000_000_000);
    }

    #[test]
    fn rejects_bad_ether_strings() {
        assert_eq!(parse_ether(""), Err(ParseError::Empty));
        assert_eq!(parse_ether("1.2.3"), Err(ParseError::InvalidChar));
        assert_eq!(parse_ether("abc"), Err(ParseError::InvalidChar));
        assert_eq!(parse_ether("0.0000000000000000001"), Err(ParseError::TooPrecise));
    }

    #[test]
    fn round_trips_through_both_directions() {
        for wei in [0u128, 1, 42, 1_234_500_000_000_000_000, u128::MAX / 2] {
            let text = format_wei(wei, 18).unwrap();
            assert_eq!(parse_ether(&text).unwrap(), wei);
        }
    }
}
