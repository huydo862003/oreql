use super::*;

/// ALTER DOMAIN: add named constraint with CHECK (ISO SQL)
#[test]
fn base__alter_domain__add_constraint__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating ADD CONSTRAINT valid_rating CHECK (VALUE >= 0)",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating")
  (AlterDomainAddConstraintClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "valid_rating")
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
            (Gte ">="))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}
