use anchor_lang::prelude::*;

/// 自定义错误码枚举
/// 定义了协议中可能出现的各种错误情况
#[error_code]
pub enum ErrorCode {
    /// 资金不足错误
    /// 当用户尝试提取或转移超过其余额的资金时触发
    #[msg("Insufficient Funds")]
    InsufficientFunds,
    
    /// 超出可借金额错误
    /// 当用户尝试借入超过其抵押品允许的最大金额时触发
    #[msg("Over Borrowable Amount")]
    OverBorrowableAmount,
    
    /// 超出还款金额错误
    /// 当用户尝试还款超过其实际欠款金额时触发
    #[msg("Over Repay Amount")]
    OverRepay,
    
    /// 健康因子过高错误
    /// 当尝试清算一个健康因子仍然很高的用户时触发
    #[msg("Health Factor Too High")]
    HealthFactorTooHigh,
}