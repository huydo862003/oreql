use super::*;

#[test]
fn tsql__spatial_stdistance__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "geom.STDistance(@pt)",
    r#"(CallExpression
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
fn tsql__spatial_starea__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "geom.STArea()",
    r#"(CallExpression
  (DotExpression
    (Identifier "geom")
    (Dot ".")
    (Identifier "STArea"))
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__xml_spatial__spatial_methods__alt__should_parse() {
  assert_expression!(
    TsqlDialect,
    "geom.STLength()",
    r#"(CallExpression
  (DotExpression
    (Identifier "geom")
    (Dot ".")
    (Identifier "STLength"))
  (LParen "(")
  (RParen ")"))"#
  );
}
