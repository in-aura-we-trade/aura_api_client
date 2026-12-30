use core::fmt::Display;

use crate::types::LimitOrderFailure;
use crate::types::SwapFailure;
use crate::types::UserActionError;

impl From<&SwapFailure> for &'static str {
    fn from(reason: &SwapFailure) -> Self {
        match reason {
            SwapFailure::StaleDataProtection => {
                "Action was attempted but not executed because stale data protection detected missing mint metadata. No transaction was sent."
            }
            SwapFailure::TaskInactive => "Task is inactive; no transaction was sent.",
            SwapFailure::BuyLimitExhausted => "Task buy limit is exhausted; no transaction was sent.",
            SwapFailure::DurableNonceUnavailable => {
                "No durable nonce is available. Open a D.Nonce account or select a nonce strategy with fallback."
            }
            SwapFailure::InsufficientBalance => {
                "Selected wallet has insufficient balance for this swap."
            }
            SwapFailure::ZeroAmount => "Calculated swap amount is zero.",
            SwapFailure::PriceImpactExceeded => {
                "Swap exceeded the configured maximum price impact."
            }
            SwapFailure::WalletNotFound => "The configured wallet no longer exists.",
            SwapFailure::NoTransactionSignatures => {
                "All transaction processors returned no signature - increase your tip or choose Aura processor"
            }
            SwapFailure::NoEnabledEvents => {
                "Config was turned off because neither creation nor migration events are enabled."
            }
            SwapFailure::NoEnabledActions => {
                "Config was turned off because it has no enabled executable action."
            }
            SwapFailure::AttemptsExhausted => {
                "Config was turned off after 100 consecutive matches produced no successful action."
            }
            SwapFailure::DlmmTwoHopArrayLimit => {
                "Insufficient DLMM liquidity within the two-bin-array limit per swap. Reduce the swap amount."
            }
            SwapFailure::UnfavorableSolQuoteRate => {
                "Swap aborted: SOL/WSOL would buy over 5% less custom quote than an equivalent USD budget, and this wallet has insufficient USD for the better route. Add the USD token used by that route (USDC, USDT or USD1), or acquire the custom quote first."
            }
            SwapFailure::UnfavorableUsdQuoteRate => {
                "Swap aborted: USD (USDC, USDT or USD1) would buy over 5% less custom quote than an equivalent SOL/WSOL budget, and this wallet has insufficient spendable SOL/WSOL for the better route. Add SOL/WSOL for that route, or acquire the custom quote first."
            }
            SwapFailure::RequestedQuoteUnavailable => {
                "Sell skipped because no eligible route reaches the requested output mint."
            }
            SwapFailure::UnfavorableSell => {
                "Sell skipped because the requested output would return over 5% less value than the best available route."
            }
            SwapFailure::NoKnownQuoteRoute => {
                "Swap aborted: no eligible sell route to SOL/WSOL, USDC, USDT or USD1 is available within two swaps."
            }
            SwapFailure::ClmmRouteUnavailable => {
                "Swap aborted: a complete CLMM tick-array route is unavailable for this amount."
            }
            SwapFailure::ClmmTwoHopArrayLimit => {
                "Insufficient CLMM liquidity within the three-tick-array limit for this two-hop swap. Reduce the swap amount."
            }
            SwapFailure::SwapBudgetTooSmall => {
                "The swap amount is too small to cover the application fee."
            }
            SwapFailure::InvalidRoute => {
                "Swap aborted: the route does not match its pool, wallet, settings or intermediate token account."
            }
            SwapFailure::NoBuyRoute => "Swap aborted: no eligible buy route is available.",
            SwapFailure::TaxExceeded => {
                "Swap skipped: additional route taxes exceed the configured maximum."
            }
            SwapFailure::TaxUnavailable => {
                "Swap skipped: taxes for the selected route could not be calculated."
            }
            SwapFailure::UnfavorableRoute => {
                "Swap skipped: the best funded route returns over 5% fewer tokens than an alternative market route for the same budget. Fund the better route or wait for prices to converge."
            }
        }
    }
}

impl Display for SwapFailure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.into())
    }
}

