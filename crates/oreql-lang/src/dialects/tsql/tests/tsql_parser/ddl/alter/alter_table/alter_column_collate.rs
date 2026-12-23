use super::*;

#[test]
fn tsql__alter_table__alter_column_collate__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ALTER COLUMN name NVARCHAR(100) COLLATE Latin1_General_CI_AS NOT NULL",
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
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Identifier "Latin1_General_CI_AS")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
