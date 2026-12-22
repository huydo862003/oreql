use super::*;

/// COUNT(*) aggregate function
#[test]
fn postgres__function_calls__count_star__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COUNT(*)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

/// SUM aggregate function
#[test]
fn postgres__function_calls__sum__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SUM(a)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (Identifier "a")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__expression__row_constructor__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ROW(1, 'a')",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__expression__string_agg_ordered__should_parse() {
  assert_expression!(
    PostgresDialect,
    "STRING_AGG(name, ', ' ORDER BY name)",
    r#"(CallExpression
  (Identifier "STRING_AGG")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__count_distinct__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json_agg__with_order__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_AGG(x ORDER BY id)",
    r#"(CallExpression
  (Identifier "JSON_AGG")
  (LParen "(")
  (Identifier "x")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__array_agg__with_order__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY_AGG(x ORDER BY id)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "x")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json_object_agg__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_OBJECT_AGG(key, value)",
    r#"(CallExpression
  (Identifier "JSON_OBJECT_AGG")
  (LParen "(")
  (KeywordKey "key")
  (Comma ",")
  (Whitespace " ")
  (KeywordValue "value")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__array_agg__distinct__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY_AGG(DISTINCT x)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__stddev__should_parse() {
  assert_expression!(
    PostgresDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__variance__should_parse() {
  assert_expression!(
    PostgresDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__percentile_cont__should_parse() {
  assert_expression!(
    PostgresDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_CONT")
    (LParen "(")
    (NumberLiteral
      (Number "0.5"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "salary")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__ifnull__should_parse() {
  assert_expression!(
    PostgresDialect,
    "IFNULL(col, 0)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__gen_random_uuid__should_parse() {
  assert_expression!(
    PostgresDialect,
    "GEN_RANDOM_UUID()",
    r#"(CallExpression
  (Identifier "GEN_RANDOM_UUID")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__md5__should_parse() {
  assert_expression!(
    PostgresDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__substring_from_for__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SUBSTRING(str FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "str")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__overlay__should_parse() {
  assert_expression!(
    PostgresDialect,
    "OVERLAY(str PLACING 'x' FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (Identifier "str")
    (Whitespace " ")
    (KeywordPlacing "PLACING")
    (StringLiteral
      (Whitespace " ")
      (String "'x'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "3")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json_build_object__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_BUILD_OBJECT('key', 1, 'name', 'Alice')",
    r#"(CallExpression
  (Identifier "JSON_BUILD_OBJECT")
  (LParen "(")
  (StringLiteral
    (String "'key'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Alice'"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json_build_array__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_BUILD_ARRAY(1, 2, 3)",
    r#"(CallExpression
  (Identifier "JSON_BUILD_ARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__jsonb_agg__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSONB_AGG(x)",
    r#"(CallExpression
  (Identifier "JSONB_AGG")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__jsonb_object_agg__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSONB_OBJECT_AGG(key, value)",
    r#"(CallExpression
  (Identifier "JSONB_OBJECT_AGG")
  (LParen "(")
  (KeywordKey "key")
  (Comma ",")
  (Whitespace " ")
  (KeywordValue "value")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__cast_as_bigint__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(x AS BIGINT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__cast_as_date__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(x AS DATE)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__cast_as_boolean__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(x AS BOOLEAN)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}
