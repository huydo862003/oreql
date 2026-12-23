use super::*;

#[test]
fn tsql__alter_table__drop_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t DROP COLUMN c",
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
    (Identifier "c")))"#
  );
}
