use super::*;

/// UNION of two SELECT statements
#[test]
fn postgres__select__union__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t UNION SELECT a FROM s",
    r#"(UnionExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// UNION ALL preserves duplicates
#[test]
fn postgres__select__union_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t UNION ALL SELECT a FROM s",
    r#"(UnionExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SetQuantifier
    (Whitespace " ")
    (KeywordAll "ALL"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// INTERSECT of two SELECT statements
#[test]
fn postgres__select__intersect__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t INTERSECT SELECT a FROM s",
    r#"(IntersectExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// EXCEPT of two SELECT statements
#[test]
fn postgres__select__except__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t EXCEPT SELECT a FROM s",
    r#"(ExceptExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

#[test]
fn postgres__select__except_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT x FROM a EXCEPT ALL SELECT x FROM b",
    r#"(ExceptExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "a"))))
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (SetQuantifier
    (Whitespace " ")
    (KeywordAll "ALL"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "b")))))"#
  );
}

#[test]
fn postgres__select__intersect_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT x FROM a INTERSECT ALL SELECT x FROM b",
    r#"(IntersectExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "a"))))
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (SetQuantifier
    (Whitespace " ")
    (KeywordAll "ALL"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "b")))))"#
  );
}
