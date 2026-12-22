use super::*;

#[test]
fn oracle__cast_with_format__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CAST(x AS VARCHAR2(20) FORMAT '999')",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "20"))
        (RParen ")")))
    (FormatClause
      (Whitespace " ")
      (KeywordFormat "FORMAT")
      (StringLiteral
        (Whitespace " ")
        (String "'999'"))))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__cast__format_date__should_parse() {
  assert_expression!(
    OracleDialect,
    "CAST(a AS DATE FORMAT 'YYYY-MM-DD')",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (KeywordA "a")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE"))
    (FormatClause
      (Whitespace " ")
      (KeywordFormat "FORMAT")
      (StringLiteral
        (Whitespace " ")
        (String "'YYYY-MM-DD'"))))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__cast__format_timestamp__should_parse() {
  assert_expression!(
    OracleDialect,
    "CAST(a AS TIMESTAMP FORMAT 'YYYY-MM-DD HH24:MI:SS')",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (KeywordA "a")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP"))
    (FormatClause
      (Whitespace " ")
      (KeywordFormat "FORMAT")
      (StringLiteral
        (Whitespace " ")
        (String "'YYYY-MM-DD HH24:MI:SS'"))))
  (RParen ")"))"#
  );
}
