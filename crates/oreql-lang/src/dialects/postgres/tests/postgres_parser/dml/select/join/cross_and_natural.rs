use super::*;

/// CROSS JOIN with no condition
#[test]
fn postgres__select__cross_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t CROSS JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s"))))))"#
  );
}

/// NATURAL JOIN with no condition
#[test]
fn postgres__select__natural_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t NATURAL JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordNatural "NATURAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s"))))))"#
  );
}
