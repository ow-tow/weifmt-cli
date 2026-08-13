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
