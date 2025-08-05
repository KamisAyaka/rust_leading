# Leading - Solana DeFi 借贷协议

Leading 是一个基于 Solana 区块链的去中心化金融（DeFi）借贷协议智能合约项目。该项目使用 Anchor 框架开发，允许用户存入资产、借入资产，并实现抵押品清算机制。

## 🏗️ 项目架构

```mermaid
graph TD
    A[Leading Program] --> B[State]
    A --> C[Instructions]
    A --> D[Constants]
    A --> E[Error]

    C --> C1[Admin]
    C --> C2[Deposit]
    C --> C3[Withdraw]
    C --> C4[Borrow]
    C --> C5[Repay]
    C --> C6[Liquidate]

    B --> B1[User Account]
    B --> B2[Bank Account]

    C1 --> B1
    C1 --> B2
    C2 --> B1
    C2 --> B2
    C3 --> B1
    C3 --> B2
    C4 --> B1
    C4 --> B2
    C5 --> B1
    C5 --> B2
    C6 --> B1
    C6 --> B2
```

### 核心组件

1. **State**: 定义程序的状态结构

   - `User`: 用户账户信息，包括存款、借款和相关份额
   - `Bank`: 银行账户信息，包括总存款、总借款和风险参数

2. **Instructions**: 程序的所有指令实现

   - `init_bank`: 初始化银行账户
   - `init_user`: 初始化用户账户
   - `deposit`: 存款功能
   - `withdraw`: 提款功能
   - `borrow`: 借款功能
   - `repay`: 还款功能
   - `liquidate`: 清算功能

3. **Constants**: 定义程序常量

   - 价格预言机 feed ID
   - 最大价格数据年龄

4. **Error**: 自定义错误类型

## 🚀 功能特性

- **存款**: 用户可以存入 SOL 和 USDC 资产
- **借款**: 用户可以借入资产，以存款作为抵押
- **还款**: 用户可以偿还借款
- **提款**: 用户可以提取存款
- **清算**: 当用户的抵押品价值低于阈值时，其他用户可以清算其抵押品
- **风险管理**: 通过 LTV（Loan-to-Value）和清算阈值控制风险

## 📦 技术栈

- [Anchor](https://book.anchor-lang.com/) - Solana 的框架
- [Rust](https://www.rust-lang.org/) - 智能合约编程语言
- [TypeScript](https://www.typescriptlang.org/) - 测试和脚本
- [Solana](https://solana.com/) - 区块链平台

## 🛠️ 开发环境设置

### 先决条件

- Rust 和 Cargo
- Solana CLI 工具
- Anchor CLI
- Node.js 和 Yarn

### 安装

```bash
# 克隆项目
git clone <repository-url>
cd leading

# 安装依赖
yarn install
```

### 构建程序

```bash
anchor build
```

### 运行测试

```bash
anchor test
```

## 🧪 测试

项目使用 Bankrun 进行测试，这是一种用于 Solana 程序的测试框架。测试文件位于 [tests/](tests/) 目录中。

运行测试:

```bash
anchor test
```

## 📚 程序接口

### 指令

1. **init_bank**

   - 初始化一个新的银行账户
   - 设置清算阈值和最大 LTV

2. **init_user**

   - 为用户初始化账户
   - 设置用户将使用的 USDC 地址

3. **deposit**

   - 存入指定数量的资产

4. **withdraw**

   - 提取指定数量的资产

5. **borrow**

   - 借入指定数量的资产

6. **repay**

   - 偿还指定数量的借款

7. **liquidate**
   - 清算抵押不足的用户

## 📖 使用示例

```javascript
// 初始化用户账户
const tx = await program.methods
  .initUser(usdcMintPublicKey)
  .accounts({
    signer: provider.wallet.publicKey,
  })
  .rpc();
```

## 🤝 贡献

欢迎贡献！请 Fork 仓库并创建 Pull Request。

## 📄 许可证

该项目使用 ISC 许可证 - 请参阅 [LICENSE](LICENSE) 文件了解详情。
