use crate::dialects::parse::DialectParser;
use crate::dialects::parse::DialectParserConfig;
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxKindSet;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// Check if a token kind can be used as an identifier
  #[inline]
  pub fn is_identifier(kind: OreqlSyntaxKind, allowed: &SyntaxKindSet) -> bool {
    kind == OreqlSyntaxKind::Identifier || allowed.contains(kind)
  }

  /// Parse a dotted name reference, e.g `a.b.c`
  fn parse_reference<D: DialectParser>(
    &mut self,
    allowed: &SyntaxKindSet,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node(node_kind);
    let kind = D::peek_next_significant_token(self).kind;
    if Self::is_identifier(kind, allowed) {
      D::eat_next_significant_token(self);
      while D::peek_next_significant_token(self).kind == OreqlSyntaxKind::Dot {
        D::eat_next_significant_token(self);
        let after_dot_kind = D::peek_next_significant_token(self).kind;
        if Self::is_identifier(after_dot_kind, allowed) {
          D::eat_next_significant_token(self);
        } else {
          let start = D::peek_next_significant_token(self)
            .string
            .start_byte_offset;
          let end = D::peek_next_significant_token(self).string.end_byte_offset;
          self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
          break;
        }
      }
    } else {
      let start = D::peek_next_significant_token(self)
        .string
        .start_byte_offset;
      let end = D::peek_next_significant_token(self).string.end_byte_offset;
      self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
    }
    self.builder.finish_node(node_kind);
  }

  /// Parse a dotted table reference, e.g `db.schema.table`
  #[inline]
  pub fn parse_table_reference<D: DialectParser>(&mut self, config: &DialectParserConfig<D>) {
    self.parse_reference::<D>(
      &config.allowed_unquoted_identifier_tokens,
      OreqlSyntaxKind::TableReference,
    );
  }
}
