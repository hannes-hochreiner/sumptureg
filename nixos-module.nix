{ config, lib, pkgs, ... }:
let
  cfg = config.services.sumptureg;

  configFile = (pkgs.formats.toml { }).generate "sumptureg.toml" {
    database_url = cfg.databaseUrl;
    bind_address = "${cfg.host}:${toString cfg.port}";
    trust_real_ip = true;
    users = map (u: {
      name = u.name;
      user_id = u.userId;
      devices = map (d: { ip = d.ip; client_id = d.clientId; }) u.devices;
    }) cfg.users;
  };

  deviceSubmodule = lib.types.submodule {
    options = {
      ip = lib.mkOption {
        type = lib.types.str;
        description = "IP address of the device (as seen by the server).";
        example = "10.0.0.1";
      };
      clientId = lib.mkOption {
        type = lib.types.str;
        description = "Stable UUID identifying this device in the Rustend clients table.";
        example = "a1b2c3d4-e5f6-7890-abcd-ef1234567890";
      };
    };
  };

  userSubmodule = lib.types.submodule {
    options = {
      name = lib.mkOption {
        type = lib.types.str;
        description = "Display name of the user.";
        example = "Hannes";
      };
      userId = lib.mkOption {
        type = lib.types.str;
        description = "Stable UUID identifying the user across all their devices.";
        example = "11111111-2222-3333-4444-555555555555";
      };
      devices = lib.mkOption {
        type = lib.types.listOf deviceSubmodule;
        default = [ ];
        description = "Devices belonging to this user.";
      };
    };
  };
in
{
  options.services.sumptureg = {
    enable = lib.mkEnableOption "SumptuReg expense tracker";

    package = lib.mkOption {
      type = lib.types.package;
      description = "The sumptureg-server package to run.";
    };

    databaseUrl = lib.mkOption {
      type = lib.types.str;
      description = ''
        PostgreSQL connection URL.
        For local socket authentication (no password):
          postgresql:///sumptureg?host=/run/postgresql
        For a remote database:
          postgresql://user:password@host/dbname
      '';
      example = "postgresql:///sumptureg?host=/run/postgresql";
    };

    host = lib.mkOption {
      type = lib.types.str;
      default = "127.0.0.1";
      description = "IP address or hostname to bind the HTTP server to.";
      example = "0.0.0.0";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 3000;
      description = "TCP port the HTTP server listens on.";
    };

    users = lib.mkOption {
      type = lib.types.listOf userSubmodule;
      default = [ ];
      description = ''
        List of users and their devices. Each device is identified by its
        source IP address (as seen by the server inside the VPN). Each user
        and device needs a stable UUID that must not change after first use.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.sumptureg = {
      description = "SumptuReg expense tracker";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" "postgresql.service" ];

      environment = {
        SUMPTUREG_CONFIG = "${configFile}";
      };

      serviceConfig = {
        ExecStart = "${cfg.package}/bin/sumptureg-server";
        DynamicUser = true;
        Restart = "on-failure";
        RestartSec = "5s";

        # Hardening
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelTunables = true;
        ProtectControlGroups = true;
        RestrictSUIDSGID = true;
      };
    };
  };
}
