use super::*;

/// COPY is recognized as a keyword in BigQuery (registered for CREATE TABLE ... COPY),
/// so COPY users FROM ... parses as CopyStatement (BigQuery does not use COPY for data loading,
/// but the parser produces a CopyStatement node rather than ErrorNode)
#[test]
fn bigquery__commands__copy__parses_as_copy_statement() {
  assert_tree!(
    BigqueryDialect,
    "COPY users FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'/tmp/data.csv'")))"#
  );
}
