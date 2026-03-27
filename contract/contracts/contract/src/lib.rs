#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Vec, String, Address};

#[contract]
pub struct OnChainResume;

#[contractimpl]
impl OnChainResume {

    pub fn set_resume(
        env: Env,
        user: Address,
        name: String,
        skills: Vec<String>,
        experience: String,
    ) {
        user.require_auth();

        let data = (name, skills, experience);
        env.storage().instance().set(&user, &data);
    }

    pub fn get_resume(
        env: Env,
        user: Address,
    ) -> Option<(String, Vec<String>, String)> {

        env.storage().instance().get(&user)
    }
}