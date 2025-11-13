#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store business information
#[contracttype]
#[derive(Clone)]
pub struct Business {
    pub name: String,
    pub total_points_issued: u64,
    pub is_active: bool,
}

// Structure to store customer loyalty points
#[contracttype]
#[derive(Clone)]
pub struct CustomerPoints {
    pub customer_addr: Address,
    pub points_balance: u64,
    pub total_earned: u64,
    pub total_redeemed: u64,
}

// Mapping for businesses
#[contracttype]
pub enum BusinessBook {
    Business(Address)
}

// Mapping for customer points
#[contracttype]
pub enum PointsBook {
    Customer(Address)
}

// Symbol for tracking total businesses
const TOTAL_BUSINESSES: Symbol = symbol_short!("T_BIZ");

#[contract]
pub struct LoyaltyPointsContract;

#[contractimpl]
impl LoyaltyPointsContract {
    
    // Function 1: Register a new business in the loyalty program
    pub fn register_business(env: Env, business_addr: Address, name: String) {
        business_addr.require_auth();
        
        let key = BusinessBook::Business(business_addr.clone());
        let existing = env.storage().instance().get::<BusinessBook, Business>(&key);
        
        if existing.is_some() {
            log!(&env, "Business already registered!");
            panic!("Business already registered!");
        }
        
        let business = Business {
            name: name.clone(),
            total_points_issued: 0,
            is_active: true,
        };
        
        env.storage().instance().set(&key, &business);
        
        let mut total_biz: u64 = env.storage().instance().get(&TOTAL_BUSINESSES).unwrap_or(0);
        total_biz += 1;
        env.storage().instance().set(&TOTAL_BUSINESSES, &total_biz);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Business registered: {}", name);
    }
    
    // Function 2: Issue loyalty points to a customer
    pub fn issue_points(env: Env, business_addr: Address, customer_addr: Address, points: u64) {
        business_addr.require_auth();
        
        // Verify business is registered and active
        let biz_key = BusinessBook::Business(business_addr.clone());
        let mut business = env.storage().instance().get::<BusinessBook, Business>(&biz_key)
            .unwrap_or_else(|| panic!("Business not registered!"));
        
        if !business.is_active {
            panic!("Business is not active!");
        }
        
        // Get or create customer record
        let cust_key = PointsBook::Customer(customer_addr.clone());
        let mut customer = env.storage().instance().get::<PointsBook, CustomerPoints>(&cust_key)
            .unwrap_or(CustomerPoints {
                customer_addr: customer_addr.clone(),
                points_balance: 0,
                total_earned: 0,
                total_redeemed: 0,
            });
        
        // Update customer points
        customer.points_balance += points;
        customer.total_earned += points;
        
        // Update business stats
        business.total_points_issued += points;
        
        // Save updated records
        env.storage().instance().set(&cust_key, &customer);
        env.storage().instance().set(&biz_key, &business);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Issued {} points to customer", points);
    }
    
    // Function 3: Redeem points for products/services
    pub fn redeem_points(env: Env, customer_addr: Address, business_addr: Address, points: u64) {
        customer_addr.require_auth();
        
        // Verify business exists
        let biz_key = BusinessBook::Business(business_addr.clone());
        let business = env.storage().instance().get::<BusinessBook, Business>(&biz_key)
            .unwrap_or_else(|| panic!("Business not found!"));
        
        if !business.is_active {
            panic!("Business is not active!");
        }
        
        // Get customer record
        let cust_key = PointsBook::Customer(customer_addr.clone());
        let mut customer = env.storage().instance().get::<PointsBook, CustomerPoints>(&cust_key)
            .unwrap_or_else(|| panic!("Customer has no points!"));
        
        // Check if customer has enough points
        if customer.points_balance < points {
            log!(&env, "Insufficient points! Balance: {}, Requested: {}", customer.points_balance, points);
            panic!("Insufficient points!");
        }
        
        // Deduct points
        customer.points_balance -= points;
        customer.total_redeemed += points;
        
        // Save updated customer record
        env.storage().instance().set(&cust_key, &customer);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Redeemed {} points successfully", points);
    }
    
    // Function 4: View customer points balance
    pub fn view_customer_points(env: Env, customer_addr: Address) -> CustomerPoints {
        let key = PointsBook::Customer(customer_addr.clone());
        
        env.storage().instance().get(&key).unwrap_or(CustomerPoints {
            customer_addr: customer_addr.clone(),
            points_balance: 0,
            total_earned: 0,
            total_redeemed: 0,
        })
    }
    
    // View business information
    pub fn view_business(env: Env, business_addr: Address) -> Business {
        let key = BusinessBook::Business(business_addr.clone());
        
        env.storage().instance().get(&key).unwrap_or(Business {
            name: String::from_str(&env, "Not_Found"),
            total_points_issued: 0,
            is_active: false,
        })
    }
}