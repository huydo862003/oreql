use super::*;

/// SELECT TOP n
#[test]
fn base__select__top_n__should_parse() {
  assert_tree!(
    "SELECT TOP 10 a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT TOP n PERCENT
#[test]
fn base__select__top_percent__should_parse() {
  assert_tree!(
    "SELECT TOP 10 PERCENT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordPercent "PERCENT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT TOP n WITH TIES: includes tied rows in ordering
#[test]
fn base__select__top_with_ties__should_parse() {
  assert_tree!(
    "SELECT TOP 10 WITH TIES a FROM t ORDER BY score DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordTies "TIES"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "score")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

#[test]
fn base__select__top_other__should_parse() {
  assert_tree!(
    "SELECT TOP 100 id, name FROM users ORDER BY name",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "100")))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name"))))"#
  );
}
