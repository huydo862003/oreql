use super::*;

/// Posix regex match operator ~ (case sensitive)
#[test]
fn redshift__posix_regex_match__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col ~ 'pattern'",
    r#"(BinaryExpression
  (Identifier "col")
  (Operator
    (Whitespace " ")
    (Tilde "~"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// Posix regex no-match operator !~
#[test]
fn redshift__posix_regex_no_match__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col !~ 'pattern'",
    r#"(BinaryExpression
  (Identifier "col")
  (Operator
    (Whitespace " ")
    (ExclamationTilde "!~"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// Posix regex case-insensitive match operator ~*
#[test]
fn redshift__posix_regex_case_insensitive__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col ~* 'pattern'",
    r#"(BinaryExpression
  (Identifier "col")
  (Operator
    (Whitespace " ")
    (TildeStar "~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// Posix regex case-insensitive no-match operator !~*
#[test]
fn redshift__posix_regex_case_insensitive_no_match__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col !~* 'pattern'",
    r#"(BinaryExpression
  (Identifier "col")
  (Operator
    (Whitespace " ")
    (ExclamationTildeStar "!~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}
