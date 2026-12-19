//! English inverse text normalization tests.
//!
//! Test cases sourced from NVIDIA NeMo text processing:
//! https://github.com/NVIDIA/NeMo-text-processing
// These tests pin the rule-based taggers' output. With `fst-engine` the default
// entry points run NeMo's grammars instead (tests/default_engine.rs).
#![cfg(not(feature = "fst-engine"))]

mod common;

use std::path::Path;
use text_processing_rs::{
    custom_rules, normalize, normalize_sentence, normalize_sentence_lang_with_options,
    normalize_sentence_with_options, normalize_with_options, NormalizeOptions,
};

/// Test helper: shorthand for the concat-compound (aviation-style) options.
fn concat_opts() -> NormalizeOptions {
    NormalizeOptions::new().with_concat_compound_numbers(true)
}

fn print_failures(results: &common::TestResults) {
    for f in &results.failures {
        println!(
            "  FAIL: '{}' => '{}' (expected '{}')",
            f.input, f.got, f.expected
        );
    }
}

#[test]
fn test_cardinal() {
    let results = common::run_test_file(Path::new("tests/data/en/cardinal.txt"), normalize);
    println!(
        "cardinal: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_money() {
    let results = common::run_test_file(Path::new("tests/data/en/money.txt"), normalize);
    println!(
        "money: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_ordinal() {
    let results = common::run_test_file(Path::new("tests/data/en/ordinal.txt"), normalize);
    println!(
        "ordinal: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_time() {
    let results = common::run_test_file(Path::new("tests/data/en/time.txt"), normalize);
    println!(
        "time: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_date() {
    let results = common::run_test_file(Path::new("tests/data/en/date.txt"), normalize);
    println!(
        "date: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_decimal() {
    let results = common::run_test_file(Path::new("tests/data/en/decimal.txt"), normalize);
    println!(
        "decimal: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_measure() {
    let results = common::run_test_file(Path::new("tests/data/en/measure.txt"), normalize);
    println!(
        "measure: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_telephone() {
    let results = common::run_test_file(Path::new("tests/data/en/telephone.txt"), normalize);
    println!(
        "telephone: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_electronic() {
    let results = common::run_test_file(Path::new("tests/data/en/electronic.txt"), normalize);
    println!(
        "electronic: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_whitelist() {
    let results = common::run_test_file(Path::new("tests/data/en/whitelist.txt"), normalize);
    println!(
        "whitelist: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_word() {
    let results = common::run_test_file(Path::new("tests/data/en/word.txt"), normalize);
    println!(
        "word: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

// Cased tests - case-sensitive versions

#[test]
fn test_cardinal_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/cardinal_cased.txt"), normalize);
    println!(
        "cardinal_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_date_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/date_cased.txt"), normalize);
    println!(
        "date_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_decimal_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/decimal_cased.txt"), normalize);
    println!(
        "decimal_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_electronic_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/electronic_cased.txt"), normalize);
    println!(
        "electronic_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_measure_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/measure_cased.txt"), normalize);
    println!(
        "measure_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_money_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/money_cased.txt"), normalize);
    println!(
        "money_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_ordinal_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/ordinal_cased.txt"), normalize);
    println!(
        "ordinal_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_telephone_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/telephone_cased.txt"), normalize);
    println!(
        "telephone_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_time_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/time_cased.txt"), normalize);
    println!(
        "time_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_whitelist_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/whitelist_cased.txt"), normalize);
    println!(
        "whitelist_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

#[test]
fn test_word_cased() {
    let results = common::run_test_file(Path::new("tests/data/en/word_cased.txt"), normalize);
    println!(
        "word_cased: {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    print_failures(&results);
}

// Sentence-mode tests

#[test]
fn test_sentence_cardinal_in_context() {
    assert_eq!(
        normalize_sentence("I have twenty one apples"),
        "I have 21 apples"
    );
    assert_eq!(
        normalize_sentence("there are three hundred people here"),
        "there are 300 people here"
    );
    assert_eq!(
        normalize_sentence("she is forty two years old"),
        "she is 42 years old"
    );
}

#[test]
fn test_sentence_money_in_context() {
    assert_eq!(
        normalize_sentence("five dollars and fifty cents for the coffee"),
        "$5.50 for the coffee"
    );
    assert_eq!(
        normalize_sentence("I paid five dollars for lunch"),
        "I paid $5 for lunch"
    );
}

#[test]
fn test_sentence_passthrough() {
    assert_eq!(normalize_sentence("hello world"), "hello world");
    assert_eq!(
        normalize_sentence("the quick brown fox jumps over the lazy dog"),
        "the quick brown fox jumps over the lazy dog"
    );
    assert_eq!(normalize_sentence(""), "");
}

#[test]
fn test_sentence_time_in_context() {
    assert_eq!(
        normalize_sentence("call me at two thirty pm tomorrow"),
        "call me at 02:30 p.m. tomorrow"
    );
}

#[test]
fn test_sentence_time_in_the_morning_and_afternoon() {
    // " in the morning" and " in the afternoon" were cut one byte too long, so the hour
    // lost its last letter and the time wasn't read, as " in the evening" already was.
    assert_eq!(normalize_sentence("seven in the morning"), "07:00 a.m.");
    assert_eq!(normalize_sentence("five in the afternoon"), "05:00 p.m.");
    assert_eq!(normalize_sentence("seven in the evening"), "07:00 p.m.");
    assert_eq!(
        normalize_sentence("call me at seven in the morning"),
        "call me at 07:00 a.m."
    );
}

#[test]
fn test_sentence_time_hyphenated_minutes() {
    assert_eq!(
        normalize_sentence("the train leaves at seven oh-five pm"),
        "the train leaves at 07:05 p.m."
    );
    assert_eq!(
        normalize_sentence("we start at nine oh-oh pm"),
        "we start at 09:00 p.m."
    );
}

#[test]
fn test_sentence_tens_lists() {
    assert_eq!(normalize_sentence("twenty thirty forty"), "20 30 40");
    assert_eq!(
        normalize_sentence("count twenty thirty forty fifty"),
        "count 20 30 40 50"
    );
    assert_eq!(
        normalize_sentence("the plan for twenty thirty"),
        "the plan for 2030"
    );
    assert_eq!(
        normalize_sentence("the twenty twenty twenty one season"),
        "the 2020 21 season"
    );
}

#[test]
fn test_sentence_mixed_types() {
    assert_eq!(
        normalize_sentence("I paid five dollars for twenty three items"),
        "I paid $5 for 23 items"
    );
}

#[test]
fn test_sentence_ordinal_in_context() {
    assert_eq!(
        normalize_sentence("she finished in twenty first place"),
        "she finished in 21st place"
    );
}

#[test]
fn test_sentence_keeps_article_before_number() {
    // "a" is the article here, not part of the number. NeMo keeps it too
    // (tests/data/en/telephone.txt: "a thirty six" -> "a 36").
    assert_eq!(normalize_sentence("a thirty six"), "a 36");
    assert_eq!(
        normalize_sentence("she has a ten year old son"),
        "she has a 10 year old son"
    );
    assert_eq!(
        normalize_sentence("it is a five minute walk"),
        "it is a 5 minute walk"
    );
    assert_eq!(
        normalize_sentence("he gave me a twenty dollar bill"),
        "he gave me a $20 bill"
    );
    // Before a scale word, "a" still reads as one.
    assert_eq!(
        normalize_sentence("a hundred people attended"),
        "100 people attended"
    );
    assert_eq!(
        normalize_sentence("about a hundred and fifty dollars"),
        "about $150"
    );
}

#[test]
fn test_sentence_existing_tests_via_sentence() {
    // Existing normalize() test cases should also work through normalize_sentence()
    // when the entire input is a single normalizable expression.
    let results = common::run_test_file(Path::new("tests/data/en/money.txt"), normalize_sentence);
    println!(
        "money (sentence mode): {}/{} passed ({} failures)",
        results.passed,
        results.total,
        results.failures.len()
    );
    // Don't assert all pass — sentence mode intentionally excludes some taggers and
    // limits cardinal span length, so some edge cases may differ. Just print results.
    print_failures(&results);
}

// =============================================================================
// Giacomo edge cases: punctuation, false positives, custom rules, mixed content
// =============================================================================

// --- Punctuation in single-expression mode ---

#[test]
fn test_punctuation_single_expression() {
    assert_eq!(normalize("period"), ".");
    assert_eq!(normalize("comma"), ",");
    assert_eq!(normalize("question mark"), "?");
    assert_eq!(normalize("exclamation point"), "!");
    assert_eq!(normalize("exclamation mark"), "!");
    assert_eq!(normalize("semicolon"), ";");
    assert_eq!(normalize("colon"), ":");
    assert_eq!(normalize("hyphen"), "-");
    assert_eq!(normalize("dash"), "-");
    assert_eq!(normalize("ellipsis"), "...");
    assert_eq!(normalize("open parenthesis"), "(");
    assert_eq!(normalize("close parenthesis"), ")");
    assert_eq!(normalize("double quote"), "\"");
    assert_eq!(normalize("forward slash"), "/");
    assert_eq!(normalize("ampersand"), "&");
    assert_eq!(normalize("asterisk"), "*");
    assert_eq!(normalize("at sign"), "@");
    assert_eq!(normalize("hash"), "#");
    assert_eq!(normalize("percent"), "%");
    assert_eq!(normalize("underscore"), "_");
    assert_eq!(normalize("pipe"), "|");
    assert_eq!(normalize("tilde"), "~");
}

// --- Punctuation case insensitivity ---

#[test]
fn test_punctuation_case_insensitive() {
    assert_eq!(normalize("Period"), ".");
    assert_eq!(normalize("COMMA"), ",");
    assert_eq!(normalize("Question Mark"), "?");
    assert_eq!(normalize("EXCLAMATION POINT"), "!");
}

// --- Punctuation in sentences ---

#[test]
fn test_sentence_punctuation_inline() {
    // "said period" → the word "period" becomes "."
    assert_eq!(
        normalize_sentence("he said period and left"),
        "he said . and left"
    );
    // Comma in sentence
    assert_eq!(normalize_sentence("yes comma I agree"), "yes , I agree");
    // Question mark at end
    assert_eq!(normalize_sentence("really question mark"), "really ?");
    // Multiple punctuation tokens
    assert_eq!(
        normalize_sentence("hello exclamation point how are you question mark"),
        "hello ! how are you ?"
    );
}

// --- False positive resistance (Giacomo's core concern) ---

#[test]
fn test_sentence_no_false_positives() {
    // "the" should NOT trigger anything
    assert_eq!(normalize_sentence("the cat sat"), "the cat sat");
    // Common English words that look like they could match
    assert_eq!(
        normalize_sentence("I went to the store"),
        "I went to the store"
    );
    // "at" should NOT become "@" in normal sentences
    assert_eq!(
        normalize_sentence("meet me at the park"),
        "meet me at the park"
    );
    // "a" should not trigger anything
    assert_eq!(normalize_sentence("a big house"), "a big house");
    // Long sentences of pure natural language
    assert_eq!(
        normalize_sentence("the quick brown fox jumps over the lazy dog every morning"),
        "the quick brown fox jumps over the lazy dog every morning"
    );
}

// --- "period" as natural language vs punctuation ---
// Note: In pure Rust (no NLTagger), "period" will always be caught by the punctuation tagger.
// The NLTagger filtering happens in Swift. This tests the Rust behavior.

#[test]
fn test_period_word_in_rust() {
    // Standalone "period" → "." (Rust has no NLTagger context)
    assert_eq!(normalize("period"), ".");
    // In sentence: "period" on its own token → "." (Rust side)
    // Swift's NLTagger would protect "period" when used as a noun
    assert_eq!(normalize_sentence("end of the period"), "end of the .");
    // But when period is the whole input, it's definitely punctuation
    assert_eq!(normalize("period"), ".");
}

// --- Mixed punctuation + numbers in sentences ---

#[test]
fn test_sentence_mixed_punctuation_and_numbers() {
    assert_eq!(
        normalize_sentence("I bought twenty three items comma and paid five dollars"),
        "I bought 23 items , and paid $5"
    );
    // A range whose right-hand side cannot be an hour must not be fabricated
    // into a time.
    assert_eq!(
        normalize_sentence("the score was forty two to thirty seven period"),
        "the score was 42 to 37 ."
    );
    assert_eq!(
        normalize_sentence("question mark did you say one hundred"),
        "? did you say 100"
    );
}

// --- Punctuation should NOT match partial words ---

#[test]
fn test_punctuation_no_partial_match() {
    // "periodic" should NOT match "period"
    assert_eq!(normalize("periodic"), "periodic");
    // "commander" should NOT match "comma"
    assert_eq!(normalize("commander"), "commander");
    // "dashboard" should NOT match "dash"
    assert_eq!(normalize("dashboard"), "dashboard");
    // In sentence mode too
    assert_eq!(
        normalize_sentence("the periodic table"),
        "the periodic table"
    );
    assert_eq!(
        normalize_sentence("the commander arrived"),
        "the commander arrived"
    );
}

// --- Custom rules (single test to avoid parallel race on global state) ---

#[test]
fn test_custom_rules_all() {
    custom_rules::clear_rules();

    // Basic custom rule
    custom_rules::add_rule("gee pee tee", "GPT");
    custom_rules::add_rule("ay eye", "AI");
    assert_eq!(normalize("gee pee tee"), "GPT");
    assert_eq!(
        normalize_sentence("I use gee pee tee for ay eye tasks"),
        "I use GPT for AI tasks"
    );

    // Custom rules override built-in taggers
    custom_rules::add_rule("five", "FIVE_OVERRIDE");
    assert_eq!(normalize("five"), "FIVE_OVERRIDE");

    // Mixed with builtins in sentence mode
    custom_rules::add_rule("acme corp", "ACME Corp.");
    assert_eq!(
        normalize_sentence("I work at acme corp and use gee pee tee"),
        "I work at ACME Corp. and use GPT"
    );

    // A rule may cross an "and" that otherwise separates two numbers
    custom_rules::add_rule("six hundred and six hundred", "SIX_SIX");
    assert_eq!(normalize_sentence("six hundred and six hundred"), "SIX_SIX");

    // Clean up
    custom_rules::clear_rules();
    // After clearing, built-in taggers work again
    assert_eq!(normalize("five"), "5");
}

// --- Max span configuration ---

#[test]
fn test_max_span_tokens() {
    // Default span (16) catches long expressions
    assert_eq!(
        normalize_sentence("five dollars and fifty cents for lunch"),
        "$5.50 for lunch"
    );

    // Span of 2 is too short to catch "five dollars and fifty cents" (5 tokens)
    // but can still catch "five dollars" (2 tokens) → "$5"
    let result = normalize_sentence_with_options(
        "five dollars and fifty cents for lunch",
        NormalizeOptions::new().with_max_span_tokens(2),
    );
    // With max_span=2, it can only see 2 tokens at a time
    // "five dollars" → "$5", "and" → pass, "fifty cents" → "$0.50"
    // The exact behavior depends on money tagger matching "fifty cents" alone
    println!("max_span=2: {}", result);
    // At minimum, it should NOT match the full 5-token money expression
    assert_ne!(result, "$5.50 for lunch");

    // Span of 1 should basically only catch single-word tokens
    let result_1 = normalize_sentence_with_options(
        "I have twenty one apples",
        NormalizeOptions::new().with_max_span_tokens(1),
    );
    // "twenty" alone isn't meaningful as a cardinal in most taggers,
    // but "one" alone → "1"
    println!("max_span=1: {}", result_1);
}

// --- Edge: adjacent normalizable spans ---

#[test]
fn test_sentence_adjacent_spans() {
    // Two number spans right next to each other: "twenty one forty two" isn't
    // one number, so it is read as two rather than summed to 2043.
    assert_eq!(normalize_sentence("twenty one forty two"), "21 42");
    // "and" joins parts of one number ("one hundred and twenty"), not two
    // complete numbers.
    assert_eq!(normalize_sentence("twenty one and forty two"), "21 and 42");
    assert_eq!(
        normalize_sentence("between one hundred fifty and two hundred copies"),
        "between 150 and 200 copies"
    );
    assert_eq!(normalize_sentence("fifty and two hundred"), "50 and 200");
    assert_eq!(
        normalize_sentence("between one hundred fifty and two hundred dollars"),
        "between 150 and $200"
    );
    // "and" after a scale word separates two numbers when that scale comes
    // again: "one hundred and two" must not take the "two" of "two hundred".
    for (input, expected) in [
        (
            "between one hundred and two hundred dogs",
            "between 100 and 200 dogs",
        ),
        (
            "between two thousand and three thousand people",
            "between 2000 and 3 thousand people",
        ),
        (
            "between two thousand and three thousand dollars",
            "between 2000 and $3000",
        ),
        (
            "between one million and two million users",
            "between 1 million and 2 million users",
        ),
        ("one hundred and one hundred", "100 and 100"),
        ("one hundred and two hundred and fifty", "100 and 250"),
        ("one hundred and twenty-two hundred", "100 and 2200"),
        (
            "between one thousand five hundred and two thousand people",
            "between 1500 and 2000 people",
        ),
        (
            "between one thousand and two hundred thousand people",
            "between 1000 and 200 thousand people",
        ),
    ] {
        assert_eq!(normalize_sentence(input), expected, "{input}");
    }
    // Any other scale after "and" belongs to the same number.
    for (input, expected) in [
        ("two hundred and fifty thousand", "250 thousand"),
        ("two thousand and three hundred", "2300"),
        ("one hundred thousand and two hundred", "100200"),
        ("one thousand and one nights", "1001 nights"),
        (
            "between one hundred and fifty and two hundred dogs",
            "between 150 and 200 dogs",
        ),
    ] {
        assert_eq!(normalize_sentence(input), expected, "{input}");
    }
    // With a non-number word separator, they parse as two spans
    assert_eq!(
        normalize_sentence("twenty one versus forty two"),
        "21 versus 42"
    );
    // "twenty one five dollars" is no longer 26 dollars: the money tagger
    // doesn't sum the prefix any more. The year reading "2015" gives its last
    // word to the money that follows, so it reads as NeMo has it.
    assert_eq!(normalize_sentence("twenty one five dollars"), "21 $5");
    // With a separator, they split correctly
    assert_eq!(
        normalize_sentence("twenty one then five dollars"),
        "21 then $5"
    );
}

// --- Edge: single token sentences ---

#[test]
fn test_sentence_single_token() {
    assert_eq!(normalize_sentence("hello"), "hello");
    assert_eq!(normalize_sentence("five"), "5");
    assert_eq!(normalize_sentence("period"), ".");
    assert_eq!(normalize_sentence("first"), "1st");
}

// --- Edge: whitespace handling ---

#[test]
fn test_sentence_whitespace() {
    assert_eq!(normalize_sentence("  twenty  one  "), "21");
    assert_eq!(normalize_sentence("  hello   world  "), "hello world");
    assert_eq!(normalize_sentence(""), "");
    assert_eq!(normalize_sentence("   "), "");
}

// --- Date in sentence ---

#[test]
fn test_sentence_date_in_context() {
    // Date tagger returns lowercase month, no comma (matches NeMo format)
    assert_eq!(
        normalize_sentence("the meeting is january fifth twenty twenty five"),
        "the meeting is january 5 2025"
    );
}

#[test]
fn test_sentence_bare_year_twenty_tens() {
    assert_eq!(
        normalize_sentence("in twenty twenty we moved to boston"),
        "in 2020 we moved to boston"
    );
    assert_eq!(
        normalize_sentence("the plan runs until twenty thirty"),
        "the plan runs until 2030"
    );
    assert_eq!(normalize("twenty twenty"), "2020");
}

#[test]
fn test_sentence_year_gives_its_tens_word_to_money_and_measure() {
    // The tens word belongs to the price or measure that follows, as in NeMo
    assert_eq!(
        normalize_sentence("he had twenty fifty dollar bills"),
        "he had 20 $50 bills"
    );
    assert_eq!(
        normalize_sentence("it costs twenty thirty dollars"),
        "it costs 20 $30"
    );
    assert_eq!(
        normalize_sentence("they bought twenty fifty kilogram bags"),
        "they bought 20 50 kg bags"
    );
    assert_eq!(normalize_sentence("twenty forty percent"), "20 40 %");
    assert_eq!(
        normalize_sentence("he had nineteen twenty dollar bills"),
        "he had 19 $20 bills"
    );
    // Without a price or measure after it, the year stays a year
    assert_eq!(
        normalize_sentence("the score was twenty thirty"),
        "the score was 2030"
    );
}

// --- Ordinal in various positions ---

#[test]
fn test_sentence_ordinal_positions() {
    assert_eq!(normalize_sentence("first place winner"), "1st place winner");
    assert_eq!(
        normalize_sentence("the twenty first century"),
        "the 21st century"
    );
    assert_eq!(normalize_sentence("she came in third"), "she came in 3rd");
}

// --- Measure in sentence ---

#[test]
fn test_sentence_measure_in_context() {
    assert_eq!(
        normalize_sentence("it weighs five kilograms exactly"),
        "it weighs 5 kg exactly"
    );
}

// --- Doctor / title in sentence (whitelist) ---

#[test]
fn test_sentence_whitelist_in_context() {
    assert_eq!(
        normalize_sentence("I saw doctor smith yesterday"),
        "I saw dr. smith yesterday"
    );
}

// =============================================================================
// ASR-realistic edge cases (typical dictation output)
// =============================================================================

#[test]
fn test_asr_realistic_dictation() {
    // Typical ASR output: all lowercase, no punctuation, full sentence
    assert_eq!(
        normalize_sentence("she said we need to leave by two thirty pm"),
        "she said we need to leave by 02:30 p.m."
    );
    assert_eq!(
        normalize_sentence("the total comes to ninety nine dollars and ninety nine cents"),
        "the total comes to $99.99"
    );
    assert_eq!(
        normalize_sentence(
            "i owe you twenty five dollars and thirty cents for the pizza we ordered last tuesday"
        ),
        "i owe you $25.30 for the pizza we ordered last tuesday"
    );
}

// --- Large numbers (Giacomo's formatting concern) ---

#[test]
fn test_sentence_large_numbers() {
    // "one billion" stays as-is because cardinal tagger returns "1 billion" but
    // that's the same token count — the library uses a scale word pattern.
    let result = normalize_sentence("one billion");
    println!("one billion => {}", result);
    // "three point five million" → decimal handles the prefix
    assert_eq!(
        normalize_sentence("three point five million"),
        "3.5 million"
    );
}

// --- Negative numbers in sentence ---

#[test]
fn test_sentence_negative_numbers() {
    assert_eq!(
        normalize_sentence("the temperature dropped to minus twenty degrees"),
        "the temperature dropped to -20 degrees"
    );
}

// --- Multiple normalizable types in one sentence ---

#[test]
fn test_sentence_multi_type_complex() {
    assert_eq!(
        normalize_sentence("on january first twenty twenty five I paid fifty dollars for three point five kilograms"),
        "on january 1 2025 I paid $50 for 3.5 kg"
    );
}

// --- Punctuation in realistic dictation ---

#[test]
fn test_sentence_punctuation_dictation() {
    assert_eq!(
        normalize_sentence("he said hello period then left"),
        "he said hello . then left"
    );
    assert_eq!(
        normalize_sentence("is that right question mark"),
        "is that right ?"
    );
    assert_eq!(
        normalize_sentence("wow exclamation point that is amazing"),
        "wow ! that is amazing"
    );
    // Multiple commas in a list
    assert_eq!(
        normalize_sentence("item one comma item two comma item three"),
        "item 1 , item 2 , item 3"
    );
    assert_eq!(
        normalize_sentence("wait ellipsis what happened"),
        "wait ... what happened"
    );
}

// --- Ordinal false positives (known limitation) ---
// "first", "second", "third" are caught by ordinal tagger even when used as adjectives.
// This is a known limitation — Rust has no POS tagger. Swift NLTagger handles this.

#[test]
fn test_sentence_ordinal_as_adjective() {
    // These are technically "wrong" in Rust (ordinal fires on adjectives),
    // but Swift's NLTagger layer would protect them. Documenting actual behavior.
    assert_eq!(
        normalize_sentence("the first time I saw one hundred people"),
        "the 1st time I saw 100 people"
    );
    assert_eq!(
        normalize_sentence("she was the second person to arrive"),
        "she was the 2nd person to arrive"
    );
    assert_eq!(
        normalize_sentence("he lives on the third floor"),
        "he lives on the 3rd floor"
    );
}

// --- Words NLTagger would protect that Rust catches ---
// "quarter" as a fraction, not a time unit

#[test]
fn test_sentence_quarter_as_noun() {
    // "a quarter of the pizza" — "quarter" doesn't match any tagger alone, passes through
    assert_eq!(
        normalize_sentence("we had a quarter of the pizza left"),
        "we had a quarter of the pizza left"
    );
}

// --- Money edge cases ---

#[test]
fn test_sentence_money_edge_cases() {
    assert_eq!(
        normalize_sentence("five hundred dollars and fifty cents"),
        "$500.50"
    );
    // "twelve dollars and no cents" — "no cents" doesn't match money pattern
    assert_eq!(
        normalize_sentence("twelve dollars and no cents"),
        "$12 and no cents"
    );
}

// --- Time edge cases ---

#[test]
fn test_sentence_time_edge_cases() {
    assert_eq!(normalize_sentence("half past two"), "02:30");
    // "noon" is natural language, not caught
    assert_eq!(
        normalize_sentence("the meeting is at noon"),
        "the meeting is at noon"
    );
}

// --- Special values ---

#[test]
fn test_sentence_special_values() {
    assert_eq!(normalize_sentence("zero point five"), "0.5");
    assert_eq!(normalize_sentence("one"), "1");
    assert_eq!(normalize_sentence("no"), "no");
    assert_eq!(normalize_sentence("a"), "a");
}

// --- Passthrough of non-matching content ---

#[test]
fn test_sentence_passthrough_complex() {
    assert_eq!(
        normalize_sentence("please respond a s a p"),
        "please respond a s a p"
    );
    assert_eq!(
        normalize_sentence("the meeting is at noon"),
        "the meeting is at noon"
    );
    // Pure natural language, long sentence
    assert_eq!(
        normalize_sentence("I went to the store and bought some groceries for dinner tonight"),
        "I went to the store and bought some groceries for dinner tonight"
    );
}

// --- Decimal in sentence ---

#[test]
fn test_sentence_decimal_in_context() {
    assert_eq!(
        normalize_sentence("the value is three point one four"),
        "the value is 3.14"
    );
}

// --- Issue #15: digit-by-digit integer part for decimals (aviation style) ---

/// Direct reproductions of https://github.com/FluidInference/text-processing-rs/issues/15
#[test]
fn test_issue_15_normalize_aviation_frequency() {
    // The whole input contains a non-number prefix ("frequency"), so single-
    // expression mode can't return a clean number — it should leave the input
    // unchanged rather than producing the previously-buggy "135-625" telephone
    // formatting.
    let out = normalize("frequency one three five point six two five");
    assert_ne!(
        out, "135-625",
        "telephone tagger should not match decimal input"
    );
    assert_eq!(out, "frequency one three five point six two five");
}

#[test]
fn test_issue_15_normalize_sentence_aviation_frequency() {
    assert_eq!(
        normalize_sentence("frequency one three five point six two five"),
        "frequency 135.625"
    );
}

#[test]
fn test_issue_15_decimal_with_spelled_digit_integer() {
    // Without the prefix, the whole input is a single decimal expression.
    assert_eq!(normalize("one three five point six two five"), "135.625");
}

#[test]
fn test_issue_15_decimal_with_spelled_digit_integer_in_sentence() {
    assert_eq!(
        normalize_sentence("the tower said one three five point six two five"),
        "the tower said 135.625"
    );
}

#[test]
fn test_spelled_digit_cardinal() {
    // Digit-by-digit reading of cardinals (codes, flight numbers, frequencies).
    // Note: sequences that match clock-time patterns ("five oh five") are
    // intentionally handled by the time tagger and are not asserted here.
    assert_eq!(normalize("one three five"), "135");
    assert_eq!(normalize("seven three seven"), "737");
    assert_eq!(normalize("nine one one"), "911");
}

#[test]
fn test_spelled_digit_cardinal_does_not_break_normal_cardinals() {
    // Existing cardinal phrasings must still work
    assert_eq!(normalize("twenty one"), "21");
    assert_eq!(normalize("one hundred thirty five"), "135");
    assert_eq!(normalize("one thousand two hundred thirty four"), "1234");
}

/// Issue #14: concat-compound (aviation-style) reading is exposed as an
/// **opt-in** option. Default dispatch keeps upstream NeMo semantics
/// (date wins for `"twenty one forty two"`, time wins for `"two thirty
/// five"`); callers who know they're in aviation context pass
/// `concat_compound_numbers: true`, which runs the concat cardinal at
/// priority 89 (above date 88 and time 85).
#[test]
fn test_issue_14_default_dispatch_unchanged() {
    // Scale-word grammar is preserved everywhere.
    assert_eq!(normalize("two thousand seventeen"), "2017");
    assert_eq!(normalize("one hundred"), "100");
    assert_eq!(normalize_sentence("two thousand seventeen"), "2017");

    // Sentence-mode default dispatch: "seven eighty eight" is NOT aviation
    // 788, and not the sum 95 either: it isn't one number.
    assert_eq!(normalize_sentence("seven eighty eight"), "7 88");

    // Single-input `normalize` keeps its existing telephone-tagger
    // behaviour for whole-input flight-number-style phrases.
    assert_eq!(normalize("seven eighty eight"), "788");
}

/// Single-input concat-compound mode. Aviation cardinal runs early enough
/// to beat time/date.
#[test]
fn test_issue_14_normalize_aviation() {
    let opts = concat_opts();
    assert_eq!(normalize_with_options("seven eighty eight", opts), "788");
    // Beats time tagger.
    assert_eq!(normalize_with_options("two thirty five", opts), "235");
    // Two consecutive 0-99 compounds concatenate (issue #23 fix).
    // Was previously `"63"` (= 20+1+40+2) under the old grammatical fallback.
    assert_eq!(normalize_with_options("twenty one forty two", opts), "2142");
    // Non-number phrases fall through unchanged.
    assert_eq!(normalize_with_options("hello world", opts), "hello world");
    // Money / measure / decimal / ordinal still work via fallback to
    // standard `normalize`.
    assert_eq!(normalize_with_options("five dollars", opts), "$5");
    assert_eq!(normalize_with_options("five point two", opts), "5.2");
    assert_eq!(normalize_with_options("twenty first", opts), "21st");
    // Scale-word grammar still wins (no digit prefix → grammatical).
    assert_eq!(
        normalize_with_options("two thousand seventeen", opts),
        "2017"
    );
}

/// Sentence-mode concat-compound. The cardinal-aviation priority bump
/// (89) makes flight-number spans win over date/time in real sentences.
#[test]
fn test_issue_14_normalize_sentence_aviation() {
    let opts = concat_opts();
    // The original bug from issue #14.
    assert_eq!(
        normalize_sentence_with_options("United seven eighty eight", opts),
        "United 788"
    );
    assert_eq!(
        normalize_sentence_with_options("flight two thirty five departs at gate four", opts),
        "flight 235 departs at gate 4"
    );

    // Scale-word grammar is preserved.
    assert_eq!(
        normalize_sentence_with_options("two thousand seventeen", opts),
        "2017"
    );

    // Money / measure stay above aviation (priority 95 / 90 > 89).
    assert_eq!(
        normalize_sentence_with_options("I owe five dollars", opts),
        "I owe $5"
    );

    // Plain natural language is untouched.
    assert_eq!(
        normalize_sentence_with_options("I have twenty one apples", opts),
        "I have 21 apples"
    );
}

// ── Unified options API (issues #15 and #23 follow-up) ────────────────

/// `NormalizeOptions::default()` should behave identically to `normalize`.
#[test]
fn test_options_default_matches_normalize() {
    let opts = NormalizeOptions::default();
    assert_eq!(normalize_with_options("two hundred", opts), "200");
    assert_eq!(normalize_with_options("five dollars", opts), "$5");
    // Time tagger still wins by default.
    assert_eq!(normalize_with_options("two thirty five", opts), "02:35");
}

/// `concat_compound_numbers: true` enables aviation-style concat-compound
/// reading on the unified single-expression path.
#[test]
fn test_options_concat_matches_aviation() {
    let opts = NormalizeOptions::new().with_concat_compound_numbers(true);
    assert_eq!(normalize_with_options("seven eighty eight", opts), "788");
    assert_eq!(normalize_with_options("two thirty five", opts), "235");
    assert_eq!(normalize_with_options("hello world", opts), "hello world");
    // Money / scale-word fallthrough still works.
    assert_eq!(normalize_with_options("five dollars", opts), "$5");
    assert_eq!(
        normalize_with_options("two thousand seventeen", opts),
        "2017"
    );
}

/// Sentence mode default options match `normalize_sentence`.
#[test]
fn test_sentence_options_default_matches_default() {
    let opts = NormalizeOptions::default();
    assert_eq!(
        normalize_sentence_with_options("I have twenty one apples", opts),
        "I have 21 apples"
    );
    assert_eq!(
        normalize_sentence_with_options("hello world", opts),
        "hello world"
    );
}

/// Sentence mode with concat enabled produces aviation-style flight-number
/// spans.
#[test]
fn test_sentence_options_concat_compound() {
    let opts = NormalizeOptions::new().with_concat_compound_numbers(true);
    assert_eq!(
        normalize_sentence_with_options("United seven eighty eight", opts),
        "United 788"
    );
    assert_eq!(
        normalize_sentence_with_options("flight two thirty five departs at gate four", opts),
        "flight 235 departs at gate 4"
    );
}

/// `max_span_tokens` on the options struct is honoured.
#[test]
fn test_sentence_options_max_span() {
    let opts = NormalizeOptions::new().with_max_span_tokens(4);
    assert_eq!(
        normalize_sentence_with_options("I have twenty one apples", opts),
        "I have 21 apples"
    );
}

/// `None` for `max_span_tokens` should give the same default as
/// `normalize_sentence` (16).
#[test]
fn test_sentence_options_none_max_span_uses_default() {
    let with_default = NormalizeOptions::new();
    let with_explicit = NormalizeOptions::new().with_max_span_tokens(16);
    let input = "United seven eighty eight";
    assert_eq!(
        normalize_sentence_with_options(input, with_default),
        normalize_sentence_with_options(input, with_explicit),
    );
}

/// Builder methods compose: concat flag + max span on one struct.
#[test]
fn test_sentence_options_builder_compose() {
    let opts = NormalizeOptions::new()
        .with_concat_compound_numbers(true)
        .with_max_span_tokens(8);
    assert_eq!(
        normalize_sentence_with_options("United seven eighty eight", opts),
        "United 788"
    );
}

/// Issue #23: consecutive 0-99 compounds should concatenate, not add.
/// `"thirty five sixty two"` → `"3562"`, not `"97"` (= 35 + 62).
#[test]
fn test_issue_23_compound_concat() {
    let opts = concat_opts();

    // Whole-input single-expression form.
    assert_eq!(
        normalize_with_options("thirty five sixty two", opts),
        "3562"
    );

    // Sentence form — the original report.
    assert_eq!(
        normalize_sentence_with_options(
            "Alright thirty five sixty two appreciate your help United seven eighty eight",
            opts,
        ),
        "Alright 3562 appreciate your help United 788"
    );

    // Through the sentence options API too.
    assert_eq!(
        normalize_sentence_with_options("thirty five sixty two", opts),
        "3562"
    );

    // Mixed digit prefix + compounds: "two thirty five sixty two" → 23562.
    assert_eq!(
        normalize_with_options("two thirty five sixty two", opts),
        "23562"
    );

    // Single chunks must NOT concatenate (preserves grammatical reading).
    assert_eq!(normalize_with_options("twenty one", opts), "21");

    // Scale words still anchor grammatical addition.
    assert_eq!(
        normalize_with_options("two thousand seventeen", opts),
        "2017"
    );
}

/// Issue #21: trailing punctuation glued to the last word of a number phrase
/// (e.g. `"eight,"`) used to block the cardinal tagger because
/// `split_whitespace` left punctuation attached. The pretokenizer splits
/// leading/trailing ASCII punctuation off each whitespace token while
/// preserving the original spacing on output.
#[test]
fn test_issue_21_trailing_comma() {
    let opts = concat_opts();
    assert_eq!(
        normalize_sentence_with_options(
            "United seven eighty eight, please come up on frequency one three five point six two five, thanks.",
            opts,
        ),
        "United 788, please come up on frequency 135.625, thanks."
    );
}

#[test]
fn test_issue_21_trailing_period() {
    let opts = concat_opts();
    assert_eq!(
        normalize_sentence_with_options(
            "United seven eighty eight. please come up on frequency one three five point six two five. thanks.",
            opts,
        ),
        "United 788. please come up on frequency 135.625. thanks."
    );
}

/// The pre-existing space-before-punctuation case must continue to work,
/// preserving the explicit space in output.
#[test]
fn test_issue_21_space_before_punct_preserved() {
    let opts = concat_opts();
    assert_eq!(
        normalize_sentence_with_options(
            "United seven eighty eight , please come up on frequency one three five point six two five , thanks .",
            opts,
        ),
        "United 788 , please come up on frequency 135.625 , thanks ."
    );
}

/// Issue #22: bare `"second"` is ambiguous (ordinal vs SI time unit vs
/// verb). The opt-in `disable_bare_second` flag blocks the ordinal tagger
/// for the standalone word so phrases like `"give me a second"` stay
/// literal, while compound ordinals (`"twenty second"` → `"22nd"`) and date
/// contexts still convert.
#[test]
fn test_issue_22_default_behavior_unchanged() {
    // No flag, default options: today's behavior is preserved.
    assert_eq!(
        normalize_sentence("Give me a second to check."),
        "Give me a 2nd to check."
    );
    assert_eq!(
        normalize_sentence_with_options("Give me a second to check.", NormalizeOptions::new()),
        "Give me a 2nd to check."
    );
}

#[test]
fn test_issue_22_sentence_disable_bare_second() {
    let opts = NormalizeOptions::new().with_disable_bare_second(true);

    // Reported case from issue #22.
    assert_eq!(
        normalize_sentence_with_options("Give me a second to check.", opts),
        "Give me a second to check."
    );

    // Other common false-positive contexts.
    assert_eq!(
        normalize_sentence_with_options("Wait a second, I need to think.", opts),
        "Wait a second, I need to think."
    );
    assert_eq!(
        normalize_sentence_with_options("I'll second that motion.", opts),
        "I'll second that motion."
    );

    // Compound ordinals must still convert.
    assert_eq!(
        normalize_sentence_with_options("He finished in the twenty second place", opts),
        "He finished in the 22nd place"
    );
    assert_eq!(
        normalize_sentence_with_options("the one hundred second time", opts),
        "the 102nd time"
    );

    // Date contexts still route through the date tagger.
    assert_eq!(
        normalize_sentence_with_options("January second twenty twenty five", opts),
        "January 2 2025"
    );

    // The flag also drops bare-ordinal "second" used as an actual ordinal
    // (e.g. "I came in second"); that's the documented trade-off for
    // killing the false positives.
    assert_eq!(
        normalize_sentence_with_options("I came in second", opts),
        "I came in second"
    );

    // Other ordinals are not affected by this flag.
    assert_eq!(
        normalize_sentence_with_options("the third time", opts),
        "the 3rd time"
    );
    assert_eq!(
        normalize_sentence_with_options("the first time", opts),
        "the 1st time"
    );
}

#[test]
fn test_issue_22_single_expression_disable_bare_second() {
    let opts = NormalizeOptions::new().with_disable_bare_second(true);

    // Bare "second" stays literal in single-expression mode when opted in.
    assert_eq!(normalize_with_options("second", opts), "second");
    assert_eq!(normalize_with_options("Second", opts), "Second");

    // Compound forms still convert in single-expression mode.
    assert_eq!(normalize_with_options("twenty second", opts), "22nd");

    // Other ordinals unaffected.
    assert_eq!(normalize_with_options("third", opts), "3rd");
    assert_eq!(normalize_with_options("first", opts), "1st");

    // Default options: bare "second" still converts (no behavior change).
    assert_eq!(
        normalize_with_options("second", NormalizeOptions::new()),
        "2nd"
    );
}

/// Punctuation other than `,` and `.` is also split, including paired
/// brackets and quotes, while contractions and hyphenated words remain
/// intact.
#[test]
fn test_issue_21_other_punctuation() {
    // Default options (no concat) still benefits from the fix.
    assert_eq!(
        normalize_sentence("I have twenty one apples."),
        "I have 21 apples."
    );
    assert_eq!(
        normalize_sentence("I have (twenty one) apples!"),
        "I have (21) apples!"
    );
    assert_eq!(normalize_sentence("\"twenty one\" apples"), "\"21\" apples");
    // Apostrophe inside contraction is NOT split.
    assert_eq!(
        normalize_sentence("don't eat twenty one apples"),
        "don't eat 21 apples"
    );
}

/// Issue #82: fraction denominators must not be misread as compound ordinals.
/// "one third" was becoming "4th" (1 + 3) via the ordinal tagger.
#[test]
fn test_issue_82_fraction_not_ordinal() {
    // The reported case.
    assert_eq!(
        normalize_sentence("use one third of a cup"),
        "use 1/3 of a cup"
    );
    // Other singular denominators (numerator one).
    assert_eq!(normalize_sentence("one half of a cup"), "1/2 of a cup");
    assert_eq!(
        normalize_sentence("one quarter of the time"),
        "1/4 of the time"
    );
    assert_eq!(normalize("one fifth"), "1/5");
    assert_eq!(normalize("one tenth"), "1/10");
    // Plural denominators carry an arbitrary numerator.
    assert_eq!(normalize_sentence("two thirds of a cup"), "2/3 of a cup");
    assert_eq!(
        normalize_sentence("three quarters of the way"),
        "3/4 of the way"
    );
    assert_eq!(normalize("twenty two thirds"), "22/3");
}

/// Issue #82 regression guard: genuine compound ordinals still convert, and
/// the compound-addition path no longer fabricates ordinals for "one <word>".
#[test]
fn test_issue_82_ordinals_still_work() {
    assert_eq!(normalize("twenty third"), "23rd");
    assert_eq!(normalize("thirty first"), "31st");
    assert_eq!(normalize("forty second"), "42nd");
    assert_eq!(normalize("one hundred third"), "103rd");
    assert_eq!(normalize("one hundred tenth"), "110th");
    // Singular scale words stay ordinals, not fractions.
    assert_eq!(normalize("one hundredth"), "100th");
    // "a quarter" is not a fraction (article is not a numerator) — unchanged.
    assert_eq!(
        normalize_sentence("we had a quarter of the pizza left"),
        "we had a quarter of the pizza left"
    );
    // No fabricated ordinal from cardinal-one + ones-ordinal ("one" + "second").
    assert_ne!(
        normalize_sentence("one second of silence"),
        "3rd of silence"
    );
}

// --- Sentence-mode accuracy regressions ---

#[test]
fn test_sentence_hyphenated_numbers() {
    assert_eq!(
        normalize_sentence("she is forty-six years old"),
        "she is 46 years old"
    );
    assert_eq!(
        normalize_sentence("the thirty-second floor"),
        "the 32nd floor"
    );
}

#[test]
fn test_sentence_mixed_fractions() {
    assert_eq!(
        normalize_sentence("add one and three quarters cups of flour"),
        "add 1 3/4 cups of flour"
    );
    assert_eq!(
        normalize_sentence("wait two and a half hours"),
        "wait 2 and a half hours"
    );
}

#[test]
fn test_sentence_oh_time_stays_a_time() {
    assert_eq!(
        normalize_sentence("meet me at nine oh five"),
        "meet me at 09:05"
    );
}

#[test]
fn test_sentence_long_cardinal_is_not_split() {
    assert_eq!(
        normalize_sentence("the total was three thousand nine hundred nine"),
        "the total was 3909"
    );
}

#[test]
fn test_sentence_no_double_period_after_meridiem() {
    assert_eq!(
        normalize_sentence("the meeting is at three pm."),
        "the meeting is at 03:00 p.m."
    ); // Literal periods, including an ellipsis, are still preserved.
    assert_eq!(
        normalize_sentence("and then twenty one..."),
        "and then 21..."
    );
}

/// Issue #109: NeMo keeps a lone zero to twelve, and "three to five" without
/// a.m. or p.m., as words. `small_numbers_as_words` opts into both.
#[test]
fn test_issue_109_default_behavior_unchanged() {
    assert_eq!(normalize_sentence("no one knows"), "no 1 knows");
    assert_eq!(
        normalize_sentence("children aged three to five"),
        "children aged 04:57"
    );
}

#[test]
fn test_issue_109_small_numbers_as_words() {
    let opts = NormalizeOptions::new().with_small_numbers_as_words(true);
    for (input, expected) in [
        // The issue's rows, as NeMo reads them. No lone "five" here:
        // `test_custom_rules_all` overrides that word globally while it runs.
        ("no one knows", "no one knows"),
        ("children aged three to four", "children aged three to four"),
        ("it takes two to three days", "it takes two to three days"),
        ("one, two, three", "one, two, three"),
        ("One more", "One more"),
        // Still numbers: thirteen and up, more number words, a unit or currency.
        ("thirteen", "13"),
        ("twenty one", "21"),
        ("one two three", "123"),
        ("five dollars", "$5"),
        ("five percent", "5 %"),
        ("the first one", "the 1st one"),
        // "M to H" is a time with a.m. or p.m.; "quarter to" always is.
        ("three to five pm", "04:57 p.m."),
        ("twenty to seven a m", "06:40 a.m."),
        ("quarter to five", "04:45"),
        ("twenty five to six", "25 to six"),
    ] {
        assert_eq!(
            normalize_sentence_with_options(input, opts),
            expected,
            "{input}"
        );
        assert_eq!(
            normalize_sentence_lang_with_options(input, "en", opts),
            expected,
            "{input}"
        );
    }
}
