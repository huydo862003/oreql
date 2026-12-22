use super::*;

/// DuckDB `'sub' IN 'full_string'` shorthand string contains check
///
/// Parses correctly as InExpression with a string on the RHS (not a sublist)
#[test]
fn duckdb__substring_in_string__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT 'sub' IN 'full_string'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (InExpression
        (StringLiteral
          (Whitespace " ")
          (String "'sub'"))
        (Whitespace " ")
        (KeywordIn "IN")
        (StringLiteral
          (Whitespace " ")
          (String "'full_string'"))))))"#
  );
}

/// DuckDB `expr IN MAP {k1: v1}` map key membership check
#[test]
fn duckdb__in_map__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT 'key' IN MAP {'a': 1, 'b': 2}",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (InExpression
        (StringLiteral
          (Whitespace " ")
          (String "'key'"))
        (Whitespace " ")
        (KeywordIn "IN")
        (MapExpression
          (Whitespace " ")
          (KeywordMap "MAP")
          (StructExpression
            (Whitespace " ")
            (LBrace "{")
            (StringLiteral
              (String "'a'"))
            (Colon ":")
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'b'"))
            (Colon ":")
            (NumberLiteral
              (Whitespace " ")
              (Number "2"))
            (RBrace "}")))))))"#
  );
}
