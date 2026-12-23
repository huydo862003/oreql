//! Set operation parsing: UNION, INTERSECT, EXCEPT, and CORRESPONDING clause

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

use super::DmlQueryConfig;

impl ParserContext<'_> {
  /// Wrap trailing `UNION`, `INTERSECT`, or `EXCEPT` chains (plus trailing `ORDER BY`/`LIMIT`/`OFFSET`/`FETCH`) starting at `checkpoint`
  #[inline]
  pub(super) fn parse_trailing_set_operations<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &DmlQueryConfig,
  ) {
    while matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordUnion
        | OreqlSyntaxKind::KeywordIntersect
        | OreqlSyntaxKind::KeywordExcept
        | OreqlSyntaxKind::KeywordMinus
    ) {
      let node_kind = match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordUnion => OreqlSyntaxKind::UnionExpression,
        OreqlSyntaxKind::KeywordIntersect => OreqlSyntaxKind::IntersectExpression,
        // MINUS is Oracle's dialect-specific synonym for EXCEPT
        _ => OreqlSyntaxKind::ExceptExpression,
      };
      self.builder.start_node_at(checkpoint);
      self.eat_next_significant_token::<D>(); // UNION / INTERSECT / EXCEPT
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordDistinct
      ) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
      }
      self.parse_dispatch::<D>(config.set_operation_modifiers);
      self.parse_query_primary::<D>();
      // Trailing ORDER BY / LIMIT / OFFSET / FETCH / FOR UPDATE applying to the combined set operation
      self.parse_dispatch::<D>(config.set_operation_post_clauses);
      self.builder.finish_node(node_kind);
    }
  }

  /// [Dispatch handler] Parse `CORRESPONDING [BY (col, ...)]` - ISO SQL F301
  /// Specifies that set operation columns are matched by name rather than position
  pub fn parse_corresponding_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCorresponding));
    self.eat_next_significant_token::<D>(); // CORRESPONDING
    // Optional BY (col_list)
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordBy) && self.eat_if::<D>(OreqlSyntaxKind::LParen) {
      loop {
        if self
          .next_significant_kind::<D>()
          .is_can_be_identifier_group()
        {
          D::parse_identifier(self);
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.eat_if::<D>(OreqlSyntaxKind::RParen);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CorrespondingClause);
  }
}
