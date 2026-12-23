use super::*;

#[test]
fn redshift__true_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

#[test]
fn redshift__false_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}

#[test]
fn redshift__null_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

#[test]
fn redshift__decimal_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "3.14",
    r#"(NumberLiteral
  (Number "3.14"))"#
  );
}

#[test]
fn redshift__negative_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "-42",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (NumberLiteral
    (Number "42")))"#
  );
}

#[test]
fn redshift__scientific_notation__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "1.5e10",
    r#"(NumberLiteral
  (Number "1.5e10"))"#
  );
}

#[test]
fn redshift__date_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATE '2023-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2023-01-01'")))"#
  );
}

#[test]
fn redshift__timestamp_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TIMESTAMP '2023-01-01 00:00:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2023-01-01 00:00:00'")))"#
  );
}

#[test]
fn redshift__dollar_quoted_string__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "$$hello world$$",
    r#"(StringLiteral
  (HeredocString "$$hello world$$"))"#
  );
}

#[test]
fn redshift__escape_string__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "E'hello\\nworld'",
    r#"(Identifier "E")"#
  );
}
