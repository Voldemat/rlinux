pub mod cgroup;
pub mod seccomp;

pub struct Actor {
    context: crate::context::Context,
    config: crate::config::unit::Unit,
}

impl Actor {
    pub fn new(
        context: crate::context::Context,
        unit: crate::config::unit::Unit,
    ) -> Self {
        Self {
            context,
            config: unit,
        }
    }

    pub async fn main(self) -> Result<(), String> {
        let crate::config::unit::UnitSpec::Service(unit) = self.config.spec
        else {
            return Err(
                "Only service units are supported right now".to_string()
            );
        };
        let program = seccomp::build_program(&unit.seccomp)
            .map_err(|e| format!("Failed to build seccomp program: {e}"))?;
        self.context
            .logger
            .lock()
            .await
            .info(&format!("Created seccomp program: {:?}", program));
        let cgroup_path =
            cgroup::create_cgroup(&self.config.name, &unit.cgroup)
                .await
                .map_err(|e| e.to_string())?;
        self.context
            .logger
            .lock()
            .await
            .info(&format!("Create cgroup: {}", cgroup_path.display()));

        Ok(())
    }
}
