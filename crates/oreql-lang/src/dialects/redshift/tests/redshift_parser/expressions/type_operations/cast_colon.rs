use super::*;

#[test]
fn redshift__cast_colon__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::VARCHAR",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordVarchar "VARCHAR")))"#
  );
}

#[test]
fn redshift__cast_colon_varchar_param__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::VARCHAR(100)",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "100"))
      (RParen ")"))))"#
  );
}

#[test]
fn redshift__cast_colon_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::DATE",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordDate "DATE")))"#
  );
}

#[test]
fn redshift__cast_colon_integer__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::INTEGER",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}

#[test]
fn redshift__cast_colon_boolean__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::BOOLEAN",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordBoolean "BOOLEAN")))"#
  );
}

#[test]
fn redshift__cast_colon_text__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::TEXT",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordText "TEXT")))"#
  );
}

#[test]
fn redshift__cast_colon_super__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::SUPER",
    r#"(TypeCastExpression
  (Identifier "col")
  (DColon "::")
  (DataType
    (KeywordSuper "SUPER")))"#
  );
}
