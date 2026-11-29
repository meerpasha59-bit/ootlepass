use tari_template_lib::prelude::*;

#[template]
mod template {
    use super::*;

    /// A membership/subscription pass: creator sells passes, holders prove membership by badge.
    pub struct OotlePass {
        passes: ResourceAddress,
        revenue: Vault,
        price: Amount,
        next_id: u64,
    }

    impl OotlePass {
        pub fn new(payment_resource: ResourceAddress, price: Amount) -> Component<OotlePass> {
            let passes = ResourceBuilder::non_fungible().with_token_symbol("PASS").build();
            Component::new(Self {
                passes,
                revenue: Vault::new_empty(payment_resource),
                price,
                next_id: 1,
            })
            .with_access_rules(AccessRules::allow_all())
            .create()
        }

        pub fn price(&self) -> Amount { self.price }

        pub fn pass_resource(&self) -> ResourceAddress { self.passes }

        /// Buy a pass: pays exact price, mints a membership NFT.
        pub fn buy(&mut self, payment: Bucket) -> Bucket {
            assert!(payment.amount() == self.price, "Incorrect payment");
            self.revenue.deposit(payment);
            let id = self.next_id;
            self.next_id += 1;
            ResourceManager::get(self.passes).mint_non_fungible(NonFungibleId::from_u64(id), &(), &())
        }
    }
}
