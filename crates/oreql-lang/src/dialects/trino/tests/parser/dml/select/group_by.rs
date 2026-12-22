use super::*;

/// Trino OFFSET n ROW (singular ROW keyword)
#[test]
fn trino__select__offset_row__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT a FROM t OFFSET 5 ROW",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordRow "ROW")))"#
  );
}

/// Trino GROUP BY ROLLUP: generates subtotals and grand total for grouped dimensions
#[test]
fn trino__select__group_by_rollup__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT a, SUM(b) FROM t GROUP BY ROLLUP(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))))"#
  );
}

/// Trino GROUP BY GROUPING SETS: explicit multi-dimensional grouping specification
#[test]
fn trino__select__group_by_grouping_sets__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT a, SUM(b) FROM t GROUP BY GROUPING SETS ((a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (GroupingSets
      (Whitespace " ")
      (KeywordGroupingSets "GROUPING SETS")
      (Whitespace " ")
      (LParen "(")
      (ParenExpression
        (LParen "(")
        (Identifier "a")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

/// Trino GROUP BY CUBE: generates all possible grouping combinations
#[test]
fn trino__select__group_by_cube__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT a, SUM(b) FROM t GROUP BY CUBE(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Cube
      (Whitespace " ")
      (KeywordCube "CUBE")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))))"#
  );
}

/// Trino GROUP BY ALL: infers grouping columns automatically from non-aggregate SELECT expressions
#[test]
fn trino__select__group_by_all__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT region, SUM(sales) FROM t GROUP BY ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "sales")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}

/// Trino SELECT GROUP BY AUTO (all grouping keys automatically)
#[test]
fn trino__select__group_by_auto__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT region, SUM(sales) FROM t GROUP BY AUTO",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "sales")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "AUTO")))"#
  );
}

/// Trino `JSON_TABLE(doc, '$.items[*]' COLUMNS (...))` JSON table function
#[test]
fn trino__select__json_table__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT name FROM JSON_TABLE(doc, '$.items[*]' COLUMNS (name VARCHAR PATH '$.name'))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (JsonTableExpression
        (Whitespace " ")
        (KeywordJsonTable "JSON_TABLE")
        (LParen "(")
        (Identifier "doc")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'$.items[*]'"))
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (Whitespace " ")
        (LParen "(")
        (ColumnDefinition
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordVarchar "VARCHAR"))
          (Whitespace " ")
          (KeywordPath "PATH")
          (StringLiteral
            (Whitespace " ")
            (String "'$.name'")))
        (RParen ")")
        (RParen ")")))))"#
  );
}

/// Trino `FROM t PIVOT (agg FOR col IN (...))` PIVOT in FROM clause
#[test]
fn trino__select__pivot_in_from__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT * FROM t PIVOT (SUM(val) FOR region IN ('North', 'South'))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (PivotExpression
        (Whitespace " ")
        (Identifier "t")
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (Whitespace " ")
          (LParen "(")
          (CallExpression
            (Identifier "SUM")
            (LParen "(")
            (Identifier "val")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "region")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (StringLiteral
              (String "'North'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'South'"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Trino `INNER JOIN right_t NEAREST ON (...)` NEAREST join
///
/// [!] Parser gap: `NEAREST` consumed as alias for right_t - ON with tuple expression
/// parses partially but `MATCH (...)` clause isn't recognized
#[test]
fn trino__select__nearest_join__parser_gap() {
  assert_tree!(
    TrinoDialect,
    "SELECT * FROM left_t INNER JOIN right_t NEAREST ON (left_t.ts, right_t.ts) MATCH (left_t.ts >= right_t.ts)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "left_t"))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "right_t")
          (Whitespace " ")
          (Identifier "NEAREST")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (TupleExpression
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "left_t")
            (Dot ".")
            (Identifier "ts"))
          (Comma ",")
          (DotExpression
            (Whitespace " ")
            (Identifier "right_t")
            (Dot ".")
            (Identifier "ts"))
          (RParen ")")))))
  (ErrorNode
    (Whitespace " ")
    (KeywordMatch "MATCH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "left_t")
    (Dot ".")
    (Identifier "ts")
    (Whitespace " ")
    (Gte ">=")
    (Whitespace " ")
    (Identifier "right_t")
    (Dot ".")
    (Identifier "ts")
    (RParen ")")))"#
  );
}

/// Trino `WITH FUNCTION f(...) RETURNS type RETURN expr SELECT ...` inline function
#[test]
fn trino__select__with_function__should_parse() {
  assert_tree!(
    TrinoDialect,
    "WITH FUNCTION f(x INT) RETURNS INT RETURN x + 1 SELECT f(1)",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (WithFunctionDefinition
      (Whitespace " ")
      (KeywordFunction "FUNCTION")
      (Whitespace " ")
      (Identifier "f")
      (LParen "(")
      (ColumnDefinition
        (Identifier "x")
        (DataType
          (Whitespace " ")
          (KeywordInt "INT")))
      (RParen ")")
      (Whitespace " ")
      (KeywordReturns "RETURNS")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Whitespace " ")
      (KeywordReturn "RETURN")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "x")
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (CallExpression
          (Whitespace " ")
          (Identifier "f")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (RParen ")"))))))"#
  );
}

/// Trino `SELECT * FROM TABLE(func(arg => val))` polymorphic table function call
///
/// Parses correctly as CallExpression with TABLE keyword and lambda arg inside
#[test]
fn trino__select__table_polymorphic__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT * FROM TABLE(func(arg => 1))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (KeywordTable "TABLE")
        (LParen "(")
        (CallExpression
          (Identifier "func")
          (LParen "(")
          (LambdaExpression
            (Identifier "arg")
            (Whitespace " ")
            (FatArrow "=>")
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))
          (RParen ")"))
        (RParen ")")))))"#
  );
}
