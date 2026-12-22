use super::*;

/// Databricks ALTER TABLE SET ROW FILTER
#[test]
fn databricks__alter_table__set_row_filter__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t SET ROW FILTER my_filter ON (col1, col2)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetRowFilterClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (Identifier "my_filter")
    (Whitespace " ")
    (KeywordOn "ON")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "col1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "col2")
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE DROP ROW FILTER
#[test]
fn databricks__alter_table__drop_row_filter__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t DROP ROW FILTER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterDropRowFilterClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordFilter "FILTER")))"#
  );
}
