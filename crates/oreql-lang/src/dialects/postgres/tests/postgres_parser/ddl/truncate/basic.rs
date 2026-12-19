use super::*;

/// TRUNCATE table without TABLE keyword
#[test]
fn postgres__truncate__table_name__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TRUNCATE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// TRUNCATE TABLE with TABLE keyword
#[test]
fn postgres__truncate__with_table_keyword__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
