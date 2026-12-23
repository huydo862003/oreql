use super::*;

#[test]
fn tsql__create_table__filetable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.docs AS FILETABLE WITH (FILETABLE_DIRECTORY = 'docs')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "docs"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "FILETABLE")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "FILETABLE_DIRECTORY")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'docs'")))
      (RParen ")"))))"#
  );
}
