//! The customer-bound helper: carries the identity so every call
//! pre-fills it. Created by `Polar::actor()`, as upstream's
//! `polar.actor({ external_customer_id })`.

use super::{MeteringError, polar::Polar};
use crate::outpost::EventInput;

/// The identity an actor carries: exactly one customer identifier, at
/// most one member identifier.
#[derive(Debug, Clone, Default)]
pub struct ActorInput {
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub member_id: Option<String>,
    pub external_member_id: Option<String>,
}

impl ActorInput {
    /// The customer's Polar ID, with an optional matching member ID.
    pub fn customer(customer_id: impl Into<String>) -> Self {
        Self { customer_id: Some(customer_id.into()), ..Default::default() }
    }

    /// The customer's ID in the caller's own system, with an optional
    /// matching external member ID.
    pub fn external_customer(external_customer_id: impl Into<String>) -> Self {
        Self { external_customer_id: Some(external_customer_id.into()), ..Default::default() }
    }
}

/// A customer-bound helper: every call pre-fills the identity the actor
/// carries, so the merchant writes the customer once and tracks or reads
/// many times.
///
/// ```no_run
/// # use bytes::Bytes;
/// # use http_body_util::Full;
/// # use polar_rsh::metering::Polar;
/// # use polar_rsh::outpost::{AccessToken, RequestBody};
/// # use tower::util::service_fn;
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// # let transport = service_fn(|_: http::Request<RequestBody>| async {
/// #     Ok::<_, std::convert::Infallible>(http::Response::new(Full::<Bytes>::default()))
/// # });
/// # let polar = Polar::builder(AccessToken::try_new("token")?)
/// #     .build_with_body(transport)
/// #     .await?;
/// let customer = polar.actor().external_customer_id("user_123");
/// customer
///     .track(polar_rsh::outpost::EventInput { name: "ai_usage".into(), ..Default::default() })
///     .await?;
/// # Ok(())
/// # }
/// ```
pub struct Actor<'a, S> {
    pub(super) polar: &'a Polar<S>,
    pub(super) identity: ActorInput,
}

/// Fluent: `polar.actor().external_customer_id("user_123")` returns the
/// bound [`Actor`]. The builder holds the polar reference, the setter
/// consumes it.
#[must_use]
pub struct ActorBuilder<'a, S> {
    pub(super) polar: &'a Polar<S>,
    pub(super) input: ActorInput,
}

impl<'a, S> ActorBuilder<'a, S> {
    /// The customer's Polar ID: returns the bound actor.
    pub fn customer_id(self, id: impl Into<String>) -> Actor<'a, S> {
        let mut input = self.input;
        input.customer_id = Some(id.into());
        Actor { polar: self.polar, identity: input }
    }

    /// The customer's ID in the caller's own system: returns the bound
    /// actor.
    pub fn external_customer_id(self, id: impl Into<String>) -> Actor<'a, S> {
        let mut input = self.input;
        input.external_customer_id = Some(id.into());
        Actor { polar: self.polar, identity: input }
    }

    /// The customer's Polar ID and the member's Polar ID.
    pub fn customer(mut self, customer_id: impl Into<String>) -> Self {
        self.input.customer_id = Some(customer_id.into());
        self
    }

    /// The customer's external ID and the member's external ID.
    pub fn external_customer(mut self, external_customer_id: impl Into<String>) -> Self {
        self.input.external_customer_id = Some(external_customer_id.into());
        self
    }

    /// The member's Polar ID.
    pub fn member_id(mut self, id: impl Into<String>) -> Self {
        self.input.member_id = Some(id.into());
        self
    }

    /// The member's external ID.
    pub fn external_member_id(mut self, id: impl Into<String>) -> Self {
        self.input.external_member_id = Some(id.into());
        self
    }

    /// Builds the actor from the identity as set.
    pub fn build(self) -> Actor<'a, S> {
        Actor { polar: self.polar, identity: self.input }
    }
}

impl<S, B> Actor<'_, S>
where
    S: tower::Service<http::Request<crate::outpost::RequestBody>, Response = http::Response<B>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Future: Send,
    S::Error: std::error::Error + Send + Sync + 'static,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    /// Fetches the customer's snapshot ahead of the first read, so it
    /// doesn't wait the 5-second timeout. Call it when the user signs in.
    pub async fn warmup(&self) {
        self.polar
            .warmup(
                self.identity.customer_id.as_deref(),
                self.identity.external_customer_id.as_deref(),
            )
            .await;
    }

    /// Records the event, carrying the actor's identity and member.
    ///
    /// # Errors
    /// Returns [`MeteringError::InvalidEvent`] when the metadata doesn't
    /// match the event's schema.
    pub async fn track(&self, event: EventInput) -> Result<(), MeteringError> {
        let event = EventInput {
            customer_id: self.identity.customer_id.clone(),
            external_customer_id: self.identity.external_customer_id.clone(),
            ..event
        };
        self.polar.track(event).await
    }

    /// Reads the meter, carrying the actor's identity: the selector names
    /// the meter, the actor names the customer.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error.
    pub async fn meter(
        &self,
        selector: MeterSelector,
    ) -> Result<Option<super::CustomerMeter>, MeteringError> {
        self.polar
            .meter(crate::outpost::MeterQuery {
                meter_id: selector.meter_id,
                external_meter_id: selector.external_meter_id,
                customer_id: self.identity.customer_id.clone(),
                external_customer_id: self.identity.external_customer_id.clone(),
            })
            .await
    }

    /// Checks the benefit, carrying the actor's identity and member: the
    /// selector names the benefit, the actor names the customer.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error.
    pub async fn benefit(
        &self,
        selector: BenefitSelector,
    ) -> Result<Option<super::GrantedBenefit>, MeteringError> {
        self.polar
            .benefit(crate::outpost::BenefitQuery {
                customer_id: self.identity.customer_id.clone(),
                external_customer_id: self.identity.external_customer_id.clone(),
                member_id: self.identity.member_id.clone(),
                external_member_id: self.identity.external_member_id.clone(),
                benefit_id: selector.benefit_id,
                external_benefit_id: selector.external_benefit_id,
            })
            .await
    }
}

/// Which meter a read balances: exactly one of the identifiers.
#[derive(Debug, Clone, Default)]
pub struct MeterSelector {
    pub meter_id: Option<String>,
    pub external_meter_id: Option<String>,
}

/// Which grant a benefit check looks for: exactly one of the identifiers.
#[derive(Debug, Clone, Default)]
pub struct BenefitSelector {
    pub benefit_id: Option<String>,
    pub external_benefit_id: Option<String>,
}
