use crate::OreqlSyntaxKind;
use crate::base_dialect::{DataTypeConfig, DialectParser, ParserContext};
use crate::dialects::BigqueryDialect;

/// [Backbone handler] Parse BigQuery data types, including `ANY TYPE` wildcard
///
/// `ANY TYPE` is a 2-token compound type used in BigQuery templated UDF parameter lists
pub fn parse_bigquery_data_type(context: &mut ParserContext<'_>) {
  let config = BigqueryDialect::parser_config();
  if context.next_significant_kind::<BigqueryDialect>() == OreqlSyntaxKind::KeywordAny
    && context
      .peek_nth_significant_token::<BigqueryDialect>(1)
      .kind
      == OreqlSyntaxKind::KeywordType
  {
    context.builder.start_node();
    context.eat_next_significant_token::<BigqueryDialect>(); // ANY
    context.eat_next_significant_token::<BigqueryDialect>(); // TYPE
    context.builder.finish_node(OreqlSyntaxKind::DataType);
    return;
  }
  context.parse_data_type::<BigqueryDialect>(&DataTypeConfig {
    data_type_keywords: &config.data_type_keywords,
    nested_type_keywords: &config.nested_type_keywords,
    struct_type_keywords: &config.struct_type_keywords,
    allowed_unquoted: &config.allowed_unquoted_identifier_tokens,
    postfix_modifiers: &config.data_type_postfix_modifiers,
    allow_space_separated_struct_fields: config.allow_space_separated_struct_fields,
  });
}

/// [Dispatch handler] Parse BigQuery data type parameters:
/// `OBJECT(name TYPE, ...)` uses struct-field (name TYPE) pairs inside parentheses
pub fn parse_bigquery_data_type_parameters(
  context: &mut ParserContext<'_>,
  type_kind: OreqlSyntaxKind,
) {
  if type_kind == OreqlSyntaxKind::KeywordObject {
    // OBJECT(field_name TYPE, ...): same as ROW(...) in Trino
    context.builder.start_node();
    context.eat_next_significant_token::<BigqueryDialect>(); // (
    if !context.is_at_significant_kind::<BigqueryDialect>(OreqlSyntaxKind::RParen) {
      BigqueryDialect::parse_struct_type_field(context);
      while context.eat_if::<BigqueryDialect>(OreqlSyntaxKind::Comma) {
        BigqueryDialect::parse_struct_type_field(context);
      }
    }
    context.expect::<BigqueryDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::DataTypeParameter);
  } else {
    context.parse_data_type_parameters::<BigqueryDialect>(type_kind);
  }
}
