use super::*;

#[test]
fn base__create_view__with_simple_select__should_parse() {
  assert_tree!(
    "CREATE VIEW v AS SELECT 1",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn base__create_view__with_check_option__should_parse() {
  assert_tree!(
    "CREATE VIEW v AS SELECT 1 WITH CHECK OPTION",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (WithCheckOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

/// WITH CASCADED CHECK OPTION - ISO SQL F221 view updatability
#[test]
fn base__create_view__with_cascaded_check_option__should_parse() {
  assert_tree!(
    "CREATE VIEW v AS SELECT 1 WITH CASCADED CHECK OPTION",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (WithCheckOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordCascaded "CASCADED")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}

/// CREATE MATERIALIZED VIEW: high-consensus form supported by most SQL engines
#[test]
fn base__create_view__materialized__should_parse() {
  assert_tree!(
    "CREATE MATERIALIZED VIEW mv AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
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

/// WITH LOCAL CHECK OPTION - ISO SQL F221 view updatability
#[test]
fn base__create_view__with_local_check_option__should_parse() {
  assert_tree!(
    "CREATE VIEW v AS SELECT 1 WITH LOCAL CHECK OPTION",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (WithCheckOptionClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordLocal "LOCAL")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordOption "OPTION")))"#
  );
}
