use super::*;

#[test]
fn base__explain__analyze__should_parse() {
  assert_tree!(
    "EXPLAIN ANALYZE SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn base__explain__with_select__should_parse() {
  assert_tree!(
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// EXPLAIN FORMAT JSON - MySQL-style format option
#[test]
fn base__explain__format_json__should_parse() {
  assert_tree!(
    "EXPLAIN FORMAT JSON SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// EXPLAIN parenthesized options - Postgres-style (ANALYZE, FORMAT JSON)
#[test]
fn base__explain__parenthesized_options__should_parse() {
  assert_tree!(
    "EXPLAIN (ANALYZE, FORMAT JSON) SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (LParen "(")
  (KeywordAnalyze "ANALYZE")
  (Comma ",")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
  (RParen ")")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
