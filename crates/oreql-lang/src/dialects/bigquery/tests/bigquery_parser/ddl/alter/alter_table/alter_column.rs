use super::*;

#[test]
fn bigquery__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 0",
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
    (Identifier "c")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}
