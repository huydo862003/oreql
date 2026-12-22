use super::*;

/// ClickHouse scalar CTE: `WITH now() AS ts SELECT ts`
/// ClickHouse allows scalar expressions (not just subqueries) in WITH clause
/// Parser gap: scalar CTE expression is parsed as function call in CTE name position, with
/// body becoming an ErrorNode containing the alias and SELECT
#[test]
fn clickhouse__select__with_scalar_cte__function__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "WITH now() AS ts SELECT ts",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "now")
      (LParen "(")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (SelectStatement
        (ErrorNode
          (Whitespace " ")
          (Identifier "ts")
          (Whitespace " ")
          (KeywordSelect "SELECT")
          (Whitespace " ")
          (Identifier "ts"))))))"#
  );
}

/// ClickHouse scalar CTE with arithmetic expression: `WITH 1 + 2 AS n SELECT n`
/// Parser gap: arithmetic expression is not a valid CTE name: everything falls into ErrorNode
#[test]
fn clickhouse__select__with_scalar_cte__arithmetic__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "WITH 1 + 2 AS n SELECT n",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (SelectStatement
        (ErrorNode
          (Whitespace " ")
          (Number "1")
          (Whitespace " ")
          (Plus "+")
          (Whitespace " ")
          (Number "2")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "n")
          (Whitespace " ")
          (KeywordSelect "SELECT")
          (Whitespace " ")
          (Identifier "n"))))))"#
  );
}

/// ClickHouse multiple scalar CTEs comma-separated: `WITH now() AS ts, 42 AS x SELECT ts, x`
/// Parser gap: scalar CTEs produce ErrorNode for alias and remaining
#[test]
fn clickhouse__select__with_scalar_cte__multiple__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "WITH now() AS ts, 42 AS x SELECT ts, x",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "now")
      (LParen "(")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (SelectStatement
        (ErrorNode
          (Whitespace " ")
          (Identifier "ts")
          (Comma ",")
          (Whitespace " ")
          (Number "42")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "x")
          (Whitespace " ")
          (KeywordSelect "SELECT")
          (Whitespace " ")
          (Identifier "ts")
          (Comma ",")
          (Whitespace " ")
          (Identifier "x"))))))"#
  );
}
