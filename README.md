# Solana AMM

A simple **Automated Market Maker (AMM)** built on Solana using Anchor.  
This project implements core AMM functionality such as liquidity pools, token swaps, and LP tokens with a focus on clean design and local development.

## Features

- Create liquidity pools for SPL token pairs  
- Add and remove liquidity  
- Swap tokens using a constant product formula  
- Earn fees through liquidity provision  
- Designed for localnet development and testing  

## Tech Stack

- Rust  
- Solana  
- Anchor  
- TypeScript (tests)  

## Prerequisites

- Node.js (v16 or higher)  
- Rust  
- Solana CLI  
- Anchor  

## Setup

```bash
git clone <your-repo-url>
cd solana-amm
npm install
anchor build
```
## Pricing Model

The AMM uses the constant product formula:
```bash
x * y = k
```