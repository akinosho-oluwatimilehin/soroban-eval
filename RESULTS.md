# Results

Passed runs / total runs. Updated 2027-01-02. Stellar skill commit `d6062d6`.
The skill's text is added to the prompt; this is not an agent with the skill installed.

| Model | Task | Without skill | With skill |
|---|---|---|---|
| gemini-3.5-flash-lite | 001-timelock-vault | 9/10 | 2/10 |
| gemini-3.5-flash-lite | 002-escrow-arbiter | 0/10 | 1/10 |
| gemini-3.5-flash-lite | 003-capped-allowance | 6/10 | 9/10 |
| gemini-3.5-flash-lite | 004-multisig-approval | 10/10 | 9/10 |
| gemini-3.5-flash-lite | 005-token-vesting | 0/10 | 0/10 |
| gemini-3.5-flash-lite | 006-milestone-escrow | 2/10 | 6/10 |
| gemini-3.5-flash-lite | 007-crowdfund-refunds | 10/10 | 10/10 |
| gemini-3.5-flash-lite | 008-name-registry | 9/10 | 8/10 |
| gemini-3.5-flash-lite | 009-constant-product-swap | 9/10 | 10/10 |
| gemini-3.5-flash-lite | 010-merkle-airdrop | 0/10 | 1/10 |
| gemini-3.5-flash-lite | 011-staking-rewards | 3/10 | 6/10 |
| gemini-3.5-flash-lite | 012-lending-collateral | 9/10 | 3/10 |
| gemini-3.5-flash-lite | 013-storage-ttl | 3/10 | 9/10 |
| gemini-3.5-flash-lite | **All tasks** | 70/130 | 74/130 |

## Failure reasons

| Model | Condition | Compile errors | Test failures | Rejections |
|---|---|---|---|---|
| gemini-3.5-flash-lite | Without skill | 44 | 16 | 0 |
| gemini-3.5-flash-lite | With skill | 26 | 30 | 0 |

## Token usage

First answers only. Retries are not counted.

| Model | Input tokens | Output tokens | Total tokens | Measured runs |
|---|---|---|---|---|
| gemini-3.5-flash-lite | 536190 | 117213 | 653403 | 60/260 |
