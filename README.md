# Solana Payment Infra

This project provides a foundational Rust infrastructure for simulating payment processing, showcasing best practices in Rust development, modular design, and testability. It serves as a robust starting point for building Solana-based payment solutions.

## Features

-   **Core Payment Logic**: Basic structure for handling payment requests.
-   **Modular Design**: Clear separation of concerns into library and application code.
-   **Testing**: Unit tests for core functionalities.

## Installation

To build and run this project, you need to have [Rust](https://www.rust-lang.org/tools/install) installed. We recommend using `rustup`.

1.  **Install Rust (if you haven't already)**:

    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source $HOME/.cargo/env
    ```

2.  **Clone the repository**:

    ```bash
    git clone https://github.com/your-org/solana-payment-infra.git # Placeholder
    cd solana-payment-infra
    ```

3.  **Build the project**:

    ```bash
    cargo build
    ```

## Usage

### Running the example application

```bash
cargo run
```

This will execute the `main.rs` example, simulating a payment transaction.

### Running tests

```bash
cargo test
```

This command will run all unit tests defined in the project, ensuring core logic behaves as expected.
