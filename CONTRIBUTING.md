# Přispívání

Děkujeme za zájem o Exploratory World.

## Před změnou

- Přečti [projektový brief](EXPLORATORY_WORLD_PROJECT_BRIEF.md) a [architekturu](docs/ARCHITECTURE.md).
- Pro větší změnu nejdřív otevři issue nebo ADR a dohodni se na směru.
- Nepřidávej do doménových modulů závislost na GTK.

## Kontroly před odesláním

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

U nového obsahu doplň původ, autora a licenci. U externích volání počítej s timeoutem, rate limitem a chybovým stavem.
