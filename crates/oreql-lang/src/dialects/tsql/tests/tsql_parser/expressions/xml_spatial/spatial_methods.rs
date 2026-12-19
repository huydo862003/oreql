use super::*;

#[test]
fn tsql__expressions__spatial_stdistance__should_parse() {
  assert_expression!(
    TsqlDialect,
    "geom.STDistance(@pt)",
    r#"(FunctionCall
  (DotExpression
    (Identifier "geom")
    (Dot ".")
    (Identifier "STDistance"))
  (LParen "(")
  (PositionalParameter
    (Parameter "@pt"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__spatial_starea__should_parse() {
  assert_expression!(
    TsqlDialect,
    "geom.STArea()",
    r#"(FunctionCall
  (DotExpression
    (Identifier "geom")
    (Dot ".")
    (Identifier "STArea"))
  (LParen "(")
  (RParen ")"))"#
  );
}
