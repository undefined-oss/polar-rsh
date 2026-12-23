//! Type aliases of the `common` resource.
/// A type alias shared across resources.
pub type AggregateField = crate::v2026_04::common::newtypes::AggregateFieldValue;
/// A type alias shared across resources.
pub type MetadataOutputType = std::collections::BTreeMap<
    String,
    crate::v2026_04::common::unions::MetadataOutputTypeAdditionalPropertiesUnion,
>;
/// A type alias shared across resources.
pub type MetadataQuery = Option<
    std::collections::BTreeMap<
        String,
        crate::v2026_04::common::unions::MetadataQueryAnyOf0AdditionalPropertiesUnion,
    >,
>;
