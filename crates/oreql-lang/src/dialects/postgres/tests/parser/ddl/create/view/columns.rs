use super::*;

/// CREATE VIEW with explicit column names bound to SELECT output positions
#[test]
fn postgres__create_view__columns__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE VIEW v (a, b) AS SELECT 1, 2",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

#[test]
fn postgres__create_view__columns_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE VIEW v (col1, col2, col3) AS SELECT a, b, c FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col3")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (Comma ",")
        (Whitespace " ")
        (Identifier "c")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__create_view__columns_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE VIEW myschema.v (x, y) AS SELECT a, b FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "v"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
