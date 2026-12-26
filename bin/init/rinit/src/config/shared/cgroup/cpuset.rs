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

impl std::fmt::Display for CpusetPartition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Member => f.write_str("member"),
            Self::Root => f.write_str("root"),
            Self::Isolated => f.write_str("isolated"),
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpusetLimits {
    pub cpus: Option<IdList>,
    pub mems: Option<IdList>,
    pub cpus_exclusive: Option<IdList>,
    pub partition: Option<CpusetPartition>,
}
