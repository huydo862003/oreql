use super::*;

/// ClickHouse dictGet('dict', 'attr', key): dictionary lookup
#[test]
fn clickhouse__dict_get__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "dictGet('my_dict', 'name', id)",
    r#"(CallExpression
  (Identifier "dictGet")
  (LParen "(")
  (StringLiteral
    (String "'my_dict'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "id")
  (RParen ")"))"#
  );
}

/// ClickHouse dictGetOrDefault with fallback value
#[test]
fn clickhouse__dict_get_or_default__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "dictGetOrDefault('my_dict', 'name', id, 'unknown')",
    r#"(CallExpression
  (Identifier "dictGetOrDefault")
  (LParen "(")
  (StringLiteral
    (String "'my_dict'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "id")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'unknown'"))
  (RParen ")"))"#
  );
}

/// ClickHouse multiIf(cond1, val1, cond2, val2, default): chained conditional
#[test]
fn clickhouse__multi_if__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "multiIf(x > 10, 'big', x > 5, 'med', 'small')",
    r#"(CallExpression
  (Identifier "multiIf")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'big'"))
  (Comma ",")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'med'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'small'"))
  (RParen ")"))"#
  );
}

/// ClickHouse bar(val, min, max, width): console bar chart
#[test]
fn clickhouse__bar__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "bar(val, 0, 100, 40)",
    r#"(CallExpression
  (Identifier "bar")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "40"))
  (RParen ")"))"#
  );
}

/// ClickHouse formatReadableSize(bytes) human-readable formatter
#[test]
fn clickhouse__format_readable_size__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "formatReadableSize(1024)",
    r#"(CallExpression
  (Identifier "formatReadableSize")
  (LParen "(")
  (NumberLiteral
    (Number "1024"))
  (RParen ")"))"#
  );
}

/// ClickHouse runningAccumulate(agg_state): running aggregate over sorted data
#[test]
fn clickhouse__running_accumulate__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "runningAccumulate(state)",
    r#"(CallExpression
  (Identifier "runningAccumulate")
  (LParen "(")
  (Identifier "state")
  (RParen ")"))"#
  );
}

/// ClickHouse finalizeAggregation(state): finalize aggregate state
#[test]
fn clickhouse__finalize_aggregation__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "finalizeAggregation(state)",
    r#"(CallExpression
  (Identifier "finalizeAggregation")
  (LParen "(")
  (Identifier "state")
  (RParen ")"))"#
  );
}

/// ClickHouse initializeAggregation('func', col): initialize aggregate state
#[test]
fn clickhouse__initialize_aggregation__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "initializeAggregation('sum', col)",
    r#"(CallExpression
  (Identifier "initializeAggregation")
  (LParen "(")
  (StringLiteral
    (String "'sum'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// ClickHouse countIf(cond): conditional aggregate count
#[test]
fn clickhouse__count_if__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "countIf(x > 0)",
    r#"(CallExpression
  (Identifier "countIf")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}

/// ClickHouse groupBitmap(col): bitmap aggregate
#[test]
fn clickhouse__group_bitmap__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "groupBitmap(col)",
    r#"(CallExpression
  (Identifier "groupBitmap")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// ClickHouse `has(arr, 1)`: array membership test
#[test]
fn clickhouse__expr__has_array_membership__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT has(arr, 1) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "has")
        (LParen "(")
        (Identifier "arr")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `dictGet('dict', 'attr', key)`: dictionary attribute lookup
/// Note: `key` is parsed as KeywordKey token (not Identifier) since KEY is a reserved word
#[test]
fn clickhouse__expr__dict_get__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT dictGet('dict', 'attr', key) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "dictGet")
        (LParen "(")
        (StringLiteral
          (String "'dict'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'attr'"))
        (Comma ",")
        (Whitespace " ")
        (KeywordKey "key")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `transform(x, [from], [to], default)` value mapping: parsed as CallExpression
#[test]
fn clickhouse__expr__transform_value_mapping__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT transform(x, [1, 2, 3], ['a', 'b', 'c'], 'unknown') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "transform")
        (LParen "(")
        (Identifier "x")
        (Comma ",")
        (ArrayExpression
          (Whitespace " ")
          (LBracket "[")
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
          (RBracket "]"))
        (Comma ",")
        (ArrayExpression
          (Whitespace " ")
          (LBracket "[")
          (StringLiteral
            (String "'a'"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'b'"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'c'"))
          (RBracket "]"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'unknown'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse lagInFrame / leadInFrame frame-aware window functions
#[test]
fn clickhouse__expr__lag_in_frame__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "lagInFrame(x, 1, 0)",
    r#"(CallExpression
  (Identifier "lagInFrame")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// ClickHouse nonNegativeDerivative window function: parsed as CallExpression
#[test]
fn clickhouse__expr__non_negative_derivative__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "nonNegativeDerivative(metric, ts)",
    r#"(CallExpression
  (Identifier "nonNegativeDerivative")
  (LParen "(")
  (Identifier "metric")
  (Comma ",")
  (Whitespace " ")
  (Identifier "ts")
  (RParen ")"))"#
  );
}

/// ClickHouse Date + Time produces DateTime (BinaryExpression with + operator)
#[test]
fn clickhouse__expr__date_plus_time__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "toDate('2024-01-01') + toTime('12:00:00')",
    r#"(BinaryExpression
  (CallExpression
    (Identifier "toDate")
    (LParen "(")
    (StringLiteral
      (String "'2024-01-01'"))
    (RParen ")"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (CallExpression
    (Whitespace " ")
    (Identifier "toTime")
    (LParen "(")
    (StringLiteral
      (String "'12:00:00'"))
    (RParen ")")))"#
  );
}
