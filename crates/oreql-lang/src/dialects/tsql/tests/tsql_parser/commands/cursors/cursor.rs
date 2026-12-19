use super::*;

#[test]
fn tsql__commands__cursor_declare__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DECLARE c CURSOR FOR SELECT id FROM t",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "c")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}

#[test]
fn tsql__commands__cursor_fetch_next__should_parse() {
  assert_tree!(
    TsqlDialect,
    "FETCH NEXT FROM c INTO @id",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "c")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (PositionalParameter
      (Whitespace " ")
      (Parameter "@id"))))"#
  );
}
