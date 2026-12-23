use super::*;

#[test]
fn tsql__alter_table__alter_column_add_drop_sparse__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ALTER COLUMN extra ADD SPARSE; ALTER TABLE dbo.t ALTER COLUMN extra DROP SPARSE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "extra")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordSparse "SPARSE")))"#
  );
}
