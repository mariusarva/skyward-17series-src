//! The phone's own programs that use the keys its secure world keeps.
//! Which they are and how each is started is read from the installed
//! system's own partitions, as its init and its service directories read
//! them, so no phone is told of them by hand, and a system that names them
//! otherwise after an update is followed as it is.

use anyhow::{Context, Result};
use skyward_config::Service;
use skyward_programs::naming::{self, Does};
use skyward_programs::phone::{self, Partition, Phone, PARTITIONS};
use skyward_programs::secure::{self, Driver, Step};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What the partitions of an installed system say that the recovery acts
/// on.
pub struct Found {
    /// Every service of the newer kind the phone describes: what its own
    /// service directory takes from the programs that register them, and
    /// what the recovery's is told of, so that each of the phone's
    /// programs registers there all it registers on the phone.
    pub described: Vec<String>,
    /// What to do to use the phone's keys, in order, or why the partitions
    /// do not say.
    pub steps: Result<Vec<Step>>,
}

/// What the partitions of the slot's installed system say. Which build of
/// the hardware a partition describes the phone's init may name itself as
/// the phone starts; where it does and the build has no name yet, the
/// recovery names it first, as the phone's scripts have init name it, and
/// reads the partitions as the phone so named.
///
/// `libraries` is where the libraries the phone's partitions were built
/// against are opened, on a phone that carries them as a bundle of their
/// own: each of its programs is given the folder among its own.
pub fn found(slot: skyward_vab::Slot, libraries: Option<&Path>) -> Result<Found> {
    let mut phone = read(slot, libraries)?;
    let unnamed = naming::steps(&phone)?;
    if !unnamed.is_empty() {
        name(&unnamed)?;
        phone = read(slot, libraries)?;
    }
    // The charge step is kept with the settings. It decides which of Xiaomi's
    // charging services are started: none in the default step, the charging
    // service in fast, and that with the secret keeper in the fastest.
    let mode = crate::settings::read()
        .ok()
        .and_then(|kept| kept.held().map(|settings| settings.charge_mode.clone()))
        .and_then(|name| skyward_ui::app::ChargeMode::named(&name))
        .unwrap_or_default();
    Ok(Found { described: phone.told_of(), steps: secure::steps(&phone, mode.charging_service(), mode.secret_keeper()) })
}

/// The phone as the partitions of the slot's installed system describe it,
/// read with the properties its init has as it reads them: the
/// bootloader's, with those the recovery has set beside them as the
/// phone's init sets them, and the installed build's. `libraries` is as
/// [`found`] takes it.
fn read(slot: skyward_vab::Slot, libraries: Option<&Path>) -> Result<Phone> {
    let properties = skyward_info::installed_props(slot)?;
    let mounted = skyward_vab::mounted_partitions(slot)?;
    let mut partitions = Vec::new();
    for name in PARTITIONS {
        let named = format!("{name}{}", slot.suffix());
        let partition = mounted.iter().find(|m| m.partition == named).with_context(|| format!("{named} is not mounted"))?;
        partitions.push(Partition::mounted(name, &partition.mount_point));
    }
    Phone::read(partitions, properties, libraries)
}

/// Do what the phone's init does to name the builds its partitions
/// describe: run each program to its end, and set each property to its
/// value as the properties stand by then, the programs having set theirs.
/// Init goes on however a program ends, and a property whose value names
/// one nobody has set stays unset, as init leaves it.
fn name(does: &[Does]) -> Result<()> {
    for one in does {
        match one {
            Does::Run(program) => {
                let status = crate::services::once(program)?;
                skyward_sys::kmsg(&format!("ran {} {}, which ended: {status}", program.service.path, program.service.args.join(" ")))?;
            }
            Does::Set { name, value } => match phone::expand(value, skyward_sys::prop) {
                Some(value) => {
                    skyward_sys::set_prop(name, &value)?;
                    skyward_sys::kmsg(&format!("{name} is {value}, as the phone's init sets it"))?;
                }
                None => skyward_sys::kmsg(&format!("{name} stays unset, as the phone's init leaves it: nothing has set what {value} names"))?,
            },
        }
    }
    Ok(())
}

/// The programs among `steps`, as the recovery keeps them running.
pub fn programs(steps: &[Step]) -> Vec<Service> {
    secure::programs(steps).into_iter().map(|started| started.service.clone()).collect()
}

/// Whether the recovery serves the secure element service among `steps`.
pub fn serves_elements(steps: &[Step]) -> bool {
    steps.contains(&Step::ServeElements)
}

/// Whether `path` is the phone's own se_omapi, which is not to start where
/// the recovery serves Android's secure element service itself: the service
/// directory takes the first registration of that name and turns the other
/// away, which ends the program that is turned away.
pub fn omapi_clash(path: &str, serves_elements: bool) -> bool {
    serves_elements && Path::new(path).file_name().is_some_and(|name| name.to_string_lossy() == "se_omapi")
}

/// The file name a program is known by, whichever folder it is named from:
/// `/sbin/qseecomd` and `/vendor/bin/qseecomd` are the same program.
pub fn program_name(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_string(), |name| name.to_string_lossy().into_owned())
}

/// Whether the configuration's program is the recovery's to start: not where
/// the phone's keys start the same program by the same file name, as qseecomd
/// and the secure element's service are named by both, and not where it is the
/// phone's se_omapi and the recovery serves that service itself. A second
/// copy cannot have the same devices or service name, and a program the
/// service directory turns away ends at once and is started again.
pub fn keep_config_service(path: &str, started_by_keys: &[String], serves_elements: bool) -> bool {
    !omapi_clash(path, serves_elements)
        && !started_by_keys.iter().any(|started| program_name(started) == program_name(path))
}

