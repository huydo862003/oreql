use super::*;

/// Databricks CREATE TABLE SHALLOW CLONE src
#[test]
fn databricks__create_table__shallow_clone__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t SHALLOW CLONE src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordShallow "SHALLOW")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "src")))"#
  );
}

/// Databricks CREATE TABLE DEEP CLONE src
#[test]
fn databricks__create_table__deep_clone__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t DEEP CLONE src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordDeep "DEEP")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "src")))"#
  );
}
