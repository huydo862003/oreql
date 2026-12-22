use super::*;

#[test]
fn base__copy__with_from_file__should_parse() {
  assert_tree!(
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

#[test]
fn base__copy__to_file__should_parse() {
  assert_tree!(
    "COPY orders TO '/tmp/out.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "orders")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (String "'/tmp/out.csv'")))"#
  );
}

#[test]
fn base__copy__with_column_list__should_parse() {
  assert_tree!(
    "COPY users (id, name) FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'/tmp/data.csv'")))"#
  );
}

#[test]
fn base__copy__subquery_to_file__should_parse() {
  assert_tree!(
    "COPY (SELECT a FROM t) TO '/tmp/out.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "a")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")"))
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (String "'/tmp/out.csv'")))"#
  );
}