/// How long a driver may take to have its node made once its module is
/// loaded: it makes its device as it takes its chip up, and ueventd makes
/// the node once the kernel has told it of the device.
const NODE_MADE: Duration = Duration::from_secs(5);

/// Load the module of `driver` from the first of the `modules` folders
/// that has it, wait for the node it makes, and give the node the owner
/// and permissions the phone's own rules give it, which the secure
/// element's service opens it by.
fn drive(driver: &Driver, modules: &[PathBuf]) -> Result<()> {
    for path in skyward_modules::load(modules, &[driver.module.to_string()])? {
        skyward_sys::kmsg(&format!("loaded {}", path.display()))?;
    }
    skyward_sys::wait_file(Path::new(driver.node), NODE_MADE).with_context(|| format!("wait for the node {} makes", driver.module))?;
    skyward_sys::ueventd::apply_to(driver.node)?;
    skyward_sys::kmsg(&format!("{} is given the owner its phone describes", driver.node))
}

/// Do `steps` in order: start each program and wait until it is ready,
/// load the driver of the chip a secure element is in where one stands
/// among them, from the `modules` folders, and serve the secure element
/// service where it stands among them, which is after the secure elements'
/// own services have registered and before the weaver that reaches its
/// secure element through it starts. Each program names every folder its
/// libraries are looked for in.
pub fn start(steps: &[Step], modules: &[PathBuf]) -> Result<()> {
    let serves = serves_elements(steps);
    for step in steps {
        match step {
            Step::Start(program) => {
                if omapi_clash(&program.service.path, serves) {
                    skyward_sys::kmsg(&format!("{} is not started: the recovery serves {} itself", program.service.path, skyward_omapi::SERVICE))?;
                    continue;
                }
                crate::services::start(std::slice::from_ref(program.as_ref()), None)?;
            }
            Step::Drive(driver) => drive(driver, modules)?,
            Step::ServeElements => {
                let readers = skyward_omapi::start()?;
                skyward_sys::kmsg(&format!("{} is served, with a reader for each of {} secure elements: {}", skyward_omapi::SERVICE, readers.len(), readers.join(", ")))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skyward_config::Service;
    use skyward_programs::secure::Started;

    fn started(path: &str) -> Step {
        Step::Start(Box::new(Started {
            service: Service {
                path: path.into(),
                args: Vec::new(),
                libraries: Vec::new(),
                oneshot: false,
                ready_property: None,
                ready_service: None,
                registers: Vec::new(),
                ready_hardware_service: None,
                when: None,
                user: None,
                groups: Vec::new(),
                capabilities: Vec::new(),
                optional: true,
            },
            sockets: Vec::new(),
            environment: Vec::new(),
            anew: false,
        }))
    }

    #[test]
    fn the_vendor_omapi_is_not_kept_where_the_recovery_serves_the_service_itself() {
        let steps = vec![started("/sbin/se_omapi"), started("/sbin/qseecomd")];
        let serving = vec![Step::ServeElements];
        assert!(serves_elements(&serving));
        assert!(omapi_clash("/sbin/se_omapi", true));
        assert!(!omapi_clash("/sbin/se_omapi", false), "the vendor omapi is kept where the recovery serves nothing");
        assert!(!omapi_clash("/sbin/qseecomd", true));
        let key_paths: Vec<String> = programs(&steps).iter().map(|p| p.path.clone()).collect();
        assert!(!keep_config_service("/sbin/se_omapi", &key_paths, true));
        assert!(keep_config_service("/sbin/se_omapi", &[], false));
        assert!(!keep_config_service("/sbin/qseecomd", &key_paths, false), "a program the keys' steps start is not started twice by the configuration");
        assert!(!keep_config_service("/sbin/qseecomd", &["/vendor/bin/qseecomd".to_string()], false), "the same program named from another folder is still the same program");
        assert!(keep_config_service("/sbin/android.hardware.boot-service.qti", &key_paths, true));
    }
}

/// What `steps` are, a line each, as the `keys` command prints them.
pub fn describe(steps: &[Step]) -> Vec<String> {
    let mut lines = Vec::new();
    for step in steps {
        let program = match step {
            Step::Start(program) => program,
            Step::Drive(driver) => {
                lines.push(format!("load {}, which makes {}", driver.module, driver.node));
                continue;
            }
            Step::ServeElements => {
                lines.push(format!("serve {}", skyward_omapi::SERVICE));
                continue;
            }
        };
        let s = &program.service;
        let mut line = format!("start {}", s.path);
        for word in &s.args {
            line.push_str(&format!(" {word}"));
        }
        line.push_str(&format!("\n  as {} in {}", s.user.as_deref().unwrap_or("root"), if s.groups.is_empty() { "root".to_string() } else { s.groups.join(" ") }));
        if !s.capabilities.is_empty() {
            line.push_str(&format!(", keeping {}", s.capabilities.join(" ")));
        }
        for socket in &program.sockets {
            let owner = format!("{}:{}", socket.user.as_deref().unwrap_or("root"), socket.group.as_deref().unwrap_or("root"));
            line.push_str(&format!("\n  with the socket {} ({:?}, {:o}, {owner})", socket.name, socket.kind, socket.mode));
        }
        for (name, value) in &program.environment {
            line.push_str(&format!("\n  with {name}={value}"));
        }
        for ready in s.ready_property.iter().chain(&s.ready_service).chain(&s.ready_hardware_service) {
            line.push_str(&format!("\n  ready with {ready}"));
        }
        for name in &s.registers {
            line.push_str(&format!("\n  registering {name} as well"));
        }
        if program.anew {
            line.push_str("\n  started anew where an earlier recovery service left it running");
        }
        lines.push(line);
    }
    lines
}
