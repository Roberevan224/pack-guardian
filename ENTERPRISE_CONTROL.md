# Pack Guardian enterprise control model

This milestone adds a typed enterprise authorization model to the native Rust workspace.

## Organization model

- Organizations are tenant boundaries.
- Members belong to one organization and have an explicit role.
- Devices are enrolled into one organization and have a lifecycle status: pending approval, active, quarantined, or retired.
- Policy assignments target a device or group identifier and carry priority and enabled state.

## Roles

| Role | Intended access |
|---|---|
| Owner | Full organization administration |
| Organization administrator | Members, devices, enrollment, policies, assignments, reports, audit, approved updates |
| Policy manager | Create/manage policies and assignments; reports and audit |
| Helpdesk | View reports; request status and policy refresh |
| Auditor | Read-only reports and audit history |
| Device user | Request own device status |

Every device-management request is checked against the member's active state, tenant, device status, role permissions, and a required reason. Cross-organization access is denied.

## Limited device actions

The initial allowlist contains only:
- Report device status
- Refresh Pack Guardian policy
- Install an already-approved Pack Guardian update

There is no remote shell, arbitrary command execution, hidden monitoring, credential collection, or command to disable another security product. Software deployment and other high-impact actions need explicit authorization and a signed, verifiable update package.

## Audit

Audit events are hash-chained with SHA-256. This makes changes detectable when a trusted checkpoint is retained; it is not immutable storage. A production deployment must forward audit events to a separately administered append-only service and protect checkpoints.

## Current implementation boundary

This crate is the domain and authorization foundation, not a hosted enterprise service. It does not yet implement login, identity federation, network transport, enrollment tokens, cryptographic policy signing, remote device agents, or a production database. Do not expose these models as a public management API until authentication, authorization middleware, rate limits, replay protection, and TLS are implemented.

Run tests with:

```sh
cargo test -p pack-guardian-enterprise
```
