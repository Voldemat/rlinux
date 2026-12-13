/// List of CPU or memory node numbers in kernel syntax: "0-3,5,7-8".
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct IdList(Vec<(u32, u32)>);

impl TryFrom<String> for IdList {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let parse = |x: &str| {
            x.trim()
                .parse::<u32>()
                .map_err(|_| format!("invalid id list {s:?}"))
        };
        let ranges = s
            .split(',')
            .map(|part| match part.split_once('-') {
                Some((a, b)) => {
                    let (a, b) = (parse(a)?, parse(b)?);
                    if a > b {
                        return Err(format!("invalid range {a}-{b} in {s:?}"));
                    }
                    Ok((a, b))
                }
                None => parse(part).map(|n| (n, n)),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if ranges.is_empty() {
            return Err("id list must not be empty".into());
        }
        Ok(Self(ranges))
    }
}

impl std::fmt::Display for IdList {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (i, (a, b)) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            if a == b {
                write!(f, "{a}")?
            } else {
                write!(f, "{a}-{b}")?
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CpusetPartition {
    Member,
    Root,
    Isolated,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpusetLimits {
    /// cpuset.cpus
    pub cpus: Option<IdList>,
    /// cpuset.mems
    pub mems: Option<IdList>,
    /// cpuset.cpus.exclusive: CPUs reserved for this cgroup's partition
    pub cpus_exclusive: Option<IdList>,
    /// cpuset.cpus.partition
    pub partition: Option<CpusetPartition>,
}

impl CpusetLimits {
    /// (file, content) pairs, in the order they must be written.
    pub fn writes(&self) -> Vec<(&'static str, String)> {
        let mut w = Vec::new();
        if let Some(c) = &self.cpus {
            w.push(("cpuset.cpus", c.to_string()));
        }
        if let Some(m) = &self.mems {
            w.push(("cpuset.mems", m.to_string()));
        }
        if let Some(e) = &self.cpus_exclusive {
            w.push(("cpuset.cpus.exclusive", e.to_string()));
        }
        if let Some(p) = self.partition {
            let v = match p {
                CpusetPartition::Member => "member",
                CpusetPartition::Root => "root",
                CpusetPartition::Isolated => "isolated",
            };
            w.push(("cpuset.cpus.partition", v.into())); // last: depends on the CPUs above
        }
        w
    }
}

