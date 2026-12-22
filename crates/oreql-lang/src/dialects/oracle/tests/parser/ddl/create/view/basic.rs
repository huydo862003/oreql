use super::*;

/// Oracle CREATE VIEW basic
#[test]
fn oracle__create_view__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Oracle CREATE OR REPLACE VIEW with CHECK OPTION
#[test]
fn oracle__create_view__or_replace_check_option__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE VIEW v AS SELECT id FROM t WITH CHECK OPTION",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (WithCheckOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

/// Oracle `CREATE VIEW v OF emp_type WITH OBJECT IDENTIFIER (id)` object view
#[test]
fn oracle__create_view__of_type__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE VIEW v OF emp_type WITH OBJECT IDENTIFIER (id)",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (Identifier "emp_type")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordObject "OBJECT")
  (Whitespace " ")
  (Identifier "IDENTIFIER")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (RParen ")")
  (SelectStatement))"#
  );
}
