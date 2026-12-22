use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn postgres__copy__with_parenthesized_options__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WITH (FORMAT csv, HEADER true)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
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
    (Identifier "csv")
    (Comma ",")
    (Whitespace " ")
    (Identifier "HEADER")
    (Whitespace " ")
    (KeywordTrue "true")
    (RParen ")")))"#,
    vec![]
  );
}

#[test]
fn postgres__copy__parenthesized_options_nested_parens__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users TO STDOUT (FORMAT csv, FORCE_QUOTE (id, name))",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "STDOUT"))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (KeywordFormat "FORMAT")
    (Whitespace " ")
    (Identifier "csv")
    (Comma ",")
    (Whitespace " ")
    (Identifier "FORCE_QUOTE")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")")
    (RParen ")")))"#,
    vec![]
  );
}

#[test]
fn postgres__copy__with_options_and_where__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WITH (FORMAT csv) WHERE id > 0",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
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
    (Identifier "csv")
    (RParen ")"))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#,
    vec![]
  );
}

#[test]
fn postgres__copy__where_clause__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WHERE active = true",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "STDIN"))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#,
    vec![]
  );
}

/// Unclosed parenthesized options emit ExpectedToken ")" and recover inside VacuumStatement
#[test]
fn postgres__copy__unclosed_options__should_emit_diagnostic() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WITH (FORMAT csv",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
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
    (Identifier "csv")))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: ")" }]
  );
}
