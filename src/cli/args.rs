use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Parsed {
    values: HashMap<String, String>,
    flags: HashSet<String>,
    pub positionals: Vec<String>,
}

pub struct Spec<'a> {
    pub values: &'a [&'a str],
    pub flags: &'a [&'a str],
}

pub fn parse(args: &[String], spec: &Spec) -> Result<Parsed, String> {
    let mut out = Parsed::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--" {
            out.positionals.extend(args[i + 1..].iter().cloned());
            break;
        }
        if arg.len() > 1 && arg.starts_with('-') {
            let raw = arg.trim_start_matches('-');
            let (name, inline) = match raw.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (raw, None),
            };
            if spec.flags.contains(&name) {
                let enabled = inline
                    .as_deref()
                    .map(|v| !matches!(v, "false" | "0" | "no"))
                    .unwrap_or(true);
                if enabled {
                    out.flags.insert(name.to_string());
                }
            } else if spec.values.contains(&name) {
                let val = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        if i >= args.len() {
                            return Err(format!("falta valor para -{name}"));
                        }
                        args[i].clone()
                    }
                };
                out.values.insert(name.to_string(), val);
            } else {
                return Err(format!("opcion desconocida: {arg}"));
            }
            i += 1;
            continue;
        }
        out.positionals.push(arg.clone());
        i += 1;
    }
    Ok(out)
}

impl Parsed {
    pub fn flag(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.flags.contains(*n))
    }

    pub fn value(&self, names: &[&str]) -> Option<&str> {
        names.iter().find_map(|n| self.values.get(*n)).map(|s| s.as_str())
    }

    pub fn was_set(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.flags.contains(*n) || self.values.contains_key(*n))
    }

    pub fn string(&self, names: &[&str], default: &str) -> String {
        self.value(names).unwrap_or(default).to_string()
    }

    pub fn usize(&self, names: &[&str], default: usize) -> Result<usize, String> {
        match self.value(names) {
            None => Ok(default),
            Some(v) => v
                .parse::<usize>()
                .map_err(|_| format!("valor invalido para {}: {v}", names[0])),
        }
    }

    pub fn f64(&self, names: &[&str], default: f64) -> Result<f64, String> {
        match self.value(names) {
            None => Ok(default),
            Some(v) => v
                .parse::<f64>()
                .map_err(|_| format!("valor invalido para {}: {v}", names[0])),
        }
    }
}
