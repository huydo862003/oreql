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

#[test]
fn base__alter_domain__add_constraint_check_other__should_parse() {
  assert_tree!(
    "ALTER DOMAIN age ADD CONSTRAINT valid_age CHECK (VALUE BETWEEN 0 AND 150)",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "age")
  (AlterDomainAddConstraintClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "valid_age")
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BetweenExpression
          (KeywordValue "VALUE")
          (Whitespace " ")
          (KeywordBetween "BETWEEN")
          (NumberLiteral
            (Whitespace " ")
            (Number "0"))
          (Whitespace " ")
          (KeywordAnd "AND")
          (NumberLiteral
            (Whitespace " ")
            (Number "150")))
        (RParen ")")))))"#
  );
}

#[test]
fn base__alter_domain__add_constraint_not_null__should_parse() {
  assert_tree!(
    "ALTER DOMAIN email_type ADD CONSTRAINT non_empty CHECK (VALUE <> '')",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "email_type")
  (AlterDomainAddConstraintClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "non_empty")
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
            (LtGt "<>"))
          (StringLiteral
            (Whitespace " ")
            (String "''")))
        (RParen ")")))))"#
  );
}
