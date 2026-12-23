use super::*;

/* UNION */

/// UNION combining two SELECT statements
#[test]
fn sqlite__select__union__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1 UNION SELECT 2",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/// UNION ALL combining two SELECT statements without deduplication
#[test]
fn sqlite__select__union_all__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1 UNION ALL SELECT 2",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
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
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/* INTERSECT */

/// INTERSECT combining two SELECT statements
#[test]
fn sqlite__select__intersect__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1 INTERSECT SELECT 2",
    r#"(IntersectExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/* EXCEPT */

/// EXCEPT combining two SELECT statements
#[test]
fn sqlite__select__except__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1 EXCEPT SELECT 2",
    r#"(ExceptExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}
