use super::*;

#[test]
fn postgres__copy_from_stdin__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "STDIN"))"#
  );
}
