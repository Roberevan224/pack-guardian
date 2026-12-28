use directories::ProjectDirs;
use eframe::egui;
use pack_guardian_policy::{normalize_domain, Policy};
use std::{fs, path::PathBuf};

struct PackGuardianApp {
    policy: Policy,
    domain_input: String,
    status: String,
    policy_path: PathBuf,
}

impl PackGuardianApp {
    fn new() -> Self {
        let policy_path = ProjectDirs::from("org", "PackGuardian", "PackGuardian")
            .map(|dirs| dirs.config_dir().join("policy.json"))
            .unwrap_or_else(|| PathBuf::from("policy.json"));
        let policy = fs::read_to_string(&policy_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Policy>(&raw).ok())
            .unwrap_or_default();
        Self {
            policy,
            domain_input: String::new(),
            status: "Local policy loaded. Enforcement adapters are not enabled yet.".into(),
            policy_path,
        }
    }

    fn save(&mut self) {
        let mut next = self.policy.clone();
        match next.normalize_and_validate() {
            Ok(()) => {
                if let Some(parent) = self.policy_path.parent() {
                    if let Err(error) = fs::create_dir_all(parent) {
                        self.status = format!("Could not create settings folder: {error}");
                        return;
                    }
                }
                match serde_json::to_vec_pretty(&next) {
                    Ok(bytes) => {
                        let temp = self.policy_path.with_extension("json.tmp");
                        if let Err(error) = fs::write(&temp, bytes)
                            .and_then(|_| fs::rename(&temp, &self.policy_path))
                        {
                            self.status = format!("Could not save policy: {error}");
                            return;
                        }
                        self.policy = next;
                        self.status = format!("Saved locally: {}", self.policy_path.display());
                    }
                    Err(error) => self.status = format!("Could not encode policy: {error}"),
                }
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn add_domain(&mut self, blocked: bool) {
        match normalize_domain(&self.domain_input) {
            Ok(domain) => {
                let target = if blocked {
                    &mut self.policy.blocked_domains
                } else {
                    &mut self.policy.allowed_domains
                };
                if !target.contains(&domain) {
                    target.push(domain);
                    target.sort();
                }
                self.domain_input.clear();
                self.status = "Domain added. Save policy to keep the change.".into();
            }
            Err(error) => self.status = error.to_string(),
        }
    }
}

impl eframe::App for PackGuardianApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🐺 Pack Guardian");
                ui.label("Native Rust edition · local-first");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Protection policy");
            ui.label("This screen edits the local policy file. It does not yet enforce network or application restrictions.");
            ui.separator();

            ui.checkbox(&mut self.policy.enabled, "Enable Pack Guardian policy");
            ui.collapsing("Category policy", |ui| {
                ui.checkbox(&mut self.policy.categories.adult, "Adult-content category");
                ui.checkbox(&mut self.policy.categories.gambling, "Gambling category");
                ui.checkbox(&mut self.policy.categories.malware, "Malware category");
                ui.label("Category switches require a maintained category feed and enforcement adapter before they can block anything.");
            });

            ui.separator();
            ui.heading("Domain rules");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.domain_input)
                    .hint_text("example.com")
                    .desired_width(260.0));
                if ui.button("Add blocked").clicked() { self.add_domain(true); }
                if ui.button("Add allowed").clicked() { self.add_domain(false); }
            });

            ui.columns(2, |columns| {
                columns[0].strong("Blocked domains");
                let mut remove_blocked = None;
                for (index, domain) in self.policy.blocked_domains.iter().enumerate() {
                    columns[0].horizontal(|ui| {
                        ui.label(domain);
                        if ui.small_button("Remove").clicked() { remove_blocked = Some(index); }
                    });
                }
                if let Some(index) = remove_blocked { self.policy.blocked_domains.remove(index); }

                columns[1].strong("Allowed domains");
                let mut remove_allowed = None;
                for (index, domain) in self.policy.allowed_domains.iter().enumerate() {
                    columns[1].horizontal(|ui| {
                        ui.label(domain);
                        if ui.small_button("Remove").clicked() { remove_allowed = Some(index); }
                    });
                }
                if let Some(index) = remove_allowed { self.policy.allowed_domains.remove(index); }
            });

            ui.separator();
            if ui.button("Save policy").clicked() { self.save(); }
            ui.label(&self.status);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 720.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Pack Guardian",
        options,
        Box::new(|_cc| Ok(Box::new(PackGuardianApp::new()))),
    )
}
