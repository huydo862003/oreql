use super::*;

#[test]
fn oracle__create_table__fk_on_delete_cascade__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (dept_id NUMBER, FOREIGN KEY (dept_id) REFERENCES dept (id) ON DELETE CASCADE)",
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
    (Identifier "dept_id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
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
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__create_table__fk_on_delete_set_null__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (dept_id NUMBER REFERENCES dept (id) ON DELETE SET NULL)",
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
    (Identifier "dept_id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER"))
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
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__create_table__fk_omit_target_columns__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (dept_id NUMBER REFERENCES dept)",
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
    (Identifier "dept_id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "dept"))))
  (RParen ")"))"#
  );
}
