#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct RwaGuard;

#[contractimpl]
impl RwaGuard {
    // Check if a wallet is on the approved "Whitelist" for an asset
    pub fn is_compliant(env: Env, user: Address) -> bool {
        env.storage().persistent().has(&user)
    }

    // Admin function to approve a wallet (simulating KYC completion)
    pub fn approve_user(env: Env, admin: Address, user: Address) {
        admin.require_auth();
        env.storage().persistent().set(&user, &true);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn is_compliant_returns_false_for_unapproved_user() {
        let env = Env::default();
        let contract_id = env.register_contract(None, RwaGuard);
        let client = RwaGuardClient::new(&env, &contract_id);
        let user = Address::generate(&env);

        assert!(!client.is_compliant(&user));
    }

    #[test]
    fn is_compliant_returns_true_for_approved_user() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, RwaGuard);
        let client = RwaGuardClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        client.approve_user(&admin, &user);

        assert!(client.is_compliant(&user));
    }
}
