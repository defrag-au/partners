//! Numerals: the ten digits and the container words.
//!
//! Perpish has two readings, and they are different on purpose. A **quantity**
//! composes: 21 is `tav dun pik`, 100 is `sarn`, 1000 is `vot`. A **serial** is
//! read digit by digit, the way it is written: 9148 is `zom pik mek vash`. The
//! catalogue counts in digits; a speaker counts in containers.

/// The ten digits, in order.
const DIGITS: [&str; 10] = [
    "gub", "pik", "tav", "skop", "mek", "sun", "krip", "dol", "vash", "zom",
];
const TEN: &str = "dun";
const HUNDRED: &str = "sarn";
const THOUSAND: &str = "vot";

/// A number, read either as a quantity or as a serial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numeral {
    value: u32,
}

impl Numeral {
    pub fn new(value: u32) -> Self {
        Self { value }
    }

    pub fn value(self) -> u32 {
        self.value
    }

    /// The quantity reading: `tav dun pik` for 21, `sarn` for 100, `vot` for
    /// 1000. An exact hundred or thousand is the container word alone; a
    /// remainder follows it, and above 999 the multiplier recurses:
    /// `pik dun tav vot` for 12,000.
    pub fn quantity(self) -> String {
        let value = self.value;
        match value {
            0..=9 => DIGITS[value as usize].to_string(),
            10..=99 => {
                let tens = value / 10;
                let units = value % 10;
                let tens_digit = DIGITS[tens as usize];
                if units == 0 {
                    format!("{tens_digit} {TEN}")
                } else {
                    let units_digit = DIGITS[units as usize];
                    format!("{tens_digit} {TEN} {units_digit}")
                }
            }
            100..=999 => {
                let hundreds = value / 100;
                let rest = value % 100;
                let head = if hundreds == 1 {
                    HUNDRED.to_string()
                } else {
                    format!("{} {HUNDRED}", DIGITS[hundreds as usize])
                };
                if rest == 0 {
                    head
                } else {
                    format!("{head} {}", Self::new(rest).quantity())
                }
            }
            _ => {
                let thousands = value / 1000;
                let rest = value % 1000;
                let head = if thousands == 1 {
                    THOUSAND.to_string()
                } else {
                    format!("{} {THOUSAND}", Self::new(thousands).quantity())
                };
                if rest == 0 {
                    head
                } else {
                    format!("{head} {}", Self::new(rest).quantity())
                }
            }
        }
    }

    /// The serial reading: 9148 is `zom pik mek vash`.
    pub fn digits(self) -> String {
        Self::digits_of(&self.value.to_string()).expect("a decimal number")
    }

    /// The serial reading of a written number, preserving leading zeros:
    /// `0007` is `gub gub gub dol`. Non-digits are refused.
    pub fn digits_of(text: &str) -> Option<String> {
        if text.is_empty() {
            return None;
        }
        let mut words = Vec::with_capacity(text.len());
        for character in text.chars() {
            let digit = character.to_digit(10)?;
            words.push(DIGITS[digit as usize]);
        }
        Some(words.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities_compose() {
        assert_eq!(Numeral::new(0).quantity(), "gub");
        assert_eq!(Numeral::new(3).quantity(), "skop");
        assert_eq!(Numeral::new(10).quantity(), "pik dun");
        assert_eq!(Numeral::new(21).quantity(), "tav dun pik");
        assert_eq!(Numeral::new(100).quantity(), "sarn");
        assert_eq!(Numeral::new(101).quantity(), "sarn pik");
        assert_eq!(Numeral::new(110).quantity(), "sarn pik dun");
        assert_eq!(Numeral::new(148).quantity(), "sarn mek dun vash");
        assert_eq!(Numeral::new(1000).quantity(), "vot");
        assert_eq!(Numeral::new(1001).quantity(), "vot pik");
        assert_eq!(Numeral::new(2000).quantity(), "tav vot");
        assert_eq!(Numeral::new(12_000).quantity(), "pik dun tav vot");
        assert_eq!(Numeral::new(9148).quantity(), "zom vot sarn mek dun vash");
    }

    #[test]
    fn serials_read_digit_by_digit() {
        assert_eq!(Numeral::new(9148).digits(), "zom pik mek vash");
        assert_eq!(
            Numeral::digits_of("0007"),
            Some("gub gub gub dol".to_string())
        );
    }

    #[test]
    fn a_written_number_must_be_digits() {
        assert_eq!(Numeral::digits_of(""), None);
        assert_eq!(Numeral::digits_of("12a"), None);
    }
}
