use super::*;

/// PREPARE name AS statement - ISO SQL dynamic SQL
#[test]
fn postgres__prepare__simple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "PREPARE stmt AS SELECT 1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordAs "AS")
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

/// PREPARE without AS
#[test]
fn postgres__prepare__without_as__should_parse() {
  assert_tree!(
    PostgresDialect,
    "PREPARE my_query SELECT * FROM t",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "my_query")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// PREPARE stmt AS SELECT $1: parameterised prepared statement
#[test]
fn postgres__prepare__select_param__should_parse() {
  assert_tree!(
    PostgresDialect,
    "PREPARE stmt AS SELECT $1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (PositionalParameter
          (Whitespace " ")
          (Parameter "$1"))))))"#
  );
}

/// PREPARE name FROM statement - Trino / MySQL style
#[test]
fn postgres__prepare__from__should_parse() {
  assert_tree!(
    PostgresDialect,
    "PREPARE stmt FROM SELECT 1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordFrom "FROM")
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
