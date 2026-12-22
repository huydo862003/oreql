use super::*;

#[test]
fn tsql__function_calls__schema_qualified__should_parse() {
  assert_expression!(
    TsqlDialect,
    "dbo.MyFunc(x)",
    "(CallExpression\n  (DotExpression\n    (Identifier \"dbo\")\n    (Dot \".\")\n    (Identifier \"MyFunc\"))\n  (LParen \"(\")\n  (Identifier \"x\")\n  (RParen \")\"))"
  );
}
