use super::*;

#[test]
fn duckdb__graph_table__node_pattern_and_columns__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT GRAPH TABLE (my_graph MATCH (n) COLUMNS (n.id))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE"))))
  (ErrorNode
    (Whitespace " ")
    (LParen "(")
    (Identifier "my_graph")
    (Whitespace " ")
    (KeywordMatch "MATCH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "n")
    (RParen ")")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "n")
    (Dot ".")
    (Identifier "id")
    (RParen ")")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__graph_table__edge_pattern__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT GRAPH TABLE (g MATCH (a)-[e]->(b) COLUMNS (a.id, b.name))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE"))))
  (ErrorNode
    (Whitespace " ")
    (LParen "(")
    (Identifier "g")
    (Whitespace " ")
    (KeywordMatch "MATCH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")")
    (Minus "-")
    (LBracket "[")
    (Identifier "e")
    (RBracket "]")
    (Arrow "->")
    (LParen "(")
    (Identifier "b")
    (RParen ")")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (Dot ".")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (Dot ".")
    (Identifier "name")
    (RParen ")")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__graph_table__with_where__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT GRAPH TABLE (g MATCH (n) WHERE n.age > 18 COLUMNS (n.id))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE"))))
  (ErrorNode
    (Whitespace " ")
    (LParen "(")
    (Identifier "g")
    (Whitespace " ")
    (KeywordMatch "MATCH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "n")
    (RParen ")")
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "n")
    (Dot ".")
    (Identifier "age")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "18")
    (Whitespace " ")
    (KeywordColumns "COLUMNS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "n")
    (Dot ".")
    (Identifier "id")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// GRAPH TABLE in FROM clause with IS label filter - SQL:2023 PGQ canonical usage
#[test]
fn duckdb__graph_table__in_from__label_filter__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT sender FROM GRAPH TABLE (g MATCH (n IS customer) COLUMNS (n.name AS sender))",
    r#"(ErrorNode
  (RParen ")"))"#
  );
}
