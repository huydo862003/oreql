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
    D::eat_next_significant_token(self); // CONSTRAINT
    D::parse_identifier(self);
    if let Some((parse_fn, _)) = self.match_trie_prefix_at::<D, _>(config.constraints, 0) {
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
    D::eat_next_significant_token(self); // PRIMARY KEY
    self.parse_parenthesized_column_list::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// Parse table-level `UNIQUE [KEY|INDEX] [name] (<cols>)`
  #[inline]
  pub fn parse_table_unique_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::UniqueConstraint);
    D::eat_next_significant_token(self); // UNIQUE
    if matches!(
      D::peek_next_significant_token(self).kind,
      OreqlSyntaxKind::KeywordKey | OreqlSyntaxKind::KeywordIndex
    ) {
      D::eat_next_significant_token(self);
    }
    // Optional index/constraint name before `(`
    if D::peek_next_significant_token(self).kind != OreqlSyntaxKind::LParen {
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
    D::eat_next_significant_token(self); // FOREIGN KEY
    // Optional constraint name before `(` (MySQL)
    if D::peek_next_significant_token(self).kind != OreqlSyntaxKind::LParen {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordReferences {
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
    D::eat_next_significant_token(self); // CHECK
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::CheckConstraint);
  }

  /// Parse inline `INDEX | KEY [name] (<cols>)` inside `CREATE TABLE (...)`
  #[inline]
  pub fn parse_table_index_definition<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::IndexDefinition);
    D::eat_next_significant_token(self); // INDEX / KEY
    if D::peek_next_significant_token(self).kind != OreqlSyntaxKind::LParen {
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
    D::eat_next_significant_token(self); // REFERENCES
    D::parse_table_reference(self);
    if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::LParen {
      self.parse_parenthesized_column_list::<D>();
    }
    while D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordOn {
      D::eat_next_significant_token(self); // ON
      if matches!(
        D::peek_next_significant_token(self).kind,
        OreqlSyntaxKind::KeywordDelete | OreqlSyntaxKind::KeywordUpdate
      ) {
        D::eat_next_significant_token(self); // DELETE / UPDATE
      }
      match D::peek_next_significant_token(self).kind {
        OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict => {
          D::eat_next_significant_token(self);
        }
        OreqlSyntaxKind::KeywordNo => {
          D::eat_next_significant_token(self); // NO
          if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::Identifier {
            D::eat_next_significant_token(self); // ACTION
          }
        }
        OreqlSyntaxKind::KeywordSet => {
          D::eat_next_significant_token(self); // SET
          if matches!(
            D::peek_next_significant_token(self).kind,
            OreqlSyntaxKind::KeywordNull | OreqlSyntaxKind::KeywordDefault
          ) {
            D::eat_next_significant_token(self);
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
    if D::peek_next_significant_token(self).kind != OreqlSyntaxKind::LParen {
      return;
    }
    D::eat_next_significant_token(self); // (
    while !matches!(
      D::peek_next_significant_token(self).kind,
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      D::parse_identifier(self);
      // Optional prefix length, e.g `col(10)` in MySQL indexes
      if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::LParen {
        D::eat_next_significant_token(self); // (
        D::parse_expression(self);
        if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::RParen {
          D::eat_next_significant_token(self); // )
        }
      }
      // Optional sort direction `ASC` / `DESC`
      if matches!(
        D::peek_next_significant_token(self).kind,
        OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
      ) {
        D::eat_next_significant_token(self);
      }
      if !matches!(
        D::peek_next_significant_token(self).kind,
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_column_list_item::<D>();
      }
      if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::Comma {
        D::eat_next_significant_token(self);
      } else {
        break;
      }
    }
    let close = D::peek_next_significant_token(self);
    let close_kind = close.kind;
    let close_start = close.string.start_byte_offset;
    let close_end = close.string.end_byte_offset;
    if close_kind == OreqlSyntaxKind::RParen {
      D::eat_next_significant_token(self); // )
    } else {
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        close_start,
        close_end,
      );
    }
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
