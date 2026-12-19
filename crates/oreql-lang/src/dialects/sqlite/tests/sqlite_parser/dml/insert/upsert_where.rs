use super::*;

#[test]
fn sqlite__insert__upsert_do_update_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t (id, name) VALUES (1, 'a') ON CONFLICT (id) DO UPDATE SET name = excluded.name WHERE excluded.name IS NOT NULL",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name"))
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
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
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
        (DotExpression
          (Whitespace " ")
          (Identifier "excluded")
          (Dot ".")
          (Identifier "name"))))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (IsExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "excluded")
          (Dot ".")
          (Identifier "name"))
        (Whitespace " ")
        (KeywordIs "IS")
        (Whitespace " ")
        (KeywordNot "NOT")
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL"))))))"#
  );
}
