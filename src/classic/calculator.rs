// (C) 2026 - Enzo Lombardi

//! The calculator accessory, as Turbo Vision 2.0's demo had it.
//!
//! [`Calc`] is the arithmetic with no screen; [`run_calculator`] runs the
//! dialog.

use turbo_vision::app::Application;

/// The calculator's arithmetic, without the screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calc {}

impl Calc {
    /// A cleared calculator showing `0`.
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }

    /// The display's text: the sign (`-` or a blank) and the number.
    #[must_use]
    pub fn display(&self) -> String {
        " 0".to_owned()
    }

    /// Presses a key.
    pub fn key(&mut self, _key: char) {}
}

/// Runs the calculator dialog until Esc or the close box.
pub fn run_calculator(_app: &mut Application) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(keys: &str) -> String {
        let mut calc = Calc::new();
        for key in keys.chars() {
            calc.key(key);
        }
        calc.display()
    }

    #[test]
    fn starts_at_zero() {
        assert_eq!(Calc::new().display(), " 0");
    }

    #[test]
    fn adds_subtracts_multiplies_divides() {
        assert_eq!(pressed("12+30="), " 42");
        assert_eq!(pressed("5-8="), "-3");
        assert_eq!(pressed("2.5*4="), " 10");
        assert_eq!(pressed("1/4="), " 0.25");
        assert_eq!(pressed("1/3="), " 0.333333");
        assert_eq!(pressed("2/3="), " 0.666667");
    }

    #[test]
    fn small_sum_and_division_by_zero() {
        assert_eq!(pressed("12+3="), " 15");
        assert_eq!(pressed("1/0="), " Error");
    }

    #[test]
    fn a_negative_zero_result_shows_zero() {
        assert_eq!(pressed("0*5_="), " 0");
    }

    #[test]
    fn enter_works_like_equals() {
        assert_eq!(pressed("7*6\r"), " 42");
    }

    #[test]
    fn chains_operators_left_to_right() {
        assert_eq!(pressed("2+3*4="), " 20");
        assert_eq!(pressed("2+3*"), " 5");
    }

    #[test]
    fn percent_of_the_operand_after_plus_and_minus() {
        assert_eq!(pressed("200+10%"), " 220");
        assert_eq!(pressed("200-10%"), " 180");
        assert_eq!(pressed("200*10%"), " 20");
        assert_eq!(pressed("50/10%"), " 500");
    }

    #[test]
    fn percent_with_nothing_pending_leaves_the_number() {
        assert_eq!(pressed("50%"), " 50");
        assert_eq!(pressed("50%+1="), " 51");
    }

    #[test]
    fn division_by_zero_is_an_error_until_c() {
        assert_eq!(pressed("5/0="), " Error");
        assert_eq!(pressed("5/0=123+"), " Error");
        assert_eq!(pressed("5/0=c"), " 0");
        assert_eq!(pressed("5/0=C7+1="), " 8");
    }

    #[test]
    fn too_long_results_are_an_error() {
        // 1e30 has 31 digits.
        assert_eq!(pressed("999999999999999*999999999999999="), " Error");
        // 26 characters still fit.
        assert_eq!(pressed("999999999999999*12345="), " 12344999999999987712");
    }

    #[test]
    fn digits_stop_at_fifteen_but_the_point_does_not_count() {
        assert_eq!(pressed("1234567890123456789"), " 123456789012345");
        assert_eq!(pressed("12345678901234567.8"), " 123456789012345.");
        assert_eq!(pressed("1.2.3"), " 1.23");
    }

    #[test]
    fn leading_zero_is_replaced() {
        assert_eq!(pressed("007"), " 7");
        assert_eq!(pressed("0.5"), " 0.5");
        assert_eq!(pressed(".5"), " 0.5");
    }

    #[test]
    fn backspace_deletes_down_to_zero() {
        assert_eq!(pressed("123\u{8}"), " 12");
        assert_eq!(pressed("1\u{8}"), " 0");
        assert_eq!(pressed("1\u{8}\u{8}"), " 0");
    }

    #[test]
    fn sign_change_is_kept_and_counted() {
        assert_eq!(pressed("5_"), "-5");
        assert_eq!(pressed("5±±"), " 5");
        assert_eq!(pressed("5_+8="), " 3");
        // After an operator the new number starts positive.
        assert_eq!(pressed("5_+3="), "-2");
    }

    #[test]
    fn escape_and_other_keys_do_nothing() {
        assert_eq!(pressed("12\u{1b}x"), " 12");
    }

    #[test]
    fn a_trailing_point_still_reads_as_a_number() {
        assert_eq!(pressed("12.+1="), " 13");
    }
}
