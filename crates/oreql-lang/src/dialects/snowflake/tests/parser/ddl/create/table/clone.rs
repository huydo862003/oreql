use super::*;

/// Snowflake `CREATE TABLE ... CLONE source_table` to clone a table
#[test]
fn snowflake__create_table__clone__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t2 CLONE t1",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (TableCopyClause
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "t1")))"#
  );
}
