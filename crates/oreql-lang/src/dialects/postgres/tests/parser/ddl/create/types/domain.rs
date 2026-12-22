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

#[test]
fn postgres__create_type__domain_not_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DOMAIN non_null AS TEXT NOT NULL",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "non_null")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordText "TEXT"))
  (NotNullConstraint
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
