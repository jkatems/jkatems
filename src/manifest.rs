use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageManifest {
    pub package: PackageSection,
    pub build: BuildSection,
    pub dependencies: Vec<Dependency>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageSection {
    pub name: String,
    pub version: String,
    pub source: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildSection {
    pub backend: BackendTarget,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendTarget {
    LlvmIr,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dependency {
    pub name: String,
    pub requirement: DependencyRequirement,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DependencyRequirement {
    Path(String),
    Version(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Section {
    None,
    Package,
    Build,
    Dependencies,
}

pub fn parse_manifest(source: &str) -> Result<PackageManifest, Vec<Diagnostic>> {
    let mut parser = ManifestParser::new(source);
    parser.parse()
}

struct ManifestParser<'a> {
    source: &'a str,
    diagnostics: DiagnosticBag,
    section: Section,
    name: Option<String>,
    version: Option<String>,
    source_dir: Option<String>,
    backend: Option<BackendTarget>,
    dependencies: Vec<Dependency>,
}

impl<'a> ManifestParser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            diagnostics: DiagnosticBag::new(),
            section: Section::None,
            name: None,
            version: None,
            source_dir: None,
            backend: None,
            dependencies: Vec::new(),
        }
    }

    fn parse(&mut self) -> Result<PackageManifest, Vec<Diagnostic>> {
        for (line_index, line) in self.source.lines().enumerate() {
            let line_number = line_index + 1;
            let trimmed = line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if trimmed.starts_with('[') {
                self.parse_section(trimmed, line_number);
                continue;
            }

            self.parse_entry(trimmed, line_number);
        }

        let name = self.require_field(self.name.clone(), "package.name", 1);
        let version = self.require_field(self.version.clone(), "package.version", 1);
        let source_dir = self.source_dir.clone().unwrap_or_else(|| ".".to_string());
        let backend = self.backend.clone().unwrap_or(BackendTarget::LlvmIr);

        if self.diagnostics.has_errors() {
            return Err(std::mem::take(&mut self.diagnostics).into_vec());
        }

        Ok(PackageManifest {
            package: PackageSection {
                name: name.expect("required field checked"),
                version: version.expect("required field checked"),
                source: source_dir,
            },
            build: BuildSection { backend },
            dependencies: self.dependencies.clone(),
        })
    }

    fn parse_section(&mut self, trimmed: &str, line: usize) {
        if !trimmed.ends_with(']') {
            self.error(
                line,
                "section de manifeste invalide",
                Some("exemple: [package]"),
            );
            return;
        }

        let name = &trimmed[1..trimmed.len() - 1];
        self.section = match name {
            "package" => Section::Package,
            "build" => Section::Build,
            "dependencies" => Section::Dependencies,
            _ => {
                self.error(
                    line,
                    format!("section `{name}` inconnue"),
                    Some("sections supportees: [package], [build], [dependencies]"),
                );
                Section::None
            }
        };
    }

    fn parse_entry(&mut self, trimmed: &str, line: usize) {
        let Some((key, value)) = trimmed.split_once('=') else {
            self.error(
                line,
                "entree de manifeste invalide",
                Some("format attendu: cle = \"valeur\""),
            );
            return;
        };

        let key = key.trim();
        let value = value.trim();
        let Some(value) = parse_string(value) else {
            self.error(
                line,
                "valeur de manifeste invalide",
                Some("les valeurs V0 doivent etre des chaines entre guillemets"),
            );
            return;
        };

        match self.section {
            Section::Package => self.parse_package_entry(key, value, line),
            Section::Build => self.parse_build_entry(key, value, line),
            Section::Dependencies => self.parse_dependency_entry(key, value, line),
            Section::None => self.error(
                line,
                "entree hors section",
                Some("ajoute [package], [build] ou [dependencies] avant les entrees"),
            ),
        }
    }

    fn parse_package_entry(&mut self, key: &str, value: String, line: usize) {
        match key {
            "name" => {
                if is_valid_package_name(&value) {
                    self.name = Some(value);
                } else {
                    self.error(
                        line,
                        "nom de paquet invalide",
                        Some("utilise lettres, chiffres, tirets bas ou tirets"),
                    );
                }
            }
            "version" => {
                if is_valid_version(&value) {
                    self.version = Some(value);
                } else {
                    self.error(
                        line,
                        "version de paquet invalide",
                        Some("format V0 attendu: MAJOR.MINOR.PATCH, exemple 0.1.0"),
                    );
                }
            }
            "source" => {
                if value.is_empty() {
                    self.error(line, "source vide interdite", None);
                } else {
                    self.source_dir = Some(value);
                }
            }
            _ => self.error(
                line,
                format!("champ package `{key}` inconnu"),
                Some("champs supportes: name, version, source"),
            ),
        }
    }

    fn parse_build_entry(&mut self, key: &str, value: String, line: usize) {
        match key {
            "backend" => match value.as_str() {
                "llvm-ir" => self.backend = Some(BackendTarget::LlvmIr),
                _ => self.error(
                    line,
                    format!("backend `{value}` non supporte"),
                    Some("backend V0 supporte: llvm-ir"),
                ),
            },
            _ => self.error(
                line,
                format!("champ build `{key}` inconnu"),
                Some("champ supporte: backend"),
            ),
        }
    }

    fn parse_dependency_entry(&mut self, key: &str, value: String, line: usize) {
        if !is_valid_package_name(key) {
            self.error(
                line,
                "nom de dependance invalide",
                Some("utilise lettres, chiffres, tirets bas ou tirets"),
            );
            return;
        }

        if value.is_empty() {
            self.error(line, "dependance vide interdite", None);
            return;
        }

        if self.dependencies.iter().any(|dep| dep.name == key) {
            self.error(
                line,
                format!("dependance `{key}` deja declaree"),
                Some("supprime le doublon ou renomme la dependance"),
            );
            return;
        }

        self.dependencies.push(Dependency {
            name: key.to_string(),
            requirement: if is_valid_version(&value) {
                DependencyRequirement::Version(value)
            } else {
                DependencyRequirement::Path(value)
            },
        });
    }

    fn require_field(&mut self, value: Option<String>, field: &str, line: usize) -> Option<String> {
        if value.is_none() {
            self.error(
                line,
                format!("champ `{field}` manquant"),
                Some("le manifeste local V0 exige package.name et package.version"),
            );
        }
        value
    }

    fn error(&mut self, line: usize, message: impl Into<String>, hint: Option<&str>) {
        self.diagnostics
            .error(Some(Span::new(0, 0, line, 1)), message.into(), hint);
    }
}

fn parse_string(value: &str) -> Option<String> {
    if value.len() < 2 || !value.starts_with('"') || !value.ends_with('"') {
        return None;
    }

    let inner = &value[1..value.len() - 1];
    let mut parsed = String::new();
    let mut chars = inner.chars();

    while let Some(ch) = chars.next() {
        if ch != '\\' {
            parsed.push(ch);
            continue;
        }

        match chars.next()? {
            '"' => parsed.push('"'),
            '\\' => parsed.push('\\'),
            'n' => parsed.push('\n'),
            't' => parsed.push('\t'),
            _ => return None,
        }
    }

    Some(parsed)
}

fn is_valid_package_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

fn is_valid_version(value: &str) -> bool {
    let parts = value.split('.').collect::<Vec<_>>();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_manifest() {
        let manifest = parse_manifest(
            r#"
            [package]
            name = "demo"
            version = "0.1.0"

            [build]
            backend = "llvm-ir"
            "#,
        )
        .expect("manifest should parse");

        assert_eq!(manifest.package.name, "demo");
        assert_eq!(manifest.build.backend, BackendTarget::LlvmIr);
    }

    #[test]
    fn parses_local_dependencies() {
        let manifest = parse_manifest(
            r#"
            [package]
            name = "demo"
            version = "0.1.0"

            [dependencies]
            ai_core = "../ai_core"
            "#,
        )
        .expect("manifest should parse");

        assert_eq!(manifest.dependencies.len(), 1);
        assert_eq!(
            manifest.dependencies[0].requirement,
            DependencyRequirement::Path("../ai_core".to_string())
        );
    }

    #[test]
    fn parses_versioned_dependencies() {
        let manifest = parse_manifest(
            r#"
            [package]
            name = "demo"
            version = "0.1.0"

            [dependencies]
            ai_core = "1.2.3"
            "#,
        )
        .expect("manifest should parse");

        assert_eq!(manifest.dependencies.len(), 1);
        assert_eq!(
            manifest.dependencies[0].requirement,
            DependencyRequirement::Version("1.2.3".to_string())
        );
    }

    #[test]
    fn rejects_unknown_backend() {
        let diagnostics = parse_manifest(
            r#"
            [package]
            name = "demo"
            version = "0.1.0"

            [build]
            backend = "c"
            "#,
        )
        .expect_err("manifest should fail");

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("backend"))
        );
    }
}
