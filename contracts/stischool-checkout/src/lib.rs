#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, String};

#[contracttype]
#[derive(Clone)]
pub struct Receipt {
    pub student_id: String,
    pub doc_type: String,
    pub amount: i128,
    pub paid: bool,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Receipt(String), // Keyed by unique Order ID
}

#[contract]
pub struct SchoolCashierContract;

#[contractimpl]
impl SchoolCashierContract {
    // 1. Set the school treasury wallet address (can only be called once)
    pub fn init(env: Env, treasury: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract is already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &treasury);
    }

    // 2. Process payment and record the receipt on-chain
    pub fn pay_document(
        env: Env,
        student: Address,
        token_address: Address,
        order_id: String,
        student_id: String,
        doc_type: String,
        amount: i128,
    ) {
        // Require cryptographic signature from the student's wallet
        student.require_auth();

        if amount <= 0 {
            panic!("Payment amount must be greater than zero");
        }

        // Prevent duplicate order IDs
        if env.storage().persistent().has(&DataKey::Receipt(order_id.clone())) {
            panic!("Order ID already exists");
        }

        let treasury: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Contract not initialized");

        // Transfer tokens (e.g., XLM or USDC) from student to school treasury
        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&student, &treasury, &amount);

        // Save receipt permanently on-chain
        let receipt = Receipt {
            student_id,
            doc_type,
            amount,
            paid: true,
        };
        env.storage().persistent().set(&DataKey::Receipt(order_id), &receipt);
    }

    // 3. Read-only function for the registrar to verify payment
    pub fn get_receipt(env: Env, order_id: String) -> Option<Receipt> {
        env.storage().persistent().get(&DataKey::Receipt(order_id))
    }
}