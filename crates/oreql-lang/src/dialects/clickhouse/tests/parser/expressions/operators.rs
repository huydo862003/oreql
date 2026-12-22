use super::*;

/// ClickHouse AT TIME ZONE time zone conversion
#[test]
fn clickhouse__expr__at_time_zone__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "toDateTime('2023-01-01') AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (CallExpression
    (Identifier "toDateTime")
    (LParen "(")
    (StringLiteral
      (String "'2023-01-01'"))
    (RParen ")"))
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

/// ClickHouse NULL-safe equality operator <=>
#[test]
fn clickhouse__expr__null_safe_eq__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "a <=> b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// ClickHouse PostgreSQL-style regex operators: ~ ~* !~ !~*
#[test]
fn clickhouse__expr__regex_operators__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "name ~ '^[A-Z]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (Tilde "~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[A-Z]'")))"#
  );
}