impl From<&LimitOrderFailure> for &'static str {
    fn from(reason: &LimitOrderFailure) -> Self {
        match reason {
            LimitOrderFailure::StaleDataProtection => {
                "Order execution was attempted but not executed because stale data protection detected missing mint metadata. No transaction was sent; the order remains active."
            }
            LimitOrderFailure::DurableNonceUnavailable => {
                "Order was deleted because no durable nonce is available. Open a D.Nonce account or change its nonce strategy."
            }
            LimitOrderFailure::BuyPriceImpactOrSlippageExceeded => {
                "Buy order was deleted because the price moved beyond its configured slippage / maximum price-impact protection."
            }
            LimitOrderFailure::InsufficientBalance => {
                "Order was deleted because the selected wallet has insufficient balance."
            }
            LimitOrderFailure::ZeroAmount => {
                "Order was deleted because its calculated swap amount is zero."
            }
            LimitOrderFailure::NoPool => {
                "Timed order was deleted because no pool exists for the token."
            }
            LimitOrderFailure::NoActivePool => {
                "Timed order was deleted because the token has no active pool."
            }
            LimitOrderFailure::NoTransactionSignatures => {
                "Order was deleted because no transaction processor returned a signature - increase your tip or choose Aura processor"
            }
            LimitOrderFailure::TransactionTimedOut => {
                "Order was deleted after its transaction could not be confirmed before timeout."
            }
            LimitOrderFailure::TransactionFailed => {
                "Order was deleted after its transaction failed on-chain."
            }
            LimitOrderFailure::InvalidOrderOrWallet => {
                "Orders were not placed because at least one references an unknown wallet or order."
            }
            LimitOrderFailure::BatchRejected => {
                "Orders were not placed because active orders already exist or the account reached its order limit."
            }
            LimitOrderFailure::DlmmTwoHopArrayLimit => {
                "Order was deleted because the swap has insufficient DLMM liquidity within its two-bin-array account limit. Reduce the swap amount."
            }
            LimitOrderFailure::UnfavorableSolQuoteRate => {
                "Order was deleted because SOL/WSOL would buy over 5% less custom quote than an equivalent USD budget, and this wallet has insufficient USD for the better route. Add the USD token used by that route (USDC, USDT or USD1), or acquire the custom quote first."
            }
            LimitOrderFailure::UnfavorableUsdQuoteRate => {
                "Order was deleted because USD (USDC, USDT or USD1) would buy over 5% less custom quote than an equivalent SOL/WSOL budget, and this wallet has insufficient spendable SOL/WSOL for the better route. Add SOL/WSOL for that route, or acquire the custom quote first."
            }
            LimitOrderFailure::RequestedQuoteUnavailable => {
                "Order is waiting because no eligible route reaches the requested output mint."
            }
            LimitOrderFailure::UnfavorableSell => {
                "Order is waiting because the requested output would return over 5% less value than the best available route."
            }
            LimitOrderFailure::NoKnownQuoteRoute => {
                "Sell could not execute: no eligible route to SOL/WSOL, USDC, USDT or USD1 is available within two swaps."
            }
            LimitOrderFailure::ClmmRouteUnavailable => {
                "Order could not execute: a complete CLMM tick-array route is unavailable for this amount."
            }
            LimitOrderFailure::ClmmTwoHopArrayLimit => {
                "Order could not execute: insufficient CLMM liquidity within the three-tick-array limit for this two-hop swap. Reduce the swap amount."
            }
            LimitOrderFailure::SwapBudgetTooSmall => {
                "Order could not execute: the swap amount is too small to cover the application fee."
            }
            LimitOrderFailure::InvalidRoute => {
                "Order could not execute: the route does not match its pool, wallet, settings or intermediate token account."
            }
            LimitOrderFailure::NoBuyRoute => {
                "Order could not execute: no eligible buy route is available."
            }
            LimitOrderFailure::TaxExceeded => {
                "Order is waiting: additional route taxes exceed the configured maximum."
            }
            LimitOrderFailure::TaxUnavailable => {
                "Order is waiting: taxes for the selected route could not be calculated."
            }
            LimitOrderFailure::UnfavorableRoute => {
                "Order is waiting: the best funded route returns over 5% fewer tokens than an alternative market route for the same budget. Fund the better route or wait for prices to converge."
            }
        }
    }
}

