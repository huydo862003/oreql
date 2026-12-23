use super::*;

#[test]
fn tsql__alter_table__rebuild_data_compression__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t REBUILD WITH (DATA_COMPRESSION = PAGE)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "DATA_COMPRESSION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "PAGE"))
    (RParen ")")))"#
  );
}
