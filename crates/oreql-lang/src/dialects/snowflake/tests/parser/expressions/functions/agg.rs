use super::*;

/// Snowflake BOOLAND_AGG(expr) boolean AND aggregate
#[test]
fn snowflake__booland_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BOOLAND_AGG(col)",
    r#"(CallExpression
  (Identifier "BOOLAND_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake BOOLOR_AGG(expr) boolean OR aggregate
#[test]
fn snowflake__boolor_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BOOLOR_AGG(col)",
    r#"(CallExpression
  (Identifier "BOOLOR_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake BOOLXOR_AGG(expr) boolean XOR aggregate
#[test]
fn snowflake__boolxor_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BOOLXOR_AGG(col)",
    r#"(CallExpression
  (Identifier "BOOLXOR_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake BITAND_AGG(expr) bitwise AND aggregate
#[test]
fn snowflake__bitand_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BITAND_AGG(col)",
    r#"(CallExpression
  (Identifier "BITAND_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake BITOR_AGG(expr) bitwise OR aggregate
#[test]
fn snowflake__bitor_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BITOR_AGG(col)",
    r#"(CallExpression
  (Identifier "BITOR_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake BITXOR_AGG(expr) bitwise XOR aggregate
#[test]
fn snowflake__bitxor_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "BITXOR_AGG(col)",
    r#"(CallExpression
  (Identifier "BITXOR_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake KURTOSIS(expr) distribution aggregate
#[test]
fn snowflake__kurtosis__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "KURTOSIS(col)",
    r#"(CallExpression
  (Identifier "KURTOSIS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake SKEW(expr) distribution aggregate
#[test]
fn snowflake__skew__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "SKEW(col)",
    r#"(CallExpression
  (Identifier "SKEW")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake MAX_BY(value_col, sort_col) keyed max aggregate
#[test]
fn snowflake__max_by__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "MAX_BY(val, sort_key)",
    r#"(CallExpression
  (Identifier "MAX_BY")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (Whitespace " ")
  (Identifier "sort_key")
  (RParen ")"))"#
  );
}

/// Snowflake MIN_BY(value_col, sort_col) keyed min aggregate
#[test]
fn snowflake__min_by__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "MIN_BY(val, sort_key)",
    r#"(CallExpression
  (Identifier "MIN_BY")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (Whitespace " ")
  (Identifier "sort_key")
  (RParen ")"))"#
  );
}

/// Snowflake COUNT_IF(cond) conditional count
#[test]
fn snowflake__count_if__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "COUNT_IF(col > 0)",
    r#"(CallExpression
  (Identifier "COUNT_IF")
  (LParen "(")
  (BinaryExpression
    (Identifier "col")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}

/// Snowflake ANY_VALUE(expr) non-deterministic aggregate
#[test]
fn snowflake__any_value__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "ANY_VALUE(col)",
    r#"(CallExpression
  (Identifier "ANY_VALUE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake MODE(expr) most frequent value aggregate
#[test]
fn snowflake__mode__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "MODE(col)",
    r#"(CallExpression
  (Identifier "MODE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake GROUPING_ID(expr1, expr2) grouping set combination ID
#[test]
fn snowflake__grouping_id__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "GROUPING_ID(col1, col2)",
    r#"(CallExpression
  (Identifier "GROUPING_ID")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (RParen ")"))"#
  );
}

/// Snowflake VECTOR_AVG(col) vector aggregate
#[test]
fn snowflake__vector_avg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "VECTOR_AVG(col)",
    r#"(CallExpression
  (Identifier "VECTOR_AVG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake HLL_ACCUMULATE(expr) HyperLogLog sketch aggregate
#[test]
fn snowflake__hll_accumulate__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "HLL_ACCUMULATE(col)",
    r#"(CallExpression
  (Identifier "HLL_ACCUMULATE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake HLL_COMBINE(state) combine HLL sketches
#[test]
fn snowflake__hll_combine__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "HLL_COMBINE(sketch_col)",
    r#"(CallExpression
  (Identifier "HLL_COMBINE")
  (LParen "(")
  (Identifier "sketch_col")
  (RParen ")"))"#
  );
}

/// Snowflake STRTOK_SPLIT_TO_TABLE(str, delimiters) table function
#[test]
fn snowflake__strtok_split_to_table__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "STRTOK_SPLIT_TO_TABLE(col, ',')",
    r#"(CallExpression
  (Identifier "STRTOK_SPLIT_TO_TABLE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}

/// Snowflake HAVERSINE(lat1, lon1, lat2, lon2) geospatial distance
#[test]
fn snowflake__haversine__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "HAVERSINE(37.5, -122.0, 34.0, -118.0)",
    r#"(CallExpression
  (Identifier "HAVERSINE")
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
    (Number "34.0"))
  (Comma ",")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (Minus "-"))
    (NumberLiteral
      (Number "118.0")))
  (RParen ")"))"#
  );
}

/// Snowflake CONDITIONAL_TRUE_EVENT(cond) window function
#[test]
fn snowflake__conditional_true_event__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "CONDITIONAL_TRUE_EVENT(col > 0)",
    r#"(CallExpression
  (Identifier "CONDITIONAL_TRUE_EVENT")
  (LParen "(")
  (BinaryExpression
    (Identifier "col")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}

/// Snowflake APPROX_TOP_K(expr, k, counters) top-k approximate aggregate
#[test]
fn snowflake__approx_top_k__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "APPROX_TOP_K(col, 5, 50)",
    r#"(CallExpression
  (Identifier "APPROX_TOP_K")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "50"))
  (RParen ")"))"#
  );
}

/// Snowflake APPROX_TOP_K_ACCUMULATE(col, k) sketch accumulation
#[test]
fn snowflake__approx_top_k_accumulate__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "APPROX_TOP_K_ACCUMULATE(col, 5)",
    r#"(CallExpression
  (Identifier "APPROX_TOP_K_ACCUMULATE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

/// Snowflake RATIO_TO_REPORT(expr) window function
#[test]
fn snowflake__ratio_to_report__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "RATIO_TO_REPORT(col)",
    r#"(CallExpression
  (Identifier "RATIO_TO_REPORT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake CONDITIONAL_CHANGE_EVENT(expr) window function
#[test]
fn snowflake__conditional_change_event__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "CONDITIONAL_CHANGE_EVENT(col)",
    r#"(CallExpression
  (Identifier "CONDITIONAL_CHANGE_EVENT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake INTERPOLATE_FFILL(expr) forward-fill window function
#[test]
fn snowflake__interpolate_ffill__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "INTERPOLATE_FFILL(col)",
    r#"(CallExpression
  (Identifier "INTERPOLATE_FFILL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake OBJECT_AGG(key, val) object aggregation
#[test]
fn snowflake__object_agg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "OBJECT_AGG(key_col, val_col)",
    r#"(CallExpression
  (Identifier "OBJECT_AGG")
  (LParen "(")
  (Identifier "key_col")
  (Comma ",")
  (Whitespace " ")
  (Identifier "val_col")
  (RParen ")"))"#
  );
}
