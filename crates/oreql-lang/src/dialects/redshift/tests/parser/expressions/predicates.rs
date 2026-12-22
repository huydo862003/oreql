use super::*;

/// Redshift ILIKE case-insensitive pattern match
#[test]
fn redshift__expressions__predicates__ilike__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// Redshift SIMILAR TO pattern match (SQL standard regex)
#[test]
fn redshift__expressions__predicates__similar_to__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "name SIMILAR TO '%smith%'",
    r#"(SimilarToExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// Redshift AT TIME ZONE expression for timezone conversion
#[test]
fn redshift__expressions__at_time_zone__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "created_at AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "created_at")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTimeZone "TIME ZONE")
  (TimeZoneSpecification
    (StringLiteral
      (Whitespace " ")
      (String "'UTC'"))))"#
  );
}

/// `x ~ 'pattern'` regex match
#[test]
fn redshift__expr__regex_tilde__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

/// `x !~ 'pattern'` regex not match
#[test]
fn redshift__expr__regex_not_tilde__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "name !~ '^[0-9]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (ExclamationTilde "!~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[0-9]'")))"#
  );
}

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn redshift__expr__is_distinct_from__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// IS TRUE boolean predicate
#[test]
fn redshift__expr__is_true__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "cond IS TRUE",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}