impl Display for LimitOrderFailure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.into())
    }
}

// Older messages without details use the original mint-specific reason.
// New senders can supply a more precise cause without changing wire tags.
fn format_swap_failure(
    f: &mut core::fmt::Formatter<'_>,
    reason: &SwapFailure,
    details: Option<&str>,
) -> core::fmt::Result {
    if let (SwapFailure::StaleDataProtection, Some(cause)) = (reason, details) {
        return f.write_str(cause);
    }
    write!(f, "{reason}")?;
    format_details(f, details)
}

impl Display for UserActionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            UserActionError::Swap {
                mint,
                reason,
                alternative_route,
                details,
            } => {
                writeln!(f, "Swap failed")?;
                format_swap_failure(f, reason, details.as_deref())?;
                format_alternative(f, alternative_route.as_ref())?;
                write!(f, "\n\nMint: {mint}")
            }
            UserActionError::NonceRecovery { wallet, message } => {
                write!(f, "Durable nonce setup\n{message}\n\nWallet: {wallet}")
            }
            UserActionError::LimitOrder {
                mint,
                order_id: _,
                reason,
                alternative_route,
                details,
            } => {
                if let LimitOrderFailure::StaleDataProtection = reason {
                    writeln!(f, "Limit order")?;
                    f.write_str(details.as_deref().unwrap_or_else(|| reason.into()))?;
                } else {
                    write!(f, "Limit order stopped\n{reason}")?;
                    format_details(f, details.as_deref())?;
                }
                format_alternative(f, alternative_route.as_ref())?;
                write!(f, "\n\nMint: {mint}")
            }
            UserActionError::Snipe {
                mint,
                task_id: _,
                task_name,
                reason,
                alternative_route,
                details,
            } => {
                writeln!(f, "Snipe failed\nTask: {task_name}")?;
                format_swap_failure(f, reason, details.as_deref())?;
                format_alternative(f, alternative_route.as_ref())?;
                write!(f, "\n\nMint: {mint}")
            }
            UserActionError::Copytrade {
                mint,
                cfg_id: _,
                config_name,
                reason,
                balance_shortfall,
                alternative_route,
                details,
            } => {
                writeln!(f, "Copytrade failed\nConfig: {config_name}")?;
                format_swap_failure(f, reason, details.as_deref())?;
                if let Some(balance) = balance_shortfall {
                    write!(f, "\n{balance}")?;
                }
                format_alternative(f, alternative_route.as_ref())?;
                write!(f, "\n\nMint: {mint}")
            }
        }
    }
}

impl Display for crate::types::BalanceShortfall {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mint = self.quote_mint.to_string();
        let quote = match mint.as_str() {
            "So11111111111111111111111111111111111111112" => "SOL",
            "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v" => "USDC",
            "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB" => "USDT",
            "USD1ttGY1N17NEEHLmELoaybftRBUSErhqYiQzvEmuB" => "USD1",
            _ => mint.as_str(),
        };
        write!(
            f,
            "Required: {} {quote}; available: {} {quote}",
            self.required, self.available
        )?;
        if self.native_only {
            f.write_str(" (native SOL only)")?;
        }
        Ok(())
    }
}

fn format_details(f: &mut core::fmt::Formatter<'_>, details: Option<&str>) -> core::fmt::Result {
    if let Some(details) = details {
        write!(f, "\n{details}")?;
    }
    Ok(())
}

fn format_alternative(
    f: &mut core::fmt::Formatter<'_>,
    details: Option<&crate::types::BalanceShortfall>,
) -> core::fmt::Result {
    if let Some(details) = details {
        write!(f, "\nAlternative route — {details}.")?;
        if !details.native_only
            && details.quote_mint.to_string() == "So11111111111111111111111111111111111111112"
        {
            f.write_str(" SOL/WSOL are one quote balance when auto-wrap is enabled.")?;
        }
        f.write_str(
            " Required is the total quote budget, not an additional deposit; keep native SOL for transaction fees.",
        )?;
    }
    Ok(())
}

impl From<&UserActionError> for String {
    fn from(error: &UserActionError) -> Self {
        error.to_string()
    }
}

impl From<UserActionError> for String {
    fn from(error: UserActionError) -> Self {
        error.to_string()
    }
}
