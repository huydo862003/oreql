use super::*;

/// UNION of two SELECT statements
#[test]
fn base__select__union__should_parse() {
  assert_tree!(
    "SELECT a FROM t UNION SELECT b FROM s",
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
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// UNION ALL preserves the SetQuantifier node
#[test]
fn base__select__union_all__should_parse() {
  assert_tree!(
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

/// INTERSECT of two SELECT statements
#[test]
fn base__select__intersect__should_parse() {
  assert_tree!(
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
fn base__select__except__should_parse() {
  assert_tree!(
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

/// Three-way UNION chains left-associatively via nested UnionExpression nodes
#[test]
fn base__select__union_chain__should_parse() {
  assert_tree!(
    "SELECT 1 UNION SELECT 2 UNION SELECT 3",
    r#"(UnionExpression
  (UnionExpression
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
            (Number "2"))))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "3"))))))"#
  );
}

/// INTERSECT ALL: multiset intersection
#[test]
fn base__select__intersect_all__should_parse() {
  assert_tree!(
    "SELECT a FROM t INTERSECT ALL SELECT a FROM s",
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

/// EXCEPT ALL: multiset difference
#[test]
fn base__select__except_all__should_parse() {
  assert_tree!(
    "SELECT a FROM t EXCEPT ALL SELECT a FROM s",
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
/// INTERSECT DISTINCT: set intersection keeping unique rows, SetQuantifier with DISTINCT
#[test]
fn base__select__intersect_distinct__should_parse() {
  assert_tree!(
    "SELECT a FROM t INTERSECT DISTINCT SELECT a FROM s",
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
  (SetQuantifier
    (Whitespace " ")
    (KeywordDistinct "DISTINCT"))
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

/// EXCEPT DISTINCT: set difference keeping unique rows, SetQuantifier with DISTINCT
#[test]
fn base__select__except_distinct__should_parse() {
  assert_tree!(
    "SELECT a FROM t EXCEPT DISTINCT SELECT a FROM s",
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
  (SetQuantifier
    (Whitespace " ")
    (KeywordDistinct "DISTINCT"))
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

/// UNION CORRESPONDING - ISO SQL F301 column-name-matching set operation
#[test]
fn base__select__union_corresponding__should_parse() {
  assert_tree!(
    "SELECT a, b FROM t UNION CORRESPONDING SELECT b, a FROM s",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (CorrespondingClause
    (Whitespace " ")
    (KeywordCorresponding "CORRESPONDING"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "b")
        (Comma ",")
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

/// UNION CORRESPONDING BY - ISO SQL F301 with explicit column list
#[test]
fn base__select__union_corresponding_by__should_parse() {
  assert_tree!(
    "SELECT a, b FROM t UNION CORRESPONDING BY (a) SELECT b, a FROM s",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (CorrespondingClause
    (Whitespace " ")
    (KeywordCorresponding "CORRESPONDING")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "b")
        (Comma ",")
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
