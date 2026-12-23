use super::*;

#[test]
fn oracle__alter_table__drop_default__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ALTER COLUMN a DROP DEFAULT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (KeywordA "a")
    (AlterColumnDropDefault
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordDefault "DEFAULT"))))"#
  );
}
