# Invest App

Aplicação web para cadastro e acompanhamento de investimentos com autenticação por JWT, cookies e dashboard de carteira.

## Funcionalidades

- Cadastro e autenticação de usuários
- Login com cookie HTTP-only e JWT
- Cadastro, listagem e edição de ativos
- Dashboard com resumo da carteira
- Cálculo de valor total investido, valor atual e lucro/prejuízo
- Validações de entrada e mensagens de erro amigáveis
- Templates HTML com Askama
- Banco PostgreSQL em Docker
- Testes automatizados de regras principais

## Tecnologias

- Rust
- Axum
- SQLx + PostgreSQL
- Askama
- JWT (jsonwebtoken)
- BCrypt
- Docker

## Requisitos

- Rust
- Cargo
- Docker Desktop ou Docker Engine

## Configuração local

1. Clone o repositório
2. Copie o arquivo `.env.example` para `.env`
3. Ajuste as variáveis de ambiente

```env
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/invest_app
JWT_SECRET=sua_chave_secreta
```

## Executando a aplicação

### 1) Subir o banco PostgreSQL com Docker

```bash
docker compose up -d
```

### 2) Iniciar a aplicação

```bash
cargo run
```

A aplicação fica disponível em:

```text
http://127.0.0.1:3000/login
```

## Rotas principais

- `GET /` — página inicial
- `GET /login` — formulário de login
- `POST /login` — autenticação do usuário
- `GET /register` — formulário de cadastro
- `POST /register` — cadastro do usuário
- `GET /assets` — dashboard da carteira
- `GET /assets/create` — formulário para cadastro de ativos
- `POST /assets/create` — criação de ativo
- `GET /assets/:id/update` — formulário de edição
- `POST /assets/:id/update` — atualização do ativo

## Estrutura do projeto

```text
invest-app/
├── Cargo.toml
├── docker-compose.yml
├── Dockerfile
├── README.md
├── .env.example
├── src/
│   ├── db.rs
│   ├── main.rs
│   ├── models/
│   │   └── mod.rs
│   └── routes/
│       ├── asset.rs
│       ├── auth.rs
│       ├── home.rs
│       └── mod.rs
├── templates/
│   ├── assets.html
│   ├── base.html
│   ├── create_asset.html
│   ├── login.html
│   ├── register.html
│   └── update_asset.html
├── tests/
│   └── integration_test.rs
└── migrations/
    └── 001_init.sql
```

## Testes

Para executar a suíte atual:

```bash
cargo test
```

## Observações

- O dashboard calcula o valor atual da carteira e o resultado líquido usando o preço atual e o preço de compra.
- O usuário só consegue visualizar e alterar seus próprios ativos.
- O banco é criado automaticamente na inicialização do app, com ajustes para manter colunas de ativos recentes.
