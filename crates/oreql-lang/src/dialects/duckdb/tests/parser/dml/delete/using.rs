use super::*;

#[test]
fn duckdb__delete__using__aliased__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DELETE FROM t USING other o WHERE t.id = o.t_id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (UsingClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "other")
        (Whitespace " ")
        (Identifier "o"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "o")
        (Dot ".")
        (Identifier "t_id")))))"#
  );
}

#[test]
fn duckdb__delete__using__multi_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DELETE FROM t USING a, b WHERE t.a_id = a.id AND t.b_id = b.id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (UsingClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (TableExpression
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "a_id"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "a")
          (Dot ".")
          (Identifier "id")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "b_id"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "b")
          (Dot ".")
          (Identifier "id"))))))"#
  );
}

#[test]
fn duckdb__delete__using__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DELETE FROM t USING other WHERE t.id = other.t_id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (UsingClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (TableExpression
      (Whitespace " ")
      (Identifier "other")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "other")
        (Dot ".")
        (Identifier "t_id")))))"#
  );
}
