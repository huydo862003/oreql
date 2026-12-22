use super::*;

/// MySQL GROUP_CONCAT(col ORDER BY col SEPARATOR ',') with ORDER BY and SEPARATOR
#[test]
fn mysql__fn__group_concat_order_by_separator__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GROUP_CONCAT(col ORDER BY col SEPARATOR ',')",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (SeparatorClause
    (Whitespace " ")
    (KeywordSeparator "SEPARATOR")
    (StringLiteral
      (Whitespace " ")
      (String "','")))
  (RParen ")"))"#
  );
}

/// MySQL GROUP_CONCAT(DISTINCT col) basic aggregate
#[test]
fn mysql__fn__group_concat_distinct__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GROUP_CONCAT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}
/// MySQL DATE_FORMAT(dt, format): format a date value as a string
#[test]
fn mysql__expr__date_format__should_parse() {
  assert_expression!(
    MysqlDialect,
    "DATE_FORMAT(dt, '%Y-%m-%d')",
    r#"(CallExpression
  (Identifier "DATE_FORMAT")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m-%d'"))
  (RParen ")"))"#
  );
}

/// MySQL BIT_OR(col): bitwise OR aggregate function
#[test]
fn mysql__expr__bit_or__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BIT_OR(col)",
    r#"(CallExpression
  (Identifier "BIT_OR")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
