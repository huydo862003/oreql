use super::*;

/// HAVING clause with aggregate condition
#[test]
fn postgres__select__having__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, COUNT(*) FROM t GROUP BY a HAVING COUNT(*) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn postgres__select__having__multi_condition__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, COUNT(*) FROM t GROUP BY a HAVING COUNT(*) > 1 AND COUNT(*) < 100",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (BinaryExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COUNT")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (BinaryExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COUNT")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Operator
          (Whitespace " ")
          (Lt "<"))
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))))))"#
  );
}

#[test]
fn postgres__select__having__string_condition__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT name, COUNT(*) FROM t GROUP BY name HAVING name LIKE 'A%'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "name")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "name"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (LikeExpression
      (Whitespace " ")
      (Identifier "name")
      (Whitespace " ")
      (KeywordLike "LIKE")
      (StringLiteral
        (Whitespace " ")
        (String "'A%'")))))"#
  );
}

#[test]
fn postgres__select__having__without_group_by__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT MAX(salary) FROM t HAVING MAX(salary) > 100000",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "MAX")
        (LParen "(")
        (Identifier "salary")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "MAX")
        (LParen "(")
        (Identifier "salary")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "100000")))))"#
  );
}
