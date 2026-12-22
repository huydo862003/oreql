use super::*;
use crate::OreqlDiagnosticKind;

/// SELECT TOP n is not supported in Redshift - Redshift uses LIMIT instead
/// TOP is treated as a column identifier
#[test]
fn redshift__select_top__top_n__parses_incorrectly() {
  assert_tree!(
    RedshiftDialect,
    "SELECT TOP 10 a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "TOP")))
  (ErrorNode
    (Whitespace " ")
    (Number "10")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
