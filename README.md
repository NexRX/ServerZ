# ServerZ

A [Topcoat](https://github.com/tokio-rs/topcoat) application.

## Development

Install the development CLIs:

```sh
cargo install topcoat-cli
cargo install toasty-cli
```

Create the database tables by generating a migration from the models and applying it:

```sh
toasty migrate generate
toasty migrate apply --url ./data/serverz.db # optional, run will self migrate
# see more https://tokio-rs.github.io/toasty/0.12.0/guide/schema-management.html
```

Run both commands again after changing a model. The database is stored in `data.db`.

Start the development server, which rebuilds the application when you edit its source:

```sh
topcoat dev
```

Then open <http://127.0.0.1:3000>.

If you use Zed, the [Topcoat Tailwind dev extension](.zed/topcoat-tailwind/README.md)
keeps hyphenated class prefixes intact when completing inside `view!` markup.

## Project structure

| Path                                   | Contents                                                          |
| -------------------------------------- | ----------------------------------------------------------------- |
| `src/app.rs`, `src/app/`               | The route tree: the router, layouts, pages, and routes.           |
| `src/features.rs`, `src/features/`     | Everything one feature owns, such as its data and business rules. |
| `src/components.rs`, `src/components/` | Shared UI components that belong to no single feature.            |
| `src/db.rs`                            | The database connection.                                          |
| `toasty/`                              | The database migrations. Commit them with your code.              |

Pages in `app` use features and components. A feature can use shared components but never imports from `app`, and shared components never import from a feature.

## Learn more

- [Getting started](https://github.com/tokio-rs/topcoat/blob/main/docs/getting_started.md)
- [Guides](https://github.com/tokio-rs/topcoat/tree/main#learn-topcoat)
