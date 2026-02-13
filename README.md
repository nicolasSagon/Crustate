# Crustate 🦀

**Crustate** is a high-performance, open-source backoffice API designed for efficient **subtitle management**. Built with **Rust**, it aims to provide a robust, type-safe, and lightning-fast solution for handling subtitle workflows, translation management, and media accessibility data.

> 🚧 **Project Status:** Under active development.

## ✨ Features

*   **⚡ High Performance:** Built on top of [Axum](https://github.com/tokio-rs/axum) and [Tokio](https://tokio.rs/) for asynchronous processing.
*   **🛡️ Type Safety:** Leverages Rust's strong type system to minimize runtime errors.
*   **📄 Auto-Documentation:** Integrated [Swagger UI](https://swagger.io/tools/swagger-ui/) via `utoipa` for real-time API documentation.
*   **🏗️ Modular Architecture:** Designed with clean architecture principles (Services, Controllers, DTOs, Models).
*   **⚙️ Configurable:** Multi-environment configuration support (Dev, Prod, etc.).

## 🛠️ Tech Stack

*   **Language:** [Rust](https://www.rust-lang.org/)
*   **Web Framework:** [Axum](https://github.com/tokio-rs/axum)
*   **Async Runtime:** [Tokio](https://tokio.rs/)
*   **Documentation:** [Utoipa](https://github.com/juhaku/utoipa) (OpenAPI/Swagger)
*   **Serialization:** [Serde](https://serde.rs/)
*   **Configuration:** [Config](https://github.com/mehcode/config-rs)
*   **Frontend Engine:** [Askama](https://github.com/djc/askama) (Type-safe template engine)
*   **Interactive UI:** [HTMX](https://htmx.org/) (High power tools for HTML)
*   **Styling:** [TailwindCSS](https://tailwindcss.com/) (Utility-first CSS framework)

## 🎨 Frontend & Backoffice

Crustate includes a server-side rendered backoffice powered by **Askama** templates and **HTMX** for interactivity, styled with **TailwindCSS**.

### Directory Structure

*   `templates/`: Contains all HTML templates (Askama).
    *   `layouts/`: Base layout files (e.g., `base.html`).
    *   `pages/`: Individual page templates.
*   `assets/css/`: Source CSS files (Tailwind entry point).
*   `static/`: Compiled static assets (CSS, JS, images) served by the application.

### Frontend Development

To work on the frontend, you'll need **Node.js** installed to run the TailwindCSS CLI.

1.  **Install dependencies:**
    ```bash
    npm install
    ```

2.  **Start TailwindCSS in watch mode:**
    This command watches for changes in your templates and Rust files to rebuild the CSS in real-time.
    ```bash
    npm run watch:css
    ```

3.  **Build validation:**
    For production builds, generate the minified CSS:
    ```bash
    npm run build:css
    ```

## 🚀 Getting Started

### Prerequisites

*   **Rust** (latest stable version). You can install it via [rustup](https://rustup.rs/):
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

### Installation

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/crustate.git
    cd crustate
    ```

2.  **Configuration:**
    Ensure your configuration files are set up in the `configuration/` directory.

3.  **Run the server:**
    ```bash
    cargo run
    ```

    By default, the server usually starts on `http://127.0.0.1:8080` (depending on your configuration).

### Environment Variables

You can switch environments using the `APP_ENV` variable:

```bash
# Run in Production mode
APP_ENV=production cargo run
```

## 📚 API Documentation

Once the server is running, you can access the interactive Swagger documentation at:

```
http://localhost:8080/swagger-ui
```

This interface allows you to test endpoints directly from your browser.

## 🧪 Running Tests

Crustate emphasizes reliability. Run the test suite with:

```bash
cargo test
```

## 🤝 Contributing

Contributions are welcome! As an open-source project, we appreciate any help to make Crustate better.

1.  Fork the Project
2.  Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3.  Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4.  Push to the Branch (`git push origin feature/AmazingFeature`)
5.  Open a Pull Request

## 📄 License

Distributed under the MIT License. See `LICENSE` for more information.
