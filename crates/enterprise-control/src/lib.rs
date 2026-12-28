//! Enterprise tenancy, RBAC, enrollment, assignment, and auditable command model.
//! This crate models authorized management. It deliberately has no remote-shell,
//! arbitrary process execution, stealth, or security-product-disabling commands.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    OrganizationAdmin,
    PolicyManager,
    Helpdesk,
    Auditor,
    DeviceUser,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    ManageOrganization,
    ManageMembers,
    ManageDevices,
    EnrollDevices,
    ManagePolicies,
    AssignPolicies,
    ViewReports,
    ViewAuditLog,
    RequestDeviceStatus,
    RequestPolicyRefresh,
    ApproveSoftwareUpdate,
}

impl Role {
    pub fn permissions(self) -> BTreeSet<Permission> {
        use Permission::*;
        let values: &[Permission] = match self {
            Role::Owner => &[ManageOrganization, ManageMembers, ManageDevices, EnrollDevices,
                ManagePolicies, AssignPolicies, ViewReports, ViewAuditLog, RequestDeviceStatus,
                RequestPolicyRefresh, ApproveSoftwareUpdate],
            Role::OrganizationAdmin => &[ManageMembers, ManageDevices, EnrollDevices,
                ManagePolicies, AssignPolicies, ViewReports, ViewAuditLog, RequestDeviceStatus,
                RequestPolicyRefresh, ApproveSoftwareUpdate],
            Role::PolicyManager => &[ManagePolicies, AssignPolicies, ViewReports, ViewAuditLog],
            Role::Helpdesk => &[ViewReports, RequestDeviceStatus, RequestPolicyRefresh],
            Role::Auditor => &[ViewReports, ViewAuditLog],
            Role::DeviceUser => &[RequestDeviceStatus],
        };
        values.iter().copied().collect()
    }

