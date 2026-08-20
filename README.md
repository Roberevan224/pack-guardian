# Pack Guardian 🐺

Pack Guardian is a local-first family and organization safety-policy platform.

## Project goals

- Local content-policy enforcement
- Family/guardian profiles
- Organization policy support
- Browser extension integration
- Read-only discovery of existing Windows policies
- Offline operation
- GitHub-based software releases and updates

## Repository layout

- `desktop/` — desktop application shell
- `extension/` — browser extension
- `agent/` — local device-agent framework
- `policy/` — policy schemas and policy engine foundation
- `family/` — family policy framework
- `update/` — update configuration
- `installer/` — installer resources
- `docs/` — project documentation
- `.github/workflows/` — automated checks

## Development status

This repository is the initial foundation. Production enforcement, signed
updates, organization authentication, and platform-specific installers are
built incrementally.

## Security

Pack Guardian must not bypass another administrator's restrictions, collect
passwords, secretly capture screens/audio/video, or disable another security
product. Existing policies are discovered read-only and respected.

Never commit API keys, passwords, signing private keys, certificates with
private keys, or personal data.
