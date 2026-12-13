#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct DeviceId {
    pub major: u32,
    pub minor: u32,
}

impl TryFrom<String> for DeviceId {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let (a, b) = s
            .split_once(':')
            .ok_or_else(|| format!("device {s:?}: expected major:minor"))?;
        Ok(Self {
            major: a
                .parse()
                .map_err(|_| format!("device {s:?}: bad major number"))?,
            minor: b
                .parse()
                .map_err(|_| format!("device {s:?}: bad minor number"))?,
        })
    }
}

impl std::fmt::Display for DeviceId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}:{}", self.major, self.minor)
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IoDeviceLimits {
    pub device: DeviceId,
    /// Per-device io.weight; replaces the default weight for this device.
    pub weight: Option<super::shared::Weight>,
    pub rbps: Option<super::shared::Limit>, // read bytes per second
    pub wbps: Option<super::shared::Limit>, // write bytes per second
    pub riops: Option<super::shared::Limit>, // read I/O operations per second
    pub wiops: Option<super::shared::Limit>, // write I/O operations per second
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IoLimits {
    /// Default io.weight for all devices.
    pub weight: Option<super::shared::Weight>,
    #[serde(default)]
    pub devices: Vec<IoDeviceLimits>,
}

impl IoLimits {
    /// (file, content) pairs. io.weight and io.max take one line per write.
    pub fn writes(&self) -> Vec<(&'static str, String)> {
        let mut w = Vec::new();
        if let Some(super::shared::Weight(v)) = self.weight {
            w.push(("io.weight", format!("default {v}")));
        }
        for d in &self.devices {
            if let Some(super::shared::Weight(v)) = d.weight {
                w.push(("io.weight", format!("{} {v}", d.device)));
            }
            let max: Vec<String> = [
                ("rbps", d.rbps),
                ("wbps", d.wbps),
                ("riops", d.riops),
                ("wiops", d.wiops),
            ]
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| format!("{k}={v}")))
            .collect();
            if !max.is_empty() {
                w.push(("io.max", format!("{} {}", d.device, max.join(" "))));
            }
        }
        w
    }
}
