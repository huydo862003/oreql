use super::*;

/// REINDEX rebuilds all indexes
#[test]
#[ignore]
fn reindex() {
  assert_tree!(
    SqliteDialect,
    "REINDEX",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX"))"#
  );
}

/* reindex table */

/// REINDEX with table name rebuilds indexes for that table
#[test]
#[ignore]
fn reindex_table() {
  assert_tree!(
    SqliteDialect,
    "REINDEX t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/* reindex schema qualified */

/// REINDEX with schema qualified name rebuilds indexes for that object
#[test]
#[ignore]
fn reindex_schema_qualified() {
  assert_tree!(
    SqliteDialect,
    "REINDEX main.t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (DotExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "main"))
    (Dot ".")
    (Identifier "t")))"#
  );
}
