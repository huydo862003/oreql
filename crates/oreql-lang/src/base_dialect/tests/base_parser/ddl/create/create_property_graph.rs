use super::*;

/// CREATE PROPERTY GRAPH minimal form - SQL:2023 PGQ Part 16
#[test]
fn base__create_property_graph__basic__should_parse() {
  assert_tree!(
    "CREATE PROPERTY GRAPH g",
    r#"(CreatePropertyGraphStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g"))"#
  );
}

/// CREATE PROPERTY GRAPH IF NOT EXISTS
#[test]
fn base__create_property_graph__if_not_exists__should_parse() {
  assert_tree!(
    "CREATE PROPERTY GRAPH IF NOT EXISTS g",
    r#"(CreatePropertyGraphStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "g"))"#
  );
}

/// CREATE PROPERTY GRAPH with VERTEX TABLES clause
#[test]
fn base__create_property_graph__vertex_tables__should_parse() {
  assert_tree!(
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person)",
    r#"(CreatePropertyGraphStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (PropertyGraphVertexTablesClause
    (Whitespace " ")
    (KeywordVertex "VERTEX")
    (Whitespace " ")
    (Identifier "TABLES")
    (Whitespace " ")
    (LParen "(")
    (PropertyGraphTableSpec
      (Identifier "Person"))
    (RParen ")")))"#
  );
}

/// CREATE PROPERTY GRAPH vertex table with KEY, LABEL and PROPERTIES clauses
#[test]
fn base__create_property_graph__vertex_table_full__should_parse() {
  assert_tree!(
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person KEY (id) LABEL PersonLabel PROPERTIES ARE ALL COLUMNS)",
    r#"(CreatePropertyGraphStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (PropertyGraphVertexTablesClause
    (Whitespace " ")
    (KeywordVertex "VERTEX")
    (Whitespace " ")
    (Identifier "TABLES")
    (Whitespace " ")
    (LParen "(")
    (PropertyGraphTableSpec
      (Identifier "Person")
      (PropertyGraphKeyClause
        (Whitespace " ")
        (KeywordKey "KEY")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")"))
      (PropertyGraphLabelClause
        (Whitespace " ")
        (KeywordLabel "LABEL")
        (Whitespace " ")
        (Identifier "PersonLabel"))
      (PropertyGraphPropertiesClause
        (Whitespace " ")
        (Identifier "PROPERTIES")
        (Whitespace " ")
        (Identifier "ARE")
        (Whitespace " ")
        (KeywordAll "ALL")
        (Whitespace " ")
        (KeywordColumns "COLUMNS")))
    (RParen ")")))"#
  );
}

/// CREATE PROPERTY GRAPH with both VERTEX TABLES and EDGE TABLES
#[test]
fn base__create_property_graph__vertex_and_edge_tables__should_parse() {
  assert_tree!(
    "CREATE PROPERTY GRAPH g VERTEX TABLES (Person) EDGE TABLES (Knows SOURCE KEY (from_id) REFERENCES Person (id) DESTINATION KEY (to_id) REFERENCES Person (id))",
    r#"(CreatePropertyGraphStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (PropertyGraphVertexTablesClause
    (Whitespace " ")
    (KeywordVertex "VERTEX")
    (Whitespace " ")
    (Identifier "TABLES")
    (Whitespace " ")
    (LParen "(")
    (PropertyGraphTableSpec
      (Identifier "Person"))
    (RParen ")"))
  (PropertyGraphEdgeTablesClause
    (Whitespace " ")
    (KeywordEdge "EDGE")
    (Whitespace " ")
    (Identifier "TABLES")
    (Whitespace " ")
    (LParen "(")
    (PropertyGraphTableSpec
      (Identifier "Knows")
      (PropertyGraphSourceKeyClause
        (Whitespace " ")
        (KeywordSource "SOURCE")
        (PropertyGraphKeyClause
          (Whitespace " ")
          (KeywordKey "KEY")
          (Whitespace " ")
          (LParen "(")
          (Identifier "from_id")
          (RParen ")"))
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "Person")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")"))
      (PropertyGraphDestinationKeyClause
        (Whitespace " ")
        (KeywordDestination "DESTINATION")
        (PropertyGraphKeyClause
          (Whitespace " ")
          (KeywordKey "KEY")
          (Whitespace " ")
          (LParen "(")
          (Identifier "to_id")
          (RParen ")"))
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "Person")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")")))
    (RParen ")")))"#
  );
}

/// ALTER PROPERTY GRAPH ADD VERTEX TABLES
#[test]
fn base__alter_property_graph__add_vertex_tables__should_parse() {
  assert_tree!(
    "ALTER PROPERTY GRAPH g ADD VERTEX TABLES (City)",
    r#"(AlterPropertyGraphStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (PropertyGraphVertexTablesClause
    (Whitespace " ")
    (KeywordVertex "VERTEX")
    (Whitespace " ")
    (Identifier "TABLES")
    (Whitespace " ")
    (LParen "(")
    (PropertyGraphTableSpec
      (Identifier "City"))
    (RParen ")")))"#
  );
}

/// ALTER PROPERTY GRAPH DROP VERTEX TABLES
#[test]
fn base__alter_property_graph__drop_vertex_tables__should_parse() {
  assert_tree!(
    "ALTER PROPERTY GRAPH g DROP VERTEX TABLES (City)",
    r#"(AlterPropertyGraphStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordVertex "VERTEX")
  (Whitespace " ")
  (Identifier "TABLES")
  (PropertyGraphVertexTablesClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "City")
    (RParen ")")))"#
  );
}

/// DROP PROPERTY GRAPH basic form
#[test]
fn base__drop_property_graph__basic__should_parse() {
  assert_tree!(
    "DROP PROPERTY GRAPH g",
    r#"(DropPropertyGraphStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (Whitespace " ")
  (Identifier "g"))"#
  );
}

/// DROP PROPERTY GRAPH IF EXISTS with CASCADE
#[test]
fn base__drop_property_graph__if_exists_cascade__should_parse() {
  assert_tree!(
    "DROP PROPERTY GRAPH IF EXISTS g CASCADE",
    r#"(DropPropertyGraphStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (KeywordGraph "GRAPH")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "g")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
