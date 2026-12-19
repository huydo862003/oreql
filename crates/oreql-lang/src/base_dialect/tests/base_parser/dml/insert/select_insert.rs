use super::*;

/// INSERT INTO ... SELECT
#[test]
fn base__insert__with_select__should_parse() {
  assert_tree!(
    "INSERT INTO users (id) SELECT id FROM temp_users",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "users"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (RParen ")"))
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
          (Identifier "temp_users"))))))"#
  );
}
