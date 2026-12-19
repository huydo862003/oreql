use super::*;

#[test]
fn tsql__expressions__hierarchyid_getlevel__should_parse() {
  assert_expression!(
    TsqlDialect,
    "node.GetLevel()",
    r#"(CallExpression
  (DotExpression
    (Identifier "node")
    (Dot ".")
    (Identifier "GetLevel"))
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__hierarchyid_isdescendantof__should_parse() {
  assert_expression!(
    TsqlDialect,
    "node.IsDescendantOf(@root)",
    r#"(CallExpression
  (DotExpression
    (Identifier "node")
    (Dot ".")
    (Identifier "IsDescendantOf"))
  (LParen "(")
  (PositionalParameter
    (Parameter "@root"))
  (RParen ")"))"#
  );
}
