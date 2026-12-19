use super::*;

/// REPLACE INTO with explicit column list
#[test]
fn sqlite__replace_statement__with_column_list__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REPLACE INTO foo (x, y) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "foo"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "x"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "y"))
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
      (RParen ")"))))"#
  );
}
