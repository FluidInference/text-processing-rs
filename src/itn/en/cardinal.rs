//! Cardinal number tagger.
//!
//! Converts spoken number words to digits:
//! - "one" → "1"
//! - "twenty one" → "21"
//! - "one hundred twenty three" → "123"
//! - "one thousand two hundred thirty four" → "1234"
//! - "minus sixty" → "-60"

use lazy_static::lazy_static;
use std::collections::HashMap;

lazy_static! {
    /// Single digit and teen numbers
    static ref ONES: HashMap<&'static str, i64> = {
        let mut m = HashMap::new();
        m.insert("zero", 0);
        m.insert("one", 1);
        m.insert("two", 2);
        m.insert("three", 3);
        m.insert("four", 4);
        m.insert("five", 5);
        m.insert("six", 6);
        m.insert("seven", 7);
        m.insert("eight", 8);
        m.insert("nine", 9);
        m.insert("ten", 10);
        m.insert("eleven", 11);
        m.insert("twelve", 12);
        m.insert("thirteen", 13);
        m.insert("fourteen", 14);
        m.insert("fifteen", 15);
        m.insert("sixteen", 16);
        m.insert("seventeen", 17);
        m.insert("eighteen", 18);
        m.insert("nineteen", 19);
        m
    };

    /// Tens (20, 30, 40, ...)
    static ref TENS: HashMap<&'static str, i64> = {
        let mut m = HashMap::new();
        m.insert("twenty", 20);
        m.insert("thirty", 30);
        m.insert("forty", 40);
        m.insert("fifty", 50);
        m.insert("sixty", 60);
        m.insert("seventy", 70);
        m.insert("eighty", 80);
        m.insert("ninety", 90);
        m
    };

    /// Scale words (using i128 to support sextillion and larger)
    static ref SCALES: HashMap<&'static str, i128> = {
        let mut m = HashMap::new();
        m.insert("hundred", 100);
        m.insert("thousand", 1_000);
        m.insert("million", 1_000_000);
        m.insert("billion", 1_000_000_000);
        m.insert("trillion", 1_000_000_000_000);
        m.insert("quadrillion", 1_000_000_000_000_000);
        m.insert("quintillion", 1_000_000_000_000_000_000);
        m.insert("sextillion", 1_000_000_000_000_000_000_000_i128);
        // Indian numbering system
        m.insert("lakh", 100_000);
        m.insert("crore", 10_000_000);
        m
    };
}

/// What the previous word of a grammatical number filled, so a run that
/// isn't one number ("five six", "ten thirty", "twenty thirty") is rejected
/// instead of summed: a ones word may follow a tens word or a scale word, a
/// teen or tens word only a scale word (or nothing).
#[derive(PartialEq)]
enum Last {
    Start,
    Unit,
    Tens,
    Scale,
}

/// Parse spoken cardinal number to string representation.
///
/// Returns None if the input cannot be parsed as a number.
pub fn parse(input: &str) -> Option<String> {
    parse_with_reading(input, words_to_number)
}

/// Aviation / flight-number / call-sign reading variant of [`parse`].
///
/// Recognises digit-prefix + grammatical-compound phrases like
/// `"seven eighty eight"` → `"788"`. Use this from contexts where flight
/// numbers or call signs are expected. Generic dispatch keeps using
/// [`parse`] to avoid clobbering date/time semantics.
pub fn parse_aviation(input: &str) -> Option<String> {
    parse_with_reading(input, words_to_number_aviation)
}

/// Shared body of [`parse`] and [`parse_aviation`]. The only thing that
/// differs is which words-to-number reading is applied to the cleaned input.
fn parse_with_reading(input: &str, reader: fn(&str) -> Option<i128>) -> Option<String> {
    let original = input.trim();
    let input = original.to_lowercase();
    let input = input.as_str();

    // Handle "zero" specially - NeMo returns "zero" not "0"
    // Preserve original casing: "Zero" → "Zero", "zero" → "zero"
    if input == "zero" {
        return Some(original.to_string());
    }

    // When a single word is capitalized (title-case), preserve standalone
    // small number words that are commonly used as proper nouns/titles
    if original
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
        && !original.contains(' ')
    {
        match input {
            "twelve" => return Some(original.to_string()),
            _ => {}
        }
    }

    // Check for negative
    let (is_negative, rest) = if input.starts_with("minus ") {
        (true, input.strip_prefix("minus ")?)
    } else if input.starts_with("negative ") {
        (true, input.strip_prefix("negative ")?)
    } else {
        (false, input)
    };

    let num = reader(rest)?;

    if is_negative {
        Some(format!("-{}", num))
    } else {
        Some(num.to_string())
    }
}

