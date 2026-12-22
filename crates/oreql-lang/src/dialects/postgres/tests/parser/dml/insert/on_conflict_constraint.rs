use super::*;

#[test]
fn postgres__insert__on_conflict_on_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (id, name) VALUES (1, 'a') ON CONFLICT ON CONSTRAINT pk_t DO UPDATE SET name = EXCLUDED.name",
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
        (String "'a'"))
      (RParen ")")))
  (OnConflictClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "pk_t"))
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
        (DotExpression
          (Whitespace " ")
          (Identifier "EXCLUDED")
          (Dot ".")
          (Identifier "name"))))))"#
  );
}

#[test]
fn postgres__insert__on_conflict_constraint_do_nothing__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT ON CONSTRAINT uq_a DO NOTHING",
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
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "uq_a"))
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordNothing "NOTHING")))"#
  );
}

#[test]
fn postgres__insert__on_conflict_constraint_update__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (id, v) VALUES (1, 2) ON CONFLICT ON CONSTRAINT uq_id DO UPDATE SET v = excluded.v",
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
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")")))
  (OnConflictClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "uq_id"))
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
          (Identifier "excluded")
          (Dot ".")
          (Identifier "v"))))))"#
  );
}
