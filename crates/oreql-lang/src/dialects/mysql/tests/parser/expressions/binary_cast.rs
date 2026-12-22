use super::*;

/// MySQL `BINARY expr` prefix cast to binary string collation
#[test]
fn mysql__expr__binary_prefix__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BINARY col",
    r#"(UnaryExpression
  (Operator
    (KeywordBinary "BINARY"))
  (Whitespace " ")
  (Identifier "col"))"#
  );
}

/// MySQL `BINARY 'string'` prefix cast on a string literal
#[test]
fn mysql__expr__binary_prefix_string__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BINARY 'hello'",
    r#"(UnaryExpression
  (Operator
    (KeywordBinary "BINARY"))
  (StringLiteral
    (Whitespace " ")
    (String "'hello'")))"#
  );
}
