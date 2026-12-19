use super::*;

#[test]
fn tsql__commands__alter_database_scoped_configuration__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER DATABASE SCOPED CONFIGURATION SET MAXDOP = 4",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordScoped "SCOPED")
  (Whitespace " ")
  (Identifier "CONFIGURATION")
  (Whitespace " ")
  (KeywordSet "SET")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "MAXDOP")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))))"#
  );
}
