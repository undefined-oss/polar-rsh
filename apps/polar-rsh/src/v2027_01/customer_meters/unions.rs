//! Union types of the `customer_meters` resource.
/// A union type of the `customer_meters` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum CustomerMetersCreditsRequestUnion {
    CustomerMeterCreditsIdCreate(
        crate::v2027_01::customer_meters::types::CustomerMeterCreditsIdCreate,
    ),
    CustomerMeterCreditsExternalIdCreate(
        crate::v2027_01::customer_meters::types::CustomerMeterCreditsExternalIdCreate,
    ),
}
impl<'de> serde::Deserialize<'de> for CustomerMetersCreditsRequestUnion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let mut matched = None;
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::customer_meters::types::CustomerMeterCreditsIdCreate,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "CustomerMetersCreditsRequestUnion"
                )));
            }
            matched = Some(Self::CustomerMeterCreditsIdCreate(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::customer_meters::types::CustomerMeterCreditsExternalIdCreate,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "CustomerMetersCreditsRequestUnion"
                )));
            }
            matched = Some(Self::CustomerMeterCreditsExternalIdCreate(payload));
        }
        matched.ok_or_else(|| {
            serde::de::Error::custom(concat!(
                "no matching oneOf variant for ",
                "CustomerMetersCreditsRequestUnion"
            ))
        })
    }
}
