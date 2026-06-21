# SumptuReg

SumptuReg is a PWA for keeping track of small expenses during the day.

## Use Cases

### Logging expenses
As a user I want to be quickly able to register an expense for a particular date and assign a category to the expense.

An expense record contains: **amount**, **currency** (ISO 4217, default EUR), **date** (ISO 8601), and **category**.

### Monthly Summary
As a user I want to be able to see a monthly overview of the expenses I logged grouped by category and currency.
Data of the last three months should always be available offline.
Older data is fetched automatically from the server when navigating to that period.

### Defined Categories
As a user, I want the system to provide a defined list of expense categories I can choose from.

Predefined categories: Books, Cafeteria, Cereal, Cleaning supplies, Clothing, Courses, Dry cleaning, Eating out, Entertainment, Fruit, Gifts, Health, Home improvement, Meat, Personal care, Postage, Restaurants, Sports, Stationary, Transport, Vegetables, Yoghurt.

Categories are seeded server-side via a SQL migration with stable UUIDs so all clients share the same records after first sync.

### New Categories
As a user, I want to be able to create new categories if I don´t find a suitable category in the existing list.
The new category should be added to the list.

### Conflict Resolution
When two devices edit the same record before syncing, the conflict is flagged to the user. A dedicated UI allows manual resolution — this serves as a reference implementation of the full Rustend conflict resolution flow.

## Architecture

### Application Style
The system will be implemented as a progressive web app (PWA).
It will have an offline-first architecture (incl. ServiceWorker to cache required artifacts for offline use).
It will sync with a backend server automatically on app open and on network recovery.

### Programming Language
The system will be implemented in Rust (2024 edition).

### Frontend Framework
Leptos (0.8.19) will be used for the implementation of the frontend.
[Rustend](https://github.com/hannes-hochreiner/rustend) will be used for the local (offline) repository (on top of IndexedDB) and for the synchronization with the central server.

### Backend Framework
The system will use [Rustend](https://github.com/hannes-hochreiner/rustend) with a PostgreSQL database as the backend.

### Crate Structure

```
sumptureg/
├── Cargo.toml                        # workspace
├── crates/
│   ├── sumptureg-core/               # shared types (no I/O, compiles to native + WASM)
│   ├── sumptureg-app/                # Leptos frontend (WASM, built by Trunk)
│   └── sumptureg-server/             # Axum binary (serves frontend + Rustend API)
```

The server binary embeds the compiled frontend assets (via `rust-embed`) and serves them at `/`. Rustend API routes are mounted at `/api/`. No reverse proxy is required.

### Authentication

Authentication uses a static IP → user mapping configured in `config.toml`. The application is deployed in a VPN with trusted static device IPs, so no login screen or password management is needed.

### Deployment
The system will be deployed as a Nix package. The Nix flake builds the Trunk frontend output, embeds it into the server binary, and produces a single deployable binary. A NixOS systemd service unit is provided for deployment via `nixos-rebuild switch`.

## NixOS Deployment

SumptuReg ships a NixOS module. Add the flake to your NixOS configuration and enable the service:

**`flake.nix`** (on the NixOS host):
```nix
{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    sumptureg.url = "github:hannes-hochreiner/sumptureg";
  };

  outputs = { nixpkgs, sumptureg, ... }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        sumptureg.nixosModules.default
      ];
    };
  };
}
```

**`configuration.nix`** — minimal example using local PostgreSQL with socket authentication:
```nix
{ ... }:
{
  services.postgresql = {
    enable = true;
    ensureDatabases = [ "sumptureg" ];
    ensureUsers = [{
      name = "sumptureg";
      ensureDBOwnership = true;
    }];
  };

  services.sumptureg = {
    enable = true;
    databaseUrl = "postgresql:///sumptureg?host=/run/postgresql";
    host = "127.0.0.1";
    port = 3000;
    users = [
      {
        name = "Hannes";
        userId = "11111111-2222-3333-4444-555555555555";
        devices = [
          { ip = "10.0.0.1"; clientId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeee01"; }
          { ip = "10.0.0.2"; clientId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeee02"; }
        ];
      }
      {
        name = "Partner";
        userId = "22222222-3333-4444-5555-666666666666";
        devices = [
          { ip = "10.0.0.3"; clientId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeee03"; }
          { ip = "10.0.0.4"; clientId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeee04"; }
        ];
      }
    ];
  };
}
```

The `userId` and `clientId` values must be stable UUIDs that do not change after first use — generate them once with `uuidgen` and keep them fixed.

For a remote PostgreSQL instance, set `databaseUrl` to a full connection string:
```nix
services.sumptureg.databaseUrl =
  "postgresql://sumptureg:password@db.example.com/sumptureg";
```

Deploy with:
```bash
nixos-rebuild switch --flake .#myhost
```
