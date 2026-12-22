use super::*;

/// BigQuery CREATE TABLE t CLONE source_t: clone a table
#[test]
fn bigquery__create_table__clone__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t CLONE source_t",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "source_t")))"#
  );
}

/// BigQuery CREATE TABLE t COPY source_t: copy a table
#[test]
fn bigquery__create_table__copy__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t COPY source_t",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordCopy "COPY")
    (Whitespace " ")
    (Identifier "source_t")))"#
  );
}

/// BigQuery CREATE TABLE t LIKE source_table: copy schema (TableCopyClause)
#[test]
fn bigquery__create_table__like__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t LIKE source_table",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "source_table")))"#
  );
}
