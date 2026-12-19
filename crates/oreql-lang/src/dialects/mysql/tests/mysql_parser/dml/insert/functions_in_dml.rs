use super::*;

/// INSERT with function calls in VALUES
#[test]
fn mysql__insert__functions_in_values__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t (a, b) VALUES (NOW(), UUID())",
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
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (CallExpression
        (Identifier "NOW")
        (LParen "(")
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (KeywordUuid "UUID")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
