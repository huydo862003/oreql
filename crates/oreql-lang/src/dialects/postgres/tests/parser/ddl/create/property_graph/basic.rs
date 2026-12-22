use super::*;

/// CREATE PROPERTY GRAPH minimal form - SQL:2023 PGQ Part 16
#[test]
fn postgres__create_property_graph__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROPERTY GRAPH g",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "PROPERTY")
  (Whitespace " ")
  (Identifier "GRAPH")
  (Whitespace " ")
  (Identifier "g"))"#
  );
}

/// CREATE PROPERTY GRAPH IF NOT EXISTS
#[test]
fn postgres__create_property_graph__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROPERTY GRAPH IF NOT EXISTS g",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "PROPERTY")
  (Whitespace " ")
  (Identifier "GRAPH")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (Whitespace " ")
  (Identifier "g"))"#
  );
}

/// CREATE PROPERTY GRAPH with VERTEX TABLES clause
#[test]
fn postgres__create_property_graph__vertex_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person)",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "PROPERTY")
  (Whitespace " ")
  (Identifier "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (Identifier "VERTEX")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "Person")
  (RParen ")"))"#
  );
}

/// CREATE PROPERTY GRAPH vertex table with KEY, LABEL and PROPERTIES clauses
#[test]
fn postgres__create_property_graph__vertex_table_full__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person KEY (id) LABEL PersonLabel PROPERTIES ARE ALL COLUMNS)",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "PROPERTY")
  (Whitespace " ")
  (Identifier "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (Identifier "VERTEX")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "Person")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (RParen ")")
  (Whitespace " ")
  (KeywordLabel "LABEL")
  (Whitespace " ")
  (Identifier "PersonLabel")
  (Whitespace " ")
  (Identifier "PROPERTIES")
  (Whitespace " ")
  (Identifier "ARE")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (Identifier "COLUMNS")
  (RParen ")"))"#
  );
}

/// CREATE PROPERTY GRAPH with both VERTEX TABLES and EDGE TABLES
#[test]
fn postgres__create_property_graph__vertex_and_edge_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person) EDGE TABLES (Knows SOURCE KEY (from_id) REFERENCES Person (id) DESTINATION KEY (to_id) REFERENCES Person (id))",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "PROPERTY")
  (Whitespace " ")
  (Identifier "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (Identifier "VERTEX")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "Person")
  (RParen ")")
  (Whitespace " ")
  (Identifier "EDGE")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "Knows")
  (Whitespace " ")
  (KeywordSource "SOURCE")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (LParen "(")
  (Identifier "from_id")
  (RParen ")")
  (Whitespace " ")
  (KeywordReferences "REFERENCES")
  (Whitespace " ")
  (Identifier "Person")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (RParen ")")
  (Whitespace " ")
  (Identifier "DESTINATION")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (LParen "(")
  (Identifier "to_id")
  (RParen ")")
  (Whitespace " ")
  (KeywordReferences "REFERENCES")
  (Whitespace " ")
  (Identifier "Person")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (RParen ")")
  (RParen ")"))"#
  );
}

/// ALTER PROPERTY GRAPH ADD VERTEX TABLES
#[test]
fn postgres__alter_property_graph__add_vertex_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER PROPERTY GRAPH g ADD VERTEX TABLES (City)",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "PROPERTY")
    (Whitespace " ")
    (Identifier "GRAPH")
    (Whitespace " ")
    (Identifier "g")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (Identifier "VERTEX")
    (Whitespace " ")
    (KeywordTables "TABLES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "City")
    (RParen ")")))"#
  );
}

/// ALTER PROPERTY GRAPH DROP VERTEX TABLES
#[test]
fn postgres__alter_property_graph__drop_vertex_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER PROPERTY GRAPH g DROP VERTEX TABLES (City)",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "PROPERTY")
    (Whitespace " ")
    (Identifier "GRAPH")
    (Whitespace " ")
    (Identifier "g")
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (Identifier "VERTEX")
    (Whitespace " ")
    (KeywordTables "TABLES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "City")
    (RParen ")")))"#
  );
}

/// DROP PROPERTY GRAPH basic form
#[test]
fn postgres__drop_property_graph__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP PROPERTY GRAPH g",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "PROPERTY")
    (Whitespace " ")
    (Identifier "GRAPH")
    (Whitespace " ")
    (Identifier "g")))"#
  );
}

/// DROP PROPERTY GRAPH IF EXISTS with CASCADE
#[test]
fn postgres__drop_property_graph__if_exists_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP PROPERTY GRAPH IF EXISTS g CASCADE",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "PROPERTY")
    (Whitespace " ")
    (Identifier "GRAPH")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "g")
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
