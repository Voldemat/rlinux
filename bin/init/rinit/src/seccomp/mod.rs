pub fn build_rules<'a>(
    target_arch: crate::config::shared::seccomp::SeccompArch,
    rules: impl Iterator<Item = &'a crate::config::shared::seccomp::SeccompRule>,
) -> seccompiler::Result<
    std::collections::BTreeMap<i64, Vec<seccompiler::SeccompRule>>,
> {
    rules
        .map(|s| s.to_seccompiler_structs(target_arch))
        .collect::<Result<Vec<_>, _>>()
        .and_then(|rules| {
            rules
                .into_iter()
                .try_fold(
                    std::collections::HashMap::<
                        i64,
                        Vec<seccompiler::SeccompRule>,
                    >::new(),
                    |mut acc, map| {
                        for (k, v) in map {
                            acc.entry(k).or_default().extend(v)
                        }
                        Ok(acc)
                    },
                )
                .map(|acc| acc.into_iter().collect())
        })
}

pub fn build_program(
    conf: &crate::config::shared::seccomp::Seccomp,
) -> seccompiler::Result<seccompiler::BpfProgram> {
    let target_arch =
        crate::config::shared::seccomp::SeccompArch::get_target_arch();
    conf.get_for_arch(target_arch)
        .ok_or(seccompiler::Error::EmptyFilter)
        .and_then(|c| {
            build_rules(target_arch, c.rules.iter()).map(|rules| (c, rules))
        })
        .and_then(|(c, rules)| {
            seccompiler::SeccompFilter::new(
                rules,
                c.default_action.into(),
                c.rules_action.into(),
                target_arch.into(),
            )
            .and_then(TryInto::try_into)
            .map_err(Into::into)
        })
}
