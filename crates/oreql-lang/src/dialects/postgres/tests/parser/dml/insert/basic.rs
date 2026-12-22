use super::*;

/// Basic INSERT with column list and VALUES
#[test]
fn postgres__insert__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (a, b) VALUES (1, 'text')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'text'"))
      (RParen ")"))))"#
  );
}

/// INSERT without column list
#[test]
fn postgres__insert__without_column_list__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t VALUES (1, 'text')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'text'"))
      (RParen ")"))))"#
  );
}

/// PostgreSQL INSERT OVERRIDING SYSTEM VALUE: override system-generated identity column value
#[test]
fn postgres__insert__overriding_system_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t OVERRIDING SYSTEM VALUE VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (OverridingValueClause
    (Whitespace " ")
    (KeywordOverriding "OVERRIDING")
    (Whitespace " ")
    (KeywordSystem "SYSTEM")
    (Whitespace " ")
    (KeywordValue "VALUE"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

/// PostgreSQL INSERT OVERRIDING USER VALUE: prevent user from overriding system identity
#[test]
fn postgres__insert__overriding_user_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t OVERRIDING USER VALUE VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (OverridingValueClause
    (Whitespace " ")
    (KeywordOverriding "OVERRIDING")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (KeywordValue "VALUE"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

/// Postgres INSERT INTO t AS alias ... ON CONFLICT DO UPDATE using alias
#[test]
fn postgres__insert__as_alias_on_conflict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t AS new VALUES (1) ON CONFLICT (id) DO UPDATE SET val = new.val",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableAliasExpression
      (Whitespace " ")
      (Identifier "t")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "new")))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (OnConflictClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "val")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "new")
          (Dot ".")
          (Identifier "val"))))))"#
  );
}

/// Postgres WITH RECURSIVE cte AS (...) INSERT INTO t SELECT
#[test]
fn postgres__insert__with_recursive_cte__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH RECURSIVE cte AS (SELECT 1) INSERT INTO t SELECT * FROM cte",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRecursive "RECURSIVE")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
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
    (Identifier "t"))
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
        (Identifier "cte")))))"#
  );
}
