//! Query statement entry-points: DML query dispatch, WITH CTE routing, and query primary arms

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

use super::{DmlQueryConfig, WithStatementConfig};

impl ParserContext<'_> {
  /// [Backbone] Parse a `WITH ...` CTE-prefixed DML statement (`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`)
  pub fn parse_with_statement<D: DialectParser>(&mut self, config: &WithStatementConfig) {
    let checkpoint = self.builder.checkpoint();
    // Leading WITH clause
    D::parse_with_clause(self);
    // Following DML statement sharing the WITH clause at `checkpoint`
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordInsert | OreqlSyntaxKind::KeywordReplace => {
        self.parse_insert_body_at::<D>(checkpoint, &config.insert);
      }
      OreqlSyntaxKind::KeywordUpdate => {
        self.parse_update_body_at::<D>(checkpoint, &config.update);
      }
      OreqlSyntaxKind::KeywordDelete => {
        self.parse_delete_body_at::<D>(checkpoint, &config.delete);
      }
      OreqlSyntaxKind::KeywordMerge => {
        self.parse_merge_body_at::<D>(checkpoint, &config.merge);
      }
      _ => {
        self.parse_select_body_at::<D>(checkpoint, &config.select);
        self.parse_trailing_set_operations::<D>(checkpoint, &config.query);
      }
    }
    D::parse_dml_query_postfix(self, checkpoint);
  }

  /// [Backbone] Parse a query statement (`SELECT`, `WITH ...`, `VALUES`, `FROM ...`, `(...)`) followed by optional set operations
  pub fn parse_dml_query_statement<D: DialectParser>(&mut self, config: &DmlQueryConfig) {
    let kind = self.next_significant_kind::<D>();
    let set_operation_checkpoint = self.builder.checkpoint();
    if kind == OreqlSyntaxKind::KeywordWith {
      D::parse_with_statement(self);
      return;
    }
    self.parse_query_primary::<D>();
    self.parse_trailing_set_operations::<D>(set_operation_checkpoint, config);
    D::parse_dml_query_postfix(self, set_operation_checkpoint);
  }

  /// Parse a single query arm (`SELECT ...`, `FROM ...`, `VALUES ...`, or `(query)`) without consuming trailing set operations
  pub(crate) fn parse_query_primary<D: DialectParser>(&mut self) {
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordFrom => D::parse_select(self),
      OreqlSyntaxKind::KeywordValues => {
        self.builder.start_node();
        D::parse_values_clause(self);
        self.parse_dispatch::<D>(&D::parser_config().set_operation_post_clauses);
        self.builder.finish_node(OreqlSyntaxKind::SelectStatement);
      }
      OreqlSyntaxKind::KeywordTable => D::parse_table_statement(self),
      OreqlSyntaxKind::LParen => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // (
        D::parse_dml_query_statement(self);
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self
          .builder
          .finish_node(OreqlSyntaxKind::SubqueryExpression);
      }
      _ => D::parse_select(self),
    }
  }
}
