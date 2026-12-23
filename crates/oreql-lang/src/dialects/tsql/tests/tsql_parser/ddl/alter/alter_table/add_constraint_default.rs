use super::*;

#[test]
fn tsql__alter_table__add_default_for_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD CONSTRAINT df_c DEFAULT 0 FOR c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "df_c")
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (Identifier "c"))))"#
  );
}
