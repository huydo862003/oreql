use super::*;

/// INSERT with ON CONFLICT DO NOTHING
#[test]
fn base__insert__with_on_conflict_do_nothing__should_parse() {
  assert_tree!(
    "INSERT INTO users (id) VALUES (1) ON CONFLICT DO NOTHING",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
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

/// INSERT with ON CONFLICT DO UPDATE SET
#[test]
fn base__insert__with_on_conflict_do_update__should_parse() {
  assert_tree!(
    "INSERT INTO users (id, name) VALUES (1, 'alice') ON CONFLICT (id) DO UPDATE SET name = 'bob'",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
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
        (String "'alice'"))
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
        (Identifier "name")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'bob'"))))))"#
  );
}

#[test]
fn base__insert__on_conflict_other__should_parse() {
  assert_tree!(
    "INSERT INTO t (id, v) VALUES (1, 'x') ON CONFLICT (id) DO UPDATE SET v = EXCLUDED.v",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "v")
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
        (String "'x'"))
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
        (Identifier "v")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "EXCLUDED")
          (Dot ".")
          (Identifier "v"))))))"#
  );
}
