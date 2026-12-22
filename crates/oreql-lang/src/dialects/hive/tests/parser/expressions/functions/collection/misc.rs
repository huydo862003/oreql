use super::*;

/// SIZE: returns size of array or map
#[test]
fn hive__expr__size__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT SIZE(arr) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SIZE")
        (LParen "(")
        (Identifier "arr")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// MAP_KEYS: returns keys of a map
#[test]
fn hive__expr__map_keys__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT MAP_KEYS(m) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "MAP_KEYS")
        (LParen "(")
        (Identifier "m")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// MAP_VALUES: returns values of a map
#[test]
fn hive__expr__map_values__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT MAP_VALUES(m) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "MAP_VALUES")
        (LParen "(")
        (Identifier "m")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// NAMED_STRUCT: creates a struct with named fields
#[test]
fn hive__expr__named_struct__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT NAMED_STRUCT('id', 1, 'name', 'Alice')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "NAMED_STRUCT")
        (LParen "(")
        (StringLiteral
          (String "'id'"))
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
        (RParen ")")))))"#
  );
}

/// SPLIT: splits a string into an array by delimiter
#[test]
fn hive__expr__split__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT SPLIT(col, ',') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SPLIT")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "','"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
