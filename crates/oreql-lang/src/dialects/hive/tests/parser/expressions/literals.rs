use super::*;

/// Hive typed literal suffix Y (TINYINT): parser gap: suffix is consumed as an alias/identifier
/// after the number: actual parse loses the suffix and produces a bare NumberLiteral
#[test]
fn hive__typed_literal__tinyint_suffix__should_parse() {
  assert_expression!(
    HiveDialect,
    "100Y",
    r#"(NumberLiteral
  (Number "100"))"#
  );
}

/// Hive typed literal suffix S (SMALLINT): parser gap: suffix consumed as alias
#[test]
fn hive__typed_literal__smallint_suffix__should_parse() {
  assert_expression!(
    HiveDialect,
    "100S",
    r#"(NumberLiteral
  (Number "100"))"#
  );
}

/// Hive typed literal suffix L (BIGINT): parser gap: suffix consumed as alias
#[test]
fn hive__typed_literal__bigint_suffix__should_parse() {
  assert_expression!(
    HiveDialect,
    "100L",
    r#"(NumberLiteral
  (Number "100"))"#
  );
}

/// Hive typed literal suffix BD (DECIMAL): parser gap: suffix consumed as alias
#[test]
fn hive__typed_literal__decimal_suffix__should_parse() {
  assert_expression!(
    HiveDialect,
    "1.5BD",
    r#"(NumberLiteral
  (Number "1.5"))"#
  );
}

/// Hive typed literal lowercase suffix y (TINYINT): parser gap: suffix consumed as alias
#[test]
fn hive__typed_literal__lowercase_suffix__should_parse() {
  assert_expression!(
    HiveDialect,
    "42y",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/// Hive typed literal with negation and L suffix: parser gap: suffix consumed as alias
#[test]
fn hive__typed_literal__bigint_suffix__negative__should_parse() {
  assert_expression!(
    HiveDialect,
    "-100L",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (NumberLiteral
    (Number "100")))"#
  );
}

#[test]
fn hive__interval__year_to_month__should_parse() {
  assert_expression!(
    HiveDialect,
    "INTERVAL '1-2' YEAR TO MONTH",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1-2'"))
  (Whitespace " ")
  (Identifier "YEAR")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "MONTH"))"#
  );
}

#[test]
fn hive__interval__day_to_second__should_parse() {
  assert_expression!(
    HiveDialect,
    "INTERVAL '1 2:03:04' DAY TO SECOND",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 2:03:04'"))
  (Whitespace " ")
  (Identifier "DAY")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "SECOND"))"#
  );
}
