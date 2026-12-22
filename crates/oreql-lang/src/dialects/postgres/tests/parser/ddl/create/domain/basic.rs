use super::*;

#[test]
fn postgres__create_domain__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DOMAIN us_postal_code AS TEXT CHECK (VALUE ~ '\\d{5}(-\\d{4})?')",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "us_postal_code")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordText "TEXT"))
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
          (Tilde "~"))
        (StringLiteral
          (Whitespace " ")
          (String "'\\d{5}(-\\d{4})?'")))
      (RParen ")"))))"#
  );
}
