use super::*;

#[test]
fn tsql__commands__create_assembly__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ASSEMBLY MyAsm FROM 'C:\\MyAsm.dll' WITH PERMISSION_SET = SAFE",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAssembly "ASSEMBLY")
  (Whitespace " ")
  (Identifier "MyAsm")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'C:\\MyAsm.dll'"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "PERMISSION_SET")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "SAFE"))))"#
  );
}
