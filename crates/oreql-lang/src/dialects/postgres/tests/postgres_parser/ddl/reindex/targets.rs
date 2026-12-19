use super::*;

/// REINDEX INDEX with object type keyword
#[test]
fn postgres__reindex__index__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX INDEX idx_name",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "idx_name")))"#
  );
}

/// REINDEX TABLE with object type keyword
#[test]
fn postgres__reindex__table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX TABLE t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// REINDEX SCHEMA
#[test]
fn postgres__reindex__schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX SCHEMA myschema",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (TableReference
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

/// REINDEX DATABASE
#[test]
fn postgres__reindex__database__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX DATABASE mydb",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (TableReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}
