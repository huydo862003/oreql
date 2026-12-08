use super::*;

/// INSERT with ON CONFLICT DO NOTHING upsert clause
#[test]
fn insert_on_conflict_do_nothing() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT DO NOTHING",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordNothing "NOTHING")))"#
  );
}

/* ON CONFLICT DO UPDATE */

/// INSERT with ON CONFLICT targeting a column and DO UPDATE SET
#[test]
fn insert_on_conflict_do_update() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT (a) DO UPDATE SET b = excluded.b",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
    (ColumnReference
      (Identifier "a"))
    (RParen ")")
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "b"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (ColumnReference
            (Whitespace " ")
            (Identifier "excluded"))
          (Dot ".")
          (Identifier "b"))))))"#
  );
}

/* ON CONFLICT with WHERE clauses */

/// INSERT with ON CONFLICT with conflict WHERE and update WHERE clauses
#[test]
fn insert_on_conflict_do_update_with_where() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT (a) WHERE a > 0 DO UPDATE SET b = 1 WHERE b < 10",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
    (ColumnReference
      (Identifier "a"))
    (RParen ")")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "a"))
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "b"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "b"))
        (Operator
          (Whitespace " ")
          (Lt "<"))
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))))))"#
  );
}
