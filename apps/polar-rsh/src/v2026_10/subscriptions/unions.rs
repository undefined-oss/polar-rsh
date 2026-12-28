//! Union types of the `subscriptions` resource.
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomerSubscriptionUpdate {
    CustomerSubscriptionUpdateProduct(
        crate::v2026_10::subscriptions::types::CustomerSubscriptionUpdateProduct,
    ),
    CustomerSubscriptionUpdateSeats(
        crate::v2026_10::subscriptions::types::CustomerSubscriptionUpdateSeats,
    ),
    CustomerSubscriptionUpdateUnits(
        crate::v2026_10::subscriptions::types::CustomerSubscriptionUpdateUnits,
    ),
    CustomerSubscriptionCancel(crate::v2026_10::subscriptions::types::CustomerSubscriptionCancel),
    CustomerSubscriptionPause(crate::v2026_10::subscriptions::types::CustomerSubscriptionPause),
    CustomerSubscriptionResume(crate::v2026_10::subscriptions::types::CustomerSubscriptionResume),
    CustomerSubscriptionUpdateClear(
        crate::v2026_10::subscriptions::types::CustomerSubscriptionUpdateClear,
    ),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCreateCustomerMetadataAdditionalPropertiesUnion {
    String(crate::v2026_10::subscriptions::newtypes::SubscriptionCreateCustomerMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCreateExternalCustomerMetadataAdditionalPropertiesUnion {
    String(
        crate::v2026_10::subscriptions::newtypes::SubscriptionCreateExternalCustomerMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCustomFieldDataAdditionalPropertiesUnion {
    String(String),
    Integer(i64),
    Boolean(bool),
    String4(jiff::Timestamp),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum SubscriptionDiscountAnyOf0Union {
    DiscountFixedOnceForeverDurationBase(
        crate::v2026_10::common::types::DiscountFixedOnceForeverDurationBase,
    ),
    DiscountFixedRepeatDurationBase(
        crate::v2026_10::common::types::DiscountFixedRepeatDurationBase,
    ),
    DiscountPercentageOnceForeverDurationBase(
        crate::v2026_10::common::types::DiscountPercentageOnceForeverDurationBase,
    ),
    DiscountPercentageRepeatDurationBase(
        crate::v2026_10::common::types::DiscountPercentageRepeatDurationBase,
    ),
}
impl<'de> serde::Deserialize<'de> for SubscriptionDiscountAnyOf0Union {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let mut matched = None;
        if let Ok(payload) = serde_json::from_value::<
            crate::v2026_10::common::types::DiscountFixedOnceForeverDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountFixedOnceForeverDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2026_10::common::types::DiscountFixedRepeatDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountFixedRepeatDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2026_10::common::types::DiscountPercentageOnceForeverDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountPercentageOnceForeverDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2026_10::common::types::DiscountPercentageRepeatDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountPercentageRepeatDurationBase(payload));
        }
        matched.ok_or_else(|| {
            serde::de::Error::custom(concat!(
                "no matching oneOf variant for ",
                "SubscriptionDiscountAnyOf0Union"
            ))
        })
    }
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum SubscriptionPricesItemsUnion {
    LegacyRecurringProductPrice(crate::v2026_10::common::unions::LegacyRecurringProductPrice),
    ProductPrice(crate::v2026_10::common::unions::ProductPrice),
}
impl<'de> serde::Deserialize<'de> for SubscriptionPricesItemsUnion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let mut matched = None;
        if let Ok(payload) = serde_json::from_value::<
            crate::v2026_10::common::unions::LegacyRecurringProductPrice,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionPricesItemsUnion"
                )));
            }
            matched = Some(Self::LegacyRecurringProductPrice(payload));
        }
        if let Ok(payload) =
            serde_json::from_value::<crate::v2026_10::common::unions::ProductPrice>(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionPricesItemsUnion"
                )));
            }
            matched = Some(Self::ProductPrice(payload));
        }
        matched.ok_or_else(|| {
            serde::de::Error::custom(concat!(
                "no matching oneOf variant for ",
                "SubscriptionPricesItemsUnion"
            ))
        })
    }
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdate {
    SubscriptionUpdateBase(crate::v2026_10::subscriptions::types::SubscriptionUpdateBase),
    SubscriptionUpdateSeats(crate::v2026_10::subscriptions::types::SubscriptionUpdateSeats),
    SubscriptionUpdateUnits(crate::v2026_10::subscriptions::types::SubscriptionUpdateUnits),
    SubscriptionUpdateBillingPeriod(
        crate::v2026_10::subscriptions::types::SubscriptionUpdateBillingPeriod,
    ),
    SubscriptionCancel(crate::v2026_10::subscriptions::types::SubscriptionCancel),
    SubscriptionRevoke(crate::v2026_10::subscriptions::types::SubscriptionRevoke),
    SubscriptionPause(crate::v2026_10::subscriptions::types::SubscriptionPause),
    SubscriptionResume(crate::v2026_10::subscriptions::types::SubscriptionResume),
    SubscriptionUpdateClear(crate::v2026_10::subscriptions::types::SubscriptionUpdateClear),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateBaseMetadataAdditionalPropertiesUnion {
    String(crate::v2026_10::subscriptions::newtypes::SubscriptionUpdateBaseMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateBaseTrialEndAnyOf0Union {
    String(jiff::Timestamp),
    Now(monostate::MustBe!("now")),
}
/// A union type of the `subscriptions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionsCreateRequestUnion {
    SubscriptionCreateCustomer(crate::v2026_10::subscriptions::types::SubscriptionCreateCustomer),
    SubscriptionCreateExternalCustomer(
        crate::v2026_10::subscriptions::types::SubscriptionCreateExternalCustomer,
    ),
}
