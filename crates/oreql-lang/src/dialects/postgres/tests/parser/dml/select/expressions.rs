use super::*;

/// Struct field access via dot notation
#[test]
fn postgres__select__dot_field_access__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT col.field FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "col")
        (Dot ".")
        (Identifier "field"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ARRAY[...] array constructor expression
#[test]
fn postgres__select__array_constructor__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT ARRAY[1, 2, 3]",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (ArrayExpression
        (Whitespace " ")
        (KeywordArray "ARRAY")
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
        (RBracket "]")))))"#
  );
}

/// Array subscript expression arr[n]
#[test]
fn postgres__select__array_subscript__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT arr[1] FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "arr")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (RBracket "]"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Map/JSON key subscript expression col['key']
#[test]
fn postgres__select__map_subscript__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT col['key'] FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "col")
        (LBracket "[")
        (StringLiteral
          (String "'key'"))
        (RBracket "]"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Dollar-quoted string literal (Postgres heredoc syntax)
#[test]
fn postgres__select__dollar_quoted_string__should_parse() {
  assert_tree!(
    PostgresDialect,
    r#"SELECT $$hello$$"#,
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StringLiteral
        (Whitespace " ")
        (HeredocString "$$hello$$")))))"#
  );
}
/// DATE / TIME / TIMESTAMP typed literals
#[test]
fn postgres__select__date_time_literals__should_parse() {
  // DATE 'yyyy-mm-dd'
  assert_tree!(
    PostgresDialect,
    "SELECT DATE '2024-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DateLiteral
        (Whitespace " ")
        (KeywordDate "DATE")
        (StringLiteral
          (Whitespace " ")
          (String "'2024-01-01'"))))))"#
  );
  // INTERVAL '...' form
  assert_tree!(
    PostgresDialect,
    "SELECT INTERVAL '1 day'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (IntervalLiteral
        (Whitespace " ")
        (KeywordInterval "INTERVAL")
        (StringLiteral
          (Whitespace " ")
          (String "'1 day'"))))))"#
  );
}

/// JSON arrow operators: col->'key' and col->>'key'
#[test]
fn postgres__select__json_access__should_parse() {
  // col->'key' returns JSON
  assert_tree!(
    PostgresDialect,
    "SELECT col->'key' FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (JsonAccessExpression
        (Whitespace " ")
        (Identifier "col")
        (Arrow "->")
        (StringLiteral
          (String "'key'")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
/// JSON text extraction: col->>'key'
#[test]
fn postgres__select__json_text_access__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT col->>'key' FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (JsonAccessTextExpression
        (Whitespace " ")
        (Identifier "col")
        (DArrow "->>")
        (StringLiteral
          (String "'key'")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// GROUP BY ALL auto-detect grouping columns
#[test]
fn postgres__select__group_by_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t GROUP BY ALL",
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
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}

/// Qualified wildcard t.* (struct/row field expansion)
#[test]
fn postgres__select__qualified_wildcard__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// String concatenation operator || (DPipe)
#[test]
fn postgres__select__string_concat_dpipe__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT 'a' || 'b'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (StringLiteral
          (Whitespace " ")
          (String "'a'"))
        (Operator
          (Whitespace " ")
          (DPipe "||"))
        (StringLiteral
          (Whitespace " ")
          (String "'b'"))))))"#
  );
}

/// Postgres JSON path operators #> (extract as JSON) and #>> (extract as text)
#[test]
fn postgres__select__json_path_operators__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT col #> '{key}', col #>> '{key}'",
    r##"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (HashArrow "#>"))
        (StringLiteral
          (Whitespace " ")
          (String "'{key}'")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (DHashArrow "#>>"))
        (StringLiteral
          (Whitespace " ")
          (String "'{key}'"))))))"##
  );
}

/// CONCAT_WS(separator, val1, val2) concatenation with separator
#[test]
fn postgres__select__concat_ws__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT CONCAT_WS(',', a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "CONCAT_WS")
        (LParen "(")
        (StringLiteral
          (String "','"))
        (Comma ",")
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

/// IGNORE NULLS / RESPECT NULLS on window functions and empty OVER () window spec
#[test]
fn postgres__select__ignore_nulls_and_empty_over__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT LAG(a) IGNORE NULLS OVER ()",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (UnaryExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "LAG")
            (LParen "(")
            (Identifier "a")
            (RParen ")"))
          (Operator
            (Whitespace " ")
            (KeywordIgnore "IGNORE")
            (Whitespace " ")
            (KeywordNulls "NULLS")))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (RParen ")"))))))"#
  );
}

/// FILTER (WHERE cond) on aggregate functions
#[test]
fn postgres__select__aggregate_filter_where__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT SUM(x) FILTER (WHERE x > 0)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "x")
          (RParen ")"))
        (Whitespace " ")
        (KeywordFilter "FILTER")
        (Whitespace " ")
        (LParen "(")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "x")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}

/// EXISTS (SELECT ...) subquery predicate
#[test]
fn postgres__select__exists_subquery__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT EXISTS (SELECT 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (ExistsExpression
        (Whitespace " ")
        (KeywordExists "EXISTS")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))))
          (RParen ")"))))))"#
  );
}