/// Map a single-digit spoken word to its character form, or `None` if the
/// word isn't a 0-9 digit word. Recognises "oh" / "o" as 0 (common in
/// spelled-out codes and aviation frequencies).
fn single_digit_char(word: &str) -> Option<char> {
    Some(match word {
        "zero" | "oh" | "o" => '0',
        "one" => '1',
        "two" => '2',
        "three" => '3',
        "four" => '4',
        "five" => '5',
        "six" => '6',
        "seven" => '7',
        "eight" => '8',
        "nine" => '9',
        _ => return None,
    })
}

/// `"a"` reads as one only right before a scale word at the start of a
/// number (`"a hundred"`, `"a thousand"`). Anywhere else it's the article,
/// which belongs to the text around the number: `"a ten year old"` is
/// `"a 10 year old"`, not `"10 year old"`.
fn article_only_before_scale(words: &[&str]) -> bool {
    words.iter().enumerate().all(|(i, w)| {
        *w != "a" || (i == 0 && words.get(1).is_some_and(|next| SCALES.contains_key(*next)))
    })
}

/// `"and"` only joins a scale word to what follows it: `"two hundred and
/// fifty five"`, `"one thousand and one"`. Anywhere else it sits between two
/// numbers (`"one hundred fifty and two hundred"`), which must not merge.
fn and_only_after_scale(words: &[&str]) -> bool {
    words
        .windows(2)
        .all(|pair| pair[1] != "and" || SCALES.contains_key(pair[0]))
}

/// Whether an `"and"` separates two numbers rather than joining the parts of
/// one, given the words before it (nearest first) and after it. It does when the
/// first scale after it that is not smaller than the scale right before it was
/// already used: `"one hundred and two hundred"`, `"one thousand five hundred
/// and two thousand"`. A new larger scale multiplies the whole group (`"two
/// hundred and fifty thousand"`).
pub(crate) fn and_separates_numbers<'a>(
    before: impl Iterator<Item = &'a str>,
    after: impl Iterator<Item = &'a str>,
) -> bool {
    let used: Vec<i128> = before.map_while(scale_or_zero).collect();
    let Some(&joined) = used.first().filter(|scale| **scale > 0) else {
        return false;
    };
    after
        .map_while(scale_or_zero)
        .find(|scale| *scale >= joined)
        .is_some_and(|scale| used.contains(&scale))
}

/// The value of a scale word, 0 for any other number word, `None` for the rest.
fn scale_or_zero(word: &str) -> Option<i128> {
    let word = word.to_lowercase();
    let word = word.as_str();
    SCALES
        .get(word)
        .copied()
        .or_else(|| (ONES.contains_key(word) || TENS.contains_key(word)).then_some(0))
}

