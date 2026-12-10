//! CLI parameter parsing.

use super::protocol::ProtocolKind;
use super::workloads::Layout;

#[derive(Clone, Debug)]
pub struct Params {
    pub manifest_path: String,
    pub family: Option<String>,
    pub workload: Option<String>,
    pub entities: Option<usize>,
    pub components: Option<Vec<usize>>,
    pub types: Option<Vec<usize>>,
    pub layout: Option<Layout>,
    pub protocol: ProtocolKind,
    pub arms: Option<Vec<String>>,
    pub csv: Option<String>,
    pub derived: Option<String>,
    pub core: Option<usize>,
    pub density: Option<f32>,
    pub help: bool,
    pub list_workloads: bool,
    pub print_pinned_core: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self::new()
    }
}

impl Params {
    pub fn new() -> Self {
        Self {
            manifest_path: "matrix.toml".into(),
            family: None,
            workload: None,
            entities: None,
            components: None,
            types: None,
            layout: None,
            protocol: ProtocolKind::Gate,
            arms: None,
            csv: None,
            derived: None,
            core: None,
            density: None,
            help: false,
            list_workloads: false,
            print_pinned_core: false,
        }
    }

    pub fn parse() -> Result<Self, String> {
        let argv: Vec<String> = std::env::args().skip(1).collect();
        Self::parse_from(&argv)
    }

    pub fn parse_from(argv: &[String]) -> Result<Self, String> {
        let mut params = Self::new();
        let mut i = 0usize;
        while i < argv.len() {
            let arg = argv[i].as_str();
            let value = |i: usize, name: &str| -> Result<&str, String> {
                argv.get(i + 1)
                    .map(String::as_str)
                    .ok_or_else(|| format!("{name} needs a value"))
            };
            match arg {
                "--help" | "-h" => {
                    params.help = true;
                    return Ok(params);
                }
                "--list-workloads" => params.list_workloads = true,
                "--print-pinned-core" => params.print_pinned_core = true,
                "--gate" => params.protocol = ProtocolKind::Gate,
                "--probe" => params.protocol = ProtocolKind::Probe,
                "--protocol" => {
                    let value = value(i, "--protocol")?;
                    params.protocol = ProtocolKind::parse(value).ok_or_else(|| {
                        format!("unknown protocol `{value}`; expected gate or probe")
                    })?;
                    i += 1;
                }
                "--manifest" => {
                    params.manifest_path = value(i, "--manifest")?.to_string();
                    i += 1;
                }
                "--family" => {
                    params.family = Some(value(i, "--family")?.to_string());
                    i += 1;
                }
                "--workload" => {
                    params.workload = Some(value(i, "--workload")?.to_string());
                    i += 1;
                }
                "--entities" => {
                    let value = value(i, "--entities")?;
                    let n = value.parse().map_err(|_| {
                        format!("--entities expects a non-negative integer, got `{value}`")
                    })?;
                    if n == 0 {
                        return Err("--entities must be >= 1".into());
                    }
                    params.entities = Some(n);
                    i += 1;
                }
                "--components" => {
                    params.components = Some(parse_usize_list(
                        value(i, "--components")?,
                        "--components",
                        0,
                    )?);
                    i += 1;
                }
                "--types" => {
                    params.types = Some(parse_usize_list(value(i, "--types")?, "--types", 1)?);
                    i += 1;
                }
                "--layout" => {
                    let value = value(i, "--layout")?;
                    params.layout = Some(Layout::parse(value).ok_or_else(|| {
                        format!(
                            "unknown layout `{value}`; expected dense, modular, sparse, random"
                        )
                    })?);
                    i += 1;
                }
                "--arms" => {
                    let value = value(i, "--arms")?;
                    let arms: Vec<String> = value
                        .split(',')
                        .map(str::trim)
                        .filter(|arm| !arm.is_empty())
                        .map(str::to_string)
                        .collect();
                    if arms.is_empty() {
                        return Err("--arms needs at least one arm or substring".into());
                    }
                    params.arms = Some(arms);
                    i += 1;
                }
                "--csv" => {
                    params.csv = Some(value(i, "--csv")?.to_string());
                    i += 1;
                }
                "--derived" => {
                    params.derived = Some(value(i, "--derived")?.to_string());
                    i += 1;
                }
                "--core" => {
                    let value = value(i, "--core")?;
                    params.core = Some(
                        value
                            .parse()
                            .map_err(|_| format!("--core expects an integer, got `{value}`"))?,
                    );
                    i += 1;
                }
                "--density" => {
                    let value = value(i, "--density")?;
                    let density: f32 = value
                        .parse()
                        .map_err(|_| format!("--density expects a number, got `{value}`"))?;
                    if !(0.0..=1.0).contains(&density) {
                        return Err("--density must be in 0.0..=1.0".into());
                    }
                    params.density = Some(density);
                    i += 1;
                }
                other => return Err(format!("unknown argument `{other}`")),
            }
            i += 1;
        }
        Ok(params)
    }
}

fn parse_usize_list(value: &str, name: &str, min: usize) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let parsed: usize = item
            .parse()
            .map_err(|_| format!("{name} expects integers, got `{item}`"))?;
        if parsed < min {
            return Err(format!("{name} values must be >= {min}, got {parsed}"));
        }
        out.push(parsed);
    }
    if out.is_empty() {
        return Err(format!("{name} needs at least one value"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Params, String> {
        let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        Params::parse_from(&owned)
    }

    #[test]
    fn parses_valid_cli_flags() {
        let p = parse(&[
            "--family", "iteration",
            "--workload", "read_components",
            "--entities", "10000",
            "--components", "2,4",
            "--types", "64,256",
            "--layout", "sparse",
            "--density", "0.5",
            "--protocol", "probe",
            "--arms", "nagara_ecs,hecs",
            "--core", "2",
            "--csv", "out.csv",
            "--derived", "out-derived.csv",
        ])
        .unwrap();
        assert_eq!(p.family.as_deref(), Some("iteration"));
        assert_eq!(p.workload.as_deref(), Some("read_components"));
        assert_eq!(p.entities, Some(10000));
        assert_eq!(p.components.as_deref(), Some(&[2, 4][..]));
        assert_eq!(p.types.as_deref(), Some(&[64, 256][..]));
        assert_eq!(p.layout, Some(Layout::Sparse));
        assert_eq!(p.density, Some(0.5));
        assert_eq!(p.protocol, ProtocolKind::Probe);
        assert_eq!(p.arms.as_deref(), Some(&["nagara_ecs".to_string(), "hecs".to_string()][..]));
        assert_eq!(p.core, Some(2));
        assert_eq!(p.csv.as_deref(), Some("out.csv"));
        assert_eq!(p.derived.as_deref(), Some("out-derived.csv"));
    }

    #[test]
    fn rejects_unknown_and_invalid_flags() {
        assert!(parse(&["--unknown"]).is_err());
        assert!(parse(&["--entities", "0"]).is_err());
        assert!(parse(&["--density", "1.5"]).is_err());
        assert!(parse(&["--protocol", "fast"]).is_err());
        assert!(parse(&["--layout", "clustered"]).is_err());
        assert_eq!(parse(&["--layout", "grouped"]).unwrap().layout, Some(Layout::Grouped));
    }
}
