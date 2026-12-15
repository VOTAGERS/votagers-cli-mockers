use dialoguer::{Input, Select, theme::ColorfulTheme};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_GROUP_ID: &str = "id.or.votagers.mock";
pub const SPRING_BOOT_VERSION: &str = "4.1.2";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildTool {
    Maven,
    Gradle,
}

impl BuildTool {
    pub fn label(self) -> &'static str {
        match self {
            Self::Maven => "Maven",
            Self::Gradle => "Gradle",
        }
    }

    pub fn command(self) -> &'static str {
        match self {
            Self::Maven => "mvn",
            Self::Gradle => "gradle",
        }
    }

    pub fn requirement(self, grpc: bool) -> &'static str {
        match (self, grpc) {
            (Self::Maven, true) => "Maven 3.9.6 or newer",
            (Self::Maven, false) => "Maven 3.6.3 or newer",
            (Self::Gradle, _) => "Gradle 8.14 or newer, or Gradle 9",
        }
    }

    fn minimum_version(self, grpc: bool) -> (u64, u64, u64) {
        match (self, grpc) {
            (Self::Maven, true) => (3, 9, 6),
            (Self::Maven, false) => (3, 6, 3),
            (Self::Gradle, _) => (8, 14, 0),
        }
    }
}

pub fn run_command(build_tool: BuildTool) -> &'static str {
    match build_tool {
        BuildTool::Maven => "mvn spring-boot:run",
        BuildTool::Gradle => "gradle bootRun",
    }
}

pub fn build_command(build_tool: BuildTool) -> &'static str {
    match build_tool {
        BuildTool::Maven => "mvn test",
        BuildTool::Gradle => "gradle test",
    }
}

pub fn prompt_build_tool() -> Result<BuildTool, dialoguer::Error> {
    let options = ["Maven", "Gradle"];
    let selected = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Build Tool")
        .default(0)
        .items(options)
        .interact()?;

    Ok(if selected == 0 {
        BuildTool::Maven
    } else {
        BuildTool::Gradle
    })
}

pub fn prompt_validated(
    prompt: &str,
    default: &str,
    validator: fn(&str) -> bool,
    validation_message: &'static str,
) -> Result<String, dialoguer::Error> {
    Input::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(default.to_string())
        .validate_with(move |input: &String| {
            if validator(input) {
                Ok(())
            } else {
                Err(validation_message)
            }
        })
        .interact_text()
}

pub fn is_valid_project_name(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
        && value
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
}

pub fn is_valid_java_package(value: &str) -> bool {
    !value.is_empty()
        && value
            .split('.')
            .all(|segment| is_valid_java_identifier(segment) && !is_java_keyword(segment))
}

pub fn is_valid_java_type_name(value: &str) -> bool {
    value
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_uppercase())
        && is_valid_java_identifier(value)
        && !is_java_keyword(value)
}

fn is_valid_java_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    characters
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic() || character == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn is_java_keyword(value: &str) -> bool {
    matches!(
        value,
        "abstract"
            | "assert"
            | "boolean"
            | "break"
            | "byte"
            | "case"
            | "catch"
            | "char"
            | "class"
            | "const"
            | "continue"
            | "default"
            | "do"
            | "double"
            | "else"
            | "enum"
            | "extends"
            | "final"
            | "finally"
            | "float"
            | "for"
            | "goto"
            | "if"
            | "implements"
            | "import"
            | "instanceof"
            | "int"
            | "interface"
            | "long"
            | "native"
            | "new"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "return"
            | "short"
            | "static"
            | "strictfp"
            | "super"
            | "switch"
            | "synchronized"
            | "this"
            | "throw"
            | "throws"
            | "transient"
            | "try"
            | "void"
            | "volatile"
            | "while"
            | "true"
            | "false"
            | "null"
            | "_"
    )
}

pub fn package_path(package: &str) -> PathBuf {
    package.split('.').collect()
}

pub fn parse_version(output: &str) -> Option<(u64, u64, u64)> {
    output.split_whitespace().find_map(|token| {
        let token = token.trim_start_matches(['"', '\'']);
        if !token
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
        {
            return None;
        }
        let version = token
            .chars()
            .take_while(|character| character.is_ascii_digit() || *character == '.')
            .collect::<String>();
        let mut parts = version.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some((major, minor, patch))
    })
}

pub fn version_meets_requirement(version: (u64, u64, u64), minimum: (u64, u64, u64)) -> bool {
    version >= minimum
}

pub fn pluralize_resource(value: &str) -> String {
    let lowercase = value.to_ascii_lowercase();
    if lowercase.ends_with('y') && lowercase.len() > 1 {
        let preceding = lowercase.as_bytes()[lowercase.len() - 2];
        if matches!(preceding, b'a' | b'e' | b'i' | b'o' | b'u') {
            format!("{lowercase}s")
        } else {
            format!("{}ies", &lowercase[..lowercase.len() - 1])
        }
    } else if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|suffix| lowercase.ends_with(suffix))
    {
        format!("{lowercase}es")
    } else {
        format!("{lowercase}s")
    }
}

pub fn render_template(template: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.to_string(), |content, (key, value)| {
            content.replace(key, value)
        })
}

pub fn verify_requirements(build_tool: BuildTool, grpc: bool) -> io::Result<()> {
    verify_command_version("java", &["-version"], (17, 0, 0), "JDK 17 or newer")?;
    verify_command_version("javac", &["-version"], (17, 0, 0), "JDK 17 or newer")?;

    let requirement = if build_tool == BuildTool::Maven && grpc {
        "Maven 3.9.6 or newer (required by the gRPC protobuf plugin)"
    } else {
        build_tool.requirement(grpc)
    };
    verify_command_version(
        build_tool.command(),
        &["--version"],
        build_tool.minimum_version(grpc),
        requirement,
    )
}

