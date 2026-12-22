use super::*;

/// T-SQL `WITH XMLNAMESPACES ('uri' AS prefix) SELECT ...`
/// Parser gap: XMLNAMESPACES is treated as a CTE name in a WITH clause,
/// and the content inside parens is parsed as an ErrorNode (failed inner SELECT)
#[test]
fn tsql__select__with_xmlnamespaces__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH XMLNAMESPACES ('urn:example' AS ex) SELECT * FROM t",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "XMLNAMESPACES")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (ErrorNode
          (String "'urn:example'")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "ex")))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// T-SQL `WITH XMLNAMESPACES` with multiple namespace declarations
/// Parser gap: same as single-namespace case: treated as CTE, ErrorNode inside
#[test]
fn tsql__select__with_xmlnamespaces__multiple__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH XMLNAMESPACES ('urn:a' AS a, 'urn:b' AS b) SELECT * FROM t",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "XMLNAMESPACES")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (ErrorNode
          (String "'urn:a'")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "a")
          (Comma ",")
          (Whitespace " ")
          (String "'urn:b'")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "b")))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
