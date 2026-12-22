use super::*;

/// DuckDB list_aggregate(lst, 'sum') agg over list
#[test]
fn duckdb__list_aggregate__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "list_aggregate(lst, 'sum')",
    r#"(CallExpression
  (Identifier "list_aggregate")
  (LParen "(")
  (Identifier "lst")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'sum'"))
  (RParen ")"))"#
  );
}

/// DuckDB unnest(lst) unnest expression
#[test]
fn duckdb__unnest__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "unnest(lst)",
    r#"(CallExpression
  (KeywordUnnest "unnest")
  (LParen "(")
  (Identifier "lst")
  (RParen ")"))"#
  );
}

/// DuckDB struct_extract(s, 'field') struct field extraction
#[test]
fn duckdb__struct_extract__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "struct_extract(s, 'field')",
    r#"(CallExpression
  (Identifier "struct_extract")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'field'"))
  (RParen ")"))"#
  );
}

/// DuckDB map_from_entries([(k,v)]) map constructor from entries
#[test]
fn duckdb__map_from_entries__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "map_from_entries([('k', 1)])",
    r#"(CallExpression
  (Identifier "map_from_entries")
  (LParen "(")
  (ArrayExpression
    (LBracket "[")
    (TupleExpression
      (LParen "(")
      (StringLiteral
        (String "'k'"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (RParen ")"))
    (RBracket "]"))
  (RParen ")"))"#
  );
}

/// DuckDB range(1, 10) range generation
#[test]
fn duckdb__range__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "range(1, 10)",
    r#"(CallExpression
  (KeywordRange "range")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

/// DuckDB generate_series(1, 10) series generation
#[test]
fn duckdb__generate_series__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "generate_series(1, 10)",
    r#"(CallExpression
  (Identifier "generate_series")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

/// DuckDB duckdb_tables() metadata table function
#[test]
fn duckdb__duckdb_tables__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "duckdb_tables()",
    r#"(CallExpression
  (Identifier "duckdb_tables")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// DuckDB list_transform(lst, x -> x + 1) lambda map
#[test]
fn duckdb__list_transform__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "list_transform(lst, x -> x + 1)",
    r#"(CallExpression
  (Identifier "list_transform")
  (LParen "(")
  (Identifier "lst")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (RParen ")"))"#
  );
}

/// DuckDB list_filter(lst, x -> x > 0) lambda filter
#[test]
fn duckdb__list_filter__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "list_filter(lst, x -> x > 0)",
    r#"(CallExpression
  (Identifier "list_filter")
  (LParen "(")
  (Identifier "lst")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}

/// DuckDB list_reduce(lst, (acc, x) -> acc + x) lambda reduce
#[test]
fn duckdb__list_reduce__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "list_reduce(lst, (acc, x) -> acc + x)",
    r#"(CallExpression
  (Identifier "list_reduce")
  (LParen "(")
  (Identifier "lst")
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "acc")
      (Comma ",")
      (Whitespace " ")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "acc")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "x")))
  (RParen ")"))"#
  );
}

/// DuckDB read_csv('file') file-reading table function
#[test]
fn duckdb__read_csv__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "read_csv('data.csv')",
    r#"(CallExpression
  (Identifier "read_csv")
  (LParen "(")
  (StringLiteral
    (String "'data.csv'"))
  (RParen ")"))"#
  );
}

/// DuckDB struct_pack(a := 1, b := 2) struct constructor
#[test]
fn duckdb__struct_pack__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "struct_pack(a := 1, b := 2)",
    r#"(CallExpression
  (Identifier "struct_pack")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (Comma ",")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "2")))
  (RParen ")"))"#
  );
}

/// DuckDB union_value(tag := expr) union constructor
#[test]
fn duckdb__union_value__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "union_value(bird := 'duck')",
    r#"(CallExpression
  (Identifier "union_value")
  (LParen "(")
  (BinaryExpression
    (Identifier "bird")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (StringLiteral
      (Whitespace " ")
      (String "'duck'")))
  (RParen ")"))"#
  );
}

/// DuckDB SWITCH(expr, v1, r1, default) switch expression
#[test]
fn duckdb__switch__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "SWITCH(x, 1, 'one', 'other')",
    r#"(CallExpression
  (Identifier "SWITCH")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'one'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'other'"))
  (RParen ")"))"#
  );
}

/// DuckDB scan('file') generic file scan
#[test]
fn duckdb__scan_function__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "scan('data.parquet')",
    r#"(CallExpression
  (Identifier "scan")
  (LParen "(")
  (StringLiteral
    (String "'data.parquet'"))
  (RParen ")"))"#
  );
}

/// DuckDB glob('path') glob pattern table function
#[test]
fn duckdb__glob_function__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "glob('data/*.csv')",
    r#"(CallExpression
  (KeywordGlob "glob")
  (LParen "(")
  (StringLiteral
    (String "'data/*.csv'"))
  (RParen ")"))"#
  );
}

/// DuckDB RANGE_SESSIONIZE session window on RANGE type
#[test]
fn duckdb__range_sessionize__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "RANGE_SESSIONIZE(arr, 'GAP')",
    r#"(CallExpression
  (Identifier "RANGE_SESSIONIZE")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'GAP'"))
  (RParen ")"))"#
  );
}
