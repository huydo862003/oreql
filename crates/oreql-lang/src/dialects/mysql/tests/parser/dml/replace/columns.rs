use super::*;

/// REPLACE INTO with explicit column list
#[test]
fn mysql__replace_statement__with_column_list__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE INTO foo (x, y) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "foo")
    (Whitespace " ")
    (LParen "(")
    (Identifier "x")
    (Comma ",")
    (Whitespace " ")
    (Identifier "y")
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

#[test]
fn mysql__replace__columns_multi__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE INTO t (a, b, c) VALUES (1, 2, 3)",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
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
    (Comma ",")
    (Whitespace " ")
    (Identifier "c")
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
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "3"))
      (RParen ")"))))"#
  );
}

#[test]
fn mysql__replace__columns_expr__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPLACE INTO t (a, b) VALUES (NOW(), UUID())",
    r#"(InsertStatement
  (KeywordReplace "REPLACE")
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
