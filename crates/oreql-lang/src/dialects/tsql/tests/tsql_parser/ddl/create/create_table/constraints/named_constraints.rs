use super::*;

#[test]
fn tsql__create_table__named_check_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE emp (sal INT, CONSTRAINT chk_sal CHECK (sal > 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "sal")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (CheckConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "chk_sal"))
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "sal")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")")))
  (RParen ")"))"#
  );
}
