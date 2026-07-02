# IAM — Identity & Access Management Platform

**Author:** Sarvohit Behera | RustyPeeps Cohort V1.0  
**Stack:** Rust · Axum · PostgreSQL · SQLx · JWT · bcrypt · Docker

---

## What is this?

This is a backend API that answers three questions about any user:

1. **Who are you?** → Authentication (login, JWT tokens)
2. **Which organization do you belong to?** → Organizations & Memberships
3. **What are you allowed to do?** → RBAC (Role-Based Access Control)

It's inspired by real-world systems like Auth0, Clerk, and AWS IAM.

---

## How to run it

### Step 1 — Start the database

```bash
docker compose up -d
```

This starts PostgreSQL on port 5432. Wait a few seconds for it to be ready.

### Step 2 — Copy the environment file

```bash
cp .env.example .env
```

The defaults in `.env` already match the Docker setup — no changes needed for development.

### Step 3 — Run the server

```bash
cargo run
```

The server starts at `http://localhost:3000`. Migrations run automatically on startup.

### Step 4 — Check it's working

```bash
curl http://localhost:3000/health
```

Should return: `{"status":"ok","service":"iam"}`

---

## Running the tests

```bash
# Unit tests (no database needed)
cargo test --lib

# All tests (database must be running)
docker compose up -d
cargo test
```

---

## API Reference

All endpoints that require authentication need this header:
```
Authorization: Bearer <access_token>
```

### Auth

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/auth/register` | ❌ | Create account |
| POST | `/auth/login` | ❌ | Login, get tokens |
| POST | `/auth/refresh` | ❌ | Get new access token |
| POST | `/auth/logout` | ✅ | Invalidate session |

**Register:**
```json
POST /auth/register
{
  "email": "alice@example.com",
  "name": "Alice",
  "password": "securepassword"
}
```

**Login:**
```json
POST /auth/login
{ "email": "alice@example.com", "password": "securepassword" }
```
Returns:
```json
{
  "access_token": "eyJ...",
  "refresh_token": "eyJ...",
  "token_type": "Bearer"
}
```

### Users

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/users/me` | ✅ | Get your profile |
| PATCH | `/users/me` | ✅ | Update your name |

### Organizations

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/organizations` | ✅ | Create organization |
| GET | `/organizations` | ✅ | List all (paginated) |
| GET | `/organizations/:id` | ✅ | Get one |
| PATCH | `/organizations/:id` | ✅ | Update (needs `organization:update` permission) |

**Create:**
```json
POST /organizations
{ "name": "Acme Inc", "slug": "acme-inc", "description": "A company" }
```

### Organization Members

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/organizations/:id/members` | ✅ | Add member |
| GET | `/organizations/:id/members` | ✅ | List members |
| DELETE | `/organizations/:id/members/:user_id` | ✅ | Remove member |

**Add member:**
```json
POST /organizations/:id/members
{ "user_id": "uuid-here", "role_id": "uuid-here" }
```

### Roles

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/roles` | ✅ | Create role |
| GET | `/roles?org_id=uuid` | ✅ | List roles in org |
| PATCH | `/roles/:id` | ✅ | Update role |
| DELETE | `/roles/:id` | ✅ | Delete role |
| POST | `/roles/:id/permissions` | ✅ | Assign permission to role |
| DELETE | `/roles/:id/permissions/:perm_id` | ✅ | Remove permission from role |

### Permissions

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/permissions` | ✅ | List all available permissions |

### Sessions

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/sessions` | ✅ | List your active sessions |
| DELETE | `/sessions/:id` | ✅ | Revoke a session |

### API Keys

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/api-keys` | ✅ | Create API key (shown once!) |
| GET | `/api-keys?org_id=uuid` | ✅ | List keys for org |
| DELETE | `/api-keys/:id?org_id=uuid` | ✅ | Revoke a key |

### Audit Logs

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/audit-logs?org_id=uuid&limit=50` | ✅ | List audit log entries |

---

## Complete example flow

```bash
# 1. Register
curl -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"alice@example.com","name":"Alice","password":"password123"}'

# 2. Login — save the tokens!
curl -X POST http://localhost:3000/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"alice@example.com","password":"password123"}'
# → {"access_token":"eyJ...","refresh_token":"eyJ...","token_type":"Bearer"}

TOKEN="eyJ..."  # paste your access_token here

# 3. View profile
curl http://localhost:3000/users/me \
  -H "Authorization: Bearer $TOKEN"

# 4. Create an organization
curl -X POST http://localhost:3000/organizations \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name":"Acme Inc","slug":"acme-inc"}'

# 5. Create a role
curl -X POST http://localhost:3000/roles \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"organization_id":"<org-id>","name":"Admin"}'

# 6. List permissions
curl http://localhost:3000/permissions \
  -H "Authorization: Bearer $TOKEN"

# 7. Assign a permission to the role
curl -X POST http://localhost:3000/roles/<role-id>/permissions \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"permission_id":"<permission-id>"}'

# 8. View audit log
curl "http://localhost:3000/audit-logs?org_id=<org-id>" \
  -H "Authorization: Bearer $TOKEN"
