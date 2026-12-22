use super::*;

use crate::types::OreqlDiagnosticKind;

/// Number literal
#[test]
fn base__literals__number_literal__should_parse() {
  assert_expression!(
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/// String literal
#[test]
fn base__literals__string_literal__should_parse() {
  assert_expression!(
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

/// Boolean and null literals
#[test]
fn base__literals__boolean_and_null_literals__should_parse() {
  assert_expression!(
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
  assert_expression!(
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

/// INTERVAL literal
#[test]
fn base__literals__interval_literal__should_parse() {
  assert_expression!(
    "INTERVAL '1' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

/// INTERVAL with quoted string containing unit
#[test]
fn base__literals__interval_string_day__should_parse() {
  assert_expression!(
    "INTERVAL '1 day'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 day'")))"#
  );
}

/// INTERVAL with quoted months string
#[test]
fn base__literals__interval_string_months__should_parse() {
  assert_expression!(
    "INTERVAL '3 months'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'3 months'")))"#
  );
}

/// DATE literal
#[test]
fn base__literals__date_literal__should_parse() {
  assert_expression!(
    "DATE '2024-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01'")))"#
  );
}

/// TIME literal (SQL standard F051-02)
#[test]
fn base__literals__time_literal__should_parse() {
  assert_expression!(
    "TIME '12:30:00'",
    r#"(TimeLiteral
  (KeywordTime "TIME")
  (StringLiteral
    (Whitespace " ")
    (String "'12:30:00'")))"#
  );
}

/// TIMESTAMP literal (SQL standard F051-04)
#[test]
fn base__literals__timestamp_literal__should_parse() {
  assert_expression!(
    "TIMESTAMP '2024-01-15 12:30:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-15 12:30:00'")))"#
  );
}

/// AT TIME ZONE postfix expression (SQL standard F051-08)
#[test]
fn base__literals__at_time_zone__should_parse() {
  assert_expression!(
    "ts AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "ts")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (TimeZoneSpecification
    (StringLiteral
      (Whitespace " ")
      (String "'UTC'"))))"#
  );
}

/// Hex literal in expression context - ISO SQL T661
#[test]
fn base__literals__hex_literal__should_parse() {
  assert_expression!(
    "0xFF",
    r#"(NumberLiteral
  (HexString "0xFF"))"#
  );
}

/// Binary literal in expression context - ISO SQL T661
#[test]
fn base__literals__binary_literal__should_parse() {
  assert_expression!(
    "0b1010",
    r#"(NumberLiteral
  (BitString "0b1010"))"#
  );
}

/// Underscore in numeric literal - ISO SQL T662
#[test]
fn base__literals__underscore_separator__should_parse() {
  assert_expression!(
    "1_000_000",
    r#"(NumberLiteral
  (Number "1_000_000"))"#
  );
}

/// DATE without string literal emits a diagnostic
#[test]
fn base__literals__date_missing_string__should_parse() {
  assert_expression!(
    "DATE 42",
    r#"(DateLiteral
  (KeywordDate "DATE"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken {
      expected: "string literal"
    }]
  );
}

struct PrefixedStringsDialect;

impl crate::base_dialect::DialectParser for PrefixedStringsDialect {
  fn tokenizer_config() -> &'static crate::base_dialect::DialectTokenizerConfig<Self> {
    static CONFIG: std::sync::LazyLock<
      crate::base_dialect::DialectTokenizerConfig<PrefixedStringsDialect>,
    > = std::sync::LazyLock::new(|| {
      crate::base_dialect::DialectTokenizerConfig::builder()
        .with_byte_string_delimiters(&[("b'", "'")])
        .with_national_string_delimiters(&[("N'", "'")])
        .with_raw_string_delimiters(&[("r'", "'")])
        .with_unicode_string_delimiters(&[("U&'", "'")])
        .build()
    });
    &CONFIG
  }

  fn parser_config() -> &'static crate::base_dialect::DialectParserConfig<Self> {
    static CONFIG: std::sync::LazyLock<
      crate::base_dialect::DialectParserConfig<PrefixedStringsDialect>,
    > = std::sync::LazyLock::new(crate::base_dialect::DialectParserConfig::default);
    &CONFIG
  }
}

#[test]
fn base__literals__prefixed_strings_in_parse_atom__should_parse() {
  assert_expression!(
    PrefixedStringsDialect,
    "b'bytes'",
    r#"(StringLiteral
  (ByteString "b'bytes'"))"#
  );
  assert_expression!(
    PrefixedStringsDialect,
    "N'nat'",
    r#"(StringLiteral
  (NationalString "N'nat'"))"#
  );
  assert_expression!(
    PrefixedStringsDialect,
    "r'raw'",
    r#"(StringLiteral
  (RawString "r'raw'"))"#
  );
  assert_expression!(
    PrefixedStringsDialect,
    "U&'uni'",
    r#"(StringLiteral
  (UnicodeString "U&'uni'"))"#
  );
}
