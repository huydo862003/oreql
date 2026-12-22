use super::*;

/// Redshift HLL_CREATE_SKETCH(expr): HyperLogLog sketch aggregate
#[test]
fn redshift__hll_create_sketch__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL_CREATE_SKETCH(col)",
    r#"(CallExpression
  (Identifier "HLL_CREATE_SKETCH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Redshift HLL_CARDINALITY(sketch): estimate cardinality from HLL sketch
#[test]
fn redshift__hll_cardinality__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL_CARDINALITY(sketch)",
    r#"(CallExpression
  (Identifier "HLL_CARDINALITY")
  (LParen "(")
  (Identifier "sketch")
  (RParen ")"))"#
  );
}

/// Redshift IS_ARRAY(val): SUPER type predicate
#[test]
fn redshift__is_array__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_ARRAY(val)",
    r#"(CallExpression
  (Identifier "IS_ARRAY")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Redshift IS_VALID_JSON(str): legacy VARCHAR JSON validation
#[test]
fn redshift__is_valid_json__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_VALID_JSON(str)",
    r#"(CallExpression
  (Identifier "IS_VALID_JSON")
  (LParen "(")
  (Identifier "str")
  (RParen ")"))"#
  );
}

/// Redshift FARMFINGERPRINT64(val): hash function
#[test]
fn redshift__farmfingerprint64__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FARMFINGERPRINT64(col)",
    r#"(CallExpression
  (Identifier "FARMFINGERPRINT64")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Redshift OCTETINDEX(str, str2): string position function
#[test]
fn redshift__octetindex__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "OCTETINDEX('hello', col)",
    r#"(CallExpression
  (Identifier "OCTETINDEX")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Redshift H3_FromLongLat(lng, lat, res): H3 geospatial function
#[test]
fn redshift__h3_from_long_lat__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "H3_FromLongLat(37.5, -122.0, 5)",
    r#"(CallExpression
  (Identifier "H3_FromLongLat")
  (LParen "(")
  (NumberLiteral
    (Number "37.5"))
  (Comma ",")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (Minus "-"))
    (NumberLiteral
      (Number "122.0")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

/// Redshift SUPER_TYPE function
#[test]
fn redshift__expr__super_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT SUPER_TYPE(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SUPER_TYPE")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
