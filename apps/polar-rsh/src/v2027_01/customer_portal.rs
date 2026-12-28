//! Operations and data types for the `customer_portal` resource.
//!
//! The entry point is [`CustomerPortal`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.customer_portal().benefit_grants()`.
pub mod benefit_grants;
pub mod customer_meters;
pub mod customer_session;
pub mod customers;
pub mod downloadables;
pub mod license_keys;
pub mod members;
pub mod orders;
pub mod organizations;
pub mod seats;
pub mod subscriptions;
pub use self::{
    benefit_grants::CustomerPortalBenefitGrants, customer_meters::CustomerPortalCustomerMeters,
    customer_session::CustomerPortalCustomerSession, customers::CustomerPortalCustomers,
    downloadables::CustomerPortalDownloadables, license_keys::CustomerPortalLicenseKeys,
    members::CustomerPortalMembers, orders::CustomerPortalOrders,
    organizations::CustomerPortalOrganizations, seats::CustomerPortalSeats,
    subscriptions::CustomerPortalSubscriptions,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortal<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortal<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Access the child
    /// [`CustomerPortalBenefitGrants`](benefit_grants::CustomerPortalBenefitGrants)
    /// resource.
    pub fn benefit_grants(
        &self,
    ) -> crate::v2027_01::customer_portal::benefit_grants::CustomerPortalBenefitGrants<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::benefit_grants::CustomerPortalBenefitGrants::new(
            self.client,
        )
    }

    /// Access the child
    /// [`CustomerPortalCustomerMeters`](customer_meters::CustomerPortalCustomerMeters)
    /// resource.
    pub fn customer_meters(
        &self,
    ) -> crate::v2027_01::customer_portal::customer_meters::CustomerPortalCustomerMeters<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::customer_meters::CustomerPortalCustomerMeters::new(
            self.client,
        )
    }

    /// Access the child
    /// [`CustomerPortalCustomerSession`](customer_session::CustomerPortalCustomerSession)
    /// resource.
    pub fn customer_session(
        &self,
    ) -> crate::v2027_01::customer_portal::customer_session::CustomerPortalCustomerSession<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::customer_session::CustomerPortalCustomerSession::new(
            self.client,
        )
    }

    /// Access the child
    /// [`CustomerPortalCustomers`](customers::CustomerPortalCustomers)
    /// resource.
    pub fn customers(
        &self,
    ) -> crate::v2027_01::customer_portal::customers::CustomerPortalCustomers<'a, ClientService>
    {
        crate::v2027_01::customer_portal::customers::CustomerPortalCustomers::new(self.client)
    }

    /// Access the child
    /// [`CustomerPortalDownloadables`](downloadables::CustomerPortalDownloadables)
    /// resource.
    pub fn downloadables(
        &self,
    ) -> crate::v2027_01::customer_portal::downloadables::CustomerPortalDownloadables<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::downloadables::CustomerPortalDownloadables::new(
            self.client,
        )
    }

    /// Access the child
    /// [`CustomerPortalLicenseKeys`](license_keys::CustomerPortalLicenseKeys)
    /// resource.
    pub fn license_keys(
        &self,
    ) -> crate::v2027_01::customer_portal::license_keys::CustomerPortalLicenseKeys<'a, ClientService>
    {
        crate::v2027_01::customer_portal::license_keys::CustomerPortalLicenseKeys::new(self.client)
    }

    /// Access the child
    /// [`CustomerPortalMembers`](members::CustomerPortalMembers) resource.
    pub fn members(
        &self,
    ) -> crate::v2027_01::customer_portal::members::CustomerPortalMembers<'a, ClientService> {
        crate::v2027_01::customer_portal::members::CustomerPortalMembers::new(self.client)
    }

    /// Access the child [`CustomerPortalOrders`](orders::CustomerPortalOrders)
    /// resource.
    pub fn orders(
        &self,
    ) -> crate::v2027_01::customer_portal::orders::CustomerPortalOrders<'a, ClientService> {
        crate::v2027_01::customer_portal::orders::CustomerPortalOrders::new(self.client)
    }

    /// Access the child
    /// [`CustomerPortalOrganizations`](organizations::CustomerPortalOrganizations)
    /// resource.
    pub fn organizations(
        &self,
    ) -> crate::v2027_01::customer_portal::organizations::CustomerPortalOrganizations<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::organizations::CustomerPortalOrganizations::new(
            self.client,
        )
    }

    /// Access the child [`CustomerPortalSeats`](seats::CustomerPortalSeats)
    /// resource.
    pub fn seats(
        &self,
    ) -> crate::v2027_01::customer_portal::seats::CustomerPortalSeats<'a, ClientService> {
        crate::v2027_01::customer_portal::seats::CustomerPortalSeats::new(self.client)
    }

    /// Access the child
    /// [`CustomerPortalSubscriptions`](subscriptions::CustomerPortalSubscriptions)
    /// resource.
    pub fn subscriptions(
        &self,
    ) -> crate::v2027_01::customer_portal::subscriptions::CustomerPortalSubscriptions<
        'a,
        ClientService,
    > {
        crate::v2027_01::customer_portal::subscriptions::CustomerPortalSubscriptions::new(
            self.client,
        )
    }
}
