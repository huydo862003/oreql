use super::*;

/// Spark MODE(col) aggregate
#[test]
fn spark__mode__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "MODE(col)",
    r#"(CallExpression
  (Identifier "MODE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark PERCENTILE(col, 0.5) aggregate
#[test]
fn spark__percentile__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "PERCENTILE(col, 0.5)",
    r#"(CallExpression
  (Identifier "PERCENTILE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.5"))
  (RParen ")"))"#
  );
}

/// Spark PERCENTILE_APPROX(col, 0.5, 100) aggregate
#[test]
fn spark__percentile_approx__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "PERCENTILE_APPROX(col, 0.5, 100)",
    r#"(CallExpression
  (Identifier "PERCENTILE_APPROX")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.5"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (RParen ")"))"#
  );
}

/// Spark MEDIAN(col) aggregate
#[test]
fn spark__median__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "MEDIAN(col)",
    r#"(CallExpression
  (Identifier "MEDIAN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark HISTOGRAM_NUMERIC(col, 5) aggregate
#[test]
fn spark__histogram_numeric__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "HISTOGRAM_NUMERIC(col, 5)",
    r#"(CallExpression
  (Identifier "HISTOGRAM_NUMERIC")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

/// Spark TRY_AVG(col) NULL-on-overflow aggregate
#[test]
fn spark__try_avg__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "TRY_AVG(col)",
    r#"(CallExpression
  (Identifier "TRY_AVG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark TRY_SUM(col) NULL-on-overflow aggregate
#[test]
fn spark__try_sum__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "TRY_SUM(col)",
    r#"(CallExpression
  (Identifier "TRY_SUM")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark COUNT_MIN_SKETCH(col, eps, confidence, seed) aggregate
#[test]
fn spark__count_min_sketch__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "COUNT_MIN_SKETCH(col, 0.01, 0.95, 42)",
    r#"(CallExpression
  (Identifier "COUNT_MIN_SKETCH")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.01"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.95"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "42"))
  (RParen ")"))"#
  );
}

/// Spark MAP(ARRAY[k1,k2], ARRAY[v1,v2]) map constructor
#[test]
fn spark__map_constructor__should_parse() {
  assert_expression!(
    SparkDialect,
    "MAP(ARRAY[1, 2], ARRAY[3, 4])",
    r#"(MapExpression
  (KeywordMap "MAP")
  (LParen "(")
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RBracket "]"))
  (Comma ",")
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "3"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (RBracket "]"))
  (RParen ")"))"#
  );
}

/// Spark PERCENTILE_CONT with WITHIN GROUP ordered set aggregate
#[test]
fn spark__percentile_cont__within_group__should_parse() {
  assert_expression!(
    SparkDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY col)",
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
      (Identifier "col")))
  (RParen ")"))"#
  );
}

/// Spark LISTAGG with WITHIN GROUP ordered set aggregate
#[test]
fn spark__listagg__within_group__should_parse() {
  assert_expression!(
    SparkDialect,
    "LISTAGG(col, ',') WITHIN GROUP (ORDER BY col)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "col")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "','"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (RParen ")"))"#
  );
}

/// Spark APPROX_TOP_K(expr, k, maxItemsTracked) top-k sketch aggregate
#[test]
fn spark__approx_top_k__should_parse() {
  assert_expression!(
    SparkDialect,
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

/// Spark PERCENTILE_APPROX(col, pct): approximate percentile aggregate
#[test]
fn spark__percentile_approx__should_parse() {
  assert_expression!(
    SparkDialect,
    "PERCENTILE_APPROX(col, 0.5)",
    r#"(CallExpression
  (Identifier "PERCENTILE_APPROX")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.5"))
  (RParen ")"))"#
  );
}

/// Spark COLLECT_LIST(col): aggregate all values into a list (with duplicates)
#[test]
fn spark__collect_list__should_parse() {
  assert_expression!(
    SparkDialect,
    "COLLECT_LIST(col)",
    r#"(CallExpression
  (Identifier "COLLECT_LIST")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark COLLECT_SET(col): aggregate distinct values into a set
#[test]
fn spark__collect_set__should_parse() {
  assert_expression!(
    SparkDialect,
    "COLLECT_SET(col)",
    r#"(CallExpression
  (Identifier "COLLECT_SET")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark FIRST(col, ignoreNulls): first value in a group, optionally ignoring nulls
#[test]
fn spark__first_ignore_nulls__should_parse() {
  assert_expression!(
    SparkDialect,
    "FIRST(col, true)",
    r#"(CallExpression
  (KeywordFirst "FIRST")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "true"))
  (RParen ")"))"#
  );
}
