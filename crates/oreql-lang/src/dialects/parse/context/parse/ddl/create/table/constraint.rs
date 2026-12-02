use oreql_utils::TrieMap;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// Parse `CONSTRAINT <name> <table_constraint>`
  #[inline]
  pub fn parse_table_named_constraint<D: DialectParser>(
    &mut self,
    config: &TableConstraintsConfig,
  ) {
    self.builder.start_node(OreqlSyntaxKind::NamedConstraint);
    self.eat_next_significant_token::<D>(); // CONSTRAINT
    D::parse_identifier(self);
    if let Some((parse_fn, _)) = self.walk_trie_prefix_from::<D, _>(config.constraints, 0) {
      parse_fn(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::NamedConstraint);
  }

  /// Parse table-level `PRIMARY KEY (<cols>)`
  #[inline]
  pub fn parse_table_primary_key_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::PrimaryKeyConstraint);
    self.eat_next_significant_token::<D>(); // PRIMARY KEY
    self.parse_parenthesized_column_list::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// Parse table-level `UNIQUE [KEY|INDEX] [name] (<cols>)`
  #[inline]
  pub fn parse_table_unique_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::UniqueConstraint);
    self.eat_next_significant_token::<D>(); // UNIQUE
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordKey | OreqlSyntaxKind::KeywordIndex
    ) {
      self.eat_next_significant_token::<D>();
    }
    // Optional index/constraint name before `(`
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    self.builder.finish_node(OreqlSyntaxKind::UniqueConstraint);
  }

  /// Parse table-level `FOREIGN KEY [name] (<cols>) REFERENCES <table> [(cols)] [ON ...]`
  #[inline]
  pub fn parse_table_foreign_key_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::ForeignKeyConstraint);
    self.eat_next_significant_token::<D>(); // FOREIGN KEY
    // Optional constraint name before `(` (MySQL)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferences) {
      self.parse_references_constraint::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ForeignKeyConstraint);
  }

  /// Parse table-level `CHECK (<expr>)`
  #[inline]
  pub fn parse_table_check_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::CheckConstraint);
    self.eat_next_significant_token::<D>(); // CHECK
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::CheckConstraint);
  }

  /// Parse inline `INDEX | KEY [name] (<cols>)` inside `CREATE TABLE (...)`
  #[inline]
  pub fn parse_table_index_definition<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::IndexDefinition);
    self.eat_next_significant_token::<D>(); // INDEX / KEY
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    self.builder.finish_node(OreqlSyntaxKind::IndexDefinition);
  }

  /// Parse `REFERENCES table [(cols)] [ON DELETE|UPDATE action]...`
  pub(super) fn parse_references_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::ReferencesConstraint);
    self.eat_next_significant_token::<D>(); // REFERENCES
    D::parse_table_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_list::<D>();
    }
    while self.eat_if::<D>(OreqlSyntaxKind::KeywordOn) {
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordDelete | OreqlSyntaxKind::KeywordUpdate
      ) {
        self.eat_next_significant_token::<D>(); // DELETE / UPDATE
      }
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict => {
          self.eat_next_significant_token::<D>();
        }
        OreqlSyntaxKind::KeywordNo => {
          self.eat_next_significant_token::<D>(); // NO
          self.eat_if::<D>(OreqlSyntaxKind::Identifier); // ACTION
        }
        OreqlSyntaxKind::KeywordSet => {
          self.eat_next_significant_token::<D>(); // SET
          if matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::KeywordNull | OreqlSyntaxKind::KeywordDefault
          ) {
            self.eat_next_significant_token::<D>();
          }
        }
        _ => break,
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ReferencesConstraint);
  }

  /// Parse a parenthesized column list `(col1 [ASC|DESC], col2, ...)`
  pub(super) fn parse_parenthesized_column_list<D: DialectParser>(&mut self) {
    if !self.eat_if::<D>(OreqlSyntaxKind::LParen) {
      return;
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      D::parse_identifier(self);
      // Optional prefix length, e.g `col(10)` in MySQL indexes
      if self.eat_if::<D>(OreqlSyntaxKind::LParen) {
        D::parse_expression(self);
        self.eat_if::<D>(OreqlSyntaxKind::RParen);
      }
      // Optional sort direction `ASC` / `DESC`
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
      ) {
        self.eat_next_significant_token::<D>();
      }
      if !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_column_list_item::<D>();
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Synchronize past unexpected tokens inside a parenthesized column list until `,` or `)`
  #[inline]
  fn synchronize_column_list_item<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(OreqlDiagnosticKind::UnexpectedToken, |kind| {
      matches!(kind, OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen)
    });
  }
}

/* Per-method config wrapper */

pub struct TableConstraintsConfig<'a> {
  pub constraints: &'a TrieMap<OreqlSyntaxKind, fn(&mut ParserContext<'_>)>,
}