```

---

## Architecture

```
HTTP Request
     ↓
  Router (main.rs)
     ↓
  Handler (handlers/)      ← validates input, calls services/repos, returns JSON
     ↓
  Repository (repositories/) ← all database queries live here, nowhere else
     ↓
  PostgreSQL
```

**Shared services** (no DB access):
- `services/jwt.rs` — token creation and validation
- `services/password.rs` — bcrypt hashing
- `services/auth.rs` — permission checking (uses DB)
- `services/api_key.rs` — key generation

**Middleware:**
- `middleware/auth.rs` — extracts `AuthUser` from the JWT in the request header

---

## Database schema

```
users
  id, email (unique), name, password_hash, created_at, updated_at

sessions
  id, user_id → users, refresh_token (unique), user_agent, ip_address,
  created_at, expires_at, revoked_at

organizations
  id, name, slug (unique), description, created_by → users, created_at, updated_at

roles
  id, organization_id → organizations, name, description, created_at, updated_at
  UNIQUE(organization_id, name)

permissions
  id, name (unique), description, created_at

role_permissions
  role_id → roles, permission_id → permissions
  PRIMARY KEY (role_id, permission_id)

memberships
  id, user_id → users, organization_id → organizations, role_id → roles, joined_at
  UNIQUE(user_id, organization_id)

api_keys
  id, organization_id → organizations, created_by → users, name, description,
  key_hash (unique), key_prefix, scopes[], expires_at, revoked_at, created_at

audit_logs
  id, actor_id → users, action, resource_type, resource_id,
  organization_id → organizations, metadata (jsonb), ip_address, created_at
```

---

## Security design

| Concern | How it's handled |
|---------|-----------------|
| Passwords | bcrypt hashed — never stored as plain text |
| JWT tokens | Signed with HMAC-SHA256, expire after 1 hour (access) / 7 days (refresh) |
| API keys | bcrypt hashed — shown to user ONCE, only hash stored |
| Authorization | Every sensitive endpoint checks `has_permission()` before acting |
| Refresh token rotation | Old token is revoked when a new one is issued |
| Session revocation | Refresh tokens are stored in DB so they can be explicitly revoked |

---

## Default permissions (seeded by migration 008)

```
user:create         user:read           user:update         user:delete
organization:read   organization:update
role:create         role:update         role:delete
permission:assign
member:add          member:remove
api_key:create      api_key:delete
audit_log:read
```

---

## Project structure

```
iam/
├── Cargo.toml
├── .env.example
├── docker-compose.yml
├── README.md
├── migrations/
│   ├── 001_create_users.sql
│   ├── 002_create_sessions.sql
│   ├── 003_create_organizations.sql
│   ├── 004_create_roles_and_permissions.sql
│   ├── 005_create_memberships.sql
│   ├── 006_create_api_keys.sql
│   ├── 007_create_audit_logs.sql
│   └── 008_seed_permissions.sql
├── tests/
│   └── integration_test.rs
└── src/
    ├── main.rs              ← entry point, router
    ├── lib.rs               ← exports for tests
    ├── error.rs             ← AppError → HTTP responses
    ├── config/mod.rs        ← reads environment variables
    ├── models/              ← structs matching DB tables
    ├── repositories/        ← ALL database queries
    ├── services/            ← business logic (jwt, password, auth, api_key)
    ├── handlers/            ← HTTP handlers (one file per resource)
    └── middleware/          ← auth.rs (JWT extractor)
```

---

## Design decisions (for the viva)

**Why separate repositories, services, and handlers?**
Each layer has one job. Handlers deal with HTTP (parsing requests, returning responses). Repositories deal with the database. Services contain business logic. This makes the code easy to change and test independently.

**Why bcrypt for passwords AND API keys?**
Bcrypt is a slow hash function designed specifically for passwords. Even if the database is leaked, an attacker can't quickly brute-force the original values. The same principle applies to API keys — they're secrets that must be protected.

**Why two tokens (access + refresh)?**
Access tokens are short-lived (1 hour) so if one is stolen, it expires quickly. Refresh tokens are long-lived (7 days) but stored in the database so they can be explicitly revoked. This gives security without forcing users to log in every hour.

**Why store refresh tokens in the database?**
JWTs are stateless — the server can't "revoke" them without a database lookup. By storing refresh tokens, we can invalidate a session immediately (e.g. when a user logs out or we detect suspicious activity).

**Why RBAC instead of assigning permissions directly to users?**
Roles group permissions logically (e.g. "Admin" = all permissions). Assigning roles to users is simpler to manage than assigning individual permissions. When you change what "Admin" can do, it applies to everyone with that role automatically.

**Why is `isa.rs` the only file... wait, wrong project.** 😄

**Why `COALESCE` in UPDATE queries?**
`COALESCE($1, name)` means "use $1 if it's not null, otherwise keep the current value". This lets clients send partial updates (only the fields they want to change) without overwriting everything.

**Why are audit logs non-fatal?**
`.await.ok()` means "don't fail the request if audit logging fails". Audit logs are important but they shouldn't break the user's actual operation. A failed audit log is a monitoring problem, not a user-facing error.
