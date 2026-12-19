use super::*;

#[test]
fn tsql__create_table__check_not_for_replication__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (age INT, CONSTRAINT ck_age CHECK NOT FOR REPLICATION (age >= 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "age")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (CheckConstraint
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "ck_age")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordReplication "REPLICATION")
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
    (RParen ")"))
  (RParen ")"))"#
  );
}
