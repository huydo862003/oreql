use super::*;

/// Trino COUNT(DISTINCT col): distinct aggregate
#[test]
fn trino__expr__functions__count_distinct__should_parse() {
  assert_expression!(
    TrinoDialect,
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

/// Trino SUM(DISTINCT amount): distinct sum
#[test]
fn trino__expr__functions__sum_distinct__should_parse() {
  assert_expression!(
    TrinoDialect,
    "SUM(DISTINCT amount)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "amount")
  (RParen ")"))"#
  );
}

/// Trino ARRAY_AGG with ORDER BY inside aggregate
#[test]
fn trino__expr__functions__array_agg_ordered__should_parse() {
  assert_expression!(
    TrinoDialect,
    "ARRAY_AGG(col ORDER BY col ASC)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "col")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordAsc "ASC"))))
  (RParen ")"))"#
  );
}

/// Trino reduce_agg(input, init, input_fn, combine_fn): reduce aggregate
#[test]
fn trino__reduce_agg__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "reduce_agg(col, 0, (a, b) -> a + b, (a, b) -> a + b)",
    r#"(CallExpression
  (Identifier "reduce_agg")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "b")))
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "b")))
  (RParen ")"))"#
  );
}

/// Trino MAP_AGG(key, value): aggregate to map
#[test]
fn trino__map_agg__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "MAP_AGG(k, v)",
    r#"(CallExpression
  (Identifier "MAP_AGG")
  (LParen "(")
  (Identifier "k")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v")
  (RParen ")"))"#
  );
}

/// Trino MULTIMAP_AGG(key, value): aggregate to multimap
#[test]
fn trino__multimap_agg__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "MULTIMAP_AGG(k, v)",
    r#"(CallExpression
  (Identifier "MULTIMAP_AGG")
  (LParen "(")
  (Identifier "k")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v")
  (RParen ")"))"#
  );
}

/// Trino GEOMETRIC_MEAN(x): geometric mean aggregate
#[test]
fn trino__geometric_mean__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "GEOMETRIC_MEAN(col)",
    r#"(CallExpression
  (Identifier "GEOMETRIC_MEAN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Trino EVERY(bool) / BOOL_AND / BOOL_OR: boolean aggregates
#[test]
fn trino__bool_aggregates__should_parse() {
  assert_expression!(
    TrinoDialect,
    "EVERY(col > 0)",
    r#"(CallExpression
  (Identifier "EVERY")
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

/// Trino CHECKSUM(x): checksum aggregate
#[test]
fn trino__checksum__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "CHECKSUM(col)",
    r#"(CallExpression
  (Identifier "CHECKSUM")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Trino COMBINATIONS(arr, n): n-combinations of array elements
#[test]
fn trino__combinations__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "COMBINATIONS(arr, 2)",
    r#"(CallExpression
  (Identifier "COMBINATIONS")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// Trino NGRAMS(arr, n): n-grams of array
#[test]
fn trino__ngrams__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "NGRAMS(arr, 3)",
    r#"(CallExpression
  (Identifier "NGRAMS")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
