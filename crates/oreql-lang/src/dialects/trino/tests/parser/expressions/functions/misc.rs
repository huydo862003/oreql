use super::*;

/// Trino DOT_PRODUCT(arr1, arr2) vector dot product
#[test]
fn trino__dot_product__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "DOT_PRODUCT(arr1, arr2)",
    r#"(CallExpression
  (Identifier "DOT_PRODUCT")
  (LParen "(")
  (Identifier "arr1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "arr2")
  (RParen ")"))"#
  );
}

/// Trino EUCLIDEAN_DISTANCE(arr1, arr2) vector distance
#[test]
fn trino__euclidean_distance__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "EUCLIDEAN_DISTANCE(arr1, arr2)",
    r#"(CallExpression
  (Identifier "EUCLIDEAN_DISTANCE")
  (LParen "(")
  (Identifier "arr1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "arr2")
  (RParen ")"))"#
  );
}

/// Trino FORMAT_NUMBER(number) human-readable number format
#[test]
fn trino__format_number__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "FORMAT_NUMBER(1500000)",
    r#"(CallExpression
  (Identifier "FORMAT_NUMBER")
  (LParen "(")
  (NumberLiteral
    (Number "1500000"))
  (RParen ")"))"#
  );
}

/// Trino PARSE_DATA_SIZE(str) parse size string to bigint bytes
#[test]
fn trino__parse_data_size__basic__should_parse() {
  assert_expression!(
    TrinoDialect,
    "PARSE_DATA_SIZE('1GB')",
    r#"(CallExpression
  (Identifier "PARSE_DATA_SIZE")
  (LParen "(")
  (StringLiteral
    (String "'1GB'"))
  (RParen ")"))"#
  );
}

/// Trino MAP(ARRAY[k1,k2], ARRAY[v1,v2]) map constructor
#[test]
fn trino__map_constructor__should_parse() {
  assert_expression!(
    TrinoDialect,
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
/// Trino MAX(x, n) top-n array aggregate
#[test]
fn trino__fn__max_n__should_parse() {
  assert_expression!(
    TrinoDialect,
    "MAX(x, 3)",
    r#"(CallExpression
  (Identifier "MAX")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// Trino MIN(x, n) bottom-n array aggregate
#[test]
fn trino__fn__min_n__should_parse() {
  assert_expression!(
    TrinoDialect,
    "MIN(x, 3)",
    r#"(CallExpression
  (Identifier "MIN")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// Trino contains(arr, val): array membership check parsed as generic call
#[test]
fn trino__expr__contains__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT contains(arr, 1) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "contains")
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

/// Trino TYPEOF(col): returns type name of an expression as a generic call
#[test]
fn trino__expr__typeof__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT TYPEOF(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "TYPEOF")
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

/// Trino format('%s %s', first, last): string interpolation function
#[test]
fn trino__expr__format__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT format('%s %s', first, last) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "format")
        (LParen "(")
        (StringLiteral
          (String "'%s %s'"))
        (Comma ",")
        (Whitespace " ")
        (KeywordFirst "first")
        (Comma ",")
        (Whitespace " ")
        (KeywordLast "last")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
