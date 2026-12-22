use super::*;

#[test]
fn base__alter_table__with_add_constraint_check__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT chk CHECK (age > 0)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk")
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "age")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}

#[test]
fn base__alter_table__add_check_named__should_parse() {
  assert_tree!(
    "ALTER TABLE employees ADD CONSTRAINT chk_age CHECK (age BETWEEN 18 AND 65)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "employees")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk_age")
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BetweenExpression
          (Identifier "age")
          (Whitespace " ")
          (KeywordBetween "BETWEEN")
          (NumberLiteral
            (Whitespace " ")
            (Number "18"))
          (Whitespace " ")
          (KeywordAnd "AND")
          (NumberLiteral
            (Whitespace " ")
            (Number "65")))
        (RParen ")")))))"#
  );
}
