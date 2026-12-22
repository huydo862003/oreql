use super::*;

/// MySQL DELETE LOW_PRIORITY QUICK IGNORE modifiers
#[test]
fn mysql__delete__priority_quick_ignore__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE LOW_PRIORITY QUICK IGNORE FROM t",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (KeywordLowPriority "LOW_PRIORITY")
  (Whitespace " ")
  (KeywordQuick "QUICK")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
