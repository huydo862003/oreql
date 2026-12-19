use super::*;

/// CREATE DOMAIN
#[test]
fn postgres__create_type__domain__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DOMAIN positive_int AS INTEGER CHECK (VALUE > 0)",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordInt "INTEGER")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (LParen "(")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (RParen ")"))"#
  );
}