/// Convert spoken number words to integer.
///
/// Two readings are accepted, in order:
/// - **Digit-by-digit** (codes, flight numbers, aviation frequencies):
///   `"one three five"` → `135`. Triggered when every token is a single-digit
///   word (`zero`-`nine`, plus `oh`/`o` for `0`).
/// - **Grammatical** (English number grammar): `"twenty one"` → `21`,
///   `"one hundred twenty three"` → `123`, `"one thousand two hundred thirty
///   four"` → `1234`. Uses a left-to-right accumulator with scale words
///   multiplying the current group.
///
/// Filler words `"and"` and `"a"` are stripped; `"a"` only at the start and
/// before a scale word (`"a hundred"`). A run of ones, teens and
/// tens words that isn't one number is `None`, not a sum: `"ten thirty"`,
/// `"five six"`, `"twenty one forty two"`.
///
/// Note: aviation flight-number reading (`"seven eighty eight"` → `788`) is
/// **not** applied here because it conflicts with the time tagger (e.g.
/// `"two thirty five"` is the time 02:35). Use [`words_to_number_aviation`]
/// for opt-in flight-number / call-sign contexts.
pub fn words_to_number(input: &str) -> Option<i128> {
    let input = input.to_lowercase().replace('-', " ");
    let unfiltered: Vec<&str> = input.split_whitespace().collect();
    if matches!(unfiltered.first(), Some(&"and"))
        || matches!(unfiltered.last(), Some(&"and" | &"a"))
        || !article_only_before_scale(&unfiltered)
        || !and_only_after_scale(&unfiltered)
    {
        return None;
    }
    let words: Vec<&str> = input
        .split_whitespace()
        .filter(|w| *w != "and" && *w != "a")
        .collect();

    if words.is_empty() {
        return None;
    }

    // Digit-by-digit reading wins whenever it's unambiguous, but only for
    // multi-token inputs. Single-token "oh" / "o" must not read as 0 — those
    // forms are only digits in the context of a longer code (e.g. "oh oh
    // seven"). Single-token "zero" / "one" / ... fall through to grammatical
    // and resolve correctly there.
    // A run with a filler word ("and", "a") isn't a code: "five and six" is
    // a list.
    if words.len() >= 2
        && words.len() == unfiltered.len()
        && words.iter().all(|w| single_digit_char(w).is_some())
    {
        return words
            .iter()
            .map(|w| single_digit_char(w).unwrap())
            .collect::<String>()
            .parse()
            .ok();
    }

    grammatical_words_to_number(&words)
}

/// Aviation / flight-number / call-sign reading of a number phrase.
///
/// Recognises consecutive 0-99 compounds and concatenates them rather than
/// summing. Examples:
/// - `"seven eighty eight"` → `788` (digit + tens+ones compound)
/// - `"two thirty five"` → `235`
/// - `"thirty five sixty two"` → `3562` (two tens+ones compounds — fixes #23)
/// - `"twenty one"` → `21` (single chunk; identical to grammatical)
///
/// Falls back to [`words_to_number`] (grammatical addition) when the chunk
/// pattern does not apply, including any phrase containing a scale word
/// (`hundred`, `thousand`, ...). This preserves `"two thousand seventeen"`
/// → `2017`.
///
/// This is **opt-in**: callers reach for it explicitly from flight-number /
/// call-sign contexts. Generic ITN/TN dispatch keeps using [`words_to_number`]
/// to avoid clobbering date/time/measure semantics (e.g. `"two thirty five"`
/// as the time 02:35).
pub fn words_to_number_aviation(input: &str) -> Option<i128> {
    let input = input.to_lowercase().replace('-', " ");
    let unfiltered: Vec<&str> = input.split_whitespace().collect();
    if matches!(unfiltered.first(), Some(&"and"))
        || matches!(unfiltered.last(), Some(&"and" | &"a"))
        || !article_only_before_scale(&unfiltered)
        || !and_only_after_scale(&unfiltered)
    {
        return None;
    }
    let words: Vec<&str> = input
        .split_whitespace()
        .filter(|w| *w != "and" && *w != "a")
        .collect();

    if words.is_empty() {
        return None;
    }

    // Digit-by-digit reading wins when unambiguous (multi-token only — see
    // [`words_to_number`] for the rationale on rejecting bare "oh" / "o").
    // A run with a filler word ("and", "a") isn't a code: "five and six" is
    // a list.
    if words.len() >= 2
        && words.len() == unfiltered.len()
        && words.iter().all(|w| single_digit_char(w).is_some())
    {
        return words
            .iter()
            .map(|w| single_digit_char(w).unwrap())
            .collect::<String>()
            .parse()
            .ok();
    }

    // Concatenated 0-99 compound chunks. Skipped if a scale word appears,
    // since `"two thousand seventeen"` must stay grammatical (= 2017).
    let has_scale = words.iter().any(|w| SCALES.contains_key(*w));
    if !has_scale {
        if let Some(chunks) = peel_compound_chunks(&words) {
            if chunks.len() >= 2 {
                let combined: String = chunks.iter().map(|n| n.to_string()).collect();
                return combined.parse::<i128>().ok();
            }
        }
    }

    grammatical_words_to_number(&words)
}

