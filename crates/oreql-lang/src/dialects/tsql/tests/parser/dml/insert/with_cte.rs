use super::*;

/// INSERT with CTE source
#[test]
fn tsql__insert__with_cte__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH src AS (SELECT id, name FROM staging) INSERT INTO target SELECT id, name FROM src",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "src")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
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
            (Identifier "staging"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTarget "target"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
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
        (Identifier "src")))))"#
  );
}

/// INSERT with CTE and WHERE filter
#[test]
fn tsql__insert__with_cte__filtered__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH active AS (SELECT * FROM users WHERE status = 1) INSERT INTO active_users SELECT * FROM active",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "active")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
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
            (Identifier "users")))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "status")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "active_users"))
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
        (Identifier "active")))))"#
  );
}

/// INSERT SELECT from multiple CTEs
#[test]
fn tsql__insert__with_cte__multi_cte__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH a AS (SELECT id FROM t1), b AS (SELECT id FROM t2) INSERT INTO result SELECT a.id FROM a JOIN b ON a.id = b.id",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t1"))))
      (RParen ")"))
    (Comma ",")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "b")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t2"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "result"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (DotExpression
          (Whitespace " ")
          (Identifier "a")
          (Dot ".")
          (Identifier "id"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (JoinExpression
        (TableExpression
          (Whitespace " ")
          (Identifier "a"))
        (Whitespace " ")
        (KeywordJoin "JOIN")
        (TableExpression
          (Whitespace " ")
          (Identifier "b"))
        (JoinOnClause
          (Whitespace " ")
          (KeywordOn "ON")
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "a")
              (Dot ".")
              (Identifier "id"))
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "b")
              (Dot ".")
              (Identifier "id"))))))))"#
  );
}
