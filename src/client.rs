#[path = "client/types.rs"]
#[allow(clippy::large_enum_variant, reason = "Generated shared API types mirror the server; retain their public by-value payloads instead of adding client-only boxes")]
mod api_types;
pub use api_types::types;

use types::{QuoteOutput, SwapAmount};

crate::impl_swap_amount!(SwapAmount, QuoteOutput);

impl SwapAmount {
    pub fn set_fixed(&mut self, amount: decisol::QuoteLamports) {
        *self = match self {
            Self::Buy(_) | Self::BuyPerc { .. } => Self::Buy(amount),
            _ => Self::sell_out(amount, self.quote_output()),
        };
    }

    pub const fn set_percentage(&mut self, amount: decisol::UD128) {
        *self = match self {
            Self::Buy(_) | Self::BuyPerc { .. } => Self::BuyPerc { amount },
            _ => Self::SellPerc {
                amount,
                quote_output: self.quote_output(),
            },
        };
    }
}

// Keep defaults available to api-types-only consumers as well as RPC clients.
impl Default for types::FeeMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl Default for types::CopyTradeSellAmountFilterMode {
    fn default() -> Self {
        Self::Value
    }
}

#[cfg(feature = "client-generic")]
pub mod ct_rpc;
#[cfg(feature = "client-generic")]
pub mod limit_orders_rpc;
#[cfg(feature = "client-generic")]
pub mod login_rpc;
#[cfg(feature = "client")]
pub mod partner;
#[cfg(feature = "client-generic")]
pub mod snipe_rpc;
#[cfg(feature = "client-generic")]
pub mod trade_rpc;
#[cfg(feature = "client-generic")]
pub mod utility_rpc;

#[cfg(feature = "client")]
use crate::{
    UserCtxInterceptor,
    client::{
        ct_rpc::aura_ct_rpc::aura_ct_rpc_client::AuraCtRpcClient,
        limit_orders_rpc::aura_limit_orders_rpc::aura_limit_orders_rpc_client::AuraLimitOrdersRpcClient,
        snipe_rpc::aura_snipe_rpc::aura_snipe_rpc_client::AuraSnipeRpcClient,
        trade_rpc::aura_rpc::aura_rpc_client::AuraRpcClient,
        utility_rpc::aura_utils_rpc::aura_utils_rpc_client::AuraUtilsRpcClient,
    },
};
#[cfg(feature = "client")]
use std::marker::PhantomData;
#[cfg(feature = "client")]
use tonic::{
    service::{Interceptor, interceptor::InterceptedService},
    transport::Channel,
};

#[cfg(feature = "client")]
type RpcSvc<I> = InterceptedService<Channel, I>;

#[cfg(feature = "client")]
#[derive(Clone)]
pub struct AuraClients<I, Ctx> {
    channel: Channel,
    interceptor: I,
    _ctx: PhantomData<fn() -> Ctx>,
}

#[cfg(feature = "client")]
impl<I, Ctx> AuraClients<I, Ctx>
where
    I: Interceptor + Clone + Send + 'static,
    Ctx: UserCtxInterceptor,
{
    #[inline]
    pub fn new(channel: Channel, interceptor: I) -> Self {
        Self {
            channel,
            interceptor,
            _ctx: PhantomData,
        }
    }

    #[inline]
    pub const fn channel(&self) -> &Channel {
        &self.channel
    }

    #[inline]
    pub fn aura(&self) -> AuraRpcClient<RpcSvc<I>, Ctx> {
        AuraRpcClient::with_interceptor(self.channel.clone(), self.interceptor.clone())
    }

    #[inline]
    pub fn ct(&self) -> AuraCtRpcClient<RpcSvc<I>, Ctx> {
        AuraCtRpcClient::with_interceptor(self.channel.clone(), self.interceptor.clone())
    }

    #[inline]
    pub fn snipe(&self) -> AuraSnipeRpcClient<RpcSvc<I>, Ctx> {
        AuraSnipeRpcClient::with_interceptor(self.channel.clone(), self.interceptor.clone())
    }

    #[inline]
    pub fn utils(&self) -> AuraUtilsRpcClient<RpcSvc<I>, Ctx> {
        AuraUtilsRpcClient::with_interceptor(self.channel.clone(), self.interceptor.clone())
    }

    #[inline]
    pub fn limit_orders(&self) -> AuraLimitOrdersRpcClient<RpcSvc<I>, Ctx> {
        AuraLimitOrdersRpcClient::with_interceptor(self.channel.clone(), self.interceptor.clone())
    }
}
