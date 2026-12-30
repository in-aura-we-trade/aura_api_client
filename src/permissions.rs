//! Stable permission bits used by Aura, Telegram and partner backends.
//! Root-only operations deliberately have no bit.
pub const READ: u32 = 1;
pub const TRADE: u32 = 1 << 1;
pub const ORDERS: u32 = 1 << 2;
pub const CREATE_CT: u32 = 1 << 3;
pub const MANAGE_CT: u32 = 1 << 4;
pub const CREATE_SNIPE: u32 = 1 << 5;
pub const MANAGE_SNIPE: u32 = 1 << 6;
pub const WALLET: u32 = 1 << 7;
pub const SETTINGS: u32 = 1 << 8;

/// Only Telegram can grant this permission. Keep it out of the default login mask.
pub const MANAGE_KEYS: u32 = 1 << 9;

/// Suggested permissions for an integration that only creates paused tasks.
pub const TASK_IMPORT: u32 = CREATE_CT | CREATE_SNIPE;
pub const ALL: u32 =
    READ | TRADE | ORDERS | CREATE_CT | MANAGE_CT | CREATE_SNIPE | MANAGE_SNIPE | WALLET | SETTINGS;

/// Explicit opt-in permissions plus the original trading permissions.
pub const SUPPORTED: u32 = ALL | MANAGE_KEYS;

pub const LABELS: &[(u32, &str)] = &[
    (READ, "Read account, activity and tasks"),
    (TRADE, "Buy and sell"),
    (ORDERS, "Place and cancel orders"),
    (CREATE_CT, "Create paused copy trades"),
    (MANAGE_CT, "Edit, run and delete copy trades"),
    (CREATE_SNIPE, "Create paused snipes"),
    (MANAGE_SNIPE, "Edit, run and delete snipes"),
    (WALLET, "Switch wallets, wrap SOL, manage accounts"),
    (SETTINGS, "Change execution settings"),
    (MANAGE_KEYS, "Manage scoped API keys"),
];
