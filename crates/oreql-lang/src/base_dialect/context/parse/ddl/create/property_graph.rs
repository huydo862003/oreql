use crate::OreqlDiagnosticKind::ExpectedToken;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE PROPERTY GRAPH [IF NOT EXISTS] name [VERTEX TABLES (...)] [EDGE TABLES (...)]`
  ///
  /// SQL:2023 PGQ Part 16 Property Graph DDL
  #[inline]
  pub fn parse_create_property_graph<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // PROPERTY
    self.eat_next_significant_token::<D>(); // GRAPH
    if self.next_significant_kind::<D>() == KeywordIf {
      self.parse_if_not_exists_clause::<D>();
    }
    D::parse_name_reference(self);
    if self.next_significant_kind::<D>() == KeywordVertex {
      self.parse_property_graph_vertex_tables::<D>();
    }
    if self.next_significant_kind::<D>() == KeywordEdge {
      self.parse_property_graph_edge_tables::<D>();
    }
    self.builder.finish_node(CreatePropertyGraphStatement);
  }

  /// [Backbone] Parse `PROPERTY GRAPH name { ADD | DROP } { VERTEX | EDGE } TABLES (...)`
  ///
  /// Called after ALTER was consumed by `parse_alter`, closes that outer node
  /// SQL:2023 PGQ Part 16
  #[inline]
  pub fn parse_alter_property_graph<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // PROPERTY
    self.eat_next_significant_token::<D>(); // GRAPH
    D::parse_name_reference(self);
    loop {
      let kind = self.next_significant_kind::<D>();
      if kind == KeywordAdd {
        self.eat_next_significant_token::<D>(); // ADD
        if self.next_significant_kind::<D>() == KeywordVertex {
          self.parse_property_graph_vertex_tables::<D>();
        } else if self.next_significant_kind::<D>() == KeywordEdge {
          self.parse_property_graph_edge_tables::<D>();
        } else {
          break;
        }
      } else if kind == KeywordDrop {
        self.eat_next_significant_token::<D>(); // DROP
        if self.next_significant_kind::<D>() == KeywordVertex {
          self.eat_next_significant_token::<D>(); // VERTEX
          self.eat_next_significant_token::<D>(); // TABLES
          self.builder.start_node();
          self.expect::<D>(LParen, ExpectedToken { expected: "(" });
          self.parse_comma_separated_identifiers::<D>();
          self.expect::<D>(RParen, ExpectedToken { expected: ")" });
          self.builder.finish_node(PropertyGraphVertexTablesClause);
        } else if self.next_significant_kind::<D>() == KeywordEdge {
          self.eat_next_significant_token::<D>(); // EDGE
          self.eat_next_significant_token::<D>(); // TABLES
          self.builder.start_node();
          self.expect::<D>(LParen, ExpectedToken { expected: "(" });
          self.parse_comma_separated_identifiers::<D>();
          self.expect::<D>(RParen, ExpectedToken { expected: ")" });
          self.builder.finish_node(PropertyGraphEdgeTablesClause);
        } else {
          break;
        }
      } else {
        break;
      }
    }
    self.builder.finish_node(AlterPropertyGraphStatement);
  }

  /// [Backbone] Parse `PROPERTY GRAPH [IF EXISTS] name [CASCADE | RESTRICT]`
  ///
  /// Called after DROP was consumed by `parse_drop`, closes that outer node
  /// SQL:2023 PGQ Part 16
  #[inline]
  pub fn parse_drop_property_graph<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // PROPERTY
    self.eat_next_significant_token::<D>(); // GRAPH
    if self.next_significant_kind::<D>() == KeywordIf {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_name_reference(self);
    if matches!(
      self.next_significant_kind::<D>(),
      KeywordCascade | KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self.builder.finish_node(DropPropertyGraphStatement);
  }

  fn parse_property_graph_vertex_tables<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // VERTEX
    self.eat_next_significant_token::<D>(); // TABLES
    self.expect::<D>(LParen, ExpectedToken { expected: "(" });
    self.parse_property_graph_table_spec::<D>();
    while self.eat_if::<D>(Comma) {
      self.parse_property_graph_table_spec::<D>();
    }
    self.expect::<D>(RParen, ExpectedToken { expected: ")" });
    self.builder.finish_node(PropertyGraphVertexTablesClause);
  }

  fn parse_property_graph_edge_tables<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // EDGE
    self.eat_next_significant_token::<D>(); // TABLES
    self.expect::<D>(LParen, ExpectedToken { expected: "(" });
    self.parse_property_graph_edge_table_spec::<D>();
    while self.eat_if::<D>(Comma) {
      self.parse_property_graph_edge_table_spec::<D>();
    }
    self.expect::<D>(RParen, ExpectedToken { expected: ")" });
    self.builder.finish_node(PropertyGraphEdgeTablesClause);
  }

  fn parse_property_graph_table_spec<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_name_reference(self);
    if self.next_significant_kind::<D>() == KeywordKey {
      self.parse_property_graph_key_clause::<D>();
    }
    if self.next_significant_kind::<D>() == KeywordLabel {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // LABEL
      D::parse_name_reference(self);
      self.builder.finish_node(PropertyGraphLabelClause);
    }
    self.parse_property_graph_properties::<D>();
    self.builder.finish_node(PropertyGraphTableSpec);
  }

  fn parse_property_graph_edge_table_spec<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_name_reference(self);
    if self.next_significant_kind::<D>() == KeywordKey {
      self.parse_property_graph_key_clause::<D>();
    }
    if self.next_significant_kind::<D>() == KeywordSource {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // SOURCE
      self.parse_property_graph_key_clause::<D>(); // KEY (cols)
      self.eat_if::<D>(KeywordReferences);
      D::parse_name_reference(self);
      if self.next_significant_kind::<D>() == LParen {
        self.eat_next_significant_token::<D>(); // (
        self.parse_comma_separated_identifiers::<D>();
        self.eat_if::<D>(RParen);
      }
      self.builder.finish_node(PropertyGraphSourceKeyClause);
    }
    if self.next_significant_kind::<D>() == KeywordDestination {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // DESTINATION
      self.parse_property_graph_key_clause::<D>(); // KEY (cols)
      self.eat_if::<D>(KeywordReferences);
      D::parse_name_reference(self);
      if self.next_significant_kind::<D>() == LParen {
        self.eat_next_significant_token::<D>(); // (
        self.parse_comma_separated_identifiers::<D>();
        self.eat_if::<D>(RParen);
      }
      self.builder.finish_node(PropertyGraphDestinationKeyClause);
    }
    if self.next_significant_kind::<D>() == KeywordLabel {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // LABEL
      D::parse_name_reference(self);
      self.builder.finish_node(PropertyGraphLabelClause);
    }
    self.parse_property_graph_properties::<D>();
    self.builder.finish_node(PropertyGraphTableSpec);
  }

  fn parse_property_graph_key_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // KEY
    self.expect::<D>(LParen, ExpectedToken { expected: "(" });
    self.parse_comma_separated_identifiers::<D>();
    self.expect::<D>(RParen, ExpectedToken { expected: ")" });
    self.builder.finish_node(PropertyGraphKeyClause);
  }

  /// Parse `PROPERTIES ARE ALL COLUMNS | NO PROPERTIES | PROPERTIES (col [, ...])` clause
  fn parse_property_graph_properties<D: DialectParser>(&mut self) {
    let kind = self.next_significant_kind::<D>();
    // PROPERTIES is plural and not tokenized as a keyword, matched by text
    if kind == KeywordProperty || kind.is_can_be_identifier_group() {
      let text = self.peek_next_significant_token::<D>().string;
      let text_bytes = text.get(self.string_pool);
      if text_bytes.eq_ignore_ascii_case(b"PROPERTIES") {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // PROPERTIES
        if self
          .next_significant_kind::<D>()
          .is_can_be_identifier_group()
        {
          self.eat_next_significant_token::<D>(); // ARE
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>(); // ALL
          }
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>(); // COLUMNS
          }
        } else if self.next_significant_kind::<D>() == LParen {
          self.eat_next_significant_token::<D>(); // (
          self.parse_comma_separated_identifiers::<D>();
          self.eat_if::<D>(RParen);
        }
        self.builder.finish_node(PropertyGraphPropertiesClause);
      }
    }
    // NO PROPERTIES
    if self.next_significant_kind::<D>() == KeywordNo {
      let next_next = self.peek_nth_significant_token::<D>(2).kind;
      if next_next.is_can_be_identifier_group() {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // NO
        self.eat_next_significant_token::<D>(); // PROPERTIES
        self.builder.finish_node(PropertyGraphPropertiesClause);
      }
    }
  }
}
