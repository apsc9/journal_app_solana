# Solana Journal App

A decentralized journaling application built on the Solana blockchain using the Anchor framework. This program allows users to create, update, and delete journal entries stored on-chain.

## Features

- **Create Entry**: Users can create a new journal entry with a title and description.
- **Update Entry**: Users can update the description of an existing journal entry.
- **Delete Entry**: Users can delete their journal entries, reclaiming the rent (storage cost).
- **On-chain Storage**: All entries are stored as PDAs (Program Derived Addresses) derived from the user's public key and the entry title.

## Prerequisites

Before you begin, ensure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor](https://www.anchor-lang.com/docs/installation)
- [Yarn](https://yarnpkg.com/getting-started/install)
- [Node.js](https://nodejs.org/en/download/)

## Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd journal_app/journal
   ```

2. Install dependencies:
   ```bash
   yarn install
   ```

3. Build the program:
   ```bash
   anchor build
   ```

## Usage

### Running Tests

To run the integration tests included in the project:

```bash
anchor test
```

Or using the yarn script:

```bash
yarn run test
```

### Deploying (Localnet)

1. Start a local Solana validator:
   ```bash
   solana-test-validator
   ```

2. Deploy the program:
   ```bash
   anchor deploy
   ```

## Program Details

- **Program ID**: `Er8SwhevUzikikt9ABqGbAHQyP4MZdBwPz6ny7KbM94j`
- **Seeds**: The journal entry accounts are derived using the following seeds:
  - `title` (as bytes)
  - `author` (public key)

### Data Structure

Each `JournalEntry` account stores:
- `author`: Pubkey of the creator.
- `title`: String (max 30 characters).
- `description`: String (max 1000 characters).

### Instructions

1.  **`create_entry`**: Initializes a new account for the journal entry.
    - Inputs: `title`, `description`.
2.  **`update_entry`**: Updates the `description` of an existing entry.
    - Inputs: `title` (for seed derivation), `description`.
3.  **`delete_entry`**: Closes the journal entry account and refunds the rent to the author.
    - Inputs: `title` (for seed derivation).

## Project Structure

- `programs/journal`: Contains the Rust source code for the Solana program.
- `tests`: Contains TypeScript integration tests.
- `migrations`: Deployment scripts.
