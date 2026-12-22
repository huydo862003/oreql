use super::*;

/// BigQuery `SELECT * FROM t MATCH_RECOGNIZE (...)` pattern matching
///
/// [!] Parser gap: MATCH_RECOGNIZE produces only an ErrorNode with trailing RParen
#[test]
fn bigquery__select__match_recognize__parser_gap() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM orders MATCH_RECOGNIZE (PARTITION BY account ORDER BY ts MEASURES A.amount AS first_amount PATTERN (A B+) DEFINE A AS amount > 100, B AS amount > A.amount)",
    r#"(ErrorNode
  (RParen ")"))"#
  );
}

/// BigQuery `SELECT * FROM GRAPH_TABLE (graph MATCH ...)` graph query
///
/// [!] Parser gap: GRAPH_TABLE partially consumed - graph pattern tokens land in ErrorNode
#[test]
fn bigquery__select__graph_table__parser_gap() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM GRAPH_TABLE (mygraph MATCH (a:Person)-[e:Knows]->(b:Person) COLUMNS (a.name, b.name))",
    r#"(ErrorNode
  (RParen ")")
  (Minus "-")
  (LBracket "[")
  (Identifier "e")
  (Colon ":")
  (Identifier "Knows")
  (RBracket "]")
  (Arrow "->")
  (LParen "(")
  (Identifier "b")
  (Colon ":")
  (Identifier "Person")
  (RParen ")")
  (Whitespace " ")
  (Identifier "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Dot ".")
  (Identifier "name")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Dot ".")
  (Identifier "name")
  (RParen ")")
  (RParen ")"))"#
  );
}

/// BigQuery `WITH DIFFERENTIAL_PRIVACY OPTIONS (...)` aggregation
#[test]
fn bigquery__select__differential_privacy__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT WITH DIFFERENTIAL_PRIVACY OPTIONS (epsilon=1.0, delta=1e-10) COUNT(*) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (DifferentialPrivacyClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordDifferentialPrivacy "DIFFERENTIAL_PRIVACY")
      (Whitespace " ")
      (KeywordOptions "OPTIONS")
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "epsilon")
          (Operator
            (Eq "="))
          (NumberLiteral
            (Number "1.0")))
        (Comma ",")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "delta")
          (Operator
            (Eq "="))
          (NumberLiteral
            (Number "1e-10")))
        (RParen ")")))
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery graph predicates `node IS [NOT] SOURCE OF edge` / `ALL_DIFFERENT` / `SAME`
///
/// [!] Parser gap: GRAPH_TABLE content fails: only trailing RParen in ErrorNode
#[test]
fn bigquery__select__graph_predicates__parser_gap() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM GRAPH_TABLE(mygraph MATCH (n) WHERE n IS SOURCE OF e COLUMNS (n.id))",
    r#"(ErrorNode
  (RParen ")"))"#
  );
}
