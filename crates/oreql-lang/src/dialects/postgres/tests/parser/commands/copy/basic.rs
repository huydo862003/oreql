use super::*;

#[test]
fn postgres__copy__from_stdin__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "STDIN")))"#
  );
}

#[test]
fn postgres__copy__to_stdout__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY t TO STDOUT",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "STDOUT")))"#
  );
}

#[test]
fn postgres__copy__with_options__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY t FROM STDIN WITH (FORMAT CSV, HEADER)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "STDIN"))
  (CopyOptionsClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (KeywordFormat "FORMAT")
    (Whitespace " ")
    (Identifier "CSV")
    (Comma ",")
    (Whitespace " ")
    (Identifier "HEADER")
    (RParen ")")))"#
  );
}
