use super::*;

#[test]
fn tsql__alter_table__alter_column_add_drop_masked__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ALTER COLUMN email ADD MASKED WITH (FUNCTION = 'email()'); ALTER TABLE dbo.t ALTER COLUMN email DROP MASKED",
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
    (Identifier "email")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordMasked "MASKED")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordFunction "FUNCTION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'email()'")))
    (RParen ")")))"#
  );
}