/// Greedily peel `words` into 0-99 number chunks. Each chunk is one of:
/// - A single ONES word (0-19), e.g. `"seven"` → 7, `"sixteen"` → 16
/// - A single TENS word (20, 30, ... 90), e.g. `"twenty"` → 20
/// - A TENS word followed by a ones word (1-9), e.g. `"twenty one"` → 21
///
/// Returns `None` if any token isn't a recognised number word, so this
/// function refuses to swallow non-number tokens. `"and"` / `"a"` filler
/// must already be removed by the caller.
fn peel_compound_chunks(words: &[&str]) -> Option<Vec<i128>> {
    let mut chunks = Vec::new();
    let mut i = 0;
    while i < words.len() {
        if let Some(&tens) = TENS.get(words[i]) {
            // Greedy: try TENS + ones (1-9) before falling back to standalone.
            if i + 1 < words.len() {
                if let Some(&ones) = ONES.get(words[i + 1]) {
                    if (1..=9).contains(&ones) {
                        chunks.push((tens + ones) as i128);
                        i += 2;
                        continue;
                    }
                }
            }
            chunks.push(tens as i128);
            i += 1;
        } else if let Some(&ones) = ONES.get(words[i]) {
            // 0-19 standalone (covers digit words, ten, and teens).
            chunks.push(ones as i128);
            i += 1;
        } else {
            return None;
        }
    }
    if chunks.is_empty() {
        None
    } else {
        Some(chunks)
    }
}

