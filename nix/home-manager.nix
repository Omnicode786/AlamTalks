self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.alamtalk;
  json = pkgs.formats.json { };
  # paths.rs: ProjectDirs::from("me", "paolino", "alamtalk").
  configDir =
    if pkgs.stdenv.hostPlatform.isDarwin then
      "${config.home.homeDirectory}/Library/Application Support/me.paolino.alamtalk"
    else
      "${config.xdg.configHome}/alamtalk";
  declared = json.generate "alamtalk-settings.json" cfg.settings;
  jq = lib.getExe pkgs.jq;
  readSecret = key: path: ''
    if [[ -r ${lib.escapeShellArg path} ]]; then
      alamtalkSecrets+=(--rawfile ${lib.escapeShellArg key} ${lib.escapeShellArg path})
    else
      warnEcho ${lib.escapeShellArg "AlamTalk: cannot read ${path}, keeping the current ${key}"}
    fi
  '';
in
{
  options.programs.alamtalk = {
    enable = lib.mkEnableOption "AlamTalk, a native WhatsApp client";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "alamtalk.packages.\${pkgs.stdenv.hostPlatform.system}.default";
      description = "The AlamTalk package to install.";
    };

    settings = lib.mkOption {
      type = lib.types.attrsOf json.type;
      default = { };
      example = lib.literalExpression ''
        {
          check_for_updates = false;
          message_sound = "none";
          theme = "dark";
        }
      '';
      description = ''
        Keys merged into AlamTalk's `settings.json` on every activation. Keys
        left out keep whatever the app last saved, so window geometry, recent
        emoji and the lock verifiers survive. A key declared here is reset on
        the next activation if it is changed in the app. Per-account preferences
        such as read receipts live in each account's own file and cannot be
        declared here. Restart AlamTalk after
        activation: it reads the file at start, and its next save writes back
        the values it holds in memory.

        Values are copied to the Nix store, which every local user can read.
        Give secrets, such as proxy credentials or `giphy_key`, through
        {option}`programs.alamtalk.secretFiles` instead.
      '';
    };

    secretFiles = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = lib.literalExpression ''
        {
          proxy = config.sops.secrets.alamtalk-proxy.path;
        }
      '';
      description = ''
        Keys of `settings.json` whose string values are read at activation from
        these files, for example secrets decrypted by sops-nix or agenix, so
        they never enter the Nix store. Give each path as a string: a Nix path
        literal would be copied to the store. A trailing newline is dropped. A
        file that cannot be read leaves that key as it is, with a warning; a
        secret manager that decrypts after activation fills it on the next
        activation.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = builtins.all (key: !(cfg.settings ? ${key})) (builtins.attrNames cfg.secretFiles);
        message = "programs.alamtalk: a key cannot be in both settings and secretFiles.";
      }
    ];

    home.packages = [ cfg.package ];

    # settings.json cannot be a store symlink: the app replaces it whole on
    # every change and keeps its own state in it.
    home.activation.alamtalkSettings = lib.mkIf (cfg.settings != { } || cfg.secretFiles != { }) (
      lib.hm.dag.entryAfter [ "writeBoundary" ] ''
        alamtalkDir=${lib.escapeShellArg configDir}
        alamtalkFile="$alamtalkDir/settings.json"
        run mkdir -p -m 700 "$alamtalkDir"
        if [[ ! -e "$alamtalkFile" ]]; then
          # A file without a version is migrated as one from older releases,
          # which would replace an explicit beige or black wallpaper.
          alamtalkBase='{"version":1}'
        elif alamtalkBase=$(${jq} -ce objects "$alamtalkFile" 2>/dev/null); then
          :
        else
          warnEcho "AlamTalk: $alamtalkFile is not a JSON object, leaving it unchanged"
          alamtalkBase=
        fi
        if [[ -z "$alamtalkBase" ]]; then
          :
        elif [[ -v DRY_RUN ]]; then
          echo "Would merge ${declared} into $alamtalkFile"
        else
          alamtalkSecrets=()
          ${lib.concatStrings (lib.mapAttrsToList readSecret cfg.secretFiles)}
          alamtalkTmp=$(mktemp "$alamtalkDir/.settings.json.XXXXXX")
          ${jq} --slurpfile __alamtalkDeclared ${declared} "''${alamtalkSecrets[@]}" \
            '. * $__alamtalkDeclared[0] * ($ARGS.named | del(.__alamtalkDeclared) | map_values(rtrimstr("\n")))' \
            <<< "$alamtalkBase" > "$alamtalkTmp"
          chmod 600 "$alamtalkTmp"
          mv "$alamtalkTmp" "$alamtalkFile"
        fi
        unset alamtalkDir alamtalkFile alamtalkBase alamtalkSecrets alamtalkTmp
      ''
    );
  };
}
