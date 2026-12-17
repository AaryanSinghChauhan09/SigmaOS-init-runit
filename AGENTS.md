# AGENTS — SigmaOS-init-runit

runit init system component for SigmaOS.

Automated agents working on this component must:
- Maintain compatibility with runit service management.
- Keep all documentation SigmaOS-native.
- Keep `COMPONENT.toml`, `README.md` (`## See Also`), and `tools-sigmaos.sh` up to date.

## Build & Test

```sh
# Test service scripts
runit --version
# Validate service files
sv status /etc/sv/*
svscanctl -t /etc/service
```

## Rules

- GPL-3.0-or-later license.
- No hardcoded secrets.
- Component manifest: `COMPONENT.toml`.

## Repository Skill

- Read `.agents/skills/sigmaos-init-runit-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
