use super::*;

#[test]
fn tsql__create_table__table_constraints__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE emp (id INT, dept_id INT, PRIMARY KEY (id), FOREIGN KEY (dept_id) REFERENCES dept (id))",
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
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "dept_id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")"))
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "dept_id")))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "dept"))
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "id")))
      (RParen ")")))
  (RParen ")"))"#
  );
}
