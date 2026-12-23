use super::*;

/// CREATE DOMAIN
#[test]
fn postgres__create_type__domain__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DOMAIN positive_int AS INTEGER CHECK (VALUE > 0)",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (CheckConstraint
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (KeywordValue "VALUE")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")"))))"#
  );
}
