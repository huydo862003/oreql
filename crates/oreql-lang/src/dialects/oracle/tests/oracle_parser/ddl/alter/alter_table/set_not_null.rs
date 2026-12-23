use super::*;

#[test]
fn oracle__alter_table__set_not_null__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ALTER COLUMN a SET NOT NULL",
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
    (AlterColumnSetNotNull
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