fn verify_command_version(
    command: &str,
    args: &[&str],
    minimum: (u64, u64, u64),
    requirement: &str,
) -> io::Result<()> {
    let output = Command::new(command).args(args).output().map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Required tool '{command}' is unavailable. Install {requirement}."),
        )
    })?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let version = parse_version(&combined).ok_or_else(|| {
        io::Error::other(format!(
            "Could not read the {command} version. Install {requirement}."
        ))
    })?;
    if !output.status.success() || !version_meets_requirement(version, minimum) {
        return Err(io::Error::other(format!(
            "Detected {command} {}.{}.{}. Install {requirement}.",
            version.0, version.1, version.2
        )));
    }
    println!(
        "Detected {command} {}.{}.{}",
        version.0, version.1, version.2
    );
    Ok(())
}

pub fn write_project(
    target_directory: &Path,
    project_name: &str,
    files: Vec<(PathBuf, String)>,
) -> io::Result<PathBuf> {
    if !is_valid_project_name(project_name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Project name must be a safe single path segment.",
        ));
    }

    fs::create_dir_all(target_directory)?;
    let project_directory = target_directory.join(project_name);
    fs::create_dir(&project_directory)?;

    for (relative_path, contents) in files {
        if relative_path.is_absolute()
            || relative_path
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Generated file paths must stay inside the project directory.",
            ));
        }
        let file_path = project_directory.join(relative_path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, contents)?;
    }

    Ok(project_directory)
}

#[cfg(test)]
mod tests {
    use super::{
        BuildTool, is_valid_java_package, is_valid_java_type_name, is_valid_project_name,
        package_path, parse_version, pluralize_resource, version_meets_requirement, write_project,
    };
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_directory() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "votagers-springboot-test-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn project_names_are_safe_single_path_segments() {
        assert!(is_valid_project_name("springboot-rest-mock"));
        assert!(is_valid_project_name("votagers_api.v2"));
        assert!(!is_valid_project_name("../outside"));
        assert!(!is_valid_project_name("nested/project"));
        assert!(!is_valid_project_name(".."));
        assert!(!is_valid_project_name(""));
    }

    #[test]
    fn java_packages_accept_identifiers_and_reject_keywords() {
        assert!(is_valid_java_package("id.or.votagers.mock"));
        assert!(is_valid_java_package("com.example_1.mock"));
        assert!(!is_valid_java_package("id.or.class"));
        assert!(!is_valid_java_package("id.or.bad-name"));
        assert!(!is_valid_java_package("../outside"));
    }

    #[test]
    fn type_names_must_be_valid_java_class_identifiers() {
        assert!(is_valid_java_type_name("UserProfile"));
        assert!(!is_valid_java_type_name("userProfile"));
        assert!(!is_valid_java_type_name("User;System"));
    }

    #[test]
    fn package_names_map_to_java_source_directories() {
        assert_eq!(
            package_path("id.or.votagers.mock"),
            Path::new("id/or/votagers/mock")
        );
    }

    #[test]
    fn tool_versions_are_parsed_from_command_output() {
        assert_eq!(
            parse_version("openjdk version \"21.0.2\""),
            Some((21, 0, 2))
        );
        assert_eq!(parse_version("Apache Maven 3.8.7"), Some((3, 8, 7)));
        assert_eq!(
            parse_version(
                "Maven home: /usr/share/maven/1.0.0\nApache Maven 3.8.7\nJava version: 17.0.21"
            ),
            Some((3, 8, 7))
        );
        assert_eq!(parse_version("Gradle 8.14.2"), Some((8, 14, 2)));
        assert_eq!(parse_version("no version here"), None);
    }

    #[test]
    fn tool_versions_respect_minimum_requirements() {
        assert!(version_meets_requirement((17, 0, 0), (17, 0, 0)));
        assert!(!version_meets_requirement((16, 0, 9), (17, 0, 0)));
        assert!(version_meets_requirement((3, 9, 6), (3, 9, 6)));
        assert!(!version_meets_requirement((3, 9, 5), (3, 9, 6)));
        assert!(version_meets_requirement((9, 0, 0), (8, 14, 0)));
        assert_eq!(BuildTool::Maven.requirement(true), "Maven 3.9.6 or newer");
        assert_eq!(BuildTool::Maven.requirement(false), "Maven 3.6.3 or newer");
        assert_eq!(
            BuildTool::Gradle.requirement(false),
            "Gradle 8.14 or newer, or Gradle 9"
        );
    }

    #[test]
    fn resource_names_are_pluralized_for_endpoint_paths() {
        assert_eq!(pluralize_resource("User"), "users");
        assert_eq!(pluralize_resource("Category"), "categories");
        assert_eq!(pluralize_resource("Key"), "keys");
        assert_eq!(pluralize_resource("Address"), "addresses");
    }

    #[test]
    fn project_writer_never_overwrites_an_existing_project() {
        let target = unique_test_directory();
        let files = vec![(
            Path::new("marker.txt").to_path_buf(),
            "original".to_string(),
        )];
        let project = write_project(&target, "safe-project", files.clone())
            .expect("first project creation should succeed");

        let error = write_project(&target, "safe-project", files)
            .expect_err("existing projects must not be overwritten");

        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read_to_string(project.join("marker.txt")).expect("marker should remain"),
            "original"
        );
        fs::remove_dir_all(target).expect("temporary test directory should be removed");
    }

    #[test]
    fn project_writer_rejects_traversal_names_without_writing() {
        let target = unique_test_directory();

        let error = write_project(&target, "../outside", Vec::new())
            .expect_err("path traversal project names must be rejected");

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(!target.exists());
    }
}