    pub fn allows(self, permission: Permission) -> bool {
        self.permissions().contains(&permission)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Member {
    pub id: String,
    pub organization_id: String,
    pub display_name: String,
    pub role: Role,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeviceStatus {
    PendingApproval,
    Active,
    Quarantined,
    Retired,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManagedDevice {
    pub id: String,
    pub organization_id: String,
    pub display_name: String,
    pub platform: String,
    pub status: DeviceStatus,
    pub enrolled_at: DateTime<Utc>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub policy_version: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyAssignment {
    pub organization_id: String,
    pub policy_id: String,
    pub target_id: String,
    pub priority: i32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeviceAction {
    ReportStatus,
    RefreshPolicy,
    InstallApprovedPackGuardianUpdate,
}

impl DeviceAction {
    pub fn required_permission(self) -> Permission {
        match self {
            Self::ReportStatus => Permission::RequestDeviceStatus,
            Self::RefreshPolicy => Permission::RequestPolicyRefresh,
            Self::InstallApprovedPackGuardianUpdate => Permission::ApproveSoftwareUpdate,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthorizedRequest {
    pub organization_id: String,
    pub actor_member_id: String,
    pub device_id: String,
    pub action: DeviceAction,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlError {
    UnknownMember,
    UnknownDevice,
    InactiveMember,
    WrongOrganization,
    DeviceNotActive,
    PermissionDenied,
    EmptyReason,
}

impl std::fmt::Display for ControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for ControlError {}

/// Checks authorization before a management request is queued.
/// This is not a remote execution mechanism; actions are a closed, typed allowlist.
pub fn authorize_device_action(
    members: &BTreeMap<String, Member>,
    devices: &BTreeMap<String, ManagedDevice>,
    organization_id: &str,
    actor_id: &str,
    device_id: &str,
    action: DeviceAction,
    reason: &str,
) -> Result<AuthorizedRequest, ControlError> {
    let member = members.get(actor_id).ok_or(ControlError::UnknownMember)?;
    let device = devices.get(device_id).ok_or(ControlError::UnknownDevice)?;
    if !member.active { return Err(ControlError::InactiveMember); }
    if member.organization_id != organization_id || device.organization_id != organization_id {
        return Err(ControlError::WrongOrganization);
    }
    if device.status != DeviceStatus::Active { return Err(ControlError::DeviceNotActive); }
    if !member.role.allows(action.required_permission()) { return Err(ControlError::PermissionDenied); }
    let reason = reason.trim();
    if reason.is_empty() { return Err(ControlError::EmptyReason); }
    Ok(AuthorizedRequest {
        organization_id: organization_id.into(),
        actor_member_id: actor_id.into(),
        device_id: device_id.into(),
        action,
        reason: reason.into(),
        created_at: Utc::now(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditEvent {
    pub sequence: u64,
    pub organization_id: String,
    pub actor_member_id: String,
    pub event_type: String,
    pub target_id: String,
    pub reason: String,
    pub occurred_at: DateTime<Utc>,
    pub previous_hash: String,
    pub event_hash: String,
}

#[derive(Debug, Clone, Serialize)]
struct AuditPayload<'a> {
    sequence: u64,
    organization_id: &'a str,
    actor_member_id: &'a str,
    event_type: &'a str,
    target_id: &'a str,
    reason: &'a str,
    occurred_at: DateTime<Utc>,
    previous_hash: &'a str,
}

/// Hash-chained audit history: edits or removal within the chain are detectable
/// when a trusted checkpoint is retained. This is tamper-evident, not immutable.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    events: Vec<AuditEvent>,
}

impl AuditLog {
    pub fn append(
        &mut self,
        organization_id: &str,
        actor_member_id: &str,
        event_type: &str,
        target_id: &str,
        reason: &str,
    ) -> &AuditEvent {
        let sequence = self.events.len() as u64 + 1;
        let previous_hash = self.events.last()
            .map(|event| event.event_hash.clone())
            .unwrap_or_else(|| "GENESIS".into());
        let occurred_at = Utc::now();
        let payload = AuditPayload {
            sequence, organization_id, actor_member_id, event_type, target_id,
            reason, occurred_at, previous_hash: &previous_hash,
        };
        let bytes = serde_json::to_vec(&payload).expect("serializing audit payload should not fail");
        let event_hash = format!("{:x}", Sha256::digest(bytes));
        self.events.push(AuditEvent {
            sequence, organization_id: organization_id.into(), actor_member_id: actor_member_id.into(),
            event_type: event_type.into(), target_id: target_id.into(), reason: reason.into(),
            occurred_at, previous_hash, event_hash,
        });
        self.events.last().expect("event was just appended")
    }

    pub fn events(&self) -> &[AuditEvent] { &self.events }

    pub fn verify(&self) -> bool {
        let mut previous = "GENESIS".to_owned();
        for (index, event) in self.events.iter().enumerate() {
            if event.sequence != index as u64 + 1 || event.previous_hash != previous { return false; }
            let payload = AuditPayload {
                sequence: event.sequence,
                organization_id: &event.organization_id,
                actor_member_id: &event.actor_member_id,
                event_type: &event.event_type,
                target_id: &event.target_id,
                reason: &event.reason,
                occurred_at: event.occurred_at,
                previous_hash: &event.previous_hash,
            };
            let bytes = match serde_json::to_vec(&payload) { Ok(v) => v, Err(_) => return false };
            let expected = format!("{:x}", Sha256::digest(bytes));
            if expected != event.event_hash { return false; }
            previous = event.event_hash.clone();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> (BTreeMap<String, Member>, BTreeMap<String, ManagedDevice>) {
        let member = Member { id: "admin-1".into(), organization_id: "org-1".into(),
            display_name: "Admin".into(), role: Role::OrganizationAdmin, active: true };
        let device = ManagedDevice { id: "device-1".into(), organization_id: "org-1".into(),
            display_name: "Office laptop".into(), platform: "windows".into(),
            status: DeviceStatus::Active, enrolled_at: Utc::now(), last_seen_at: None,
            policy_version: Some(1) };
        (BTreeMap::from([(member.id.clone(), member)]),
         BTreeMap::from([(device.id.clone(), device)]))
    }

    #[test]
    fn admin_can_request_policy_refresh() {
        let (members, devices) = fixtures();
        assert!(authorize_device_action(&members, &devices, "org-1", "admin-1", "device-1",
            DeviceAction::RefreshPolicy, "Policy rollout").is_ok());
    }

    #[test]
    fn policy_manager_cannot_install_updates() {
        let (mut members, devices) = fixtures();
        members.get_mut("admin-1").unwrap().role = Role::PolicyManager;
        assert_eq!(authorize_device_action(&members, &devices, "org-1", "admin-1", "device-1",
            DeviceAction::InstallApprovedPackGuardianUpdate, "Approved update"),
            Err(ControlError::PermissionDenied));
    }

    #[test]
    fn cross_tenant_access_is_denied() {
        let (members, devices) = fixtures();
        assert_eq!(authorize_device_action(&members, &devices, "org-other", "admin-1", "device-1",
            DeviceAction::ReportStatus, "Support check"), Err(ControlError::WrongOrganization));
    }

    #[test]
    fn audit_chain_verifies_and_detects_tampering() {
        let mut log = AuditLog::default();
        log.append("org-1", "admin-1", "policy.updated", "policy-1", "Quarterly review");
        log.append("org-1", "admin-1", "device.enrolled", "device-1", "Approved enrollment");
        assert!(log.verify());
        log.events[0].reason = "changed".into();
        assert!(!log.verify());
    }
}
