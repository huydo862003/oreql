use super::*;

#[test]
fn tsql__commands__create_master_key__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE MASTER KEY ENCRYPTION BY PASSWORD = 'StrongPassword!'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaster "MASTER")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "ENCRYPTION")
  (Whitespace " ")
  (KeywordBy "BY")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "PASSWORD")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'StrongPassword!'"))))"#
  );
}
