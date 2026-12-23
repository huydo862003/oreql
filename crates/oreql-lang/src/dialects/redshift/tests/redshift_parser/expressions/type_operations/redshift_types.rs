use super::*;

#[test]
fn redshift__cast_super__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS SUPER)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordSuper "SUPER")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_hllsketch__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS HLLSKETCH)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordHllsketch "HLLSKETCH")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_geometry__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS GEOMETRY)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordGeometry "GEOMETRY")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_geography__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS GEOGRAPHY)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordGeography "GEOGRAPHY")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_varbyte__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS VARBYTE(16))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarbyte "VARBYTE")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "16"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
