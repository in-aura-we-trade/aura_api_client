//CODEGEN BELOW - DO NOT TOUCH ME
pub mod types {
    use proto_rs::proto_message;
    use chrono::DateTime;
    use chrono::TimeDelta;
    use chrono::Utc;
    use crate::UserId;
    use decisol::D128;
    use decisol::Lamports;
    use decisol::QuoteKind;
    use decisol::QuoteLamports;
    use decisol::QuoteLamportsKind;
    use decisol::Sol;
    use decisol::SolanaLamports;
    use decisol::SolanaLamportsKind;
    use decisol::Usd;
    use fastnum::UD128;
    use solana_address::Address;
    use solana_keypair::Keypair;
    use solana_signature::Signature;
    use solana_transaction_error::TransactionError;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum Action {
        Insert,
        Delete,
        Clear,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ActivationTime(
        pub u64,
    );

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ApiLimitOrder {
        pub state: OrderState,
        pub order: RawOrder,
        pub trigger: OrderEventTrigger,
        pub wallet: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ApiOrders {
        pub orders: ::proto_rs::alloc::vec::Vec<ApiLimitOrder>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ArbAttemptInfo {
        pub hop_0: DexType,
        pub hop_1: DexType,
        pub hop_0_id: Address,
        pub hop_1_id: Address,
        pub quote: QuoteLamportsKind,
        pub base: Address,
        pub amount_in: u64,
        pub profit: u64,
        pub trigger_tx_sig: Signature,
        pub leader: Address,
        pub leader_ping_us: ::core::option::Option<u64>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum ArbProfitCheck {
        Ta(
            Address,
        ),
        Sol,
        WsolAndSol(
            Address,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum AutoUnwrapWsol {
        Partial,
        None,
        All,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct BalanceShortfall {
        pub quote_mint: Address,
        pub required: UD128,
        pub available: UD128,
        pub native_only: bool,
    }

    #[derive(Clone, Debug)]
    #[proto_message]
    pub enum BeAction {
        TradeCallback(
            TradeStateUpdate,
        ),
        TradeEvent(
            ConfirmState,
        ),
        OrderEvent(
            TokenLimitOrders,
        ),
        Ping(
            Ping,
        ),
        Pong(
            Pong,
        ),
        Error(
            UserActionError,
        ),
        ApiKeyDisconnected {
            label: ::proto_rs::alloc::string::String,
            short_id: ::proto_rs::alloc::string::String,
        },
    }

    #[derive(Clone, Debug)]
    #[proto_message]
    pub struct BeUserAction {
        pub id: UserId,
        pub value: BeAction,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ClaimCashbackRequest {
        pub owner: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ClearAll;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ClearLimitOrders;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ClearLimitOrdersResponse;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CloseEmptyTokenAccountsRequest {
        pub owner: Address,
        pub blacklist_quotes: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CollectedCuStats {
        pub fingerprint: CuFingerprint,
        pub count: u64,
        pub retained: u32,
        pub min: u32,
        pub max: u32,
        pub p25: u32,
        pub p50: u32,
        pub p99: u32,
        #[proto(tag = 10)]
        pub efficiency: ::core::option::Option<CuEfficiencyStats>,
        #[proto(tag = 11)]
        pub hit_limit: ::core::option::Option<Signature>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ConfigPubkeys {
        pub act: Action,
        pub pubkeys: ::proto_rs::alloc::vec::Vec<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ConfirmState {
        pub sigs: ::proto_rs::alloc::vec::Vec<Signature>,
        pub event_slot: u64,
        pub event_idx: u64,
        pub user_id: UserId,
        pub limit_state: ::core::option::Option<LimitConfirmState>,
        pub confirm_trade_kind: ConfirmTradeKind,
        pub nonce: TxnNonce,
        pub requested_cu: u32,
        pub default_cu: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum ConfirmTradeKind {
        Snipe {
            task_id: SnipeTaskId,
            task_name: ::proto_rs::alloc::string::String,
            txn_sig: Signature,
            mint: Address,
            migration: bool,
            trade_ty: TradeType,
        },
        LimitOrder {
            token: Address,
            order: ApiLimitOrder,
        },
        Swap {
            token: Address,
            trade_ty: TradeType,
        },
        Migration {
            token: Address,
            trade_ty: TradeType,
        },
        Dev {
            token: Address,
            trade_ty: TradeType,
            tx_sig: Signature,
            filter: DevTriggerFilter,
        },
        Copytrade {
            cfg_id: CtTaskId,
            config_name: ::proto_rs::alloc::string::String,
            wallet: Address,
            tx_sig: Signature,
            trade_data: Trade,
        },
        Arb {
            info: ArbAttemptInfo,
            signer: Address,
            profit_check: ArbProfitCheck,
        },
        BulkSell {
            tokens: ::proto_rs::alloc::vec::Vec<Address>,
            aura_fees: ::proto_rs::alloc::vec::Vec<Lamports>,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ConnectionInfo {
        pub id: Address,
        pub label: ::proto_rs::alloc::string::String,
        pub permissions: u32,
        pub expires_at: i64,
        pub editable_permissions: u32,
        pub can_revoke: bool,
        pub current: bool,
        pub delegated: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Connections {
        pub entries: ::proto_rs::alloc::vec::Vec<ConnectionInfo>,
        pub page: u32,
        pub pages: u32,
        pub total: u32,
        pub grantable: u32,
        pub expires_at: i64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum CopyTradeBuyMode {
        BuyOnlyLimits,
        BuyFixed,
        BuyPercSelf,
        BuyPercMaster,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy, PartialEq, Eq)]
    #[proto_message]
    pub enum CopyTradeSellAmountFilterMode {
        Value,
        Percentage,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum CopyTradeSellMode {
        SellPercSelf,
        SellPercMaster,
        SellOnlyLimits,
        SellFixed,
        SellInit,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreateApiKeyReq {
        pub permissions: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreateDefCfg;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreateNoncesReq {
        pub wallet: Address,
        pub amount: u8,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreateNoncesResp {
        pub sig: Signature,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreateReferralNicknameReq {
        pub nickname: ::proto_rs::alloc::string::String,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CreatedApiKey {
        pub key: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtCfgId {
        pub id: CtTaskId,
        pub name: ::proto_rs::alloc::string::String,
        pub is_on: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtCfgIds {
        pub ids: ::proto_rs::alloc::vec::Vec<CtCfgId>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtImportReq {
        pub request_id: u64,
        pub updates: ::proto_rs::alloc::vec::Vec<CtUpdateField>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum CtMigrationFilter {
        NoFilter,
        OnlyBefore,
        OnlyAfter,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtTask {
        pub cfg_id: ::core::option::Option<CtTaskId>,
        pub user_id: UserId,
        pub flags: CtTaskFlags,
        pub values: CtTaskValues,
        pub triggers: CtTaskTriggers,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtTaskFlags {
        pub is_on: bool,
        pub buy_blacklist: bool,
        pub sell_blacklist: bool,
        pub limit_orders_on_buys: bool,
        pub limit_orders_on_sells: bool,
        pub buy_freezeable: bool,
        pub buy_mintable: bool,
        pub pump: bool,
        pub pump_mayhem: bool,
        pub bonk: bool,
        pub ray_amm: bool,
        pub ray_cpmm: bool,
        pub pump_amm: bool,
        pub ray_ll: bool,
        pub moon: bool,
        pub reverse_sell: bool,
        pub reverse_buy: bool,
        pub use_age: bool,
        pub use_mcap: bool,
        pub min_age: u64,
        pub max_age: u64,
        pub min_buy: u64,
        pub max_buy: u64,
        pub config_limits: bool,
        pub buys_left: i16,
        pub follow_buys: FollowSwaps,
        pub follow_sells: FollowSwaps,
        pub buy_migration_filter: CtMigrationFilter,
        pub sell_migration_filter: CtMigrationFilter,
        pub buy_user_nonce: UserNonceStrategy,
        pub sell_user_nonce: UserNonceStrategy,
        pub pump_cashback: bool,
        pub pump_amm_mayhem: bool,
        pub pump_amm_cashback: bool,
        pub quote_sol: bool,
        pub quote_usdc: bool,
        pub quote_usdt: bool,
        pub quote_usd1: bool,
        pub pump_create_v2: bool,
        pub token_type: TokenTypeFilter,
        pub min_compute_unit_limit: u32,
        pub max_compute_unit_limit: u32,
        pub min_compute_unit_price: u64,
        pub max_compute_unit_price: u64,
        pub min_account_data_size: u32,
        pub max_account_data_size: u32,
        pub use_compute_unit_limit: bool,
        pub use_compute_unit_price: bool,
        pub use_account_data_size: bool,
        pub txn_legacy: bool,
        pub txn_v0: bool,
        pub txn_v1: bool,
        pub mint_prefix: u64,
        pub mint_suffix: u64,
        pub use_mint_prefix: bool,
        pub use_mint_suffix: bool,
        pub not_mint_prefix: bool,
        pub not_mint_suffix: bool,
        pub meteora_dlmm: bool,
        pub quote_custom: bool,
        pub last_trade_only: bool,
        pub ray_clmm: bool,
        #[serde(default = "crate::serde_true")]
        pub meteora_dbc: bool,
        #[serde(default = "crate::serde_true")]
        pub meteora_damm_v2: bool,
        #[serde(default)]
        pub meteora_dlmm_pro: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub struct CtTaskId(
        pub i64,
    );

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtTaskTriggers {
        pub copy_wallets: ::proto_rs::alloc::vec::Vec<Address>,
        pub buy_blacklist: ::proto_rs::alloc::vec::Vec<Address>,
        pub sell_blacklist: ::proto_rs::alloc::vec::Vec<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtTaskValues {
        pub name: ::proto_rs::alloc::string::String,
        pub limit_orders: ApiOrders,
        pub allowed_buys: u8,
        pub token_buys: Lru<Address, u32, 32>,
        pub allowed_sells: u8,
        pub token_sells: Lru<Address, u32, 32>,
        pub buy_mode: CopyTradeBuyMode,
        pub sell_mode: CopyTradeSellMode,
        pub buy_amount: QuoteLamports,
        pub sell_amount: QuoteLamports,
        pub buy_amount_perc: UD128,
        pub sell_amount_perc: UD128,
        pub min_mcap: UD128,
        pub max_mcap: UD128,
        pub buy_tip: Lamports,
        pub sell_tip: Lamports,
        pub buy_fee: Lamports,
        pub sell_fee: Lamports,
        pub buy_slippage: UD128,
        pub sell_slippage: UD128,
        pub buy_procs: TxnProcessors,
        pub sell_procs: TxnProcessors,
        pub max_slot_latency_buy: u8,
        pub max_slot_latency_sell: u8,
        pub wallet: Address,
        pub quote_whitelist: CustomQuoteWhitelist,
        #[serde(default = "crate::consts::default_max_tax")]
        pub max_tax: ::core::option::Option<UD128>,
        #[serde(default)]
        pub buy_fee_mode: FeeMode,
        #[serde(default)]
        pub sell_fee_mode: FeeMode,
        #[serde(default)]
        pub min_sell_amount: UD128,
        #[serde(default)]
        pub max_sell_amount: UD128,
        #[serde(default)]
        pub sell_amount_filter_mode: CopyTradeSellAmountFilterMode,
        #[serde(default)]
        pub min_sell_amount_quote: ::core::option::Option<QuoteKind>,
        #[serde(default)]
        pub max_sell_amount_quote: ::core::option::Option<QuoteKind>,
        #[serde(default)]
        pub max_leader_rtt_ms: ::core::option::Option<u32>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CtUpdate {
        pub cfg_id: CtTaskId,
        pub updates: ::proto_rs::alloc::vec::Vec<CtUpdateField>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum CtUpdateField {
        ConfigLimits(
            bool,
        ),
        LeftBuys(
            u8,
        ),
        BuyMode(
            CopyTradeBuyMode,
        ),
        SellMode(
            CopyTradeSellMode,
        ),
        BuyAmountFixed(
            QuoteLamports,
        ),
        BuyAmountPerc(
            UD128,
        ),
        SellAmountFixed(
            QuoteLamports,
        ),
        SellAmountPerc(
            UD128,
        ),
        TxnProcBuy(
            TxnProcessors,
        ),
        TxnProcSell(
            TxnProcessors,
        ),
        LimitOrders(
            ApiOrders,
        ),
        Wallets(
            ConfigPubkeys,
        ),
        BuyBlackList(
            ConfigPubkeys,
        ),
        SellBlackList(
            ConfigPubkeys,
        ),
        BuyBlacklistSwitch(
            bool,
        ),
        SellBlacklistSwitch(
            bool,
        ),
        Name(
            ::proto_rs::alloc::string::String,
        ),
        MinMcap(
            UD128,
        ),
        MaxMcap(
            UD128,
        ),
        BuySlippage(
            UD128,
        ),
        BuyTip(
            Lamports,
        ),
        BuyFee(
            Lamports,
        ),
        MaxSlotLatencyBuy(
            u8,
        ),
        SellSlippage(
            UD128,
        ),
        SellTip(
            Lamports,
        ),
        SellFee(
            Lamports,
        ),
        MaxSlotLatencySell(
            u8,
        ),
        IsOn(
            bool,
        ),
        BuyMigrationFilter(
            CtMigrationFilter,
        ),
        SellMigrationFilter(
            CtMigrationFilter,
        ),
        FollowBuys(
            FollowSwaps,
        ),
        FollowSells(
            FollowSwaps,
        ),
        PumpMayhem(
            bool,
        ),
        Pump(
            bool,
        ),
        RayAmm(
            bool,
        ),
        RayCpmm(
            bool,
        ),
        PumpAmm(
            bool,
        ),
        RayLl(
            bool,
        ),
        Bonk(
            bool,
        ),
        UseAge(
            bool,
        ),
        MinAge(
            u64,
        ),
        MaxAge(
            u64,
        ),
        BuyFreezable(
            bool,
        ),
        BuyMintable(
            bool,
        ),
        UseMcap(
            bool,
        ),
        MinMasterBuy(
            Lamports,
        ),
        MaxMasterBuy(
            Lamports,
        ),
        UseLimitOrdersForBuys(
            bool,
        ),
        UseLimitOrdersForSells(
            bool,
        ),
        ReverseBuy(
            bool,
        ),
        ReverseSell(
            bool,
        ),
        AllowedBuys(
            u8,
        ),
        AllowedSells(
            u8,
        ),
        BuyNonce(
            UserNonceStrategy,
        ),
        SellNonce(
            UserNonceStrategy,
        ),
        SetWallet(
            Address,
        ),
        PumpCashback(
            bool,
        ),
        PumpAmmMayhem(
            bool,
        ),
        PumpAmmCashback(
            bool,
        ),
        QuoteSol(
            bool,
        ),
        QuoteUsdc(
            bool,
        ),
        QuoteUsdt(
            bool,
        ),
        QuoteUsd1(
            bool,
        ),
        PumpCreateV2(
            bool,
        ),
        TokenType(
            TokenTypeFilter,
        ),
        MinComputeUnitLimit(
            u32,
        ),
        MaxComputeUnitLimit(
            u32,
        ),
        MinComputeUnitPrice(
            u64,
        ),
        MaxComputeUnitPrice(
            u64,
        ),
        MinAccountDataSize(
            u32,
        ),
        MaxAccountDataSize(
            u32,
        ),
        UseComputeUnitLimit(
            bool,
        ),
        UseComputeUnitPrice(
            bool,
        ),
        UseAccountDataSize(
            bool,
        ),
        TxnLegacy(
            bool,
        ),
        TxnV0(
            bool,
        ),
        TxnV1(
            bool,
        ),
        MintPrefix(
            u64,
        ),
        MintSuffix(
            u64,
        ),
        UseMintPrefix(
            bool,
        ),
        UseMintSuffix(
            bool,
        ),
        NotMintPrefix(
            bool,
        ),
        NotMintSuffix(
            bool,
        ),
        MeteoraDlmm(
            bool,
        ),
        QuoteCustom(
            bool,
        ),
        LastTradeOnly(
            bool,
        ),
        RayClmm(
            bool,
        ),
        UseQuoteWhitelist(
            bool,
        ),
        QuoteWhitelist(
            ConfigPubkeys,
        ),
        ResetTokenBuys(
            Pubkeys,
        ),
        MeteoraDbc(
            bool,
        ),
        MeteoraDammV2(
            bool,
        ),
        MaxTax {
            maximum: ::core::option::Option<UD128>,
        },
        BuyFeeMode(
            FeeMode,
        ),
        SellFeeMode(
            FeeMode,
        ),
        MinSellAmount {
            amount: UD128,
            mode: CopyTradeSellAmountFilterMode,
            #[serde(default)]
            quote: ::core::option::Option<QuoteKind>,
        },
        MaxSellAmount {
            amount: UD128,
            mode: CopyTradeSellAmountFilterMode,
            #[serde(default)]
            quote: ::core::option::Option<QuoteKind>,
        },
        SellAmountFilterMode(
            CopyTradeSellAmountFilterMode,
        ),
        MaxLeaderRttMs {
            maximum: ::core::option::Option<u32>,
        },
        MeteoraDlmmPro(
            bool,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CuEfficiencyStats {
        pub count: u64,
        pub retained: u32,
        pub p25: f64,
        pub p50: f64,
        pub p90: f64,
        pub p99: f64,
        pub min: f64,
        pub max: f64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CuEstimateFingerprint {
        pub profiled: bool,
        pub auxiliary_known: u32,
        pub auxiliary_unknown: u32,
        pub creation_cu: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CuFingerprint {
        pub trades: ::proto_rs::alloc::vec::Vec<CuTradeFingerprint>,
        pub durable_nonce: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CuTokenProgram {
        #[proto(tag = 3)]
        pub token_2022: bool,
        #[proto(tag = 1)]
        pub tax: ::core::option::Option<bool>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CuTradeFingerprint {
        pub base: CuTokenProgram,
        pub quote: CuTokenProgram,
        pub dex: ::proto_rs::alloc::string::String,
        pub side: TradeType,
        pub first_buy: bool,
        pub instruction: u64,
        pub estimate: ::core::option::Option<CuEstimateFingerprint>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct CustomQuoteWhitelist {
        pub enabled: bool,
        pub addresses: ::proto_rs::alloc::vec::Vec<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct DeleteLimitOrdersResponse {
        pub total_orders_after: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct DeleteOrders {
        pub mint: Address,
        pub all: bool,
        pub ids: ::proto_rs::alloc::vec::Vec<OrderId>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum DevTriggerFilter {
        None,
        Perc {
            min: UD128,
            max: UD128,
        },
        QuoteAmount {
            min: QuoteLamports,
            max: QuoteLamports,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub struct DexCu {
        pub pump_buy: u32,
        pub pump_sell: u32,
        pub pump_buy_v2: u32,
        pub pump_sell_v2: u32,
        pub pump_amm_buy: u32,
        pub pump_amm_sell: u32,
        pub ray_amm_buy: u32,
        pub ray_amm_sell: u32,
        pub ray_cpmm_buy: u32,
        pub ray_cpmm_sell: u32,
        pub ray_ll_buy: u32,
        pub ray_ll_sell: u32,
        #[proto(tag = 15)]
        pub wsol: WsolSettings,
        #[proto(tag = 20)]
        pub meteora_dlmm_buy: u32,
        #[proto(tag = 21)]
        pub meteora_dlmm_sell: u32,
        #[proto(tag = 23)]
        pub ray_clmm_buy: u32,
        #[proto(tag = 24)]
        pub ray_clmm_sell: u32,
        #[serde(default = "crate::consts::meteora_dbc_buy_cu")]
        #[proto(tag = 26)]
        pub meteora_dbc_buy: u32,
        #[serde(default = "crate::consts::meteora_dbc_sell_cu")]
        #[proto(tag = 27)]
        pub meteora_dbc_sell: u32,
        #[serde(default = "crate::consts::meteora_damm_v2_buy_cu")]
        #[proto(tag = 29)]
        pub meteora_damm_v2_buy: u32,
        #[serde(default = "crate::consts::meteora_damm_v2_sell_cu")]
        #[proto(tag = 30)]
        pub meteora_damm_v2_sell: u32,
        #[serde(default = "crate::consts::meteora_dlmm_pro_buy_cu")]
        #[proto(tag = 32)]
        pub meteora_dlmm_pro_buy: u32,
        #[serde(default = "crate::consts::meteora_dlmm_pro_sell_cu")]
        #[proto(tag = 33)]
        pub meteora_dlmm_pro_sell: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct DexCuResponse {
        pub user: DexCu,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct DexCuStatsResponse {
        pub collected: ::proto_rs::alloc::vec::Vec<CollectedCuStats>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum DexType {
        Pump,
        PumpAmm,
        RayAmm,
        RayCpmm,
        RayLl,
        MeteoraDlmm,
        RayClmm,
        MeteoraDbc,
        MeteoraDammV2,
        MeteoraDlmmPro,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum Direction {
        Above,
        Below,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Done;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct EditConnectionReq {
        pub id: Address,
        pub expected: u32,
        pub permissions: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy, PartialEq, Eq)]
    #[proto_message]
    pub enum FeeMode {
        Auto,
        Exact,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct FetchFullWalletsInfo {
        pub active: Address,
        pub balances: WalletBalances,
        pub accounts_state: WalletUtilAccountsInfo,
        pub wallets: ::proto_rs::alloc::vec::Vec<Address>,
        pub cashback: ::core::option::Option<WalletCashbackUi>,
        pub cleanup: ::core::option::Option<WalletCleanupUi>,
        pub market_restore_available: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct FetchFullWalletsInfoReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct FetchInfo;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct FetchInfoResponse {
        pub wallet: Address,
        pub balances: WalletBalances,
        pub token_accounts: ::core::option::Option<WalletTaInfo>,
        pub wallets_num: u32,
        pub limit_orders_num: u32,
        pub ct_cfgs_num: u32,
        pub snipes_num: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum FollowSwaps {
        FollowOff,
        First,
        All,
        Custom,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetCfgIds;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetDexCu;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetDexCuStats;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetLimitOrders;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetReferralInfoReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetUserReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetUserResp {
        pub user: ::core::option::Option<UserBe>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetUsersReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetVersionReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct GetVersionResp {
        pub api_version: ::proto_rs::alloc::string::String,
        pub extension_version: ::proto_rs::alloc::string::String,
        pub slot: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct LimitConfirmState {
        pub order_id: OrderId,
        pub meta: OrderMeta,
        pub user_id: UserId,
        pub mint: Address,
        pub wallet: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum LimitOrderFailure {
        DurableNonceUnavailable,
        BuyPriceImpactOrSlippageExceeded,
        InsufficientBalance,
        ZeroAmount,
        NoPool,
        NoActivePool,
        NoTransactionSignatures,
        TransactionTimedOut,
        TransactionFailed,
        InvalidOrderOrWallet,
        BatchRejected,
        DlmmTwoHopArrayLimit,
        UnfavorableSolQuoteRate,
        UnfavorableUsdQuoteRate,
        NoKnownQuoteRoute,
        ClmmRouteUnavailable,
        ClmmTwoHopArrayLimit,
        SwapBudgetTooSmall,
        InvalidRoute,
        NoBuyRoute,
        TaxExceeded,
        TaxUnavailable,
        UnfavorableRoute,
        StaleDataProtection,
        RequestedQuoteUnavailable,
        UnfavorableSell,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct LimitOrders {
        pub orders: ::proto_rs::alloc::vec::Vec<ApiLimitOrder>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct LiqState {
        pub pc_raw: u64,
        pub token_raw: u64,
        pub pc_v: u64,
        pub token_v: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ListConnectionsReq {
        pub page: u32,
        pub id: ::core::option::Option<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Lru<K, V, const CAP: usize> {
        pub items: ::proto_rs::alloc::vec::Vec<LruPair<K, V>>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct LruPair<K, V> {
        pub k: K,
        pub v: V,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct MainUniSub;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct MakeWithdrawReq {
        pub destination: Address,
        pub amount: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct MakeWithdrawResp {
        pub sig: Signature,
        pub fee: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum MarketExecuteMode {
        Always,
        OnlyInProfit,
        OnlyInLoss,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct MarketTrade {
        pub wallet: ::core::option::Option<Address>,
        pub amount: SwapAmount,
        pub mint: Address,
        pub slippage: UD128,
        pub tip: Lamports,
        pub procs: ::core::option::Option<TxnProcessors>,
        pub nonce: UserNonceStrategy,
        pub priority_fee: Lamports,
        pub slot_latency: ::core::option::Option<u8>,
        pub expire_at: ::core::option::Option<DateTime<Utc>>,
        pub rpc_nonce: ::core::option::Option<u64>,
        pub max_price_impact: ::core::option::Option<UD128>,
        pub limit_orders: ApiOrders,
        pub filters: TradeFilters,
        #[serde(default = "crate::consts::default_max_tax")]
        pub max_tax: ::core::option::Option<UD128>,
        #[serde(default)]
        pub fee_mode: FeeMode,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum MigrationStatus {
        Pre,
        Post,
        NonMigratable,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct OpenTaRequest {
        pub owner: Address,
        pub mint: Address,
        pub kind: TokenAccountKindUi,
        pub is_2022: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct OrderEditResult {
        pub id: ::core::option::Option<OrderId>,
        pub status: OrderEditStatus,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum OrderEditStatus {
        Invalid,
        Placed,
        NotFound,
        InFlight,
        AtCapacity,
        Duplicate,
        AlreadyActive,
        Conflict,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum OrderEventTrigger {
        Immediate,
        Migration,
        DevBuy {
            filter: DevTriggerFilter,
        },
        DevSell {
            filter: DevTriggerFilter,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Eq, PartialEq, Copy, Hash)]
    #[proto_message]
    pub struct OrderId(
        pub i64,
    );

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct OrderMeta {
        pub trigger: OrderEventTrigger,
        pub left_attempts: i8,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum OrderState {
        Placed {
            id: OrderId,
            left_attempts: i8,
            expire_timestamp_utc: i64,
            status: OrderStatus,
            activate_timestamp_utc: u64,
            mint: Address,
        },
        Api {
            id: ::core::option::Option<OrderId>,
            expire_dur: ::core::option::Option<TimeDelta>,
            activate_dur: ::core::option::Option<TimeDelta>,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum OrderStatus {
        Execute,
        Skip,
        Remove,
    }

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum ParsedTradeUi {
        Buy {
            mint: Address,
            ticker: ::proto_rs::alloc::string::String,
            base: SolanaLamports,
            quote: ::core::option::Option<QuoteLamports>,
            mc_usd: ::core::option::Option<UD128>,
            price_usd: ::core::option::Option<UD128>,
            native_quote: ::core::option::Option<SolanaLamports>,
            quote_mint: ::core::option::Option<Address>,
            expenses: ::core::option::Option<TradeExpenses>,
            hops: ::proto_rs::alloc::vec::Vec<TradeHopUi>,
        },
        Sell {
            mint: Address,
            ticker: ::proto_rs::alloc::string::String,
            base: SolanaLamports,
            quote: ::core::option::Option<QuoteLamports>,
            pnl: ::core::option::Option<UD128>,
            mc_usd: ::core::option::Option<UD128>,
            price_usd: ::core::option::Option<UD128>,
            native_quote: ::core::option::Option<SolanaLamports>,
            quote_mint: ::core::option::Option<Address>,
            expenses: ::core::option::Option<TradeExpenses>,
            hops: ::proto_rs::alloc::vec::Vec<TradeHopUi>,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Ping {
        pub count: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Pong {
        pub count: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum ProcKind {
        Aura,
        Jito,
        Bloxroute,
        Nozomi,
        NextBlock,
        Slot0,
        Astra,
        BlockRazor,
        Node1,
        TpuPen,
        Helius,
        Stellium,
        Soyas,
        Falcon,
        Raiden,
        Circular,
        FlashBlock,
        Meridian,
        Blocksprint,
        Landx,
        Manka,
        Blockrush,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ProcessorStats {
        pub total_slot_lat: u64,
        pub sent_txn_count: u64,
        pub landed_txn_count: u64,
        pub error_txn_count: u64,
        pub prio_fee: u64,
        pub tip: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Pubkeys {
        pub values: ::proto_rs::alloc::vec::Vec<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct QuoteConversion {
        pub denomination_mint: Address,
        pub rate: UD128,
        pub valuation_pool: ::core::option::Option<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy, PartialEq, Eq)]
    #[proto_message]
    pub enum QuoteOutput {
        Known(
            QuoteLamportsKind,
        ),
        Custom(
            Address,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct QuoteState {
        pub usd_buy: Usd,
        pub usd_sell: Usd,
        pub usd_sell_unknown: Usd,
        pub sol_buy: Sol,
        pub sol_sell: Sol,
        pub sol_sell_unknown: Sol,
        pub network_spent: Lamports,
        pub tip_spent: Lamports,
        pub aura_spent: Lamports,
        pub valuation_incomplete: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RawOrder {
        pub slippage: UD128,
        pub tip: Lamports,
        pub fee: Lamports,
        pub target: Target,
        pub amount: SwapAmount,
        pub procs: TxnProcessors,
        pub nonce: UserNonceStrategy,
        pub slot_latency: u8,
        #[serde(default = "crate::consts::default_max_tax")]
        pub max_tax: ::core::option::Option<UD128>,
        #[serde(default)]
        pub fee_mode: FeeMode,
        #[serde(default)]
        pub max_leader_rtt_ms: ::core::option::Option<u32>,
        #[serde(default)]
        pub max_price_impact: ::core::option::Option<UD128>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct ReferralInfo {
        pub nickname: ::core::option::Option<::std::string::String>,
        pub referrer_nickname: ::core::option::Option<::std::string::String>,
        #[proto(tag = 4)]
        pub referrals_count: u64,
    }

    #[derive(Debug)]
    #[proto_message]
    pub struct RegisterUserReq {
        pub keypair: Keypair,
        pub referral: ::core::option::Option<::std::string::String>,
        pub referrer_id: ::core::option::Option<u64>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RemoveWallet {
        pub to_remove: Address,
        pub new: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RestoreWalletMarketsReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RestoreWalletMarketsResult {
        pub attempted_mints: u32,
        pub restored_markets: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RevokeConnectionReq {
        pub id: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct RevokeSelfReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SellAllRequest {
        pub wallet: ::core::option::Option<Address>,
        pub sell_known_quotes: bool,
        pub base_mints: ::proto_rs::alloc::vec::Vec<Address>,
        #[serde(default = "crate::consts::default_max_tax")]
        pub max_tax: ::core::option::Option<UD128>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SellAllResult {
        pub sells_queued: u32,
        pub total_amount_out: D128,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum SnipeBuyAmount {
        Fixed,
        PercSelf,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeCfgId {
        pub id: SnipeTaskId,
        pub name: ::proto_rs::alloc::string::String,
        pub is_on: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeCfgIds {
        pub ids: ::proto_rs::alloc::vec::Vec<SnipeCfgId>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeImportReq {
        pub request_id: u64,
        pub updates: ::proto_rs::alloc::vec::Vec<SnipeUpdateField>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum SnipeSellAmount {
        Fixed,
        PercSelf,
        Init,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeTask {
        pub cfg_id: ::core::option::Option<SnipeTaskId>,
        pub user_id: UserId,
        pub flags: SnipeTaskFlags,
        pub values: SnipeTaskValues,
        pub triggers: SnipeTaskTriggers,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeTaskFlags {
        pub is_on: bool,
        pub blacklist: bool,
        pub snipe_all: bool,
        pub creation: bool,
        pub migration: bool,
        pub pump: bool,
        pub pump_mayhem: bool,
        pub ray_amm: bool,
        pub ray_cpmm: bool,
        pub pump_amm: bool,
        pub ray_ll: bool,
        pub bonk: bool,
        pub use_time: bool,
        pub min_age: u64,
        pub max_age: u64,
        pub min_dev_buy: u64,
        pub max_dev_buy: u64,
        pub buy_freezable: bool,
        pub buy_mintable: bool,
        pub use_mcap: bool,
        pub config_limits: bool,
        pub buys_left: i16,
        pub buy_mode: bool,
        pub sell_mode: bool,
        pub buy_user_nonce: UserNonceStrategy,
        pub sell_user_nonce: UserNonceStrategy,
        pub pump_create_v2: bool,
        pub txn_legacy: bool,
        pub txn_v0: bool,
        pub txn_v1: bool,
        pub min_compute_unit_limit: u32,
        pub max_compute_unit_limit: u32,
        pub min_compute_unit_price: u64,
        pub max_compute_unit_price: u64,
        pub min_account_data_size: u32,
        pub max_account_data_size: u32,
        pub mint_prefix: u64,
        pub mint_suffix: u64,
        pub use_compute_unit_limit: bool,
        pub use_compute_unit_price: bool,
        pub use_account_data_size: bool,
        pub use_mint_prefix: bool,
        pub use_mint_suffix: bool,
        pub not_mint_prefix: bool,
        pub not_mint_suffix: bool,
        pub pump_cashback: bool,
        pub pump_amm_mayhem: bool,
        pub pump_amm_cashback: bool,
        pub quote_sol: bool,
        pub quote_usdc: bool,
        pub quote_usdt: bool,
        pub quote_usd1: bool,
        pub token_type: TokenTypeFilter,
        pub meteora_dlmm: bool,
        pub shred: bool,
        pub quote_custom: bool,
        pub ray_clmm: bool,
        #[serde(default = "crate::serde_true")]
        pub meteora_dbc: bool,
        #[serde(default = "crate::serde_true")]
        pub meteora_damm_v2: bool,
        #[serde(default)]
        pub meteora_dlmm_pro: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub struct SnipeTaskId(
        pub i64,
    );

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeTaskTriggers {
        pub devs: ::proto_rs::alloc::vec::Vec<Address>,
        pub mints: ::proto_rs::alloc::vec::Vec<Address>,
        pub blacklist: ::proto_rs::alloc::vec::Vec<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeTaskValues {
        pub name: ::proto_rs::alloc::string::String,
        pub min_mcap: UD128,
        pub max_mcap: UD128,
        pub limit_orders: ApiOrders,
        pub use_limit_orders: bool,
        pub latest_state_slippage: bool,
        pub allow_multiple_actions_for_mint: bool,
        pub allow_multiple_actions_for_dev: bool,
        pub buy_amount: SnipeBuyAmount,
        pub buy_perc: UD128,
        pub buy_exact: QuoteLamports,
        pub buy_slippage: UD128,
        pub buy_tip: Lamports,
        pub buy_fee: Lamports,
        pub max_slot_latency_buy: u8,
        pub sell_amount: SnipeSellAmount,
        pub sell_perc: UD128,
        pub sell_exact: QuoteLamports,
        pub sell_slippage: UD128,
        pub sell_tip: Lamports,
        pub sell_fee: Lamports,
        pub max_slot_latency_sell: u8,
        pub buy_procs: TxnProcessors,
        pub sell_procs: TxnProcessors,
        pub wallet: Address,
        pub max_buys_per_dev: u8,
        pub dev_buys: Lru<Address, u32, 4000>,
        pub quote_whitelist: CustomQuoteWhitelist,
        #[serde(default = "crate::consts::default_max_tax")]
        pub max_tax: ::core::option::Option<UD128>,
        #[serde(default)]
        pub buy_fee_mode: FeeMode,
        #[serde(default)]
        pub sell_fee_mode: FeeMode,
        #[serde(default)]
        pub max_leader_rtt_ms: ::core::option::Option<u32>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct SnipeUpdate {
        pub cfg_id: SnipeTaskId,
        pub updates: ::proto_rs::alloc::vec::Vec<SnipeUpdateField>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum SnipeUpdateField {
        BuyMode(
            bool,
        ),
        BuyAmount(
            SnipeBuyAmount,
        ),
        SellAmount(
            SnipeSellAmount,
        ),
        SellMode(
            bool,
        ),
        ConfigLimits(
            bool,
        ),
        LeftBuys(
            u8,
        ),
        TxnProcBuy(
            TxnProcessors,
        ),
        TxnProcSell(
            TxnProcessors,
        ),
        LimitOrders(
            ApiOrders,
        ),
        Devs(
            ConfigPubkeys,
        ),
        Mints(
            ConfigPubkeys,
        ),
        BlackList(
            ConfigPubkeys,
        ),
        BlacklistSwitch(
            bool,
        ),
        Name(
            ::proto_rs::alloc::string::String,
        ),
        MinMcap(
            UD128,
        ),
        MaxMcap(
            UD128,
        ),
        UseLimitOrders(
            bool,
        ),
        LatestStateSlippage(
            bool,
        ),
        AllowMultipleActionsForMint(
            bool,
        ),
        AllowMultipleActionsForDev(
            bool,
        ),
        BuyAmountPerc(
            UD128,
        ),
        SellAmountPerc(
            UD128,
        ),
        BuyAmountFixed(
            QuoteLamports,
        ),
        SellAmountFixed(
            QuoteLamports,
        ),
        BuySlippage(
            UD128,
        ),
        BuyTip(
            Lamports,
        ),
        BuyFee(
            Lamports,
        ),
        MaxSlotLatencyBuy(
            u8,
        ),
        SellSlippage(
            UD128,
        ),
        SellTip(
            Lamports,
        ),
        SellFee(
            Lamports,
        ),
        MaxSlotLatencySell(
            u8,
        ),
        IsOn(
            bool,
        ),
        SnipeAll(
            bool,
        ),
        Creation(
            bool,
        ),
        Migration(
            bool,
        ),
        Pump(
            bool,
        ),
        PumpMayhem(
            bool,
        ),
        RayAmm(
            bool,
        ),
        RayCpmm(
            bool,
        ),
        PumpAmm(
            bool,
        ),
        RayLl(
            bool,
        ),
        Bonk(
            bool,
        ),
        UseAge(
            bool,
        ),
        MinAge(
            u64,
        ),
        MaxAge(
            u64,
        ),
        BuyFreezable(
            bool,
        ),
        BuyMintable(
            bool,
        ),
        UseMcap(
            bool,
        ),
        MinDevBuy(
            Lamports,
        ),
        MaxDevBuy(
            Lamports,
        ),
        BuyNonce(
            UserNonceStrategy,
        ),
        SellNonce(
            UserNonceStrategy,
        ),
        SetWallet(
            Address,
        ),
        PumpCreateV2(
            bool,
        ),
        TxnLegacy(
            bool,
        ),
        TxnV0(
            bool,
        ),
        TxnV1(
            bool,
        ),
        MinComputeUnitLimit(
            u32,
        ),
        MaxComputeUnitLimit(
            u32,
        ),
        MinComputeUnitPrice(
            u64,
        ),
        MaxComputeUnitPrice(
            u64,
        ),
        MinAccountDataSize(
            u32,
        ),
        MaxAccountDataSize(
            u32,
        ),
        MintPrefix(
            u64,
        ),
        MintSuffix(
            u64,
        ),
        UseComputeUnitLimit(
            bool,
        ),
        UseComputeUnitPrice(
            bool,
        ),
        UseAccountDataSize(
            bool,
        ),
        UseMintPrefix(
            bool,
        ),
        UseMintSuffix(
            bool,
        ),
        NotMintPrefix(
            bool,
        ),
        NotMintSuffix(
            bool,
        ),
        PumpCashback(
            bool,
        ),
        PumpAmmMayhem(
            bool,
        ),
        PumpAmmCashback(
            bool,
        ),
        QuoteSol(
            bool,
        ),
        QuoteUsdc(
            bool,
        ),
        QuoteUsdt(
            bool,
        ),
        QuoteUsd1(
            bool,
        ),
        TokenType(
            TokenTypeFilter,
        ),
        MeteoraDlmm(
            bool,
        ),
        Shred(
            bool,
        ),
        QuoteCustom(
            bool,
        ),
        RayClmm(
            bool,
        ),
        MaxBuysPerDev(
            u8,
        ),
        UseQuoteWhitelist(
            bool,
        ),
        QuoteWhitelist(
            ConfigPubkeys,
        ),
        ResetDevBuys(
            Pubkeys,
        ),
        ResetMintActions(
            Pubkeys,
        ),
        MeteoraDbc(
            bool,
        ),
        MeteoraDammV2(
            bool,
        ),
        MaxTax {
            maximum: ::core::option::Option<UD128>,
        },
        BuyFeeMode(
            FeeMode,
        ),
        SellFeeMode(
            FeeMode,
        ),
        MaxLeaderRttMs {
            maximum: ::core::option::Option<u32>,
        },
        MeteoraDlmmPro(
            bool,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Social {
        pub name: ::proto_rs::alloc::string::String,
        pub value: ::proto_rs::alloc::string::String,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[serde(from = "crate::client::StoredSwapAmount")]
    #[proto_message]
    pub enum SwapAmount {
        Buy(
            QuoteLamports,
        ),
        BuyPerc {
            amount: UD128,
        },
        SellPerc {
            amount: UD128,
            quote_output: ::core::option::Option<QuoteOutput>,
        },
        SellOut {
            amount: u64,
            kind: QuoteLamportsKind,
            quote_output: ::core::option::Option<QuoteOutput>,
        },
        SellInit {
            quote_output: ::core::option::Option<QuoteOutput>,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum SwapFailure {
        DurableNonceUnavailable,
        InsufficientBalance,
        ZeroAmount,
        PriceImpactExceeded,
        WalletNotFound,
        NoTransactionSignatures,
        NoEnabledEvents,
        NoEnabledActions,
        AttemptsExhausted,
        DlmmTwoHopArrayLimit,
        UnfavorableSolQuoteRate,
        UnfavorableUsdQuoteRate,
        NoKnownQuoteRoute,
        ClmmRouteUnavailable,
        ClmmTwoHopArrayLimit,
        SwapBudgetTooSmall,
        InvalidRoute,
        NoBuyRoute,
        TaxExceeded,
        TaxUnavailable,
        UnfavorableRoute,
        StaleDataProtection,
        TaskInactive,
        BuyLimitExhausted,
        RequestedQuoteUnavailable,
        UnfavorableSell,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum Target {
        Price {
            price: UD128,
            direction: Direction,
            denomination: ::core::option::Option<QuoteKind>,
        },
        Profit {
            init_profit_perc: UD128,
            recalced_profit: ::core::option::Option<UD128>,
            direction: Direction,
        },
        MovingPerc {
            price_perc: UD128,
            local_ath: ::core::option::Option<UD128>,
            direction: Direction,
            denomination: ::core::option::Option<QuoteKind>,
        },
        PricePerc {
            price_perc: UD128,
            price: ::core::option::Option<UD128>,
            direction: Direction,
            denomination: ::core::option::Option<QuoteKind>,
        },
        Mcap {
            mcap: UD128,
            price: ::core::option::Option<UD128>,
            direction: Direction,
        },
        Market {
            mode: MarketExecuteMode,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TokenAccountKind {
        Ata {
            bump: u8,
        },
        CanonicalPda {
            bump: u8,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TokenAccountKindUi {
        Ata,
        Pda,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenBalanceInner {
        pub pda_balance: TokenBalanceSealed,
        pub ata_balance: TokenBalanceSealed,
        pub pda_bump: u8,
        pub ata_bump: u8,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenBalanceSealed {
        pub balance: u64,
        pub slot: u64,
        pub account_exists: bool,
        pub trading_restricted: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenLimitOrders {
        pub mint: Address,
        pub orders: ::proto_rs::alloc::vec::Vec<ApiLimitOrder>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenMeta {
        pub supply: ::core::option::Option<SolanaLamports>,
        pub tax_bps: ::core::option::Option<UD128>,
        pub ticker: ::proto_rs::alloc::string::String,
        pub name: ::proto_rs::alloc::string::String,
        pub mint_auth: bool,
        pub freeze_auth: bool,
        pub socials: ::proto_rs::alloc::vec::Vec<Social>,
        pub uri: ::proto_rs::alloc::string::String,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPool {
        pub mint: Address,
        pub pool_id: Address,
        pub pool_type: DexType,
        pub migration_status: MigrationStatus,
        pub price: UD128,
        pub base_liq_raw: SolanaLamports,
        pub quote_liq_raw: SolanaLamports,
        pub base_liq_v: SolanaLamports,
        pub quote_liq_v: SolanaLamports,
        pub quote_mint: Address,
        pub market_cap: ::core::option::Option<UD128>,
        pub liquidity_quote: UD128,
        pub quote_conversion: ::core::option::Option<QuoteConversion>,
        pub quote_symbol: ::core::option::Option<::std::string::String>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPosition {
        pub mint: Address,
        pub ticker: ::proto_rs::alloc::string::String,
        pub pnl: ::core::option::Option<UD128>,
        pub quote_value: QuoteLamports,
        pub orders_num: u32,
        pub last_traded_slot: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPositions {
        pub v: ::proto_rs::alloc::vec::Vec<TokenPosition>,
        pub sol_balance: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPositionsReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPositionsUi {
        pub positions: ::proto_rs::alloc::vec::Vec<TokenPosition>,
        pub sol_balance: Lamports,
        pub selected: ::core::option::Option<TokenTradeState>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenPositionsUiReq {
        pub mint: ::core::option::Option<Address>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenStatus {
        pub most_liq_pool: TokenPool,
        pub token_meta: TokenMeta,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenTradeState {
        pub pda_balance: TokenBalanceSealed,
        pub ata_balance: TokenBalanceSealed,
        pub base: SolanaLamportsKind,
        pub is_2022: bool,
        pub base_buy: SolanaLamports,
        pub base_sell: SolanaLamports,
        pub buy_n: u32,
        pub sell_n: u32,
        pub last_traded_slot: u64,
        pub quote: QuoteState,
        pub total_quote_position: ::core::option::Option<QuoteLamports>,
        pub mint: Address,
        pub pnl: ::core::option::Option<UD128>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TokenTradeStateInner {
        pub base_buy: SolanaLamports,
        pub base_sell: SolanaLamports,
        pub quote: QuoteState,
        pub buy_n: u32,
        pub sell_n: u32,
        pub last_traded_slot: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TokenTypeFilter {
        All,
        Token,
        Token2022,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Trade {
        pub mint: Address,
        pub pool_id: Address,
        pub trader: Address,
        pub dex_data: DexType,
        pub base: SolanaLamports,
        pub quote: SolanaLamports,
        pub side: TradeType,
        pub pre_base_balance: SolanaLamports,
        pub pre_quote_balance: SolanaLamports,
        pub liq: LiqState,
        pub migration: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TradeExpenses {
        pub network: Lamports,
        pub tip: Lamports,
        pub aura: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TradeFilters {
        pub min_mcap: ::core::option::Option<UD128>,
        pub max_mcap: ::core::option::Option<UD128>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TradeHopUi {
        pub mint: Address,
        pub ticker: ::proto_rs::alloc::string::String,
        pub base: SolanaLamports,
        pub native_quote: SolanaLamports,
        pub quote_mint: Address,
        pub side: TradeType,
        pub mc_usd: ::core::option::Option<UD128>,
        pub price_usd: ::core::option::Option<UD128>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TradeResponse {
        pub slot: u64,
        pub order_results: ::proto_rs::alloc::vec::Vec<OrderEditResult>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TradeStateUpdate {
        Landed {
            signature: Signature,
            state: TxnConfirmState,
            fingerprint: ::core::option::Option<CuFingerprint>,
        },
        Lost {
            signatures: ::proto_rs::alloc::vec::Vec<Signature>,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum TradeType {
        Sell,
        Buy,
        AddLiquidity,
        RemoveLiquidity,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TransactionErrorWithAccount {
        pub account: ::core::option::Option<Address>,
        pub err: TransactionError,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TurnOffAll;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TurnOnAll;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TxnConfirmState {
        Failed {
            tips: TxnTipsParsed,
            cu: u32,
            err: TransactionErrorWithAccount,
            proc: ProcKind,
            slot_sent: u64,
            slot_land: u64,
            idx_sent: u64,
            idx_land: u64,
        },
        Confirmed {
            trades: ::proto_rs::alloc::vec::Vec<ParsedTradeUi>,
            tips: TxnTipsParsed,
            cu: u32,
            proc: ProcKind,
            slot_sent: u64,
            slot_land: u64,
            idx_sent: u64,
            idx_land: u64,
        },
        Lost,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum TxnNonce {
        Custom,
        Durable,
        None,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TxnProcessors {
        pub jito_validators: bool,
        pub aura: bool,
        #[serde(default, skip_serializing)]
        pub bloxroute: bool,
        pub nozomi: bool,
        #[serde(default, skip_serializing)]
        pub next_block: bool,
        #[serde(default, skip_serializing)]
        pub slot0: bool,
        pub astra: bool,
        #[serde(default, skip_serializing)]
        pub block_razor: bool,
        pub node1: bool,
        #[serde(default = "crate::serde_true")]
        pub helius: bool,
        #[serde(default, skip_serializing)]
        pub stellium: bool,
        #[serde(default, skip_serializing)]
        pub soyas: bool,
        #[serde(default, skip_serializing)]
        pub falcon: bool,
        #[serde(default, skip_serializing)]
        #[proto(tag = 15)]
        pub circular: bool,
        #[serde(default, skip_serializing)]
        #[proto(tag = 16)]
        pub flash_block: bool,
        #[serde(default, skip_serializing, alias = "moon")]
        #[proto(tag = 17)]
        pub meridian: bool,
        #[serde(default, skip_serializing)]
        #[proto(tag = 18)]
        pub blocksprint: bool,
        #[serde(default = "crate::serde_true")]
        #[proto(tag = 19)]
        pub aura_revert: bool,
        #[serde(default = "crate::serde_true")]
        #[proto(tag = 20)]
        pub landx: bool,
        #[serde(default, skip_serializing)]
        #[proto(tag = 21)]
        pub manka: bool,
        #[serde(default, skip_serializing)]
        #[proto(tag = 22)]
        pub blockrush: bool,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TxnProcessorsStats {
        pub jito: ProcessorStats,
        pub aura: ProcessorStats,
        pub bloxroute: ProcessorStats,
        pub nozomi: ProcessorStats,
        pub next_block: ProcessorStats,
        pub slot0: ProcessorStats,
        pub astra: ProcessorStats,
        pub block_razor: ProcessorStats,
        pub tpu_pen: ProcessorStats,
        pub node1: ProcessorStats,
        pub stellium: ProcessorStats,
        pub helius: ProcessorStats,
        pub soyas: ProcessorStats,
        pub falcon: ProcessorStats,
        #[proto(tag = 16)]
        pub circular: ProcessorStats,
        #[proto(tag = 17)]
        pub flashblock: ProcessorStats,
        #[proto(tag = 18)]
        pub meridian: ProcessorStats,
        #[proto(tag = 19)]
        pub blocksprint: ProcessorStats,
        #[proto(tag = 20)]
        pub landx: ProcessorStats,
        #[proto(tag = 21)]
        pub manka: ProcessorStats,
        #[proto(tag = 22)]
        pub blockrush: ProcessorStats,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TxnProcsStatReq;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct TxnTipsParsed {
        pub priority: Lamports,
        pub jito: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum UnwrapWsolAmount {
        All,
        Some(
            u64,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UnwrapWsolRequest {
        pub owner: Address,
        pub kind: TokenAccountKindUi,
        pub amount: UnwrapWsolAmount,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UpdateLimitOrdersResponse {
        pub total_orders: u32,
        pub results: ::proto_rs::alloc::vec::Vec<OrderEditResult>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UpdateNoncesReq {
        pub wallet: Address,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UpdateNoncesResp {
        pub found: u8,
        pub updated: u8,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UpdateTokenLimitOrders {
        pub mint: Address,
        pub orders: ApiOrders,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum UserAction {
        TradeCallback(
            TradeStateUpdate,
        ),
        TradeEvent(
            ConfirmState,
        ),
        OrderEvent(
            TokenLimitOrders,
        ),
        TokenTradeStats(
            TokenTradeState,
        ),
        Ping(
            Ping,
        ),
        Pong(
            Pong,
        ),
        Error(
            UserActionError,
        ),
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub enum UserActionError {
        Swap {
            mint: Address,
            reason: SwapFailure,
            alternative_route: ::core::option::Option<BalanceShortfall>,
            details: ::core::option::Option<::std::string::String>,
        },
        LimitOrder {
            mint: Address,
            order_id: ::core::option::Option<OrderId>,
            reason: LimitOrderFailure,
            alternative_route: ::core::option::Option<BalanceShortfall>,
            details: ::core::option::Option<::std::string::String>,
        },
        Snipe {
            mint: Address,
            task_id: SnipeTaskId,
            task_name: ::proto_rs::alloc::string::String,
            reason: SwapFailure,
            alternative_route: ::core::option::Option<BalanceShortfall>,
            details: ::core::option::Option<::std::string::String>,
        },
        Copytrade {
            mint: Address,
            cfg_id: CtTaskId,
            config_name: ::proto_rs::alloc::string::String,
            reason: SwapFailure,
            balance_shortfall: ::core::option::Option<BalanceShortfall>,
            alternative_route: ::core::option::Option<BalanceShortfall>,
            details: ::core::option::Option<::std::string::String>,
        },
        NonceRecovery {
            wallet: Address,
            message: ::proto_rs::alloc::string::String,
        },
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UserActionEventSub;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UserBe {
        pub active_wallet: Address,
        pub wallets: ::proto_rs::alloc::vec::Vec<Address>,
        pub api_key: Address,
        pub balance: Lamports,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub enum UserNonceStrategy {
        Durable,
        Hybrid,
        Custom,
        All,
        AllHybrid,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct Users {
        pub users: ::proto_rs::alloc::vec::Vec<UserId>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct UtilAccsInfo {
        pub pump_uva: bool,
        pub pump_amm_uva: bool,
        pub pump_amm_uva_ata: bool,
        pub custom_nonce: bool,
        pub durable_nonces: u8,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WalletBalances {
        pub sol: TokenBalanceSealed,
        pub wsol_ata: TokenBalanceSealed,
        pub usdc_ata: TokenBalanceSealed,
        pub usd1_ata: TokenBalanceSealed,
        pub usdt_ata: TokenBalanceSealed,
        pub wsol_pda: TokenBalanceSealed,
        pub usdc_pda: TokenBalanceSealed,
        pub usd1_pda: TokenBalanceSealed,
        pub usdt_pda: TokenBalanceSealed,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WalletCashbackUi {
        pub approx_net_usd: UD128,
        pub claimable_accounts: u32,
        pub unpriced_accounts: u32,
        pub pending_accounts: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WalletCleanupUi {
        pub protected_lamports: Lamports,
        pub protected_accounts: u32,
        pub all_lamports: Lamports,
        pub all_accounts: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WalletTaInfo {
        pub wsol_ata: bool,
        pub usdc_ata: bool,
        pub usd1_ata: bool,
        pub usdt_ata: bool,
        pub wsol_pda: bool,
        pub usdc_pda: bool,
        pub usd1_pda: bool,
        pub usdt_pda: bool,
        pub positions: u32,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WalletUtilAccountsInfo {
        pub token_accounts: WalletTaInfo,
        pub util_accs: UtilAccsInfo,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[proto_message]
    pub struct WrapWsolRequest {
        pub owner: Address,
        pub kind: TokenAccountKindUi,
        pub amount: u64,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Copy)]
    #[proto_message]
    pub struct WsolSettings {
        pub auto_wrap: bool,
        pub auto_unwrap: AutoUnwrapWsol,
    }

}
