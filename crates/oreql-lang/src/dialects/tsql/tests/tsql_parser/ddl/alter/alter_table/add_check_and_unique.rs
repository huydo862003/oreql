use super::*;

#[test]
fn tsql__alter_table__add_check_and_unique_constraints__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ADD CONSTRAINT ck_age CHECK (age >= 0), CONSTRAINT uq_email UNIQUE (email)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "ck_age")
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
          (Gte ">="))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")")))
  (Comma ",")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "uq_email")
  (UniqueConstraint
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "email")))
    (RParen ")")))"#
  );
}
