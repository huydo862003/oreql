use super::*;

#[test]
fn duckdb__alter_table__drop_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t DROP COLUMN age",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "age")))"#
  );
}
