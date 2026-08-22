# Invest App

Este projeto é uma aplicação web em Rust para controlar investimentos pessoais. Ele permite cadastrar usuários, autenticar no sistema, registrar ativos financeiros e acompanhar o desempenho da carteira em um painel simples e funcional.

## O que o projeto faz

- Cria contas de usuários com senha segura
- Realiza login com autenticação por JWT e cookie
- Registra ativos como ações, FIIs, ETFs e outros investimentos
- Permite editar informações do ativo
- Calcula o valor total investido, valor atual e lucro/prejuízo
- Exibe um dashboard com resumo da carteira
- Guarda os dados em PostgreSQL com SQLx

## Como executar a aplicação

### Pré-requisitos

- Rust e Cargo instalados
- Docker instalado e em execução

### Passos

1. Clone este repositório
2. Crie um arquivo `.env` com base no `.env.example`
3. Inicie o banco com Docker:

```bash
docker compose up -d
```

4. Rode a aplicação:

```bash
cargo run
```

5. Acesse no navegador:

```text
http://127.0.0.1:3000/login
```

## Quais tecnologias foram usadas

- Rust
- Axum
- SQLx
- PostgreSQL
- Askama
- JWT (jsonwebtoken)
- BCrypt
- Docker

## Qual melhoria foi implementada

A principal melhoria foi transformar a base inicial em um dashboard real de carteira de investimentos. Adicionei:

- formulário mais completo para cadastrar ativos
- campos extras como tipo, preço atual e observações
- cálculo do valor total da carteira
- resumo financeiro com lucro/prejuízo
- validações mais claras para erros de cadastro e login
- páginas de login, cadastro e dashboard mais amigáveis
- testes cobrindo validações e cálculos principais

## Como testar a versão

Execute:

```bash
cargo test
```

Se quiser testar a aplicação inteira localmente, siga os passos de execução acima e depois acesse `/login` no navegador.

## O que aprendi durante o desafio

Neste desafio aprendi a organizar melhor uma aplicação web em Rust, separando rotas, modelos e regras de negócio. Também entendi melhor como integrar Axum com SQLx, autenticação por JWT, uso de cookies e templates HTML com Askama. Além disso, foi muito útil praticar a criação de dashboard financeiro, validação de dados e escrita de testes para garantir que os principais fluxos funcionem corretamente.

## Repositório

Este projeto foi publicado em um repositório próprio do GitHub para manter a versão final do desafio disponível e revisável.
