use super::*;

/// Spark MAP_ZIP_WITH(map1, map2, (k, v1, v2) -> expr): zip two maps
#[test]
fn spark__map_zip_with__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "MAP_ZIP_WITH(m1, m2, (k, v1, v2) -> v1 + v2)",
    r#"(CallExpression
  (Identifier "MAP_ZIP_WITH")
  (LParen "(")
  (Identifier "m1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "m2")
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "k")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v2")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "v1")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "v2")))
  (RParen ")"))"#
  );
}

/// Spark TRANSFORM_KEYS(map, (k, v) -> new_k): transform map keys
#[test]
fn spark__transform_keys__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "TRANSFORM_KEYS(m, (k, v) -> k + 1)",
    r#"(CallExpression
  (Identifier "TRANSFORM_KEYS")
  (LParen "(")
  (Identifier "m")
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "k")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "k")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (RParen ")"))"#
  );
}

/// Spark TRANSFORM_VALUES(map, (k, v) -> new_v): transform map values
#[test]
fn spark__transform_values__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "TRANSFORM_VALUES(m, (k, v) -> v * 2)",
    r#"(CallExpression
  (Identifier "TRANSFORM_VALUES")
  (LParen "(")
  (Identifier "m")
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "k")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "v")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))))
  (RParen ")"))"#
  );
}

/// Spark COLLECT_UNION(expr): union aggregate
#[test]
fn spark__collect_union__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "COLLECT_UNION(col)",
    r#"(CallExpression
  (Identifier "COLLECT_UNION")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Spark MAX_BY(x, y): keyed max: returns x corresponding to max y
#[test]
fn spark__max_by__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "MAX_BY(name, score)",
    r#"(CallExpression
  (Identifier "MAX_BY")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (Whitespace " ")
  (Identifier "score")
  (RParen ")"))"#
  );
}

/// Spark MIN_BY(x, y): keyed min: returns x corresponding to min y
#[test]
fn spark__min_by__basic__should_parse() {
  assert_expression!(
    SparkDialect,
    "MIN_BY(name, score)",
    r#"(CallExpression
  (Identifier "MIN_BY")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (Whitespace " ")
  (Identifier "score")
  (RParen ")"))"#
  );
}