/// Parse a grammatical English number with running-sum + scale multiplication.
fn grammatical_words_to_number(words: &[&str]) -> Option<i128> {
    // "eleven hundred" = 1100, "twenty hundred" = 2000
    if words.len() == 2 && words[1] == "hundred" {
        if let Some(&val) = ONES.get(words[0]) {
            if (11..=19).contains(&val) {
                return Some((val * 100) as i128);
            }
        }
        if let Some(&val) = TENS.get(words[0]) {
            return Some((val * 100) as i128);
        }
    }

    // "eleven hundred twenty one" = 1100 + 21
    if words.len() >= 2 && words[1] == "hundred" {
        if let Some(&first_val) = ONES.get(words[0]) {
            if (11..=99).contains(&first_val) {
                let base = (first_val * 100) as i128;
                let rest = words[2..].join(" ");
                if let Some(remainder) = words_to_number(&rest) {
                    return Some(base + remainder);
                }
            }
        }
        if let Some(&first_val) = TENS.get(words[0]) {
            let base = (first_val * 100) as i128;
            let rest = words[2..].join(" ");
            if let Some(remainder) = words_to_number(&rest) {
                return Some(base + remainder);
            }
        }
    }

    let mut result: i128 = 0;
    let mut current: i128 = 0;
    let mut found_number = false;
    let mut last = Last::Start;

    for &word in words {
        if let Some(&val) = ONES.get(word) {
            let allowed = if val < 10 {
                last != Last::Unit
            } else {
                last == Last::Start || last == Last::Scale
            };
            if !allowed {
                return None;
            }
            current += val as i128;
            found_number = true;
            last = Last::Unit;
        } else if let Some(&val) = TENS.get(word) {
            if !(last == Last::Start || last == Last::Scale) {
                return None;
            }
            current += val as i128;
            found_number = true;
            last = Last::Tens;
        } else if word == "hundred" {
            // A group has one hundreds place: "one hundred two hundred" is two
            // numbers, not 102 × 100.
            if current >= 100 {
                return None;
            }
            last = Last::Scale;
            if current == 0 {
                current = 1;
            }
            current *= 100;
            found_number = true;
        } else if let Some(&scale) = SCALES.get(word) {
            if scale >= 1000 {
                if current == 0 {
                    current = 1;
                }
                current *= scale;
                result += current;
                current = 0;
                found_number = true;
                last = Last::Scale;
            }
        } else {
            return None;
        }
    }

    if found_number {
        Some(result + current)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ones() {
        assert_eq!(parse("one"), Some("1".to_string()));
        assert_eq!(parse("two"), Some("2".to_string()));
        assert_eq!(parse("nine"), Some("9".to_string()));
        assert_eq!(parse("ten"), Some("10".to_string()));
        assert_eq!(parse("fifteen"), Some("15".to_string()));
        assert_eq!(parse("nineteen"), Some("19".to_string()));
    }

    #[test]
    fn test_tens() {
        assert_eq!(parse("twenty"), Some("20".to_string()));
        assert_eq!(parse("twenty one"), Some("21".to_string()));
        assert_eq!(parse("forty two"), Some("42".to_string()));
        assert_eq!(parse("ninety nine"), Some("99".to_string()));
        assert_eq!(parse("forty-six"), Some("46".to_string()));
    }

    #[test]
    fn test_hundreds() {
        assert_eq!(parse("one hundred"), Some("100".to_string()));
        assert_eq!(parse("one hundred one"), Some("101".to_string()));
        assert_eq!(parse("one hundred and one"), Some("101".to_string()));
        assert_eq!(parse("two hundred twenty two"), Some("222".to_string()));
    }

    #[test]
    fn test_eleven_hundred() {
        assert_eq!(parse("eleven hundred"), Some("1100".to_string()));
        assert_eq!(parse("twenty one hundred"), Some("2100".to_string()));
        assert_eq!(parse("eleven hundred twenty one"), Some("1121".to_string()));
    }

    #[test]
    fn test_thousands() {
        assert_eq!(parse("one thousand"), Some("1000".to_string()));
        assert_eq!(parse("one thousand one"), Some("1001".to_string()));
        assert_eq!(parse("one thousand one hundred"), Some("1100".to_string()));
        assert_eq!(
            parse("one thousand two hundred thirty four"),
            Some("1234".to_string())
        );
    }

    #[test]
    fn test_millions() {
        assert_eq!(parse("one million"), Some("1000000".to_string()));
        assert_eq!(parse("two million three"), Some("2000003".to_string()));
    }

    #[test]
    fn test_negative() {
        assert_eq!(parse("minus sixty"), Some("-60".to_string()));
        assert_eq!(
            parse("minus twenty five thousand thirty seven"),
            Some("-25037".to_string())
        );
    }

    #[test]
    fn test_zero() {
        assert_eq!(parse("zero"), Some("zero".to_string()));
        assert_eq!(parse("Zero"), Some("Zero".to_string()));
    }

    #[test]
    fn test_twelve_capitalized() {
        assert_eq!(parse("Twelve"), Some("Twelve".to_string()));
        assert_eq!(parse("twelve"), Some("12".to_string()));
    }

    #[test]
    fn test_invalid() {
        assert_eq!(parse("hello"), None);
        assert_eq!(parse("one hello"), None);
        assert_eq!(parse("and thirty two"), None);
        assert_eq!(parse("twenty one and"), None);
        assert_eq!(parse("twenty one a"), None);
    }

    /// Digit-by-digit reading (issue #15). Sequences of single-digit words
    /// like "one three five" should concatenate to 135, not sum to 9.
    #[test]
    fn test_spelled_digit_sequence() {
        assert_eq!(parse("one three five"), Some("135".to_string()));
        assert_eq!(parse("seven three seven"), Some("737".to_string()));
        assert_eq!(parse("nine one one"), Some("911".to_string()));
        assert_eq!(parse("six two five"), Some("625".to_string()));
        assert_eq!(parse("one two"), Some("12".to_string()));
        // "oh"/"o" read as 0 in spelled codes
        assert_eq!(parse("five oh five"), Some("505".to_string()));
        assert_eq!(parse("four o four"), Some("404".to_string()));
    }

    /// Single-token "oh" / "o" must not be read as digit 0. Those forms
    /// are only digits inside a longer spelled code; in isolation they are
    /// interjections / letters.
    #[test]
    fn test_bare_oh_not_zero() {
        assert_eq!(words_to_number("oh"), None);
        assert_eq!(words_to_number("o"), None);
        assert_eq!(words_to_number_aviation("oh"), None);
        assert_eq!(words_to_number_aviation("o"), None);
        assert_eq!(parse("oh"), None);
        assert_eq!(parse_aviation("oh"), None);
        // Sanity: bare "zero" still resolves (via grammatical), and the
        // multi-token spelled forms still work.
        assert_eq!(words_to_number("zero"), Some(0));
        assert_eq!(words_to_number("oh oh seven"), Some(7));
    }

    #[test]
    fn test_words_to_number_digit_sequence() {
        assert_eq!(words_to_number("one three five"), Some(135));
        assert_eq!(words_to_number("six two five"), Some(625));
    }

    /// Aviation flight-number style (issue #14): opt-in helper. A leading run
    /// of single-digit words gets concatenated with the trailing grammatical
    /// compound, e.g. "seven eighty eight" = "7" ‖ 88 = 788. Generic
    /// `words_to_number` deliberately does *not* do this — it would overlap
    /// with the time tagger ("two thirty five" → 02:35).
    #[test]
    fn test_words_to_number_aviation_flight_number() {
        assert_eq!(words_to_number_aviation("seven eighty eight"), Some(788));
        assert_eq!(words_to_number_aviation("two thirty five"), Some(235));
        assert_eq!(words_to_number_aviation("three forty seven"), Some(347));
        assert_eq!(words_to_number_aviation("nine eleven"), Some(911));
        // Multi-digit prefix.
        assert_eq!(
            words_to_number_aviation("two seven eighty eight"),
            Some(2788)
        );
    }

    /// Aviation helper falls back to grammatical when no digit prefix exists.
    #[test]
    fn test_words_to_number_aviation_falls_back_to_grammatical() {
        assert_eq!(words_to_number_aviation("twenty one"), Some(21));
        assert_eq!(words_to_number_aviation("one hundred"), Some(100));
    }

    /// Aviation helper must keep grammatical reading when a scale word is
    /// present. "two thousand seventeen" must stay 2017, not 22017.
    #[test]
    fn test_words_to_number_aviation_scale_word_forces_grammatical() {
        assert_eq!(
            words_to_number_aviation("two thousand seventeen"),
            Some(2017)
        );
        assert_eq!(
            words_to_number_aviation("two million three"),
            Some(2_000_003)
        );
    }

    /// Generic `words_to_number` (the dispatch path) must NOT do aviation
    /// reading, and a run that isn't one number is not summed either:
    /// "seven eighty eight" is neither 788 nor 95 there.
    #[test]
    fn test_words_to_number_no_aviation_reading() {
        assert_eq!(words_to_number("seven eighty eight"), None);
        assert_eq!(words_to_number("twenty one forty two"), None);
        assert_eq!(words_to_number("two thousand seventeen"), Some(2017));
    }

    #[test]
    fn test_article_reads_as_one_only_before_a_scale() {
        assert_eq!(words_to_number("a hundred"), Some(100));
        assert_eq!(words_to_number("a thousand"), Some(1000));
        assert_eq!(words_to_number("a hundred and twelve"), Some(112));
        for s in ["a ten", "a thirty six", "a twenty five", "one a hundred"] {
            assert_eq!(words_to_number(s), None, "{s}");
            assert_eq!(words_to_number_aviation(s), None, "{s}");
        }
    }

    #[test]
    fn test_runs_that_are_not_one_number() {
        for s in [
            "five and six",
            "one and two",
            "ten thirty",
            "ten thirty five",
            "twenty thirty",
            "twenty and thirty",
            "fifteen five",
            "three thousand nine hundred nine nine",
            // "and" between two complete numbers (#110).
            "one hundred fifty and two hundred",
            "fifty and two hundred",
            "one hundred and two hundred",
            "one hundred two hundred",
        ] {
            assert_eq!(words_to_number(s), None, "{s}");
        }
        // All single digits, no "and": still the digit-by-digit reading.
        assert_eq!(words_to_number("one two three"), Some(123));
        assert_eq!(words_to_number("two thousand and five"), Some(2005));
        assert_eq!(words_to_number("one hundred and five"), Some(105));
        assert_eq!(words_to_number("one thousand and one"), Some(1001));
        assert_eq!(
            words_to_number("three thousand nine hundred nine"),
            Some(3909)
        );
        assert_eq!(words_to_number("twenty one hundred"), Some(2100));
        assert_eq!(words_to_number("nineteen hundred eighty four"), Some(1984));
        assert_eq!(words_to_number("a hundred and twelve"), Some(112));
        assert_eq!(
            words_to_number("one million two hundred thousand"),
            Some(1_200_000)
        );
    }
}
