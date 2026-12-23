use super::*;

#[test]
fn redshift__cast__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS VARCHAR)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_bigint__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS BIGINT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_varchar_param__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS VARCHAR(100))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_decimal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS DECIMAL(10, 2))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "DECIMAL")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_timestamp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS TIMESTAMP)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cast_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(col AS DATE)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__try_cast__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT TRY_CAST(col AS INT) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordTryCast "TRY_CAST")
        (LParen "(")
        (CastArgumentSpecialForm
          (Identifier "col")
          (Whitespace " ")
          (KeywordAs "AS")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__chained_cast__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col::INT::TEXT",
    r#"(TypeCastExpression
  (TypeCastExpression
    (Identifier "col")
    (DColon "::")
    (DataType
      (KeywordInt "INT")))
  (DColon "::")
  (DataType
    (KeywordText "TEXT")))"#
  );
}
