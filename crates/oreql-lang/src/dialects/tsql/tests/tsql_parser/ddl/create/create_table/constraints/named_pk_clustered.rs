use super::*;

#[test]
fn tsql__create_table__named_pk_clustered__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, CONSTRAINT pk_t PRIMARY KEY CLUSTERED (id))",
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
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "pk_t")
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (KeywordClustered "CLUSTERED")
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (RParen ")"))
  (RParen ")"))"#
  );
}
