# Windows Agent

The Windows agent currently provides a **read-only policy discovery** component.

Run from an authorized administrator account when necessary. The discovery script reports configuration information but does not modify Windows settings, browser policies, firewall rules, proxy settings, hosts entries, or third-party filters.

## Output

`discover-policies.ps1` emits JSON containing:

- Windows architecture/version
- Chrome managed-policy registry locations
- Edge managed-policy registry locations
- Windows Firewall profile status
- WinHTTP proxy configuration
- non-comment hosts-file entries
- a read-only marker

The output is intended to be consumed by the Pack Guardian policy engine.
