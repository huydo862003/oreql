use super::*;

/// ATTACH DATABASE accepts a string concatenation expression as the file path
#[test]
fn sqlite__attach_statement__with_string_concatenation_expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH DATABASE 'foo' || '.foo2' AS schema_name",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (BinaryExpression
    (StringLiteral
      (Whitespace " ")
      (String "'foo'"))
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (StringLiteral
      (Whitespace " ")
      (String "'.foo2'")))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "schema_name"))"#
  );
}

/// ATTACH DATABASE accepts a NOT EXISTS subquery expression as the file path
#[test]
fn sqlite__attach_statement__with_not_exists_subquery_expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH DATABASE NOT EXISTS(SELECT 1) AS schema_name",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (KeywordNot "NOT"))
    (ExistsExpression
      (Whitespace " ")
      (KeywordExists "EXISTS")
      (SubqueryExpression
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1")))))
        (RParen ")"))))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "schema_name"))"#
  );
}

/// ATTACH DATABASE accepts an IIF conditional expression as the file path
#[test]
fn sqlite__attach_statement__with_iif_conditional_expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH DATABASE IIF(NOT EXISTS(SELECT 1), 'foo1', 'foo2') AS schema_name",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (CallExpression
    (Whitespace " ")
    (Identifier "IIF")
    (LParen "(")
    (UnaryExpression
      (Operator
        (KeywordNot "NOT"))
      (ExistsExpression
        (Whitespace " ")
        (KeywordExists "EXISTS")
        (SubqueryExpression
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))))
          (RParen ")"))))
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'foo1'"))
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'foo2'"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "schema_name"))"#
  );
}
