use super::*;

#[test]
fn tsql__hierarchyid_getlevel__basic__should_parse() {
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
fn tsql__hierarchyid_isdescendantof__basic__should_parse() {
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

#[test]
fn tsql__expressions__xml_spatial__hierarchyid_methods__alt__should_parse() {
  assert_expression!(
    TsqlDialect,
    "node.GetRoot()",
    r#"(CallExpression
  (DotExpression
    (Identifier "node")
    (Dot ".")
    (Identifier "GetRoot"))
  (LParen "(")
  (RParen ")"))"#
  );
}
